// SPDX-License-Identifier: AGPL-3.0-only
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, RwLock};

use parlo_core::{AudioFormat, Pipeline, PipelineConfig};

use super::json_string;

type PartSink<'a> = &'a mut dyn FnMut(&[u8], u32) -> Result<(), String>;

pub(crate) fn scale_volume(pcm: &mut [u8], decibels: f32) {
    let gain = 10.0_f32.powf(decibels / 20.0);
    for pair in pcm.chunks_exact_mut(2) {
        let sample = i16::from_le_bytes([pair[0], pair[1]]);
        let scaled = (sample as f32 * gain).clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        pair.copy_from_slice(&scaled.to_le_bytes());
    }
}

pub(crate) struct Chosen {
    pub(super) engine: String,
    pub(super) stt: String,
    pub(super) from: String,
    pub(super) to: String,
    pub(super) write: String,
    pub(super) shortcut: String,
    pub(super) hands_free: String,
    pub(super) captions: String,
    pub(super) command: String,
    pub(super) meeting: String,
    pub(super) copy_shortcut: String,
    pub(super) translate_shortcut: String,
    pub(super) undo: String,
}

#[derive(Clone)]
pub(super) struct Target {
    pub(super) window: usize,
    pub(super) app: String,
}

pub(crate) struct Session {
    pub(super) pipeline: Mutex<Pipeline>,
    pub(super) settings: RwLock<Chosen>,
    pub(super) target: Mutex<Option<Target>>,
    pub(super) live_text: Mutex<Option<String>>,
    pub(super) busy: AtomicBool,
    pub(super) known: Mutex<Option<Vec<parlo_core::UnitState>>>,
    pub(super) ready: AtomicBool,
}

pub(crate) struct Working<'a>(&'a AtomicBool);

impl Drop for Working<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

pub(super) const SECURE_FIELD: &str =
    "The field in front is a password field, so Parlo will not write in it. Click a text field and try again.";

pub(super) fn rooms() -> &'static Mutex<std::collections::HashMap<String, crate::speakers::Room>> {
    static ROOMS: std::sync::OnceLock<
        Mutex<std::collections::HashMap<String, crate::speakers::Room>>,
    > = std::sync::OnceLock::new();
    ROOMS.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

pub(super) fn build(from: &str, to: &str, engine: &str, stt: &str) -> Result<Pipeline, String> {
    crate::config::check_pair(from, to)?;
    crate::inference::configure(stt)?;
    std::env::set_var("PARLO_CASCADE_SOURCE", from);
    std::env::set_var("PARLO_CASCADE_TARGET", to);
    let format = AudioFormat::mono(16_000).map_err(|error| error.to_string())?;
    Pipeline::new(
        PipelineConfig::new(format, format),
        crate::build_engine(engine)?,
    )
    .map_err(|error| error.to_string())
}

pub(super) fn warm_speech_for(language: &str) {
    let Some(choice) = crate::voice::best_for_language(language) else {
        println!("  warm       no speech voice is installed for {language}, so the first sentence loads one");
        return;
    };
    match crate::synth::speak_paced(choice.engine.id, "Parlo.", choice.model.id, None, None) {
        Ok(_) => println!(
            "  warm       {} reads {language} through {}, so the first sentence starts at once",
            choice.engine.id, choice.model.id
        ),
        Err(error) => println!("  warm       {} stays cold: {error}", choice.engine.id),
    }
}

pub(super) fn spoken_text(text: &str, language: &str) -> String {
    let text = crate::pronounce_store::apply(text);
    let answer = crate::textnorm::normalise(&text, language);
    match answer {
        Ok(answer) => answer.text,
        Err(_) => text,
    }
}

mod lifecycle;
mod read_cache;
pub(crate) use read_cache::shared as read_cache;
mod speech;
pub(crate) use speech::{resample, trim_edges};
mod state;
mod stream;
mod target;
mod text;
mod warm;

#[cfg(test)]
mod tests;
