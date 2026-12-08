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
use serde::Deserialize;
use serde_json::{json, Value};

use crate::registry::{Source, SynthSpec};

/// One part of a reading as it arrives: the bytes and the sample rate they
/// were made at.
type PartSink<'a> = &'a mut dyn FnMut(&[u8], u32) -> Result<(), String>;

pub const PROTOCOL: u8 = 1;
const MAX_TEXT: usize = 4_000;
const STREAM_TEXT: usize = 220;
const MAX_PARTS: usize = 512;
const PART_PAUSE_MS: u32 = 180;
const MAX_REPLY: usize = 64 * 1024 * 1024;
const START_TIMEOUT: Duration = Duration::from_secs(30);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(180);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_ATTEMPTS: u32 = 5;
const FIRST_WAIT: Duration = Duration::from_millis(250);
const LAST_WAIT: Duration = Duration::from_secs(8);
pub const IDLE: Duration = Duration::from_secs(30 * 60);

#[derive(Debug, Clone, Deserialize)]
pub struct Voice {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hello {
    pub protocol: u8,
    pub engine: String,
    #[serde(default)]
    pub voices: Vec<Voice>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub detail: Option<String>,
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Expression {
    #[default]
    None,
    Level(f32),
    Shape(f32),
}

impl Expression {
    fn level(self) -> Option<f32> {
        match self {
            Expression::Level(level) => Some(level),
            _ => None,
        }
    }

    fn shape(self) -> Option<f32> {
        match self {
            Expression::Shape(level) => Some(level),
            _ => None,
        }
    }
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
        let python = crate::sidecar::python_for(script.parent().unwrap_or(Path::new(".")));
        let mut command = Command::new(&python);
        crate::config::apply_huggingface(&mut command);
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
        let outcome = read_line(&lines, timeout);
        if outcome.is_err() {
            self.inner.dead.store(true, Ordering::SeqCst);
        }
        outcome
    }

    #[cfg(test)]
    pub fn speak(&self, text: &str, voice: &str, speed: f32) -> Result<(Vec<u8>, u32), String> {
        self.speak_with_id(self.next_request_id(), text, voice, Some(speed), None)
    }

    pub fn speak_with_id(
        &self,
        id: u64,
        text: &str,
        voice: &str,
        speed: Option<f32>,
        emotion: Option<f32>,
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
        self.ask(id, request)
    }

    fn ask(&self, id: u64, request: Value) -> Result<(Vec<u8>, u32), String> {
        self.send(&request)?;
        loop {
            let line = self.read(REQUEST_TIMEOUT)?;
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

    /// One request for a text in a voice the engine builds from words: the
    /// description replaces the voice id, because there is no id to name.
    pub fn speak_designed_with_id(
        &self,
        id: u64,
        text: &str,
        design: &str,
        speed: Option<f32>,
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
        self.ask(id, request)
    }

    /// One request for a sentence that fits, and one per part for a text that
    /// does not: the parts keep the voice, the pace and the level of expression,
    /// and the joined audio carries 180 ms of silence between them.
    pub fn speak_all(
        &self,
        text: &str,
        voice: &str,
        speed: Option<f32>,
        expression: Expression,
        walk: bool,
        stretch: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let mut audio: Vec<u8> = Vec::new();
        let rate = self.speak_part_list(
            text,
            parts_of(text),
            voice,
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
        self.speak_part_list(
            text,
            parts_for_stream(text),
            voice,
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
                self.speak_with_id(
                    self.next_request_id(),
                    part,
                    voice,
                    asked,
                    expression.level(),
                )
            },
            on_part,
        )
    }

    /// A text read in a voice the engine builds from words. The description
    /// rides on every part, so a long text keeps the voice it was given.
    pub fn speak_designed(
        &self,
        text: &str,
        design: &str,
        speed: Option<f32>,
        stretch: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let mut audio: Vec<u8> = Vec::new();
        let rate = self.speak_parts(
            parts_of(text),
            text,
            speed,
            true,
            stretch,
            Expression::None,
            |part, asked| self.speak_designed_with_id(self.next_request_id(), part, design, asked),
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

impl Drop for Synth {
    fn drop(&mut self) {
        if self.running() {
            let _ = self.shutdown();
        }
        self.inner.dead.store(true, Ordering::SeqCst);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn read_line(lines: &Receiver<String>, timeout: Duration) -> Result<String, String> {
    match lines.recv_timeout(timeout) {
        Ok(line) if line.len() <= MAX_REPLY => Ok(line),
        Ok(_) => Err("the speech engine sent a reply larger than 64 MB".to_string()),
        Err(mpsc::RecvTimeoutError::Timeout) => Err(format!(
            "the speech engine did not answer within {} seconds",
            timeout.as_secs()
        )),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            Err("the speech engine exited before answering".to_string())
        }
    }
}

/// Ends a sentence, in the scripts a voice here reads. The character that ends
/// it stays with the sentence it closes.
const SENTENCE_ENDS: &[char] = &[
    '.', '!', '?', '\u{2026}', ';', '\u{3002}', '\u{ff01}', '\u{ff1f}',
];

const ABBREVIATIONS: &[&str] = &[
    "al", "av", "cap", "cca", "dep", "dr", "dra", "eng", "esc", "etc", "ex", "ext", "fig", "gen",
    "ing", "lei", "lit", "n", "ob", "pag", "pág", "ref", "sr", "sra", "tel", "ten", "tte", "dept",
    "est", "gov", "hon", "jr", "lb", "ms", "mr", "mrs", "no", "oz", "ph", "prof", "rep", "sen",
    "st", "vs",
];

fn abbreviated(text: &str, index: usize) -> bool {
    let mut word = String::new();
    for character in text[..index].chars().rev() {
        if !character.is_alphanumeric() {
            break;
        }
        word.push(character);
    }
    let word: String = word.chars().rev().collect();
    if word.chars().count() == 1 && word.chars().next().is_some_and(|c| c.is_uppercase()) {
        return true;
    }
    ABBREVIATIONS.contains(&word.to_lowercase().as_str())
}

/// The text as the engine will be asked for it: one part while it fits under
/// the per request bound, and otherwise the longest run of sentences that fits,
/// so a chapter is read instead of refused.
pub fn parts_of(text: &str) -> Vec<String> {
    parts_of_within(text, MAX_TEXT)
}

/// A sound starts after the first sentence instead of after the first block, so
/// a machine that takes half the audio's length to make it still answers quickly.
pub fn parts_for_stream(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    if rest.chars().count() > STREAM_TEXT {
        if let Some(cut) =
            sentence_cut_within(rest, STREAM_TEXT).or_else(|| word_cut_within(rest, STREAM_TEXT))
        {
            let head = rest[..cut].trim();
            if !head.is_empty() {
                parts.push(head.to_string());
            }
            rest = rest[cut..].trim_start();
        }
    }
    parts.extend(parts_of(rest));
    if parts.len() > MAX_PARTS {
        return Vec::new();
    }
    parts
}

/// The text as a stream speaks it: one piece per sentence, so the first sound
/// starts after the first sentence instead of after the last one.
pub fn sentences_for_stream(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let cut = first_sentence_end(rest, STREAM_TEXT).or_else(|| {
            (rest.chars().count() > STREAM_TEXT)
                .then(|| word_cut_within(rest, STREAM_TEXT))
                .flatten()
        });
        let Some(cut) = cut else {
            parts.push(rest.to_string());
            break;
        };
        let head = rest[..cut].trim();
        if !head.is_empty() {
            parts.push(head.to_string());
        }
        rest = rest[cut..].trim_start();
    }
    parts
}

pub fn parts_of_within(text: &str, bound: usize) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    while rest.chars().count() > bound {
        let cut = sentence_cut_within(rest, bound).or_else(|| word_cut_within(rest, bound));
        let Some(cut) = cut else {
            break;
        };
        let head = rest[..cut].trim();
        if !head.is_empty() {
            parts.push(head.to_string());
        }
        rest = rest[cut..].trim_start();
        if parts.len() > MAX_PARTS {
            return Vec::new();
        }
    }
    if !rest.is_empty() {
        parts.push(rest.to_string());
    }
    parts
}

/// The byte after the last sentence that ends inside the bound, and the byte the
/// split falls on when the text carries no sentence end at all.
fn first_sentence_end(text: &str, bound: usize) -> Option<usize> {
    let mut count = 0;
    let mut characters = text.char_indices().peekable();
    while let Some((index, character)) = characters.next() {
        count += 1;
        if count > bound {
            break;
        }
        if SENTENCE_ENDS.contains(&character) {
            let boundary = characters.peek().map(|(_, next)| next.is_whitespace());
            if boundary.unwrap_or(true) && !(character == '.' && abbreviated(text, index)) {
                return Some(index + character.len_utf8());
            }
        }
    }
    None
}

fn sentence_cut_within(text: &str, bound: usize) -> Option<usize> {
    let mut count = 0;
    let mut after_end = None;
    let mut characters = text.char_indices().peekable();
    while let Some((index, character)) = characters.next() {
        count += 1;
        if count > bound {
            break;
        }
        if SENTENCE_ENDS.contains(&character) {
            let boundary = characters.peek().map(|(_, next)| next.is_whitespace());
            if boundary.unwrap_or(true) && !(character == '.' && abbreviated(text, index)) {
                after_end = Some(index + character.len_utf8());
            }
        }
    }
    after_end
}

/// A word boundary under the bound, or the bound itself when the run carries no
/// space, cut on a character boundary so no letter is torn in half.
fn word_cut_within(text: &str, bound: usize) -> Option<usize> {
    let mut space = None;
    let mut limit = None;
    for (count, (index, character)) in text.char_indices().enumerate() {
        if count >= bound {
            limit = Some(index);
            break;
        }
        if character.is_whitespace() {
            space = Some(index);
        }
    }
    space.filter(|space| *space > 0).or(limit)
}

/// The level and the pace travel as numbers to two decimals, so a reader of the
/// protocol reads `1.2` and not the binary tail of a 32 bit float.
fn level_of(value: f32) -> f64 {
    (f64::from(value) * 100.0).round() / 100.0
}

/// Whether an engine can read at this pace, and the sentence that says so when
/// it cannot. A factor of 1.0 is always allowed: it is the pace a request has
/// when nothing was asked for.
pub fn speed_policy(engine: &SynthSpec, speed: f32) -> Result<(), String> {
    if !(0.5..=2.0).contains(&speed) {
        return Err("the speed must be between 0.5 and 2.0".to_string());
    }
    if engine.speed.accepts() || (speed - 1.0).abs() < 1e-6 {
        return Ok(());
    }
    let offers: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .filter(|engine| engine.speed.accepts())
        .map(|engine| engine.id)
        .collect();
    if offers.is_empty() {
        return Err(format!(
            "the {} speech engine takes no speed, and no engine in this build does",
            engine.id
        ));
    }
    Err(format!(
        "the {} speech engine takes no speed; {} take one",
        engine.id,
        offers.join(", ")
    ))
}

/// A rate change for the engines that have no pace of their own: the samples are
/// resampled to `rate * factor`, so the audio gets shorter and keeps its pitch,
/// and the sample rate that comes back is the one the audio really has.
fn stretch_pcm(pcm: &[u8], rate: u32, factor: f32) -> (Vec<u8>, u32) {
    if (factor - 1.0).abs() < 1e-6 || pcm.len() < 4 {
        return (pcm.to_vec(), rate);
    }
    let source: Vec<i16> = pcm
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let wanted = ((source.len() as f64) / f64::from(factor)).round().max(1.0) as usize;
    let mut out: Vec<u8> = Vec::with_capacity(wanted * 2);
    for index in 0..wanted {
        let position = index as f64 * f64::from(factor);
        let left = (position.floor() as usize).min(source.len() - 1);
        let right = (left + 1).min(source.len() - 1);
        let weight = position - position.floor();
        let value = f64::from(source[left]) * (1.0 - weight) + f64::from(source[right]) * weight;
        let sample = value.round().clamp(-32768.0, 32767.0) as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }
    let stretched = (f64::from(rate) * f64::from(factor)).round().max(1.0) as u32;
    (out, stretched)
}

const TARGET_RMS: f32 = 3_000.0;
const PEAK_CEILING: f32 = 32_000.0;

fn target_level(emotion: Option<f32>) -> f32 {
    TARGET_RMS * (0.8 + 0.2 * emotion.unwrap_or(1.0).clamp(0.0, 2.0))
}

fn even_level(pcm: &mut [u8], target: f32) {
    if pcm.len() < 2 {
        return;
    }
    let mut energy = 0.0f64;
    let mut peak = 0.0f32;
    for pair in pcm.chunks_exact(2) {
        let sample = f32::from(i16::from_le_bytes([pair[0], pair[1]]));
        energy += f64::from(sample) * f64::from(sample);
        peak = peak.max(sample.abs());
    }
    let rms = (energy / (pcm.len() / 2) as f64).sqrt() as f32;
    if rms <= 1.0 || peak <= 0.0 {
        return;
    }
    let gain = (target / rms).clamp(0.7, 1.4).min(PEAK_CEILING / peak);
    if (gain - 1.0).abs() < 0.02 {
        return;
    }
    for pair in pcm.chunks_exact_mut(2) {
        let sample = f32::from(i16::from_le_bytes([pair[0], pair[1]]));
        let scaled = (sample * gain).round().clamp(-32_768.0, 32_767.0) as i16;
        pair.copy_from_slice(&scaled.to_le_bytes());
    }
}

fn manner(part: &str, position: usize) -> (f32, u32) {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in part.bytes().chain(position.to_le_bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let pace = 0.96 + (hash % 9) as f32 * 0.01;
    let breath = (part.chars().count() / 120).min(70) as u32;
    let pause = pause_for(part) + breath + (hash >> 8) as u32 % 61;
    (pace, pause)
}

/// How long the silence after a part is, before the breath and the nudge the
/// part's own text adds.
fn pause_for(part: &str) -> u32 {
    match part.trim_end().chars().last() {
        Some('.') => PART_PAUSE_MS - 20,
        Some('!') => PART_PAUSE_MS,
        Some('?') => PART_PAUSE_MS + 20,
        Some(':') => PART_PAUSE_MS - 70,
        Some(',') | Some(';') | Some('—') | Some('–') => 70,
        _ => 40,
    }
}

fn pause_bytes(rate: u32, millis: u32) -> usize {
    (rate as usize * millis as usize / 1000) * 2
}

pub fn script_for(engine: &SynthSpec) -> PathBuf {
    if engine.id == "piper" {
        if let Ok(directory) = std::env::var("PARLO_PIPER_DIR") {
            return PathBuf::from(directory).join("serve.py");
        }
    }
    project_root().join(engine.sidecar).join("serve.py")
}

fn missing_adapter(engine: &SynthSpec, script: &Path) -> String {
    if engine.tune.is_some() {
        format!(
            "{} has no published checkpoint; its weights are private and the recipe is in docs/FINETUNE.md",
            engine.name
        )
    } else {
        format!(
            "the {} adapter is missing at {}",
            engine.id,
            script.display()
        )
    }
}

fn project_root() -> PathBuf {
    match std::env::var("PARLO_TTS_ROOT") {
        Ok(directory) => PathBuf::from(directory),
        Err(_) => Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
    }
}

fn voices_directory() -> PathBuf {
    crate::models::models_root()
}

pub struct Reference<'a> {
    pub file: &'a Path,
    pub language: &'a str,
}

fn models_with(engine: &SynthSpec, cloned: Option<(&str, &Reference<'_>)>) -> String {
    let mut rows: Vec<Value> = engine
        .voices
        .iter()
        .filter_map(|id| crate::registry::model(id))
        .filter_map(|spec| match spec.source {
            Source::Voice(file) => Some(json!({
                "id": spec.id,
                "file": file,
                "languages": spec.languages,
            })),
            Source::Preset(file, speaker) => Some(json!({
                "id": spec.id,
                "file": file,
                "languages": spec.languages,
                "speaker": speaker,
            })),
            _ => None,
        })
        .collect();
    if let (Some(id), Some(reference)) = (
        cloned.map(|(id, _)| id),
        cloned.map(|(_, reference)| reference),
    ) {
        let file = engine
            .voices
            .iter()
            .filter_map(|voice| crate::registry::model(voice))
            .find_map(|spec| match spec.source {
                Source::Voice(file) => Some(file),
                _ => None,
            })
            .unwrap_or(id);
        rows.push(json!({
            "id": id,
            "file": file,
            "languages": [reference.language],
            "reference": reference.file.display().to_string(),
            "cloned": true,
        }));
    }
    Value::Array(rows).to_string()
}

fn engine_spec(id: &str) -> Result<&'static SynthSpec, String> {
    let engine = crate::registry::engine(id).ok_or_else(|| {
        let offered: Vec<&str> = crate::registry::SYNTHESIS
            .iter()
            .map(|engine| engine.id)
            .collect();
        format!(
            "there is no {id} speech engine in this build; it offers {}",
            offered.join(", ")
        )
    })?;
    if let Some(flag) = crate::registry::flag_for(engine.id) {
        if !crate::registry::enabled(engine) {
            return Err(format!(
                "the {} speech engine stays off until {flag}=1 is set",
                engine.id
            ));
        }
    }
    Ok(engine)
}

#[derive(Default)]
struct Slot {
    synth: Option<Synth>,
    backoff: Backoff,
    used: Option<Instant>,
    declared: Option<String>,
}

fn needs_restart(running: Option<&str>, wanted: &str) -> bool {
    running.is_some_and(|declared| declared != wanted)
}

struct Resident {
    id: &'static str,
    bytes: u64,
    used: Instant,
}

static ENGINES: OnceLock<Mutex<HashMap<&'static str, Slot>>> = OnceLock::new();

fn engines() -> &'static Mutex<HashMap<&'static str, Slot>> {
    ENGINES.get_or_init(|| Mutex::new(HashMap::new()))
}

#[derive(Debug, Default)]
pub struct Backoff {
    failed: u32,
}

impl Backoff {
    pub fn attempt(&self) -> u32 {
        self.failed + 1
    }

    pub fn wait(&self) -> Option<Duration> {
        if self.failed >= MAX_ATTEMPTS {
            return None;
        }
        Some(delay(self.failed))
    }

    pub fn record(&mut self) {
        self.failed = (self.failed + 1).min(MAX_ATTEMPTS);
    }

    pub fn reset(&mut self) {
        self.failed = 0;
    }
}

fn delay(failed: u32) -> Duration {
    if failed == 0 {
        return Duration::ZERO;
    }
    let steps = 1u32 << (failed - 1).min(5);
    (FIRST_WAIT * steps).min(LAST_WAIT)
}

fn weight_of(engine: &SynthSpec, models: &[crate::models::Model]) -> u64 {
    models
        .iter()
        .filter(|model| model.installed && engine.voices.contains(&model.id))
        .map(|model| model.bytes)
        .sum()
}

fn reclaim_plan(
    residents: &[Resident],
    incoming: u64,
    budget: u64,
    now: Instant,
) -> Vec<&'static str> {
    let (idle, mut keep): (Vec<&Resident>, Vec<&Resident>) = residents
        .iter()
        .partition(|resident| now.duration_since(resident.used) >= IDLE);
    let mut released: Vec<&'static str> = idle.iter().map(|resident| resident.id).collect();
    if budget == 0 {
        return released;
    }
    keep.sort_by_key(|resident| resident.used);
    let mut total: u64 = keep.iter().map(|resident| resident.bytes).sum();
    for resident in keep {
        if total + incoming <= budget {
            break;
        }
        total = total.saturating_sub(resident.bytes);
        released.push(resident.id);
    }
    released
}

fn release_for(
    slots: &mut HashMap<&'static str, Slot>,
    incoming: &SynthSpec,
) -> Result<(), String> {
    let models = crate::models::status();
    let residents: Vec<Resident> = slots
        .iter()
        .filter_map(|(id, slot)| {
            slot.synth.as_ref()?;
            let engine = crate::registry::engine(id)?;
            Some(Resident {
                id,
                bytes: weight_of(engine, &models),
                used: slot.used?,
            })
        })
        .collect();
    if residents.is_empty() {
        return Ok(());
    }
    let settings = crate::config::load();
    let report = crate::devices::detect();
    let preference = settings.engine_devices.get(incoming.id).map(String::as_str);
    let device = crate::devices::pick(incoming, &report, &settings.compute, preference);
    let budget = report.available(device.family);
    let wanted = weight_of(incoming, &models);
    for id in reclaim_plan(&residents, wanted, budget, Instant::now()) {
        let Some(slot) = slots.get_mut(id) else {
            continue;
        };
        slot.synth = None;
        slot.used = None;
        slot.declared = None;
        eprintln!(
            "released the {id} speech engine so {} fits in the {} of the {}",
            incoming.id,
            crate::devices::memory_label(budget),
            device.family.id()
        );
    }
    Ok(())
}

pub fn speak_as(
    engine: &str,
    text: &str,
    voice: &str,
    speed: f32,
) -> Result<(Vec<u8>, u32), String> {
    speak_with(engine, text, voice, Some(speed), None, None)
}

/// Reads at a pace and, when one is given, at a level of expression. A `None`
/// pace leaves it to the engine's own base instead of forcing 1.0 on it.
pub fn speak_paced(
    engine: &str,
    text: &str,
    voice: &str,
    speed: Option<f32>,
    emotion: Option<f32>,
) -> Result<(Vec<u8>, u32), String> {
    speak_with(engine, text, voice, speed, None, emotion)
}

/// Reads a text in a voice described by words, through the engine that builds
/// one. A build with no design engine answers by naming the engines that would.
pub fn speak_designed(
    engine: &str,
    text: &str,
    design: &str,
    speed: Option<f32>,
) -> Result<(Vec<u8>, u32), String> {
    let spec = engine_spec(engine)?;
    if !spec.design {
        let offers: Vec<&str> = crate::registry::SYNTHESIS
            .iter()
            .filter(|engine| engine.design)
            .map(|engine| engine.id)
            .collect();
        return Err(format!(
            "the {} speech engine builds no voice from words; {} does",
            spec.id,
            offers.join(", ")
        ));
    }
    let design = design.trim();
    if design.is_empty() {
        return Err("a designed voice needs a description".to_string());
    }
    pool_run(engine, None, speed, None, |synth, wire, _, _, stretch| {
        synth.speak_designed(text, design, wire, stretch)
    })
}

pub fn speak_cloned(
    engine: &str,
    text: &str,
    voice: &str,
    speed: f32,
    reference: &Path,
    language: &str,
) -> Result<(Vec<u8>, u32), String> {
    speak_with(
        engine,
        text,
        voice,
        Some(speed),
        Some((
            voice,
            &Reference {
                file: reference,
                language,
            },
        )),
        None,
    )
}

fn speak_with(
    engine: &str,
    text: &str,
    voice: &str,
    speed: Option<f32>,
    cloned: Option<(&str, &Reference<'_>)>,
    emotion: Option<f32>,
) -> Result<(Vec<u8>, u32), String> {
    pool_run(
        engine,
        cloned,
        speed,
        emotion,
        |synth, wire, expression, walk, stretch| {
            synth.speak_all(text, voice, wire, expression, walk, stretch)
        },
    )
}

/// The same read aloud, handed over one part at a time, for a client that starts
/// playing before the last sentence is made.
pub fn speak_each(
    engine: &str,
    text: &str,
    voice: &str,
    speed: Option<f32>,
    emotion: Option<f32>,
    on_part: PartSink<'_>,
) -> Result<u32, String> {
    pool_run(
        engine,
        None,
        speed,
        emotion,
        |synth, wire, expression, walk, stretch| {
            synth.speak_each(text, voice, wire, expression, walk, stretch, on_part)
        },
    )
}

/// Starts the engine a voice needs, keeps it warm, and runs one reading on it.
fn pool_run<T>(
    engine: &str,
    cloned: Option<(&str, &Reference<'_>)>,
    speed: Option<f32>,
    emotion: Option<f32>,
    run: impl FnOnce(&Synth, Option<f32>, Expression, bool, Option<f32>) -> Result<T, String>,
) -> Result<T, String> {
    let spec = engine_spec(engine)?;
    if let Some(pace) = speed {
        speed_policy(spec, pace)?;
    }
    let (wire_speed, stretch) = match (spec.speed, speed) {
        (crate::registry::Speed::Stretched, Some(pace)) => (None, Some(pace)),
        (_, pace) => (pace, None),
    };
    if let Some(level) = emotion {
        if !(0.0..=2.0).contains(&level) {
            return Err("the emotion must be between 0.0 and 2.0".to_string());
        }
    }
    let expression = match emotion {
        None => Expression::None,
        Some(level) if spec.emotion => Expression::Level(level),
        Some(level) => Expression::Shape(level),
    };
    let mut slots = engines()
        .lock()
        .map_err(|_| "the speech engines are unavailable".to_string())?;
    release_for(&mut slots, spec)?;
    let slot = slots.entry(spec.id).or_default();
    let declared = models_with(spec, cloned);
    if needs_restart(slot.declared.as_deref(), &declared) {
        slot.synth = None;
        slot.declared = None;
        eprintln!(
            "the {} speech engine restarts so it can declare the voice that was asked for",
            spec.id
        );
    }
    if slot.synth.is_none() {
        let Some(wait) = slot.backoff.wait() else {
            return Err(format!(
                "the {} speech engine stopped {MAX_ATTEMPTS} times in a row; check that {} starts, then try again",
                spec.id, spec.name
            ));
        };
        let attempt = slot.backoff.attempt();
        if !wait.is_zero() {
            eprintln!(
                "the {} speech engine stopped; attempt {attempt} of {MAX_ATTEMPTS} in {} ms",
                spec.id,
                wait.as_millis()
            );
            thread::sleep(wait);
        }
        let extra = [
            ("PARLO_TTS_MODELS", declared.clone()),
            ("PARLO_TTS_ENGINE", spec.id.to_string()),
        ];
        let script = script_for(spec);
        if !script.is_file() {
            return Err(missing_adapter(spec, &script));
        }
        match Synth::start_with(&script, &voices_directory(), &extra) {
            Ok(synth) => {
                slot.synth = Some(synth);
                slot.used = Some(Instant::now());
                slot.declared = Some(declared);
            }
            Err(error) => {
                slot.backoff.record();
                return Err(error);
            }
        }
    }
    let Some(synth) = slot.synth.as_ref() else {
        return Err("the speech engine did not start".to_string());
    };
    let outcome = run(synth, wire_speed, expression, spec.speed.accepts(), stretch);
    if outcome.is_err() && synth.is_dead() {
        slot.synth = None;
        slot.declared = None;
        slot.backoff.record();
    }
    if outcome.is_ok() {
        slot.backoff.reset();
        slot.used = Some(Instant::now());
    }
    outcome
}

pub struct Status {
    pub protocol: u8,
    pub declared: usize,
    pub installed: usize,
    pub running: bool,
    pub detail: Option<String>,
}

pub fn status_of(engine: &SynthSpec) -> Status {
    let script = script_for(engine);
    let models = crate::models::status();
    let installed = engine
        .voices
        .iter()
        .filter(|id| {
            models
                .iter()
                .any(|model| model.id == **id && model.installed)
        })
        .count();
    let slots = engines().lock().ok();
    let live = slots.as_ref().and_then(|slots| {
        slots
            .get(engine.id)
            .and_then(|slot| slot.synth.as_ref())
            .map(|synth| (synth.hello().detail.clone(), synth.hello().voices.len()))
    });
    let running = live.is_some();
    let mut detail = live.as_ref().and_then(|(detail, _)| detail.clone());
    if detail.is_none() && live.as_ref().map(|(_, voices)| *voices) == Some(0) {
        detail = Some(format!("the running {} engine has no voices", engine.id));
    }
    if detail.is_none() {
        detail = if !script.is_file() {
            Some(missing_adapter(engine, &script))
        } else if installed == 0 {
            Some(format!("no voice model is installed for {}", engine.name))
        } else {
            None
        };
    }
    Status {
        protocol: PROTOCOL,
        declared: engine.voices.len(),
        installed,
        running,
        detail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const FAKE: &str = r#"
import base64, json, os, sys, threading, time

mode = os.environ.get("FAKE_MODE", "ok")
pid_file = os.environ.get("FAKE_PID_FILE")
started_file = os.environ.get("FAKE_STARTED_FILE")
bye_file = os.environ.get("FAKE_BYE_FILE")
text_file = os.environ.get("FAKE_TEXT_FILE")
emotion_file = os.environ.get("FAKE_EMOTION_FILE")
speed_file = os.environ.get("FAKE_SPEED_FILE")
design_file = os.environ.get("FAKE_DESIGN_FILE")
voice_file = os.environ.get("FAKE_VOICE_FILE")

def write(payload):
    sys.stdout.write(json.dumps(payload) + "\n")
    sys.stdout.flush()

def note(path, value):
    if path:
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(value + "\n")

write({"op": "hello", "protocol": 1, "engine": "fake",
       "voices": [{"id": "a", "language": "pt"}, {"id": "b", "language": "en"}],
       "capabilities": ["speak", "cancel"] + (["design"] if os.environ.get("FAKE_DESIGN") else [])})

cancelled = set()

def slow(rid):
    while rid not in cancelled:
        time.sleep(0.02)
    write({"op": "cancelled", "id": rid})

served = 0

for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    request = json.loads(line)
    op = request.get("op")
    if op == "bye":
        note(bye_file, "bye")
        write({"op": "bye"})
        break
    if op == "cancel":
        cancelled.add(request.get("id"))
        write({"op": "cancelled", "id": request.get("id")})
        continue
    if op == "speak":
        rid = request["id"]
        note(pid_file, str(os.getpid()))
        note(started_file, str(rid))
        note(text_file, json.dumps(request.get("text", "")))
        note(emotion_file, json.dumps(request.get("emotion")))
        note(speed_file, json.dumps(request.get("speed")))
        note(design_file, json.dumps(request.get("design")))
        note(voice_file, json.dumps(request.get("voice")))
        served += 1
        rate = 22050 if mode == "flip" and served > 1 else 16000
        if mode == "die":
            os._exit(3)
        if mode == "garbage":
            sys.stdout.write("not json\n")
            sys.stdout.flush()
            continue
        if mode == "slow" and request.get("text", "").startswith("slow"):
            threading.Thread(target=slow, args=(rid,), daemon=True).start()
            continue
        write({"op": "speak", "id": rid, "voice": request.get("voice"),
               "pcm16": base64.b64encode(b"\x00\x00" * 8).decode("ascii"),
               "sample_rate": rate})
"#;

    fn python_available() -> bool {
        let candidate = std::env::var("PARLO_PYTHON").unwrap_or_else(|_| "python".to_string());
        Command::new(candidate)
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    struct Fixture {
        dir: PathBuf,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("parlo-synth-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("a temporary directory");
            Self { dir }
        }

        fn script(&self) -> PathBuf {
            let path = self.dir.join("fake_engine.py");
            fs::write(&path, FAKE).expect("the fake engine");
            path
        }

        fn voices(&self) -> PathBuf {
            self.dir.join("voices")
        }

        fn file(&self, name: &str) -> PathBuf {
            self.dir.join(name)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn wait_for(path: &Path, expected: &str) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if let Ok(text) = fs::read_to_string(path) {
                if text.lines().any(|line| line.trim() == expected) {
                    return;
                }
            }
            thread::sleep(Duration::from_millis(20));
        }
        panic!("{} never received {expected}", path.display());
    }

    fn piper() -> &'static SynthSpec {
        crate::registry::engine("piper").expect("the piper engine is in the registry")
    }

    fn extra(values: &[(&'static str, &Path)]) -> Vec<(&'static str, String)> {
        values
            .iter()
            .map(|(key, value)| (*key, value.display().to_string()))
            .collect()
    }

    #[test]
    fn the_real_adapter_speaks_when_models_are_present() {
        let directory = std::env::var("PARLO_TEST_MODELS").unwrap_or_default();
        if directory.is_empty() || !python_available() {
            return;
        }
        let engine = piper();
        let mut synth = Synth::start_with(
            &script_for(engine),
            Path::new(&directory),
            &[("PARLO_TTS_MODELS", models_with(engine, None))],
        )
        .unwrap();
        let started = Instant::now();
        let (audio, rate) = synth
            .speak("Ola, isto e um teste.", "voice-pt", 1.0)
            .expect("the real adapter speaks");
        eprintln!("real adapter took {:?}", started.elapsed());
        assert!(!audio.is_empty());
        assert_eq!(rate, 22_050);
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn each_engine_hands_its_sidecar_only_its_own_voices() {
        for engine in crate::registry::SYNTHESIS {
            // A built in engine carries its voice as code: there is no file to
            // hand over, and the model catalogue names it as built in.
            if engine.voices.iter().all(|id| {
                crate::registry::model(id)
                    .map(|model| matches!(model.source, Source::Builtin))
                    .unwrap_or(false)
            }) {
                continue;
            }
            let declared: Vec<Value> =
                serde_json::from_str(&models_with(engine, None)).expect("a list of voices");
            let ids: Vec<&str> = declared
                .iter()
                .filter_map(|row| row["id"].as_str())
                .collect();
            assert_eq!(ids, engine.voices.to_vec(), "{}", engine.id);
            for row in declared {
                let file = row["file"].as_str().unwrap_or_default();
                assert!(!file.is_empty(), "{} has no file", engine.id);
                assert!(
                    row["languages"]
                        .as_array()
                        .is_some_and(|list| !list.is_empty()),
                    "{file} declares no language"
                );
            }
        }
    }

    #[test]
    fn two_engines_start_two_different_adapters() {
        let piper = crate::registry::engine("piper").expect("the piper engine");
        let sherpa = crate::registry::engine("sherpa").expect("the sherpa engine");
        assert_ne!(script_for(piper), script_for(sherpa));
        assert!(
            script_for(piper).is_file(),
            "{}",
            script_for(piper).display()
        );
        assert!(
            script_for(sherpa).is_file(),
            "{}",
            script_for(sherpa).display()
        );
    }

    #[test]
    fn an_unknown_engine_names_the_ones_in_the_build() {
        let refused = engine_spec("nemo").err().expect("nemo is not an engine");
        assert!(refused.contains("nemo"), "{refused}");
        assert!(refused.contains("piper"), "{refused}");
        assert!(refused.contains("sherpa"), "{refused}");
    }

    #[test]
    fn the_real_sherpa_adapter_speaks_when_its_models_are_present() {
        let directory = std::env::var("PARLO_TEST_SHERPA").unwrap_or_default();
        if directory.is_empty() || !python_available() {
            return;
        }
        let engine = crate::registry::engine("sherpa").expect("the sherpa engine");
        let mut synth = Synth::start_with(
            &script_for(engine),
            Path::new(&directory),
            &[("PARLO_TTS_MODELS", models_with(engine, None))],
        )
        .unwrap();
        let (audio, rate) = synth
            .speak("Ola, isto e um teste.", "voice-sherpa-pt", 1.0)
            .expect("the sherpa adapter speaks");
        assert!(!audio.is_empty());
        assert_eq!(rate, 22_050);
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn the_real_chatterbox_adapter_speaks_when_its_models_are_present() {
        let directory = std::env::var("PARLO_TEST_CHATTERBOX").unwrap_or_default();
        if directory.is_empty() || !python_available() {
            return;
        }
        let engine = crate::registry::engine("chatterbox").expect("the chatterbox engine");
        let mut synth = Synth::start_with(
            &script_for(engine),
            Path::new(&directory),
            &[("PARLO_TTS_MODELS", models_with(engine, None))],
        )
        .unwrap();
        let (audio, rate) = synth
            .speak("Hello, this is a test.", "voice-chatterbox-en", 1.0)
            .expect("the chatterbox adapter speaks");
        assert!(!audio.is_empty());
        assert_eq!(rate, 24_000);
        assert!(synth.shutdown().is_ok());
    }

    const STUB: &str = r#"
import os, torch
class ChatterboxTTS:
    sr = 24000
    conds = object()
    @classmethod
    def from_local(cls, folder, device="cpu"):
        return cls()
    def generate(self, text, audio_prompt_path=None, exaggeration=0.5, cfg_weight=0.5, temperature=0.8):
        note = os.environ.get("STUB_NOTE")
        if note:
            used = os.path.basename(audio_prompt_path) if audio_prompt_path else "none"
            with open(note, "a", encoding="utf-8") as handle:
                handle.write(("clone" if audio_prompt_path else "voice") + "=" + used + "\n")
        return torch.zeros(1, 2400)
"#;

    #[test]
    fn a_cloned_voice_hands_the_adapter_its_reference() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("clone");
        let stub = fixture.dir.join("chatterbox");
        fs::create_dir_all(&stub).unwrap();
        fs::write(stub.join("__init__.py"), "").unwrap();
        fs::write(stub.join("tts.py"), STUB).unwrap();
        fs::create_dir_all(fixture.voices().join("chatterbox")).unwrap();
        fs::write(fixture.voices().join("chatterbox/conds.pt"), b"stub").unwrap();
        let reference = fixture.dir.join("reference.wav");
        fs::write(&reference, b"RIFF").unwrap();
        let note = fixture.file("note");
        let engine = crate::registry::engine("chatterbox").expect("the chatterbox engine");
        let declared = json!([{
            "id": "clone-ana",
            "file": "chatterbox/conds.pt",
            "languages": ["en"],
            "reference": reference.display().to_string(),
            "cloned": true,
        }])
        .to_string();
        let mut extra = extra(&[("STUB_NOTE", &note)]);
        extra.push(("PYTHONPATH", fixture.dir.display().to_string()));
        extra.push(("PARLO_TTS_MODELS", declared));
        let synth = Synth::start_with(&script_for(engine), &fixture.voices(), &extra).unwrap();
        let cloned = synth.hello().voices[0].id.clone();
        assert_eq!(cloned, "clone-ana");
        let (audio, rate) = synth.speak("Hello.", "clone-ana", 1.0).unwrap();
        assert_eq!(rate, 24_000);
        assert_eq!(audio.len(), 4_800);
        let seen = fs::read_to_string(&note).unwrap();
        assert_eq!(seen.trim(), "clone=reference.wav");
    }

    #[test]
    fn a_cloned_voice_is_added_beside_the_engines_own_voices() {
        let engine = crate::registry::engine("xtts").expect("the xtts engine");
        let own = models_with(engine, None);
        let declared: Vec<Value> = serde_json::from_str(&own).unwrap();
        assert_eq!(declared.len(), engine.voices.len());
        let reference = Path::new("reference.wav");
        let cloned = models_with(
            engine,
            Some((
                "clone-ana",
                &Reference {
                    file: reference,
                    language: "pt",
                },
            )),
        );
        let rows: Vec<Value> = serde_json::from_str(&cloned).unwrap();
        assert_eq!(rows.len(), declared.len() + 1);
        let added = rows.last().unwrap();
        assert_eq!(added["id"], "clone-ana");
        assert_eq!(added["cloned"], true);
        assert_eq!(added["languages"][0], "pt");
        assert_eq!(added["reference"], "reference.wav");
        assert!(!added["file"].as_str().unwrap().is_empty());
    }

    #[test]
    fn the_restart_waits_grow_to_the_cap_and_then_stop() {
        let mut backoff = Backoff::default();
        let mut waits = Vec::new();
        while let Some(wait) = backoff.wait() {
            assert!(backoff.attempt() <= MAX_ATTEMPTS, "{backoff:?}");
            waits.push(wait.as_millis() as u64);
            backoff.record();
        }
        assert_eq!(waits, vec![0, 250, 500, 1_000, 2_000]);
        assert_eq!(backoff.attempt(), MAX_ATTEMPTS + 1);
        assert_eq!(backoff.wait(), None);
    }

    fn text_of(length: usize) -> String {
        "palavra ".repeat(length / 8 + 1)[..length].to_string()
    }

    #[test]
    fn a_text_that_fits_is_one_part() {
        let parts = parts_of("Uma frase. Outra frase!");
        assert_eq!(parts, vec!["Uma frase. Outra frase!".to_string()]);
        assert!(parts_of("   ").is_empty());
    }

    #[test]
    fn a_stream_asks_for_the_first_sentence_before_the_rest() {
        let text = format!(
            "{}fim. {}fim. {}fim.",
            text_of(90),
            text_of(90),
            text_of(90)
        );
        let parts = parts_for_stream(&text);
        assert_eq!(parts.len(), 2, "{parts:?}");
        assert!(parts[0].ends_with("fim."));
        assert!(parts[0].chars().count() <= STREAM_TEXT);
        assert_eq!(
            parts[0].matches("fim.").count() + parts[1].matches("fim.").count(),
            3
        );
    }

    #[test]
    fn a_stream_keeps_a_short_text_in_one_part() {
        let parts = parts_for_stream("Uma frase. Outra.");
        assert_eq!(parts, vec!["Uma frase. Outra.".to_string()]);
        assert!(parts_for_stream("   ").is_empty());
    }

    #[test]
    fn a_stream_speaks_one_sentence_at_a_time() {
        let parts = sentences_for_stream("Bom dia. Está tudo bem? Até logo.");
        assert_eq!(parts, ["Bom dia.", "Está tudo bem?", "Até logo."]);
    }

    #[test]
    fn a_stream_keeps_an_abbreviation_inside_its_sentence() {
        let parts = sentences_for_stream("O Dr. Silva chegou. Ficou pouco tempo.");
        assert_eq!(parts, ["O Dr. Silva chegou.", "Ficou pouco tempo."]);
    }

    #[test]
    fn a_stream_without_a_sentence_end_cuts_on_a_word() {
        let parts = parts_for_stream(&text_of(600));
        assert_eq!(parts.len(), 2, "{parts:?}");
        assert!(parts[0].chars().count() <= STREAM_TEXT);
        assert!(!parts[0].ends_with(' '));
    }

    #[test]
    fn a_long_text_is_cut_after_the_sentences_that_fit() {
        let sentence = format!("{}fim.\n", text_of(1_400));
        let text = sentence.repeat(4);
        let parts = parts_of(&text);
        assert_eq!(
            parts.len(),
            2,
            "{:?}",
            parts.iter().map(String::len).collect::<Vec<_>>()
        );
        assert!(parts[0].chars().count() <= MAX_TEXT);
        assert!(parts[1].chars().count() <= MAX_TEXT);
        assert!(
            parts[0].ends_with("fim."),
            "{}",
            &parts[0][parts[0].len() - 20..]
        );
        assert!(parts
            .iter()
            .all(|part| !part.starts_with(' ') && !part.ends_with(' ')));
    }

    #[test]
    fn a_run_without_a_sentence_end_is_cut_at_a_space() {
        let text = text_of(9_000);
        let parts = parts_of(&text);
        assert!(parts.len() >= 3);
        assert!(parts.iter().all(|part| part.chars().count() <= MAX_TEXT));
        assert_eq!(
            parts.join(" ").split_whitespace().collect::<Vec<_>>(),
            text.split_whitespace().collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_designed_read_sends_the_words_and_names_no_voice() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("design");
        let designs = fixture.file("design");
        let names = fixture.file("voice");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[
                ("FAKE_MODE", "ok".to_string()),
                ("FAKE_DESIGN", "1".to_string()),
                ("FAKE_DESIGN_FILE", designs.display().to_string()),
                ("FAKE_VOICE_FILE", names.display().to_string()),
            ],
        )
        .expect("the fake engine starts");
        let (audio, rate) = synth
            .speak_designed("Bom dia.", "a warm storyteller", None, None)
            .expect("the words are spoken");
        assert_eq!(rate, 16_000);
        assert!(!audio.is_empty());
        assert_eq!(
            fs::read_to_string(&designs).expect("the notes").trim(),
            "\"a warm storyteller\""
        );
        assert_eq!(
            fs::read_to_string(&names).expect("the notes").trim(),
            "null",
            "a designed request carries no voice id"
        );
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn a_speak_refuses_an_engine_that_designs_nothing() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("undesigned");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[("FAKE_MODE", "ok".to_string())],
        )
        .expect("the fake engine starts");
        let refused = synth
            .speak_designed_with_id(1, "Bom dia.", "a warm storyteller", None)
            .expect_err("the engine has no design capability");
        assert!(refused.contains("builds no voice from words"), "{refused}");
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn a_quiet_part_and_a_loud_part_end_up_at_the_same_level() {
        let quiet: Vec<u8> = (0..1_600i16)
            .flat_map(|index| {
                let sample: i16 = if index % 2 == 0 { 2_400 } else { -2_400 };
                sample.to_le_bytes()
            })
            .collect();
        let mut loud = quiet.clone();
        for pair in loud.chunks_exact_mut(2) {
            let sample = i16::from_le_bytes([pair[0], pair[1]]) * 5 / 4;
            pair.copy_from_slice(&sample.to_le_bytes());
        }
        let mut first = quiet.clone();
        even_level(&mut first, TARGET_RMS);
        let mut second = loud.clone();
        even_level(&mut second, TARGET_RMS);
        assert_ne!(first, quiet);
        assert_eq!(second, loud, "a part already at the target is left alone");
        let mean = |pcm: &[u8]| {
            pcm.chunks_exact(2)
                .map(|pair| f32::from(i16::from_le_bytes([pair[0], pair[1]])).abs())
                .sum::<f32>()
                / (pcm.len() / 2) as f32
        };
        assert!((mean(&first) - mean(&second)).abs() < 40.0);
    }

    #[test]
    fn a_silent_part_is_left_alone() {
        let mut silence = vec![0u8; 200];
        even_level(&mut silence, TARGET_RMS);
        assert!(silence.iter().all(|byte| *byte == 0));
    }

    #[test]
    fn a_lower_emotion_reads_softer_and_a_higher_one_reads_louder() {
        let level = |emotion: Option<f32>| target_level(emotion);
        assert!(level(Some(0.2)) < level(None));
        assert!(level(None) < level(Some(2.0)));
        let mean = |emotion: Option<f32>| {
            let mut pcm: Vec<u8> = (0..1_600i16)
                .flat_map(|index| {
                    let sample: i16 = if index % 2 == 0 { 2_400 } else { -2_400 };
                    sample.to_le_bytes()
                })
                .collect();
            even_level(&mut pcm, level(emotion));
            pcm.chunks_exact(2)
                .map(|pair| f32::from(i16::from_le_bytes([pair[0], pair[1]])).abs())
                .sum::<f32>()
                / 800.0
        };
        assert!(mean(Some(0.2)) < mean(Some(1.0)));
        assert!(mean(Some(1.0)) < mean(Some(2.0)));
    }

    #[test]
    fn a_pause_is_bounded_deterministic_and_never_repeats() {
        let parts = [
            "Hoje foi um dia longo.",
            "O comboio das oito atrasou-se outra vez.",
            "Adeus.",
            "Ligamos depois de jantarmos, quando o miúdo estiver a dormir.",
        ];
        let mut spans = Vec::new();
        for (position, part) in parts.iter().enumerate() {
            let (pace, millis) = manner(part, position);
            assert_eq!((pace, millis), manner(part, position));
            assert!((0.96..=1.04).contains(&pace), "{pace}");
            assert!((160..=290).contains(&millis), "{millis}");
            let span = pause_bytes(24_000, millis);
            assert!(span > 0);
            spans.push(span);
        }
        assert_ne!(spans[0], spans[1]);
        assert_ne!(spans[1], spans[3]);
    }

    #[test]
    fn the_punctuation_ends_the_pause_and_not_the_other_way_round() {
        assert!(pause_for("Vens?") > pause_for("Vens!"));
        assert!(pause_for("Vens!") > pause_for("Vens."));
        assert!(pause_for("Vens.") > pause_for("Vens:"));
        assert!(pause_for("Vens:") > pause_for("Vens,"));
        assert!(pause_for("Vens,") > pause_for("e depois vens"));
    }

    #[test]
    fn a_part_cut_mid_sentence_is_not_read_as_the_end_of_one() {
        let continues = pause_for("e o comboio das oito atrasou-se outra vez");
        let ends = pause_for("e o comboio das oito atrasou-se outra vez.");
        assert!(continues < ends, "{continues} against {ends}");
    }

    #[test]
    fn a_cut_never_falls_after_an_abbreviation() {
        let text = "O Sr. Silva chegou cedo de manhã. ".repeat(250);
        assert!(text.chars().count() > MAX_TEXT);
        let parts = parts_of(&text);
        assert!(parts.len() > 1);
        assert!(parts.iter().all(|part| part != "O Sr."), "{parts:?}");
        assert!(!parts[0].ends_with("Sr."), "{parts:?}");
    }

    #[test]
    fn a_cut_never_splits_a_letter() {
        let text = "ãéíóúç ".repeat(1_200);
        let parts = parts_of(&text);
        assert!(parts.len() >= 3);
        for part in &parts {
            assert!(part.chars().count() <= MAX_TEXT);
            assert!(part.is_char_boundary(0) && part.is_char_boundary(part.len()));
            assert!(!part.contains('\u{fffd}'), "a letter was torn in half");
        }
    }

    #[test]
    fn the_parts_of_one_request_are_joined_with_a_pause() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("parts");
        let notes = fixture.file("text");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[
                ("FAKE_MODE", "ok".to_string()),
                ("FAKE_TEXT_FILE", notes.display().to_string()),
            ],
        )
        .expect("the fake engine starts");
        let text = format!("{}fim.\n", text_of(1_400)).repeat(4);
        let (audio, rate) = synth
            .speak_all(&text, "a", Some(1.0), Expression::None, true, None)
            .expect("the text is spoken");
        assert_eq!(rate, 16_000);
        let expected = parts_of(&text);
        assert_eq!(expected.len(), 2);
        let (_, pause) = manner(&expected[1], 1);
        assert_eq!(audio.len(), 16 * 2 + pause_bytes(16_000, pause));
        let asked = fs::read_to_string(&notes).expect("the notes");
        assert_eq!(asked.lines().count(), 2, "{asked}");
        assert!(asked
            .lines()
            .all(|line| line.chars().count() <= MAX_TEXT + 2));
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn a_rate_that_changes_between_parts_is_refused() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("flip");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[("FAKE_MODE", "flip".to_string())],
        )
        .expect("the fake engine starts");
        let text = format!("{}fim.\n", text_of(1_400)).repeat(4);
        let refused = synth
            .speak_all(&text, "a", Some(1.0), Expression::None, true, None)
            .expect_err("a rate that changes is refused");
        assert!(refused.contains("16000"), "{refused}");
        assert!(refused.contains("22050"), "{refused}");
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn only_the_expressive_engine_declares_an_emotion() {
        let expressive: Vec<&str> = crate::registry::SYNTHESIS
            .iter()
            .filter(|engine| engine.emotion)
            .map(|engine| engine.id)
            .collect();
        assert_eq!(expressive, vec!["chatterbox"]);
    }

    #[test]
    fn an_emotion_outside_the_range_is_refused() {
        let refused = speak_paced("piper", "Ola.", "voice-pt", Some(1.0), Some(2.5))
            .expect_err("the range is checked first");
        assert!(refused.contains("0.0 and 2.0"), "{refused}");
    }

    #[test]
    fn an_emotion_reaches_the_engine_as_a_field_of_the_request() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("emotion");
        let notes = fixture.file("emotion");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[
                ("FAKE_MODE", "ok".to_string()),
                ("FAKE_EMOTION_FILE", notes.display().to_string()),
            ],
        )
        .expect("the fake engine starts");
        let (_, rate) = synth
            .speak_all("Ola.", "a", Some(1.0), Expression::Level(1.2), true, None)
            .expect("the level is sent");
        assert_eq!(rate, 16_000);
        let seen = fs::read_to_string(&notes).expect("the notes");
        assert_eq!(seen.trim(), "1.2", "{seen}");
        synth
            .speak_all(
                "Ola outra vez.",
                "a",
                Some(1.0),
                Expression::None,
                true,
                None,
            )
            .expect("a plain request");
        let seen = fs::read_to_string(&notes).expect("the notes");
        assert_eq!(seen.lines().last(), Some("null"), "{seen}");
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn every_engine_says_where_its_pace_comes_from() {
        let native: Vec<&str> = crate::registry::SYNTHESIS
            .iter()
            .filter(|engine| engine.speed == crate::registry::Speed::Native)
            .map(|engine| engine.id)
            .collect();
        assert_eq!(
            native,
            vec![
                "piper",
                "sherpa",
                "kokoro",
                "cosyvoice",
                "native",
                "espeak-ng",
                "espeak",
                "flite",
                "festival",
                "pico2wave",
                "mimic3",
                "mimic",
                "rhvoice",
                "ekho",
                "balcon",
                "sapi",
                "say",
                "coqui",
                "kokoro-cli",
                "mbrola",
            ]
        );
        let stretched: Vec<&str> = crate::registry::SYNTHESIS
            .iter()
            .filter(|engine| engine.speed == crate::registry::Speed::Stretched)
            .map(|engine| engine.id)
            .collect();
        assert_eq!(
            stretched,
            vec![
                "pocket",
                "chatterbox",
                "xtts",
                "voxcpm",
                "qwen3",
                "omnivoice",
                "parlo-v1",
                "fish"
            ]
        );
        assert!(crate::registry::SYNTHESIS
            .iter()
            .all(|engine| engine.speed.accepts()));
    }

    #[test]
    fn a_pace_an_engine_cannot_read_is_refused_by_name() {
        let engine = SynthSpec {
            id: "silent",
            name: "Silent",
            licence: "MIT",
            terms: "",
            commercial: true,
            devices: &["cpu"],
            sidecar: "engines/tts-piper",
            protocol: 1,
            voices: &["voice-pt"],
            window: crate::registry::RefWindow::Best,
            emotion: false,
            design: false,
            speed: crate::registry::Speed::Unsupported,
            tune: None,
            default: false,
        };
        let refused = speed_policy(&engine, 1.4).expect_err("no pace");
        assert!(refused.contains("silent"), "{refused}");
        assert!(refused.contains("kokoro"), "{refused}");
        assert!(refused.contains("chatterbox"), "{refused}");
        assert!(
            speed_policy(&engine, 1.0).is_ok(),
            "the pace of a plain request is always allowed"
        );
        let out_of_range = speed_policy(piper(), 2.5).expect_err("out of range");
        assert!(out_of_range.contains("0.5 and 2.0"), "{out_of_range}");
    }

    #[test]
    fn a_pace_reaches_the_engine_to_two_decimals() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("speed");
        let notes = fixture.file("speed");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[
                ("FAKE_MODE", "ok".to_string()),
                ("FAKE_SPEED_FILE", notes.display().to_string()),
            ],
        )
        .expect("the fake engine starts");
        synth
            .speak_all("Ola.", "a", Some(1.4), Expression::None, true, None)
            .expect("the pace is sent");
        let seen = fs::read_to_string(&notes).expect("the notes");
        let asked: f64 = seen.trim().parse().expect("a number");
        assert!(
            (1.4 * 0.96..=1.4 * 1.04).contains(&asked),
            "the asked pace is kept to two decimals within the rhythm: {seen}"
        );
        synth
            .speak_all(
                "Ola outra vez.",
                "a",
                Some(1.0),
                Expression::None,
                true,
                None,
            )
            .expect("a plain request");
        let seen = fs::read_to_string(&notes).expect("the notes");
        let asked: f64 = seen
            .lines()
            .last()
            .expect("a line")
            .parse()
            .expect("a number");
        assert!((0.96..=1.04).contains(&asked), "{seen}");
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn a_stretched_part_gets_shorter_and_says_its_new_rate() {
        let pcm: Vec<u8> = (0..8i16)
            .flat_map(|sample| (sample * 1000).to_le_bytes())
            .collect();
        let (audio, rate) = stretch_pcm(&pcm, 16_000, 1.4);
        assert_eq!(audio.len(), 6 * 2, "eight samples at 1.4 are six");
        assert_eq!(rate, 22_400);
        let (same, rate) = stretch_pcm(&pcm, 16_000, 1.0);
        assert_eq!(same, pcm);
        assert_eq!(rate, 16_000);
        let (longer, rate) = stretch_pcm(&pcm, 16_000, 0.5);
        assert_eq!(longer.len(), 16 * 2, "eight samples at 0.5 are sixteen");
        assert_eq!(rate, 8_000);
    }

    #[test]
    fn a_long_text_at_a_pace_with_a_level_keeps_one_pace_and_one_pause() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("full");
        let speeds = fixture.file("speed");
        let levels = fixture.file("emotion");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[
                ("FAKE_MODE", "ok".to_string()),
                ("FAKE_SPEED_FILE", speeds.display().to_string()),
                ("FAKE_EMOTION_FILE", levels.display().to_string()),
            ],
        )
        .expect("the fake engine starts");
        let text = format!("{}fim.\n", text_of(1_400)).repeat(4);
        let (audio, rate) = synth
            .speak_all(
                &text,
                "a",
                Some(1.0),
                Expression::Level(1.2),
                true,
                Some(1.4),
            )
            .expect("the whole request is spoken");
        assert_eq!(rate, 22_400);
        let expected = parts_of(&text);
        assert_eq!(expected.len(), 2);
        let (_, millis) = manner(&expected[1], 1);
        let pause = pause_bytes(22_400, millis);
        assert_eq!(
            audio.len(),
            6 * 2 * 2 + pause,
            "two stretched parts and one pause"
        );
        let speeds = fs::read_to_string(&speeds).expect("the speeds");
        assert_eq!(
            speeds.lines().collect::<Vec<_>>(),
            vec!["1.0", "1.0"],
            "a stretched engine is read at its own pace"
        );
        let levels = fs::read_to_string(&levels).expect("the levels");
        assert_eq!(
            levels.lines().collect::<Vec<_>>(),
            vec!["1.2", "1.2"],
            "every part keeps the level"
        );
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn a_request_without_a_pace_sends_none_and_a_rhythm_walks_the_asked_one() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("base");
        let notes = fixture.file("speed");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[
                ("FAKE_MODE", "ok".to_string()),
                ("FAKE_SPEED_FILE", notes.display().to_string()),
            ],
        )
        .expect("the fake engine starts");
        synth
            .speak_all("Ola.", "a", None, Expression::None, true, None)
            .expect("the pace is left to the engine");
        let seen = fs::read_to_string(&notes).expect("the notes");
        assert_eq!(
            seen.trim(),
            "null",
            "a request that names no pace sends none: {seen}"
        );
        synth
            .speak_all(
                "Ola outra vez.",
                "a",
                Some(1.3),
                Expression::None,
                true,
                None,
            )
            .expect("the pace is sent");
        let seen = fs::read_to_string(&notes).expect("the notes");
        let asked: f64 = seen
            .lines()
            .last()
            .expect("a line")
            .parse()
            .expect("a number");
        assert!((1.3 * 0.96..=1.3 * 1.04).contains(&asked), "{seen}");
        synth
            .speak_all(
                "Ola outra vez.",
                "a",
                Some(1.0),
                Expression::None,
                false,
                None,
            )
            .expect("an engine that refuses a non one pace gets it exactly");
        let seen = fs::read_to_string(&notes).expect("the notes");
        assert_eq!(
            seen.lines().last(),
            Some("1.0"),
            "the engine that refuses a non one pace is never asked for one: {seen}"
        );
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn a_streamed_reading_hands_over_one_part_at_a_time() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("stream");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[("FAKE_MODE", "ok".to_string())],
        )
        .expect("the fake engine starts");
        let text = format!("{}fim.\n", text_of(1_400)).repeat(4);
        let mut parts = 0;
        let mut bytes = 0;
        let mut first = 0_usize;
        let rate = synth
            .speak_each(
                &text,
                "a",
                Some(1.0),
                Expression::None,
                true,
                None,
                &mut |pcm, part_rate| {
                    assert!(!pcm.is_empty(), "a part carries audio");
                    assert_eq!(part_rate, 16_000, "every part reports one rate");
                    parts += 1;
                    bytes += pcm.len();
                    if parts == 1 {
                        first = pcm.len();
                    }
                    Ok(())
                },
            )
            .expect("a long text streams");
        assert_eq!(parts, 3, "the first sentence, then the rest in two blocks");
        assert!(
            first > 0 && first < bytes / 2,
            "the first part is the short one"
        );
        assert!(bytes > 0);
        assert_eq!(rate, 16_000);
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn a_sentence_that_comes_back_clears_the_ladder() {
        let mut backoff = Backoff::default();
        backoff.record();
        backoff.record();
        assert_eq!(backoff.attempt(), 3);
        assert_eq!(backoff.wait(), Some(Duration::from_millis(500)));
        backoff.reset();
        assert_eq!(backoff.attempt(), 1);
        assert_eq!(backoff.wait(), Some(Duration::ZERO));
    }

    #[test]
    fn the_ladder_never_waits_longer_than_the_cap() {
        for failed in 0..40 {
            assert!(delay(failed) <= LAST_WAIT, "{failed} waits too long");
        }
        assert_eq!(delay(1), FIRST_WAIT);
        assert_eq!(delay(2), FIRST_WAIT * 2);
    }

    #[test]
    fn two_requests_share_one_engine_process() {
        if !python_available() {
            eprintln!("python is not on PATH, skipping the engine lifecycle test");
            return;
        }
        let fixture = Fixture::new("reuse");
        fs::create_dir_all(fixture.voices()).unwrap();
        let pid_file = fixture.file("pids");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[("FAKE_MODE", "ok".to_string())]
                .into_iter()
                .chain(extra(&[("FAKE_PID_FILE", &pid_file)]))
                .collect::<Vec<_>>(),
        )
        .unwrap();
        let hello = synth.hello();
        assert_eq!(hello.protocol, PROTOCOL);
        assert_eq!(hello.voices.len(), 2);
        assert_eq!(hello.voices[0].id, "a");
        let (first, rate) = synth.speak("one", "a", 1.0).unwrap();
        let (second, _) = synth.speak("two", "b", 1.0).unwrap();
        assert_eq!(first.len(), 16);
        assert_eq!(second.len(), 16);
        assert_eq!(rate, 16_000);
        let pids = fs::read_to_string(&pid_file).unwrap();
        let lines: Vec<&str> = pids.lines().collect();
        assert_eq!(lines.len(), 2, "{pids}");
        assert_eq!(lines[0], lines[1], "{pids}");
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn a_missing_voice_model_is_a_readable_error() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("empty");
        let voices = fixture.voices();
        fs::create_dir_all(&voices).unwrap();
        let engine = piper();
        let mut synth = Synth::start_with(
            &script_for(engine),
            &voices,
            &[("PARLO_TTS_MODELS", models_with(engine, None))],
        )
        .unwrap();
        assert!(synth.hello().voices.is_empty());
        let detail = synth.hello().detail.clone().unwrap_or_default();
        assert!(detail.contains("no voice model is installed"), "{detail}");
        let error = synth.speak("hello", "voice-pt", 1.0).unwrap_err();
        assert!(error.contains("no voice named"), "{error}");
        assert!(error.contains("installed voices: none"), "{error}");
        assert!(synth.shutdown().is_ok());
    }

    #[test]
    fn an_unknown_voice_names_the_installed_ones() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("unknown");
        fs::create_dir_all(fixture.voices()).unwrap();
        let synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[("FAKE_MODE", "ok".to_string())],
        )
        .unwrap();
        let error = synth.speak("hello", "zzz", 1.0).unwrap_err();
        assert!(error.contains("no voice named zzz"), "{error}");
        assert!(error.contains("a, b"), "{error}");
    }

    #[test]
    fn cancel_ends_a_request_and_keeps_the_engine() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("cancel");
        fs::create_dir_all(fixture.voices()).unwrap();
        let started = fixture.file("started");
        let synth = Arc::new(
            Synth::start_with(
                &fixture.script(),
                &fixture.voices(),
                &[("FAKE_MODE", "slow".to_string())]
                    .into_iter()
                    .chain(extra(&[("FAKE_STARTED_FILE", &started)]))
                    .collect::<Vec<_>>(),
            )
            .unwrap(),
        );
        let id = synth.next_request_id();
        let speaker = {
            let synth = Arc::clone(&synth);
            thread::spawn(move || synth.speak_with_id(id, "slow line", "a", Some(1.0), None))
        };
        wait_for(&started, &id.to_string());
        synth.cancel(id).unwrap();
        let outcome = speaker.join().unwrap();
        assert!(outcome.unwrap_err().contains("cancelled"));
        let (audio, _) = synth.speak("quick", "a", 1.0).unwrap();
        assert_eq!(audio.len(), 16);
    }

    #[test]
    fn a_dead_engine_reports_instead_of_hanging() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("die");
        fs::create_dir_all(fixture.voices()).unwrap();
        let synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[("FAKE_MODE", "die".to_string())],
        )
        .unwrap();
        let started = Instant::now();
        let error = synth.speak("hello", "a", 1.0).unwrap_err();
        assert!(started.elapsed() < Duration::from_secs(10));
        assert!(error.contains("exited before answering"), "{error}");
        assert!(synth.is_dead());
    }

    #[test]
    fn malformed_answers_are_reported() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("garbage");
        fs::create_dir_all(fixture.voices()).unwrap();
        let synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[("FAKE_MODE", "garbage".to_string())],
        )
        .unwrap();
        let error = synth.speak("hello", "a", 1.0).unwrap_err();
        assert!(error.contains("invalid answer"), "{error}");
        assert!(synth.is_dead());
    }

    #[test]
    fn bye_closes_the_process_and_leaves_no_orphan() {
        if !python_available() {
            return;
        }
        let fixture = Fixture::new("bye");
        fs::create_dir_all(fixture.voices()).unwrap();
        let bye = fixture.file("bye");
        let mut synth = Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &extra(&[("FAKE_BYE_FILE", &bye)]),
        )
        .unwrap();
        synth.speak("hello", "a", 1.0).unwrap();
        assert!(synth.shutdown().is_ok());
        assert!(!synth.running());
        assert_eq!(fs::read_to_string(&bye).unwrap().trim(), "bye");
    }

    #[test]
    fn a_kokoro_preset_declares_its_speaker_and_its_language() {
        let engine = crate::registry::engine("kokoro").expect("the kokoro engine");
        let declared: Vec<Value> =
            serde_json::from_str(&models_with(engine, None)).expect("a list of voices");
        let dora = declared
            .iter()
            .find(|row| row["id"] == "voice-kokoro-pf-dora")
            .expect("the Portuguese speaker is declared");
        assert_eq!(dora["speaker"], "pf_dora");
        assert_eq!(dora["languages"], json!(["pt"]));
        assert_eq!(dora["file"], "kokoro-v1.0.onnx");
        let heart = declared
            .iter()
            .find(|row| row["id"] == "voice-kokoro-af-heart")
            .expect("the English speaker is declared");
        assert_eq!(heart["speaker"], "af_heart");
        assert_eq!(heart["languages"], json!(["en"]));
    }

    #[test]
    fn the_kokoro_presets_weigh_nothing_on_top_of_their_file() {
        let engine = crate::registry::engine("kokoro").expect("the kokoro engine");
        let weight: u64 = engine
            .voices
            .iter()
            .filter_map(|id| crate::registry::model(id))
            .map(|spec| spec.bytes)
            .sum();
        assert_eq!(weight, 353_746_785);
    }

    #[test]
    fn a_voice_set_that_changed_asks_for_a_new_process() {
        assert!(!needs_restart(None, "voice-pt"));
        assert!(!needs_restart(Some("voice-pt"), "voice-pt"));
        assert!(needs_restart(Some("voice-pt"), "clone-ana"));
        assert!(needs_restart(
            Some("voice-pt,clone-ana"),
            "voice-pt,clone-ana,clone-bruno"
        ));
    }

    fn resident(id: &'static str, bytes: u64, seconds: u64, now: Instant) -> Resident {
        Resident {
            id,
            bytes,
            used: now - Duration::from_secs(seconds),
        }
    }

    #[test]
    fn an_engine_over_the_budget_releases_the_one_used_longest_ago() {
        let now = Instant::now();
        let residents = [
            resident("piper", 300, 120, now),
            resident("sherpa", 400, 30, now),
        ];
        assert_eq!(reclaim_plan(&residents, 500, 1000, now), vec!["piper"]);
        assert_eq!(reclaim_plan(&residents, 200, 1000, now), Vec::<&str>::new());
    }

    #[test]
    fn the_budget_releases_as_many_engines_as_it_needs() {
        let now = Instant::now();
        let residents = [
            resident("piper", 400, 90, now),
            resident("sherpa", 400, 60, now),
            resident("kokoro", 400, 30, now),
        ];
        assert_eq!(
            reclaim_plan(&residents, 400, 1000, now),
            vec!["piper", "sherpa"]
        );
    }

    #[test]
    fn an_engine_idle_for_half_an_hour_is_released_even_with_room() {
        let now = Instant::now();
        let residents = [
            resident("piper", 100, 31 * 60, now),
            resident("sherpa", 100, 60, now),
        ];
        assert_eq!(reclaim_plan(&residents, 100, 1_000_000, now), vec!["piper"]);
    }

    #[test]
    fn a_machine_that_reports_no_memory_keeps_engines_resident() {
        let now = Instant::now();
        let residents = [
            resident("piper", 100, 60, now),
            resident("sherpa", 100, 30, now),
        ];
        assert_eq!(reclaim_plan(&residents, 100, 0, now), Vec::<&str>::new());
    }

    #[test]
    fn an_incoming_engine_that_fits_releases_nothing() {
        let now = Instant::now();
        let residents = [resident("piper", 100, 60, now)];
        assert_eq!(reclaim_plan(&residents, 100, 200, now), Vec::<&str>::new());
        assert_eq!(reclaim_plan(&residents, 150, 200, now), vec!["piper"]);
    }
}
