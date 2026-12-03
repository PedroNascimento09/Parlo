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
    pub reference: Option<PathBuf>,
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
    let summary = match inspect(&part, &rendered) {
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

fn inspect(path: &Path, rendered: &Rendered) -> Result<Summary, String> {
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
    check_audio(&wave, rate).map(|(seconds, peak, speech)| Summary {
        seconds,
        rate,
        peak,
        speech,
        voice: rendered.voice.clone(),
        timing: rendered.timing,
    })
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
    "cloning was skipped: the voice cloning weights are gated on huggingface.co/kyutai/pocket-tts and were not accepted, so this run used a catalogue voice"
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
        seen: RefCell<Option<Request>>,
    }

    impl Fake {
        fn new(samples: Vec<f32>) -> Self {
            Fake {
                samples,
                rate: 24_000,
                fail: None,
                seen: RefCell::new(None),
            }
        }
    }

    impl Engine for Fake {
        fn name(&self) -> &'static str {
            "Fake"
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
            reference: None,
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

    #[test]
    fn a_reply_that_is_not_json_is_not_mistaken_for_one() {
        assert!(reply_of(b"hello\nnot json\n").is_none());
        let reply = reply_of(b"noise\n{\"voice\": \"alba\", \"rate\": 24000}\n").unwrap();
        assert_eq!(reply.rate, Some(24_000));
        let refused = reply_of(b"{\"error\": \"unknown_voice\"}\n").unwrap();
        assert_eq!(refused.error.as_deref(), Some("unknown_voice"));
    }
}
