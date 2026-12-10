// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::models;
use parlo_core::AudioFormat;

impl Session {
    pub(crate) fn warm(&self) {
        static WARM: std::sync::Once = std::sync::Once::new();
        WARM.call_once(|| self.do_warm());
    }

    pub(crate) fn warm_speech(&self) {
        static WARM: std::sync::Once = std::sync::Once::new();
        WARM.call_once(|| self.do_warm_speech());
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

    /// Lets go of every loaded unit unused for `limit`. The pipeline lock is
    /// held for the whole sweep, so a job that starts now waits for it and a
    /// unit it just used reads as idle for zero seconds.
    pub(crate) fn release_idle(&self, limit: std::time::Duration) -> Vec<String> {
        let mut pipeline = self.pipeline();
        let units = pipeline.lifecycle().unwrap_or_default();
        let mut released = Vec::new();
        for unit in crate::serve::power::plan(&units, limit) {
            if pipeline.unload_unit(&unit).is_ok() {
                released.push(unit);
            }
        }
        released
    }
}
