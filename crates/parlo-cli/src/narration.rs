// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use parlo_core::wav::{self, Wav};
use serde::Deserialize;

pub const MIN_SECONDS: f32 = 0.5;
pub const MIN_PEAK: f32 = 0.05;
pub const MIN_SPEECH: f32 = 0.3;

const QUIET: f32 = 0.0032;
const FRAME_MS: u32 = 20;
const MAX_SECONDS: f32 = 3_600.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub text: String,
    pub language: String,
    pub voice: Option<String>,
    pub profile: Option<String>,
    pub cloning: Option<String>,
    pub reference: Option<PathBuf>,
    /// The licence the rendered audio carries, when the engine asks recipients
    /// of an output to receive the terms or their address.
    pub licence: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Timing {
    pub load: f32,
    pub condition: f32,
    pub generate: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rendered {
    pub seconds: f32,
    pub rate: u32,
    pub voice: String,
    pub timing: Timing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub seconds: f32,
    pub rate: u32,
    pub peak: f32,
    pub speech: f32,
    pub voice: String,
    pub timing: Timing,
}

pub trait Engine {
    fn name(&self) -> &'static str;

    /// The licence the output carries when the weights ask recipients of an
    /// output to receive the terms. It is written into the wave, so a file that
    /// leaves this computer still says what it may be used for.
    fn licence(&self) -> Option<String> {
        None
    }

    fn render(&self, request: &Request, out: &Path) -> Result<Rendered, String>;
}

pub struct Pocket;

impl Engine for Pocket {
    fn name(&self) -> &'static str {
        "Pocket TTS"
    }

    fn render(&self, request: &Request, out: &Path) -> Result<Rendered, String> {
        let script = script_path();
        if !script.is_file() {
            return Err(format!(
                "the Pocket TTS bridge is missing at {}",
                script.display()
            ));
        }
        let python = python();
        let text_file = text_file_for(out);
        fs::write(&text_file, &request.text)
            .map_err(|error| format!("cannot write {}: {error}", text_file.display()))?;
        let mut command = Command::new(&python);
        crate::config::apply_huggingface(&mut command);
        command
            .arg(&script)
            .arg("--text-file")
            .arg(&text_file)
            .arg("--language")
            .arg(&request.language)
            .arg("--out")
            .arg(out);
        if let Some(voice) = &request.voice {
            command.arg("--voice").arg(voice);
        }
        if let Some(reference) = &request.reference {
            command.arg("--reference").arg(reference);
        }
        let output = command.output().map_err(|error| {
            format!(
                "cannot start {}: {error}; set PARLO_PYTHON to the interpreter that has pocket-tts installed",
                python.display()
            )
        });
        let _ = fs::remove_file(&text_file);
        let output = output?;
        let reply = reply_of(&output.stdout).ok_or_else(|| {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let detail = stderr.lines().last().unwrap_or("").trim();
            format!(
                "the Pocket TTS bridge answered nothing it could use{}",
                if detail.is_empty() {
                    String::new()
                } else {
                    format!(": {detail}")
                }
            )
        })?;
        if let Some(code) = reply.error {
            return Err(reply.message.unwrap_or(code));
        }
        Ok(Rendered {
            seconds: reply.seconds.unwrap_or_default(),
            rate: reply.rate.unwrap_or_default(),
            voice: reply.voice.unwrap_or_default(),
            timing: Timing {
                load: reply.load.unwrap_or_default(),
                condition: reply.condition.unwrap_or_default(),
                generate: reply.generate.unwrap_or_default(),
            },
        })
    }
}

#[derive(Debug, Deserialize)]
struct Reply {
    error: Option<String>,
    message: Option<String>,
    voice: Option<String>,
    seconds: Option<f32>,
    rate: Option<u32>,
    load: Option<f32>,
    condition: Option<f32>,
    generate: Option<f32>,
}

fn reply_of(stdout: &[u8]) -> Option<Reply> {
    let text = String::from_utf8_lossy(stdout);
    text.lines()
        .rev()
        .find_map(|line| serde_json::from_str::<Reply>(line.trim()).ok())
}

pub fn narrate(engine: &dyn Engine, request: &Request, out: &Path) -> Result<Summary, String> {
    if request.text.trim().is_empty() {
        return Err("there is no text to read".to_string());
    }
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
    }
    let part = part_path(out);
    let rendered = engine.render(request, &part)?;
    let licence = request.licence.clone().or_else(|| engine.licence());
    let summary = match mark(&part, engine, &licence, request, &rendered) {
        Ok(summary) => summary,
        Err(error) => {
            let _ = fs::remove_file(&part);
            return Err(error);
        }
    };
    fs::rename(&part, out).map_err(|error| {
        let _ = fs::remove_file(&part);
        format!("cannot keep {}: {error}", out.display())
    })?;
    Ok(summary)
}

fn mark(
    path: &Path,
    engine: &dyn Engine,
    licence: &Option<String>,
    request: &Request,
    rendered: &Rendered,
) -> Result<Summary, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read what the engine wrote: {error}"))?;
    let wave = wav::read_pcm16(&bytes).map_err(|error| {
        format!("the engine wrote something that is not a 16 bit wave: {error}")
    })?;
    let rate = wave.format.sample_rate();
    if rate != rendered.rate {
        return Err(format!(
            "the engine said {rate} Hz in its reply and {} Hz in the file",
            rendered.rate
        ));
    }
    let (seconds, peak, speech) = check_audio(&wave, rate)?;
    let marked = with_info(
        &wave,
        &provenance(engine.name(), request, rendered, licence),
    );
    let reread = wav::read_pcm16(&marked)
        .map_err(|error| format!("the marker left a wave no reader can open: {error}"))?;
    let (marked_seconds, _, _) = check_audio(&reread, rate)?;
    if reread.samples.len() != wave.samples.len() || (marked_seconds - seconds).abs() > 0.001 {
        return Err("the marker changed the audio it was written over".to_string());
    }
    fs::write(path, &marked).map_err(|error| format!("cannot write the marker: {error}"))?;
    Ok(Summary {
        seconds,
        rate,
        peak,
        speech,
        voice: rendered.voice.clone(),
        timing: rendered.timing,
    })
}

pub fn provenance(
    engine: &str,
    request: &Request,
    rendered: &Rendered,
    licence: &Option<String>,
) -> Vec<(&'static str, String)> {
    let mut comment = format!(
        "synthetic narration; engine={engine}; voice={}; language={}",
        rendered.voice, request.language
    );
    if let Some(profile) = &request.profile {
        let cloning = request.cloning.as_deref().unwrap_or("skipped");
        comment.push_str(&format!("; profile={profile}; cloning={cloning}"));
    }
    if let Some(licence) = licence {
        comment.push_str(&format!("; licence={licence}"));
    }
    let written = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    comment.push_str(&format!("; written={written}"));
    vec![
        ("INAM", "Parlo synthetic narration".to_string()),
        ("ICMT", comment),
        ("ISFT", format!("Parlo {}", env!("CARGO_PKG_VERSION"))),
    ]
}

fn with_info(wave: &Wav, fields: &[(&str, String)]) -> Vec<u8> {
    let mut list = Vec::new();
    list.extend_from_slice(b"INFO");
    for (id, value) in fields {
        let mut payload = value.as_bytes().to_vec();
        payload.push(0);
        list.extend_from_slice(id.as_bytes());
        list.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        list.extend_from_slice(&payload);
        if payload.len() % 2 == 1 {
            list.push(0);
        }
    }
    let channels = wave.format.channels();
    let rate = wave.format.sample_rate();
    let data_len = (wave.samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + list.len() + 8 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * channels as u32 * 2).to_le_bytes());
    out.extend_from_slice(&(channels * 2).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"LIST");
    out.extend_from_slice(&(list.len() as u32).to_le_bytes());
    out.extend_from_slice(&list);
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in &wave.samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    let size = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&size.to_le_bytes());
    out
}

pub fn check_audio(wave: &Wav, rate: u32) -> Result<(f32, f32, f32), String> {
    let seconds = wave.samples.len() as f32 / rate as f32;
    if seconds < MIN_SECONDS {
        return Err(format!(
            "the engine wrote {seconds:.2} seconds of audio, and a narration needs at least {MIN_SECONDS}"
        ));
    }
    if seconds > MAX_SECONDS {
        return Err(format!(
            "the engine wrote {seconds:.0} seconds of audio, longer than the {MAX_SECONDS:.0} a run allows"
        ));
    }
    let peak = wave
        .samples
        .iter()
        .fold(0.0_f32, |loudest, sample| loudest.max(sample.abs()));
    if peak < MIN_PEAK {
        return Err(format!(
            "the engine wrote near silence: the loudest sample is at {peak:.3}, and a narration needs {MIN_PEAK}"
        ));
    }
    let frame = (rate / (1_000 / FRAME_MS)).max(1) as usize;
    let frames: Vec<&[f32]> = wave.samples.chunks(frame).collect();
    let voiced = frames
        .iter()
        .filter(|samples| rms(samples) >= QUIET)
        .count();
    let speech = if frames.is_empty() {
        0.0
    } else {
        voiced as f32 / frames.len() as f32
    };
    if speech < MIN_SPEECH {
        return Err(format!(
            "only {:.0} of every 100 frames carry a voice, and a narration needs {:.0}",
            speech * 100.0,
            MIN_SPEECH * 100.0
        ));
    }
    Ok((seconds, peak, speech))
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let power = samples.iter().map(|sample| sample * sample).sum::<f32>();
    (power / samples.len() as f32).sqrt()
}

fn part_path(out: &Path) -> PathBuf {
    let name = out
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "narration.wav".to_string());
    out.with_file_name(format!(".{name}.part.wav"))
}

fn text_file_for(out: &Path) -> PathBuf {
    let name = out
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "narration.wav".to_string());
    out.with_file_name(format!(".{name}.text"))
}

fn script_path() -> PathBuf {
    let root = match std::env::var("PARLO_TTS_ROOT") {
        Ok(directory) => PathBuf::from(directory),
        Err(_) => Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
    };
    root.join("engines/tts-pocket/say.py")
}

fn python() -> PathBuf {
    if let Ok(configured) = std::env::var("PARLO_PYTHON") {
        return PathBuf::from(configured);
    }
    for candidate in [".venv/Scripts/python.exe", ".venv/bin/python"] {
        let path = PathBuf::from(candidate);
        if path.is_file() {
            return path;
        }
    }
    PathBuf::from("python")
}

pub fn skipped_cloning() -> &'static str {
    "cloning was skipped: the voice cloning weights sit behind an automatic gate on huggingface.co/kyutai/pocket-tts that no free account on this machine has accepted, so this run used a catalogue voice"
}

#[cfg(test)]
mod tests {
    use super::*;
    use parlo_core::AudioFormat;
    use std::cell::RefCell;
    use std::f32::consts::TAU;

    struct Fake {
        samples: Vec<f32>,
        rate: u32,
        fail: Option<String>,
        licence: Option<String>,
        seen: RefCell<Option<Request>>,
    }

    impl Fake {
        fn new(samples: Vec<f32>) -> Self {
            Fake {
                samples,
                rate: 24_000,
                fail: None,
                licence: None,
                seen: RefCell::new(None),
            }
        }

        fn gated(mut self, text: &str) -> Self {
            self.licence = Some(text.to_string());
            self
        }
    }

    impl Engine for Fake {
        fn name(&self) -> &'static str {
            "Fake"
        }

        fn licence(&self) -> Option<String> {
            self.licence.clone()
        }

        fn render(&self, request: &Request, out: &Path) -> Result<Rendered, String> {
            *self.seen.borrow_mut() = Some(request.clone());
            if let Some(message) = &self.fail {
                return Err(message.clone());
            }
            let wave = Wav {
                format: AudioFormat::mono(self.rate).unwrap(),
                samples: self.samples.clone(),
            };
            fs::write(out, wav::write_pcm16(&wave)).unwrap();
            Ok(Rendered {
                seconds: self.samples.len() as f32 / self.rate as f32,
                rate: self.rate,
                voice: "rafael".to_string(),
                timing: Timing {
                    load: 1.5,
                    condition: 3.2,
                    generate: 5.5,
                },
            })
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("parlo-narration-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn tone(seconds: f32) -> Vec<f32> {
        let rate = 24_000.0;
        (0..(rate * seconds) as usize)
            .map(|index| 0.3 * (TAU * 220.0 * index as f32 / rate).sin())
            .collect()
    }

    fn request() -> Request {
        Request {
            text: "Hoje está um dia bonito.".to_string(),
            language: "pt".to_string(),
            voice: None,
            profile: None,
            cloning: None,
            reference: None,
            licence: None,
        }
    }

    #[test]
    fn a_narration_is_written_only_after_its_audio_is_checked() {
        let folder = scratch("good");
        let out = folder.join("out.wav");
        let engine = Fake::new(tone(2.0));
        let summary = narrate(&engine, &request(), &out).unwrap();
        assert!(out.is_file());
        assert!(!part_path(&out).exists());
        assert!((summary.seconds - 2.0).abs() < 0.05);
        assert_eq!(summary.rate, 24_000);
        assert_eq!(summary.voice, "rafael");
        assert!(summary.peak > 0.2, "{summary:?}");
        assert!(summary.speech > 0.9, "{summary:?}");
        assert_eq!(summary.timing.load, 1.5);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn silence_is_refused_and_no_file_is_left_behind() {
        let folder = scratch("silence");
        let out = folder.join("out.wav");
        let engine = Fake::new(vec![0.0; 24_000 * 2]);
        let refused = narrate(&engine, &request(), &out).unwrap_err();
        assert!(refused.contains("near silence"), "{refused}");
        assert!(!out.exists());
        assert!(!part_path(&out).exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_clip_too_short_to_be_speech_is_refused() {
        let folder = scratch("short");
        let out = folder.join("out.wav");
        let engine = Fake::new(tone(0.2));
        let refused = narrate(&engine, &request(), &out).unwrap_err();
        assert!(refused.contains("seconds of audio"), "{refused}");
        assert!(!out.exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_file_that_is_not_a_wave_is_refused_and_removed() {
        let folder = scratch("rubbish");
        let out = folder.join("out.wav");
        struct Rubbish;
        impl Engine for Rubbish {
            fn name(&self) -> &'static str {
                "Rubbish"
            }
            fn render(&self, _request: &Request, out: &Path) -> Result<Rendered, String> {
                fs::write(out, b"not a wave").unwrap();
                Ok(Rendered {
                    seconds: 1.0,
                    rate: 24_000,
                    voice: "rafael".to_string(),
                    timing: Timing::default(),
                })
            }
        }
        let refused = narrate(&Rubbish, &request(), &out).unwrap_err();
        assert!(refused.contains("not a 16 bit wave"), "{refused}");
        assert!(!part_path(&out).exists());
        assert!(!out.exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn an_engine_error_reaches_the_caller_with_its_own_words() {
        let folder = scratch("refused");
        let out = folder.join("out.wav");
        let mut engine = Fake::new(tone(2.0));
        engine.fail = Some(
            "the voice named nobody is not in the catalogue; it offers alba, rafael".to_string(),
        );
        let refused = narrate(&engine, &request(), &out).unwrap_err();
        assert!(refused.contains("not in the catalogue"), "{refused}");
        assert!(!out.exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_request_reaches_the_engine_whole() {
        let folder = scratch("request");
        let out = folder.join("out.wav");
        let engine = Fake::new(tone(1.0));
        let mut wanted = request();
        wanted.voice = Some("rafael".to_string());
        wanted.profile = Some("Ana".to_string());
        narrate(&engine, &wanted, &out).unwrap();
        assert_eq!(engine.seen.borrow().as_ref().unwrap(), &wanted);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn empty_text_never_reaches_the_engine() {
        let folder = scratch("empty");
        let out = folder.join("out.wav");
        let engine = Fake::new(tone(1.0));
        let mut wanted = request();
        wanted.text = "   ".to_string();
        let refused = narrate(&engine, &wanted, &out).unwrap_err();
        assert!(refused.contains("no text"), "{refused}");
        assert!(engine.seen.borrow().is_none());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_cloning_note_names_the_weights_and_the_choice() {
        let note = skipped_cloning();
        assert!(note.contains("huggingface.co/kyutai/pocket-tts"), "{note}");
        assert!(note.contains("catalogue voice"), "{note}");
    }

    fn chunks(bytes: &[u8]) -> Vec<(String, usize, usize)> {
        let mut found = Vec::new();
        let mut cursor = 12;
        while cursor + 8 <= bytes.len() {
            let id = String::from_utf8_lossy(&bytes[cursor..cursor + 4]).to_string();
            let size = u32::from_le_bytes([
                bytes[cursor + 4],
                bytes[cursor + 5],
                bytes[cursor + 6],
                bytes[cursor + 7],
            ]) as usize;
            let start = cursor + 8;
            found.push((id, start, size));
            cursor = start + size + (size & 1);
        }
        found
    }

    #[test]
    fn the_file_itself_says_what_it_is() {
        let folder = scratch("marker");
        let out = folder.join("out.wav");
        let engine = Fake::new(tone(2.0));
        let mut wanted = request();
        wanted.profile = Some("Ana".to_string());
        wanted.licence = Some("CPML 1.0.0, non commercial, https://coqui.ai/cpml".to_string());
        let summary = narrate(&engine, &wanted, &out).unwrap();
        let bytes = fs::read(&out).unwrap();
        let listed = chunks(&bytes);
        let (_, start, size) = listed
            .iter()
            .find(|(id, _, _)| id == "LIST")
            .expect("the wave carries a LIST chunk");
        let info = &bytes[*start..*start + *size];
        assert!(info.starts_with(b"INFO"));
        let text = String::from_utf8_lossy(info);
        for wanted in [
            "synthetic narration",
            "engine=Fake",
            "voice=rafael",
            "language=pt",
            "profile=Ana",
            "cloning=skipped",
            "licence=CPML 1.0.0, non commercial, https://coqui.ai/cpml",
            "ICMT",
            "INAM",
            "ISFT",
        ] {
            assert!(text.contains(wanted), "{wanted} missing from {text}");
        }
        assert!(summary.seconds > 1.9);
        let reread = parlo_core::wav::read_pcm16(&bytes).unwrap();
        assert_eq!(reread.samples.len(), 48_000);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_gated_weight_writes_its_licence_into_the_file_by_itself() {
        let folder = scratch("gated");
        let out = folder.join("out.wav");
        let terms = "CC-BY-NC-4.0, https://example.invalid/terms";
        let engine = Fake::new(tone(2.0)).gated(terms);
        narrate(&engine, &request(), &out).unwrap();
        let text = String::from_utf8_lossy(&fs::read(&out).unwrap()).to_string();
        assert!(
            text.contains(&format!("licence={terms}")),
            "the wave does not say what its weights allow: {text}"
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_commercial_weight_leaves_no_licence_in_the_file() {
        let folder = scratch("plain");
        let out = folder.join("out.wav");
        narrate(&Fake::new(tone(2.0)), &request(), &out).unwrap();
        let text = String::from_utf8_lossy(&fs::read(&out).unwrap()).to_string();
        assert!(!text.contains("licence="), "{text}");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_marker_sits_between_the_format_and_the_audio() {
        let wave = Wav {
            format: AudioFormat::mono(24_000).unwrap(),
            samples: vec![0.0; 100],
        };
        let fields = vec![("ICMT", "synthetic narration".to_string())];
        let bytes = with_info(&wave, &fields);
        let listed = chunks(&bytes);
        let ids: Vec<&str> = listed.iter().map(|(id, _, _)| id.as_str()).collect();
        assert_eq!(ids, ["fmt ", "LIST", "data"]);
        let declared = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
        assert_eq!(declared, bytes.len() - 8);
        assert_eq!(listed[2].2, 200);
    }

    #[test]
    fn a_reply_that_is_not_json_is_not_mistaken_for_one() {
        assert!(reply_of(b"hello\nnot json\n").is_none());
        let reply = reply_of(b"noise\n{\"voice\": \"alba\", \"rate\": 24000}\n").unwrap();
        assert_eq!(reply.rate, Some(24_000));
        let refused = reply_of(b"{\"error\": \"unknown_voice\"}\n").unwrap();
        assert_eq!(refused.error.as_deref(), Some("unknown_voice"));
    }
}
