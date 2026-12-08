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

mod pocket;
pub(crate) use pocket::*;
mod narrate;
pub(crate) use narrate::*;
mod provenance;
pub(crate) use provenance::*;
mod audio;
pub(crate) use audio::*;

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
