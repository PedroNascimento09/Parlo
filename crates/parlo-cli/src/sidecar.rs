// SPDX-License-Identifier: AGPL-3.0-only
mod discovery;

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use parlo_core::{AudioFormat, Engine, EngineError, EngineOutput, Frame, UnitState};
use serde::Serialize;

mod wire;
use wire::*;
mod driver;
mod pcm;
pub use pcm::{decode_pcm16, encode_pcm16};

const DECLARED_LATENCY_MS: u32 = 1_500;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(90);
const LONG_REQUEST_TIMEOUT: Duration = Duration::from_secs(3_600);

pub struct SidecarEngine {
    child: Child,
    stdin: ChildStdin,
    stdout: Receiver<String>,
    id: String,
    languages: Vec<String>,
    sample_rate: u32,
    seq: u64,
    stream_mode: String,
}

use discovery::{engine_candidates, espeak_data_for, explicit_engine};

pub use discovery::{bundled_engine, python_for, quiet_python};

impl SidecarEngine {
    pub fn spawn(script_dir: &Path) -> Result<Self, EngineError> {
        Self::start(script_dir, true)
    }

    pub fn spawn_offline(script_dir: &Path) -> Result<Self, EngineError> {
        Self::start(script_dir, false)
    }

    fn start(script_dir: &Path, warmup: bool) -> Result<Self, EngineError> {
        let models = crate::models::models_root();
        let explicit = explicit_engine();
        let candidates = explicit
            .clone()
            .map(|path| vec![path])
            .unwrap_or_else(engine_candidates);
        let mut failures = Vec::new();
        for engine in candidates {
            match Self::spawn_binary(&engine, &models, warmup) {
                Ok(sidecar) => return Ok(sidecar),
                Err(error) => failures.push(format!("{}: {error}", engine.display())),
            }
        }
        if explicit.is_none() {
            let python = python_for(script_dir);
            match Self::spawn_python(script_dir, &python, &models, warmup) {
                Ok(sidecar) => return Ok(sidecar),
                Err(error) => failures.push(format!("{python}: {error}")),
            }
        }
        Err(EngineError::Unavailable(if failures.is_empty() {
            "no engine was found".to_string()
        } else {
            format!("no engine started: {}", failures.join("; "))
        }))
    }

    fn spawn_binary(engine: &Path, models: &Path, warmup: bool) -> Result<Self, EngineError> {
        let mut command = Command::new(engine);
        command
            .env("PARLO_MODELS_DIR", models)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        if !warmup {
            command.env("PARLO_CASCADE_WARMUP", "0");
        }
        for (name, value) in recogniser_environment() {
            command.env(name, value);
        }
        if std::env::var_os("PARLO_ESPEAK_DATA").is_none() {
            if let Some(data) = espeak_data_for(engine) {
                command.env("PARLO_ESPEAK_DATA", data);
            }
        }
        crate::quiet::hide(&mut command);
        let child = command.spawn().map_err(|error| {
            EngineError::Unavailable(format!("cannot start {}: {error}", engine.display()))
        })?;
        Self::handshake(child)
    }

    fn spawn_python(
        script_dir: &Path,
        python: &str,
        models: &Path,
        warmup: bool,
    ) -> Result<Self, EngineError> {
        let python = discovery::quiet_python(python);
        let mut command = Command::new(&python);
        command
            .arg("serve.py")
            .env("PARLO_MODELS_DIR", models)
            .current_dir(script_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        if !warmup {
            command.env("PARLO_CASCADE_WARMUP", "0");
        }
        for (name, value) in recogniser_environment() {
            command.env(name, value);
        }
        crate::models::translate::apply(&mut command);
        crate::quiet::hide(&mut command);
        let child = command.spawn().map_err(|error| {
            EngineError::Unavailable(format!(
                "cannot start {python} in {}: {error}",
                script_dir.display()
            ))
        })?;
        Self::handshake(child)
    }

    fn audio_from(&self, response: &Response) -> Result<Option<Frame>, EngineError> {
        let encoded = match response.pcm16.as_deref() {
            Some(encoded) if !encoded.is_empty() => encoded,
            _ => return Ok(None),
        };
        let bytes = BASE64
            .decode(encoded)
            .map_err(|error| EngineError::Rejected(format!("invalid base64 audio: {error}")))?;
        let format = AudioFormat::mono(response.sample_rate.unwrap_or(self.sample_rate))
            .map_err(|error| EngineError::Rejected(error.to_string()))?;
        let samples = decode_pcm16(&bytes);
        if samples.is_empty() {
            return Ok(None);
        }
        Ok(Some(Frame::new(format, samples)))
    }

    fn handshake(mut child: Child) -> Result<Self, EngineError> {
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| EngineError::Unavailable("sidecar stdin is closed".to_string()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| EngineError::Unavailable("sidecar stdout is closed".to_string()))?;
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if sender.send(line.clone()).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let mut engine = Self {
            child,
            stdin,
            stdout: receiver,
            id: "sidecar".to_string(),
            languages: Vec::new(),
            sample_rate: 16_000,
            seq: 0,
            stream_mode: "unknown".to_string(),
        };

        let hello = engine.request(&Request {
            op: "hello",
            seq: None,
            pcm16: None,
            target: None,
            clean: None,
            ..Default::default()
        })?;
        if hello.op == "error" {
            return Err(EngineError::Unavailable(
                hello
                    .error
                    .unwrap_or_else(|| "sidecar rejected hello".to_string()),
            ));
        }
        engine.id = hello.engine.unwrap_or_else(|| "sidecar".to_string());
        engine.languages = hello.target_languages;
        if let Some(rate) = hello.sample_rate {
            engine.sample_rate = rate;
        }
        Ok(engine)
    }

    pub fn stream(&mut self, samples: &[f32]) -> Result<Vec<StreamEvent>, EngineError> {
        self.seq += 1;
        self.exchange("stream", Some(encode_pcm16(samples)))
    }

    pub fn stream_window(
        &mut self,
        samples: &[f32],
        segment: f32,
    ) -> Result<Vec<StreamEvent>, EngineError> {
        self.seq += 1;
        let response = self.request(&WindowRequest {
            op: "stream",
            seq: self.seq,
            pcm16: encode_pcm16(samples),
            segment,
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }
        if let Some(mode) = response.mode {
            self.stream_mode = mode;
        }
        Ok(response.events)
    }

    pub fn close_stream(&mut self) -> Result<Vec<StreamEvent>, EngineError> {
        self.seq += 1;
        self.exchange("stream_close", None)
    }

    pub fn dictate(&mut self, pcm16: &[u8]) -> Result<String, EngineError> {
        self.dictate_timed(pcm16).map(|(text, _)| text)
    }

    pub fn dictate_timed(&mut self, pcm16: &[u8]) -> Result<(String, Vec<Word>), EngineError> {
        self.seq += 1;
        let response = self.request(&Request {
            op: "dictate",
            seq: Some(self.seq),
            pcm16: Some(BASE64.encode(pcm16)),
            target: None,
            clean: None,
            ..Default::default()
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }
        Ok((response.text.unwrap_or_default(), response.words))
    }

    pub fn write(
        &mut self,
        pcm16: &[u8],
        target: Option<&str>,
        clean: Option<&str>,
    ) -> Result<(String, String), EngineError> {
        self.seq += 1;
        let response = self.request(&Request {
            op: "write",
            seq: Some(self.seq),
            pcm16: Some(BASE64.encode(pcm16)),
            target,
            clean,
            ..Default::default()
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }
        let text = response.text.unwrap_or_default();
        let translation = response.translation.unwrap_or_else(|| text.clone());
        Ok((text, translation))
    }

    pub fn clean_text(&mut self, text: &str, clean: Option<&str>) -> Result<String, EngineError> {
        if text.trim().is_empty() {
            return Err(EngineError::Rejected("text must not be empty".to_string()));
        }
        self.seq += 1;
        let response = self.request(&CleanRequest {
            op: "clean",
            seq: self.seq,
            text,
            clean,
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }
        let edited = response.text.unwrap_or_default();
        if edited.trim().is_empty() {
            return Err(EngineError::Rejected(
                "the engine returned no text".to_string(),
            ));
        }
        Ok(edited)
    }

    pub fn set_remote(&mut self, url: &str, model: &str, key: &str) -> Result<(), EngineError> {
        if url.trim().is_empty() {
            return Err(EngineError::Rejected("no remote server is set".to_string()));
        }
        self.seq += 1;
        let response = self.request(&RemoteRequest {
            op: "remote_config",
            seq: self.seq,
            url,
            model,
            key,
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(response.error.unwrap_or_else(
                || "the engine did not accept the remote server".to_string(),
            )));
        }
        Ok(())
    }

    pub fn set_pair(&mut self, from: &str, to: &str) -> Result<(), EngineError> {
        self.seq += 1;
        let response = self.request(&PairRequest {
            op: "pair",
            seq: self.seq,
            from,
            to,
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(response.error.unwrap_or_else(
                || "the engine did not change languages".to_string(),
            )));
        }
        if !response.target_languages.is_empty() {
            self.languages = response.target_languages;
        }
        Ok(())
    }

    pub fn speak(&mut self, text: &str) -> Result<(Vec<u8>, u32), EngineError> {
        if text.trim().is_empty() {
            return Err(EngineError::Rejected("text must not be empty".to_string()));
        }
        self.seq += 1;
        let response = self.request(&SpeechRequest {
            op: "speak",
            seq: self.seq,
            text,
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "the engine could not speak".to_string()),
            ));
        }
        let encoded = response
            .pcm16
            .ok_or_else(|| EngineError::Rejected("the engine returned no audio".to_string()))?;
        let bytes = BASE64
            .decode(encoded)
            .map_err(|error| EngineError::Rejected(format!("invalid base64 audio: {error}")))?;
        if bytes.len() % 2 != 0 {
            return Err(EngineError::Rejected(
                "the engine returned an odd number of bytes".to_string(),
            ));
        }
        let rate = response.sample_rate.unwrap_or(self.sample_rate);
        if rate == 0 {
            return Err(EngineError::Rejected(
                "the engine returned no sample rate".to_string(),
            ));
        }
        Ok((bytes, rate))
    }

    pub fn embed(&mut self, pcm16: &[u8]) -> Result<Vec<f32>, EngineError> {
        self.seq += 1;
        let response = self.request(&Request {
            op: "embed",
            seq: Some(self.seq),
            pcm16: Some(BASE64.encode(pcm16)),
            target: None,
            clean: None,
            ..Default::default()
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }
        if response.embedding.is_empty() {
            return Err(EngineError::Rejected(
                "the engine measured no voice in that window".to_string(),
            ));
        }
        Ok(response.embedding)
    }

    pub fn diarize(
        &mut self,
        pcm16: &[u8],
        speakers: Option<usize>,
    ) -> Result<Vec<parlo_core::engine::DiarisedTurn>, EngineError> {
        self.seq += 1;
        let response = self.request(&DiariseRequest {
            op: "diarize",
            seq: self.seq,
            pcm16: BASE64.encode(pcm16),
            speakers,
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }
        if response.turns.is_empty() {
            return Err(EngineError::Rejected(
                "the engine found no speaker turn in that recording".to_string(),
            ));
        }
        Ok(response
            .turns
            .iter()
            .map(|turn| parlo_core::engine::DiarisedTurn {
                start: turn.start,
                end: turn.end,
                speaker: turn.speaker,
            })
            .collect())
    }

    pub fn stream_mode(&self) -> &str {
        &self.stream_mode
    }

    pub fn loaded(&mut self) -> Result<Vec<String>, EngineError> {
        let response = self.request(&Request {
            op: "loaded",
            seq: None,
            pcm16: None,
            target: None,
            clean: None,
            ..Default::default()
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(response.error.unwrap_or_else(
                || "the engine did not say what is loaded".to_string(),
            )));
        }
        Ok(response
            .units
            .iter()
            .filter_map(|value| value.as_str().map(str::to_string))
            .collect())
    }

    pub fn lifecycle_report(&mut self) -> Result<Vec<UnitState>, EngineError> {
        let response = self.request(&Request {
            op: "lifecycle",
            seq: None,
            pcm16: None,
            target: None,
            clean: None,
            ..Default::default()
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(response.error.unwrap_or_else(
                || "the engine did not say what it holds".to_string(),
            )));
        }
        response
            .units
            .iter()
            .map(|value| {
                let wire: WireUnit = serde_json::from_value(value.clone())
                    .map_err(|error| EngineError::Rejected(error.to_string()))?;
                Ok(UnitState {
                    unit: wire.unit,
                    loaded: wire.state == "loaded",
                    idle_seconds: wire.idle_seconds,
                    policy: wire.policy,
                    policy_origin: wire.policy_origin,
                })
            })
            .collect()
    }

    fn switch(&mut self, op: &str, unit: &str) -> Result<(), EngineError> {
        let response = self.request(&UnitRequest { op, unit })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| format!("the engine did not {op} {unit}")),
            ));
        }
        Ok(())
    }

    fn exchange(
        &mut self,
        op: &str,
        pcm16: Option<String>,
    ) -> Result<Vec<StreamEvent>, EngineError> {
        let response = self.request(&Request {
            op,
            seq: Some(self.seq),
            pcm16,
            target: None,
            clean: None,
            ..Default::default()
        })?;
        if response.op == "error" {
            return Err(EngineError::Unavailable(
                response
                    .error
                    .unwrap_or_else(|| "sidecar reported an error".to_string()),
            ));
        }
        if let Some(mode) = response.mode {
            self.stream_mode = mode;
        }
        Ok(response.events)
    }

    fn request<T: Serialize>(&mut self, request: &T) -> Result<Response, EngineError> {
        let value = serde_json::to_value(request)
            .map_err(|error| EngineError::Rejected(error.to_string()))?;
        let expected = value.get("seq").and_then(serde_json::Value::as_u64);
        let timeout = match value.get("op").and_then(serde_json::Value::as_str) {
            Some("dictate" | "write" | "clean" | "pair" | "speak" | "embed" | "diarize") => {
                LONG_REQUEST_TIMEOUT
            }
            _ => REQUEST_TIMEOUT,
        };
        let mut line = serde_json::to_string(&value)
            .map_err(|error| EngineError::Rejected(error.to_string()))?;
        line.push('\n');
        self.stdin
            .write_all(line.as_bytes())
            .and_then(|()| self.stdin.flush())
            .map_err(|error| EngineError::Unavailable(format!("sidecar write failed: {error}")))?;

        let mut skipped = 0;
        loop {
            let response = self
                .stdout
                .recv_timeout(timeout)
                .map_err(|error| match error {
                    std::sync::mpsc::RecvTimeoutError::Timeout => {
                        EngineError::Unavailable("the engine did not answer in time".to_string())
                    }
                    std::sync::mpsc::RecvTimeoutError::Disconnected => {
                        EngineError::Unavailable("sidecar exited without answering".to_string())
                    }
                })?;
            if response.trim().is_empty() {
                skipped += 1;
                if skipped > 5 {
                    return Err(EngineError::Unavailable(
                        "sidecar exited without answering".to_string(),
                    ));
                }
                continue;
            }
            match serde_json::from_str::<Response>(&response) {
                Ok(parsed) => {
                    if expected.is_some() && parsed.seq != expected {
                        continue;
                    }
                    return Ok(parsed);
                }
                Err(_) => {
                    skipped += 1;
                    if skipped > 5 {
                        let line: String = response.trim().chars().take(200).collect();
                        return Err(EngineError::Unavailable(format!(
                            "the engine wrote something that is not an answer: {line}"
                        )));
                    }
                    continue;
                }
            }
        }
    }
}

/// The recogniser the settings name, handed to the engine at start: the
/// backend and, for Whisper, the size faster-whisper loads. A setting that
/// never reached the process was the reason choosing Whisper changed nothing.
fn recogniser_environment() -> Vec<(&'static str, String)> {
    let config = crate::config::load();
    let mut pairs = crate::config::engine_variables(&config.stt);
    pairs.push((
        "PARLO_CASCADE_REMOVE_FILLERS",
        on_off(config.remove_fillers),
    ));
    pairs.push((
        "PARLO_CASCADE_APPLY_CORRECTIONS",
        on_off(config.apply_corrections),
    ));
    pairs.push((
        "PARLO_CASCADE_PRESERVE_TECHNICAL",
        on_off(config.preserve_technical),
    ));
    pairs
}

fn on_off(enabled: bool) -> String {
    if enabled {
        "1".into()
    } else {
        "0".into()
    }
}

#[cfg(test)]
mod tests;
