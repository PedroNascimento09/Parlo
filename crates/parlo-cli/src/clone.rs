// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::{Path, PathBuf};

use parlo_core::wav::{self, Wav};
use parlo_core::AudioFormat;

use crate::narration::{self, Rendered, Request, Timing};

pub struct Voice {
    pub engine: &'static str,
    pub engine_name: &'static str,
    pub commercial: bool,
    pub model: &'static str,
    pub voice: String,
    pub reference: PathBuf,
    pub language: String,
    pub speed: f32,
}

/// CPML asks that anyone who receives an output also receives the terms or
/// their address, so the wave carries this and the sidecar repeats it.
pub const CPML_NOTICE: &str = "CPML 1.0.0, non commercial, https://coqui.ai/cpml";

pub fn voice_id(id: &str) -> String {
    format!("clone-{}", id.trim().to_lowercase())
}

impl Voice {
    pub fn from_profile(
        profile: &crate::profiles::Profile,
        reference: &Path,
        cloner: &crate::voice::Cloner<'_>,
    ) -> Self {
        Voice {
            engine: cloner.engine.id,
            engine_name: cloner.engine.name,
            commercial: cloner.engine.commercial,
            model: cloner.model.id,
            voice: voice_id(&profile.id),
            reference: reference.to_path_buf(),
            language: profile.language.clone(),
            speed: 1.0,
        }
    }

    pub fn licence(&self) -> Option<&'static str> {
        if self.commercial {
            None
        } else {
            Some(CPML_NOTICE)
        }
    }

    pub fn note(&self) -> String {
        format!(
            "cloned from the reference of this profile through {} with {}; the weights are {}; nothing left this computer",
            self.engine_name,
            self.model,
            if self.commercial {
                "commercial"
            } else {
                "non commercial, so this output shares that limit"
            }
        )
    }
}

impl narration::Engine for Voice {
    fn name(&self) -> &'static str {
        self.engine_name
    }

    fn render(&self, request: &Request, out: &Path) -> Result<Rendered, String> {
        let started = std::time::Instant::now();
        let (pcm, rate) = match crate::synth::speak_cloned(
            self.engine,
            &request.text,
            &self.voice,
            self.speed,
            &self.reference,
            &self.language,
        ) {
            Ok(answer) => answer,
            Err(error) if error.contains("unknown_voice") => {
                return Err(format!(
                    "{error}; install the weights with `parlo voice setup {}{}`",
                    self.engine,
                    if self.commercial {
                        ""
                    } else {
                        " --accept-non-commercial"
                    }
                ))
            }
            Err(error) => return Err(error),
        };
        let samples: Vec<f32> = pcm
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / i16::MAX as f32)
            .collect();
        let format = AudioFormat::mono(rate).map_err(|error| {
            format!("the engine said {rate} Hz, which is no sample rate: {error}")
        })?;
        let wave = Wav { format, samples };
        fs::write(out, wav::write_pcm16(&wave))
            .map_err(|error| format!("cannot write {}: {error}", out.display()))?;
        Ok(Rendered {
            seconds: wave.samples.len() as f32 / rate as f32,
            rate,
            voice: self.voice.clone(),
            timing: Timing {
                load: 0.0,
                condition: started.elapsed().as_secs_f32(),
                generate: 0.0,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_becomes_one_cloned_voice_id() {
        assert_eq!(voice_id("Ana"), "clone-ana");
        assert_eq!(voice_id(" Ana "), "clone-ana");
    }

    #[test]
    fn the_note_names_the_engine_and_its_limit() {
        let profile = crate::profiles::Profile {
            id: "ana".to_string(),
            name: "Ana".to_string(),
            language: "en".to_string(),
            transcript: "a sentence".to_string(),
            licence: "recorded by me".to_string(),
            consent: "I agree".to_string(),
            reference: "reference.wav".to_string(),
            portrait: String::new(),
            seconds: 12.0,
            rate: 24_000,
            created_at: 1,
        };
        let engine = crate::registry::engine("chatterbox").expect("the chatterbox engine");
        let cloner = crate::voice::Cloner {
            engine,
            model: crate::registry::model("voice-chatterbox-en").expect("its voice"),
        };
        let voice = Voice::from_profile(&profile, Path::new("reference.wav"), &cloner);
        assert_eq!(voice.engine, "chatterbox");
        assert_eq!(voice.voice, "clone-ana");
        assert_eq!(voice.language, "en");
        assert!(voice.note().contains("Chatterbox"), "{}", voice.note());
        assert!(voice.note().contains("commercial"), "{}", voice.note());
        let engine = crate::registry::engine("xtts").expect("the xtts engine");
        let cloner = crate::voice::Cloner {
            engine,
            model: crate::registry::model("voice-xtts-multi").expect("its voice"),
        };
        let voice = Voice::from_profile(&profile, Path::new("reference.wav"), &cloner);
        assert!(!voice.commercial);
        assert!(voice.note().contains("non commercial"), "{}", voice.note());
    }
}
