// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;

mod expression;
mod limits;
mod voice;
pub use expression::Expression;
pub(crate) use limits::*;
pub use voice::Hello;

use serde_json::{json, Value};

use crate::registry::{Source, SynthSpec};

/// One part of a reading as it arrives: the bytes and the sample rate they
/// were made at.
type PartSink<'a> = &'a mut dyn FnMut(&[u8], u32) -> Result<(), String>;

fn trace(event: &str) {
    if std::env::var_os("PARLO_SYNTH_TRACE").is_some() {
        eprintln!("synth {event}");
    }
}

struct Inner {
    stdin: Mutex<ChildStdin>,
    lines: Mutex<Receiver<String>>,
    hello: Hello,
    next: AtomicU64,
    dead: AtomicBool,
}

pub struct Synth {
    child: Child,
    inner: Arc<Inner>,
}

impl Synth {
    pub fn start_with(
        script: &Path,
        voices: &Path,
        extra: &[(&str, String)],
    ) -> Result<Self, String> {
        if !script.is_file() {
            return Err(format!(
                "the speech engine is missing at {}; install the piper adapter",
                script.display()
            ));
        }
        let python = crate::sidecar::quiet_python(&crate::sidecar::python_for(
            script.parent().unwrap_or(Path::new(".")),
        ));
        let mut command = Command::new(&python);
        crate::config::apply_huggingface(&mut command);
        crate::quiet::hide(&mut command);
        command
            .arg(script)
            .env("PARLO_PIPER_VOICES", voices)
            .env("PARLO_TTS_MODELS_DIR", voices)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for (key, value) in extra {
            command.env(key, value);
        }
        crate::quiet::hide(&mut command);
        let mut child = command
            .spawn()
            .map_err(|error| format!("cannot start the speech engine with {python}: {error}"))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "the speech engine has no standard input".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "the speech engine has no standard output".to_string())?;
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let hello = match read_line(&lines, START_TIMEOUT).and_then(|line| {
            serde_json::from_str::<Hello>(&line)
                .map_err(|error| format!("the speech engine sent an invalid hello: {error}"))
        }) {
            Ok(hello) => hello,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        };
        if hello.protocol != PROTOCOL {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "the speech engine speaks protocol {} and this build speaks {PROTOCOL}",
                hello.protocol
            ));
        }
        if hello.engine.trim().is_empty() {
            let _ = child.kill();
            let _ = child.wait();
            return Err("the speech engine did not name itself".to_string());
        }
        let inner = Arc::new(Inner {
            stdin: Mutex::new(stdin),
            lines: Mutex::new(lines),
            hello,
            next: AtomicU64::new(1),
            dead: AtomicBool::new(false),
        });
        Ok(Self { child, inner })
    }

    pub fn hello(&self) -> &Hello {
        &self.inner.hello
    }

    pub fn next_request_id(&self) -> u64 {
        self.inner.next.fetch_add(1, Ordering::SeqCst)
    }

    pub fn is_dead(&self) -> bool {
        self.inner.dead.load(Ordering::SeqCst)
    }

    pub fn running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

impl Synth {
    fn send(&self, value: &Value) -> Result<(), String> {
        if self.inner.dead.load(Ordering::SeqCst) {
            return Err("the speech engine is not running".to_string());
        }
        let line = format!("{value}\n");
        trace(&format!(
            "send id={} bytes={}",
            value.get("id").map_or(0, |id| id.as_u64().unwrap_or(0)),
            line.len()
        ));
        let mut stdin = self
            .inner
            .stdin
            .lock()
            .map_err(|_| "the speech engine writer is poisoned".to_string())?;
        stdin
            .write_all(line.as_bytes())
            .and_then(|()| stdin.flush())
            .map_err(|error| {
                self.inner.dead.store(true, Ordering::SeqCst);
                format!("the speech engine stopped: {error}")
            })
    }

    fn read(&self, timeout: Duration) -> Result<String, String> {
        let lines = self
            .inner
            .lines
            .lock()
            .map_err(|_| "the speech engine reader is poisoned".to_string())?;
        let started = Instant::now();
        let outcome = read_line(&lines, timeout);
        trace(&format!(
            "read ms={} {}",
            started.elapsed().as_millis(),
            match &outcome {
                Ok(line) => format!("bytes={}", line.len()),
                Err(error) => format!("error={error}"),
            }
        ));
        if outcome.is_err() {
            self.inner.dead.store(true, Ordering::SeqCst);
        }
        outcome
    }

    #[cfg(test)]
    pub fn speak(&self, text: &str, voice: &str, speed: f32) -> Result<(Vec<u8>, u32), String> {
        self.speak_with_id(self.next_request_id(), text, voice, Some(speed), None)
    }

    #[cfg(test)]
    pub fn speak_with_id(
        &self,
        id: u64,
        text: &str,
        voice: &str,
        speed: Option<f32>,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        self.speak_with_id_in(id, text, voice, None, speed, emotion)
    }

    /// The same request, told the language to read in. Engines that read every
    /// text the same way ignore the field; the multilingual ones need it.
    pub fn speak_with_id_in(
        &self,
        id: u64,
        text: &str,
        voice: &str,
        language: Option<&str>,
        speed: Option<f32>,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        self.speak_with_id_in_at(id, text, voice, language, speed, emotion, None)
    }

    /// The same request, at a step count an engine that makes a voice in steps
    /// can follow. An engine that has no steps ignores the field.
    #[allow(clippy::too_many_arguments)]
    pub fn speak_with_id_in_at(
        &self,
        id: u64,
        text: &str,
        voice: &str,
        language: Option<&str>,
        speed: Option<f32>,
        emotion: Option<f32>,
        steps: Option<u32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let text = text.trim();
        if text.is_empty() {
            return Err("there is nothing to speak".to_string());
        }
        if text.chars().count() > MAX_TEXT {
            return Err(format!("the text is longer than {MAX_TEXT} characters"));
        }
        if let Some(pace) = speed {
            if !(0.5..=2.0).contains(&pace) {
                return Err("the speed must be between 0.5 and 2.0".to_string());
            }
        }
        if !self
            .inner
            .hello
            .capabilities
            .iter()
            .any(|capability| capability == "speak")
        {
            return Err("the speech engine does not offer speak".to_string());
        }
        if !self.inner.hello.voices.is_empty()
            && !self
                .inner
                .hello
                .voices
                .iter()
                .any(|candidate| candidate.id == voice)
        {
            let installed: Vec<&str> = self
                .inner
                .hello
                .voices
                .iter()
                .map(|candidate| candidate.id.as_str())
                .collect();
            return Err(format!(
                "the speech engine has no voice named {voice}; installed voices: {}",
                installed.join(", ")
            ));
        }
        let mut request = json!({
            "op": "speak",
            "id": id,
            "text": text,
            "voice": voice,
        });
        if let Some(pace) = speed {
            request["speed"] = json!(level_of(pace));
        }
        if let Some(level) = emotion {
            request["emotion"] = json!(level_of(level));
        }
        if let Some(language) = language {
            request["language"] = json!(language);
        }
        if let Some(steps) = steps {
            if !(4..=64).contains(&steps) {
                return Err("the steps must be between 4 and 64".to_string());
            }
            request["steps"] = json!(steps);
        }
        self.ask(id, request)
    }

    /// One request for a text read in the emotion an engine acts, in a voice
    /// held by a reference recording. The reference is the voice itself, so
    /// the emotion moves and the speaker does not.
    pub fn speak_toned_in(
        &self,
        id: u64,
        text: &str,
        voice: &str,
        language: Option<&str>,
        tone: &str,
    ) -> Result<(Vec<u8>, u32), String> {
        let text = text.trim();
        if text.is_empty() {
            return Err("there is nothing to speak".to_string());
        }
        if text.chars().count() > MAX_TEXT {
            return Err(format!("the text is longer than {MAX_TEXT} characters"));
        }
        if tone.trim().is_empty() {
            return Err("an acted read needs the emotion it acts".to_string());
        }
        if !self
            .inner
            .hello
            .capabilities
            .iter()
            .any(|capability| capability == "speak")
        {
            return Err("the speech engine does not offer speak".to_string());
        }
        let mut request = json!({
            "op": "speak",
            "id": id,
            "text": text,
            "voice": voice,
            "tone": tone.trim(),
        });
        if let Some(language) = language {
            request["language"] = json!(language);
        }
        self.ask(id, request)
    }

    fn ask(&self, id: u64, request: Value) -> Result<(Vec<u8>, u32), String> {
        self.send(&request)?;
        loop {
            let line = self.read(reply_timeout(&self.inner.hello.engine))?;
            let reply: Value = serde_json::from_str(&line).map_err(|error| {
                self.inner.dead.store(true, Ordering::SeqCst);
                format!("the speech engine sent an invalid answer: {error}")
            })?;
            if reply.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            match reply.get("op").and_then(Value::as_str).unwrap_or("") {
                "speak" => {
                    let payload = reply
                        .get("pcm16")
                        .and_then(Value::as_str)
                        .ok_or_else(|| "the speech engine returned no audio".to_string())?;
                    let pcm = BASE64.decode(payload).map_err(|error| {
                        format!("the speech engine returned unreadable audio: {error}")
                    })?;
                    let rate = reply
                        .get("sample_rate")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    if rate == 0 {
                        return Err("the speech engine returned no sample rate".to_string());
                    }
                    return Ok((pcm, rate as u32));
                }
                "cancelled" => return Err("the speech request was cancelled".to_string()),
                "error" => {
                    let code = reply
                        .get("code")
                        .and_then(Value::as_str)
                        .unwrap_or("engine_error");
                    let message = reply
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("the speech engine failed");
                    return Err(format!("{message} ({code})"));
                }
                other => return Err(format!("the speech engine sent an unknown answer: {other}")),
            }
        }
    }

    /// Loads the model behind a sidecar without reading a word, so the first
    /// read does not pay for the load. The engine answers `ready` when it holds
    /// the model, and an engine that cannot be warmed says so before the wait.
    pub fn load_in(&self, id: u64, voice: Option<&str>) -> Result<(), String> {
        if !self
            .inner
            .hello
            .capabilities
            .iter()
            .any(|capability| capability == "load")
        {
            return Err("the speech engine cannot be warmed".to_string());
        }
        let mut request = json!({ "op": "load", "id": id });
        if let Some(voice) = voice {
            request["voice"] = json!(voice);
        }
        self.send(&request)?;
        loop {
            let line = self.read(reply_timeout(&self.inner.hello.engine))?;
            let reply: Value = serde_json::from_str(&line).map_err(|error| {
                self.inner.dead.store(true, Ordering::SeqCst);
                format!("the speech engine sent an invalid answer: {error}")
            })?;
            if reply.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            match reply.get("op").and_then(Value::as_str).unwrap_or("") {
                "load" => {
                    if reply.get("ready").and_then(Value::as_bool) == Some(true) {
                        return Ok(());
                    }
                    return Err("the speech engine did not say it is ready".to_string());
                }
                "error" => {
                    let code = reply
                        .get("code")
                        .and_then(Value::as_str)
                        .unwrap_or("engine_error");
                    let message = reply
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("the speech engine failed");
                    return Err(format!("{message} ({code})"));
                }
                other => return Err(format!("the speech engine sent an unknown answer: {other}")),
            }
        }
    }

    /// One request for a text in a voice the engine builds from words: the
    /// description replaces the voice id, because there is no id to name.
    pub fn speak_designed_with_id_in(
        &self,
        id: u64,
        text: &str,
        design: &str,
        language: Option<&str>,
        speed: Option<f32>,
        steps: Option<u32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let text = text.trim();
        let design = design.trim();
        if text.is_empty() {
            return Err("there is nothing to speak".to_string());
        }
        if design.is_empty() {
            return Err("a designed voice needs a description".to_string());
        }
        if text.chars().count() > MAX_TEXT {
            return Err(format!("the text is longer than {MAX_TEXT} characters"));
        }
        if let Some(pace) = speed {
            if !(0.5..=2.0).contains(&pace) {
                return Err("the speed must be between 0.5 and 2.0".to_string());
            }
        }
        if !self
            .inner
            .hello
            .capabilities
            .iter()
            .any(|capability| capability == "design")
        {
            return Err(format!(
                "the {} speech engine builds no voice from words",
                self.inner.hello.engine
            ));
        }
        let mut request = json!({
            "op": "speak",
            "id": id,
            "text": text,
            "design": design,
        });
        if let Some(pace) = speed {
            request["speed"] = json!(level_of(pace));
        }
        if let Some(language) = language {
            request["language"] = json!(language);
        }
        if let Some(steps) = steps {
            if !(4..=64).contains(&steps) {
                return Err("the steps must be between 4 and 64".to_string());
            }
            request["steps"] = json!(steps);
        }
        self.ask(id, request)
    }

    /// One request for a sentence that fits, and one per part for a text that
    /// does not: the parts keep the voice, the pace and the level of expression,
    /// and the joined audio carries 180 ms of silence between them.
    #[cfg(test)]
    pub fn speak_all(
        &self,
        text: &str,
        voice: &str,
        speed: Option<f32>,
        expression: Expression,
        walk: bool,
        stretch: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        self.speak_all_in(text, voice, None, speed, expression, walk, stretch)
    }

    /// The same read aloud, in a language the engine has to be told about.
    #[allow(clippy::too_many_arguments)]
    pub fn speak_all_in(
        &self,
        text: &str,
        voice: &str,
        language: Option<&str>,
        speed: Option<f32>,
        expression: Expression,
        walk: bool,
        stretch: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let mut audio: Vec<u8> = Vec::new();
        let bound = text_bound(&self.inner.hello.engine);
        let rate = self.speak_part_list(
            text,
            parts_of_within(text, bound),
            voice,
            language,
            speed,
            expression,
            walk,
            stretch,
            &mut |pcm, rate| {
                let _ = rate;
                audio.extend_from_slice(pcm);
                Ok(())
            },
        )?;
        Ok((audio, rate))
    }

    /// The same read aloud, handed over one part at a time, so a client can
    /// play the first sentence while the rest is still being made. A part
    /// arrives with the silence that precedes it, already at the reported rate.
    #[allow(clippy::too_many_arguments)]
    pub fn speak_each(
        &self,
        text: &str,
        voice: &str,
        speed: Option<f32>,
        expression: Expression,
        walk: bool,
        stretch: Option<f32>,
        on_part: PartSink<'_>,
    ) -> Result<u32, String> {
        let bound = text_bound(&self.inner.hello.engine);
        self.speak_part_list(
            text,
            parts_for_stream_within(text, bound),
            voice,
            None,
            speed,
            expression,
            walk,
            stretch,
            on_part,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn speak_part_list(
        &self,
        text: &str,
        parts: Vec<String>,
        voice: &str,
        language: Option<&str>,
        speed: Option<f32>,
        expression: Expression,
        walk: bool,
        stretch: Option<f32>,
        on_part: PartSink<'_>,
    ) -> Result<u32, String> {
        self.speak_parts(
            parts,
            text,
            speed,
            walk,
            stretch,
            expression,
            |part, asked| {
                self.speak_with_id_in(
                    self.next_request_id(),
                    part,
                    voice,
                    language,
                    asked,
                    expression.level(),
                )
            },
            on_part,
        )
    }

    /// A text read in a voice the engine builds from words. The description
    /// rides on every part, so a long text keeps the voice it was given.
    pub fn speak_designed_in(
        &self,
        text: &str,
        design: &str,
        language: Option<&str>,
        speed: Option<f32>,
        stretch: Option<f32>,
        steps: Option<u32>,
    ) -> Result<(Vec<u8>, u32), String> {
        trace(&format!(
            "designed chars={} language={} speed={:?}",
            text.chars().count(),
            language.unwrap_or(""),
            speed
        ));
        let mut audio: Vec<u8> = Vec::new();
        let rate = self.speak_parts(
            parts_of_within(text, text_bound(&self.inner.hello.engine)),
            text,
            speed,
            true,
            stretch,
            Expression::None,
            |part, asked| {
                self.speak_designed_with_id_in(
                    self.next_request_id(),
                    part,
                    design,
                    language,
                    asked,
                    steps,
                )
            },
            &mut |pcm, rate| {
                let _ = rate;
                audio.extend_from_slice(pcm);
                Ok(())
            },
        )?;
        Ok((audio, rate))
    }

    #[allow(clippy::type_complexity, clippy::too_many_arguments)]
    fn speak_parts(
        &self,
        parts: Vec<String>,
        text: &str,
        speed: Option<f32>,
        walk: bool,
        stretch: Option<f32>,
        expression: Expression,
        mut read: impl FnMut(&str, Option<f32>) -> Result<(Vec<u8>, u32), String>,
        on_part: PartSink<'_>,
    ) -> Result<u32, String> {
        if parts.is_empty() {
            if text.trim().is_empty() {
                return Err("there is nothing to speak".to_string());
            }
            return Err(format!(
                "the text is longer than {} characters",
                MAX_TEXT * MAX_PARTS
            ));
        }
        let total = parts.len();
        let target = target_level(expression.shape());
        let mut rate = 0;
        for (position, part) in parts.iter().enumerate() {
            let (pace, pause) = manner(part, position);
            let asked = speed.map(|asked| match (walk, stretch) {
                (true, None) => asked * pace,
                _ => asked,
            });
            let (pcm, part_rate) = read(part, asked)
                .map_err(|error| format!("part {} of {total}: {error}", position + 1))?;
            let (pcm, part_rate) = match stretch {
                Some(factor) => stretch_pcm(&pcm, part_rate, factor),
                None => (pcm, part_rate),
            };
            if rate == 0 {
                rate = part_rate;
            } else if part_rate != rate {
                return Err(format!(
                    "the speech engine changed its sample rate from {rate} to {part_rate} between the parts of one request"
                ));
            }
            let mut levelled = pcm;
            even_level(&mut levelled, target);
            let mut handed = Vec::with_capacity(levelled.len() + 8_192);
            if position > 0 {
                handed.resize(pause_bytes(rate, pause), 0);
            }
            handed.extend_from_slice(&levelled);
            on_part(&handed, rate)?;
        }
        Ok(rate)
    }

    #[cfg(test)]
    pub fn cancel(&self, id: u64) -> Result<(), String> {
        self.send(&json!({ "op": "cancel", "id": id }))
    }

    pub fn shutdown(&mut self) -> Result<(), String> {
        if !self.running() {
            self.inner.dead.store(true, Ordering::SeqCst);
            return Ok(());
        }
        if self.send(&json!({ "op": "bye" })).is_ok() {
            let _ = self.read(CLOSE_TIMEOUT);
        }
        let deadline = Instant::now() + CLOSE_TIMEOUT;
        while Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(Some(_)) => {
                    self.inner.dead.store(true, Ordering::SeqCst);
                    return Ok(());
                }
                Ok(None) => thread::sleep(Duration::from_millis(20)),
                Err(error) => return Err(format!("cannot wait for the speech engine: {error}")),
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        Err("the speech engine did not close within 2 seconds".to_string())
    }
}

mod audio;
mod engine;
mod lifecycle;
mod text;

pub(crate) use audio::*;
pub(crate) use engine::*;
pub(crate) use lifecycle::*;
pub(crate) use text::*;

#[cfg(test)]
mod tests;
