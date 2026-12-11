// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::models;
use parlo_core::AudioFormat;

impl Session {
    /// Warms the pipeline unless a unit is already in memory, so a window that
    /// comes back from a pause pays for one check instead of a load.
    pub(crate) fn warm(&self) {
        let loaded = {
            let mut pipeline = self.pipeline();
            pipeline
                .lifecycle()
                .unwrap_or_default()
                .iter()
                .any(|unit| unit.loaded)
        };
        if loaded {
            return;
        }
        self.do_warm();
    }

    pub(crate) fn warm_speech(&self) {
        if !crate::synth::resident_report().is_empty() {
            return;
        }
        self.do_warm_speech();
    }

    pub(crate) fn do_warm_speech(&self) {
        let language = self.chosen().to.clone();
        warm_speech_for(&language);
    }

    /// Renders and stores the preview clip of every installed voice, so the
    /// library's play button answers from disk instead of running the model.
    /// Voices are grouped by their speech engine and warmed in parallel, so
    /// several engines synthesise at once instead of queueing behind one.
    pub(crate) fn warm_voice_previews(&self) {
        use std::collections::HashMap;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let voices = crate::voices::catalogue()["voices"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let total = voices.len();
        let mut groups: HashMap<&'static str, Vec<serde_json::Value>> = HashMap::new();
        for voice in voices {
            let id = match voice.get("id").and_then(|value| value.as_str()) {
                Some(id) => id,
                None => continue,
            };
            let engine = crate::voice::engine_for(id).or_else(crate::voice::default_engine);
            let Some(engine) = engine else {
                continue;
            };
            groups.entry(engine.id).or_default().push(voice);
        }
        let done = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for (_, group) in groups {
                scope.spawn(|| {
                    for voice in group {
                        let Some(id) = voice.get("id").and_then(|value| value.as_str()) else {
                            continue;
                        };
                        let language = voice
                            .get("language")
                            .and_then(|value| value.as_str())
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        if crate::voices::read_preview(id, &language).is_some() {
                            done.fetch_add(1, Ordering::Relaxed);
                            continue;
                        }
                        let sentence = crate::voices::preview_sentence(&language);
                        match self.speak_with_voice_reading(id, sentence, None, None) {
                            Ok((pcm16, rate)) => {
                                match crate::serve::routes::voice_api::encode_wav(&pcm16, rate) {
                                    Ok(wav) => {
                                        let _ = crate::voices::write_preview(id, &language, &wav);
                                        done.fetch_add(1, Ordering::Relaxed);
                                        println!("  warm       preview ready for {id}");
                                    }
                                    Err(error) => {
                                        println!("  warm       preview skipped for {id}: {error}")
                                    }
                                }
                            }
                            Err(error) => {
                                println!("  warm       preview skipped for {id}: {error}")
                            }
                        }
                    }
                });
            }
        });
        println!(
            "  warm       {} of {total} voice previews are on disk",
            done.load(Ordering::Relaxed)
        );
    }

    pub(crate) fn do_warm(&self) {
        let stt = self.chosen().stt.clone();
        let format = match AudioFormat::mono(16_000) {
            Ok(format) => format,
            Err(error) => {
                println!("  warm       {stt} stays cold: {error}");
                return;
            }
        };
        let silence = parlo_core::wav::write_pcm16(&parlo_core::Wav {
            format,
            samples: vec![0.0; 48_000],
        });
        match self.dictate(&silence) {
            Ok(_) => println!(
                "  warm       {stt} answered a silent clip, so the first sentence starts at once"
            ),
            Err(error) => println!("  warm       {stt} stays cold: {error}"),
        }
        match self.clean_text("Parlo", None) {
            Ok(_) => println!("  warm       the cleanup stage is ready"),
            Err(error) => println!("  warm       the cleanup stage stays cold: {error}"),
        }
    }

    pub(crate) fn lifecycle_snapshot(&self) -> models::Lifecycle {
        let manage = crate::config::load().manage_memory;
        if self.is_working() {
            let cached = self.known.lock().map(|known| known.clone()).unwrap_or(None);
            return models::Lifecycle {
                manage,
                units: cached.unwrap_or_default(),
            };
        }
        let units = self.pipeline().lifecycle().unwrap_or_default();
        if let Ok(mut known) = self.known.lock() {
            *known = Some(units.clone());
        }
        models::Lifecycle { manage, units }
    }

    pub(crate) fn load_unit(&self, unit: &str) -> Result<(), String> {
        self.pipeline()
            .load_unit(unit)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn unload_unit(&self, unit: &str) -> Result<(), String> {
        self.pipeline()
            .unload_unit(unit)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn release_unless(&self, keep: &[&str]) -> Vec<String> {
        let Ok(mut pipeline) = self.pipeline.try_lock() else {
            return Vec::new();
        };
        let units = pipeline.lifecycle().unwrap_or_default();
        let mut released = Vec::new();
        for unit in units.iter().filter(|unit| unit.loaded) {
            if keep.contains(&unit.unit.as_str()) {
                continue;
            }
            if pipeline.unload_unit(&unit.unit).is_ok() {
                released.push(unit.unit.clone());
            }
        }
        released
    }

    /// Lets go of every loaded unit unused for `limit`. A pipeline busy with a
    /// load or a sentence is left alone: a sweep during one would stop it
    /// halfway, and its units read as fresh anyway.
    pub(crate) fn release_idle(&self, limit: std::time::Duration) -> Vec<String> {
        let Ok(mut pipeline) = self.pipeline.try_lock() else {
            return Vec::new();
        };
        let units = pipeline.lifecycle().unwrap_or_default();
        let silence = crate::serve::power::idle_seconds();
        let mut released = Vec::new();
        for unit in crate::serve::power::plan(&units, limit, silence) {
            if pipeline.unload_unit(&unit).is_ok() {
                released.push(unit);
            }
        }
        released
    }
}
