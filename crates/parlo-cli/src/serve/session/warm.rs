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
