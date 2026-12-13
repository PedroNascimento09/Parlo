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

    /// Loads the engine an acted read will use, in the background, so the first
    /// read does not pay for the model. It returns at once, never blocks the
    /// page, and never loads an engine the licence or the disk does not allow:
    /// `tone_engine` is the only chooser, and it keeps both gates.
    pub(crate) fn warm_tone(
        &self,
        voice: Option<&str>,
        language: Option<&str>,
    ) -> Option<&'static str> {
        let spoken = match language {
            Some(language) if !language.trim().is_empty() => language.to_string(),
            _ => self.chosen().to.clone(),
        };
        let voice = voice.filter(|voice| !voice.trim().is_empty())?;
        let profile = crate::voice::profile_named(voice).ok().flatten();
        let sample = profile
            .as_ref()
            .and_then(|profile| {
                parlo_core::voice::Store::new(crate::config::data_root().join("voices"))
                    .sample(&profile.id)
                    .ok()
            })
            .or_else(|| crate::voices::read_reference(voice))?;
        let named = match &profile {
            Some(profile) => crate::clone::voice_id(&profile.id),
            None => voice.to_string(),
        };
        let engine = crate::voice::tone_engine(&spoken).or_else(|| match &profile {
            Some(profile) => crate::voice::cloner(&profile.language)
                .ok()
                .map(|cloner| cloner.engine),
            None => crate::voice::engine_for(&named).or_else(crate::voice::default_engine),
        })?;
        self.start_tone_warm(engine, &named, &spoken, sample);
        Some(engine.name)
    }

    fn start_tone_warm(
        &self,
        engine: &'static crate::registry::SynthSpec,
        voice: &str,
        language: &str,
        sample: Vec<u8>,
    ) {
        let reference = match crate::voices::keep_reference(voice, &sample) {
            Ok(path) => path,
            Err(error) => {
                println!(
                    "  warm       {engine_name} stays cold: {error}",
                    engine_name = engine.name
                );
                return;
            }
        };
        let voice = voice.to_string();
        let language = language.to_string();
        let id = engine.id;
        let name = engine.name;
        std::thread::spawn(move || {
            match crate::synth::warm_toned(id, &voice, &reference, &language) {
                Ok(()) => println!(
                    "  warm       {name} is loaded, so the first acted read starts at once"
                ),
                Err(error) => println!("  warm       {name} stays cold: {error}"),
            }
        });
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
