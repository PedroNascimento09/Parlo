// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

const FLAGS: &[(&str, &str)] = &[
    ("chatterbox", "PARLO_TTS_EXPRESSIVE"),
    ("xtts", "PARLO_TTS_MULTILINGUAL"),
    ("voxcpm", "PARLO_TTS_DESIGN"),
    ("cosyvoice", "PARLO_TTS_DESIGN"),
    ("qwen3", "PARLO_TTS_QWEN"),
    ("omnivoice", "PARLO_TTS_OMNIVOICE"),
    ("parlo-v1", "PARLO_TTS_PARLO_V1"),
    ("fish", "PARLO_TTS_FISH"),
    ("indextts", "PARLO_TTS_INDEXTTS"),
    ("outetts", "PARLO_TTS_OUTETTS"),
    ("mbrola", "PARLO_TTS_MBROLA"),
    ("moss", "PARLO_TTS_MOSS"),
    ("gpt-sovits", "PARLO_TTS_GPT_SOVITS"),
    ("dots", "PARLO_TTS_DOTS"),
    ("ming", "PARLO_TTS_MING"),
    ("confucius", "PARLO_TTS_CONFUCIUS"),
];

pub fn flag_for(engine: &str) -> Option<&'static str> {
    FLAGS
        .iter()
        .find(|(id, _)| *id == engine)
        .map(|(_, flag)| *flag)
}

pub fn switched_on(value: Option<&str>) -> bool {
    match value {
        Some(setting) => !setting.is_empty() && setting != "0",
        None => false,
    }
}

pub fn tier(engine: &SynthSpec) -> &'static str {
    if engine.emotion {
        "expressive"
    } else if engine.cloning() {
        "clone"
    } else {
        "read"
    }
}

pub fn enabled(engine: &SynthSpec) -> bool {
    match flag_for(engine.id) {
        Some(flag) => {
            switched_on(std::env::var(flag).ok().as_deref()) || crate::licence::switch_on(engine.id)
        }
        None => true,
    }
}

impl SynthSpec {
    pub fn cloning(&self) -> bool {
        self.voices
            .iter()
            .filter_map(|id| model(id))
            .any(|spec| spec.capabilities.contains(&"clone"))
    }
}

pub fn model(id: &str) -> Option<&'static ModelSpec> {
    MODELS.iter().find(|spec| spec.id == id)
}

pub fn carrier(unit: &str) -> Option<&'static str> {
    match model(unit).map(|spec| spec.source) {
        Some(Source::Preset(file, _)) => MODELS
            .iter()
            .find(|spec| matches!(spec.source, Source::Voice(other) if other == file))
            .map(|spec| spec.id),
        _ => None,
    }
}

pub fn engine_of(voice: &str) -> Option<&'static SynthSpec> {
    SYNTHESIS
        .iter()
        .find(|engine| engine.voices.contains(&voice))
}

pub fn engine(id: &str) -> Option<&'static SynthSpec> {
    SYNTHESIS.iter().find(|engine| engine.id == id)
}

impl SynthSpec {
    pub fn languages(&self) -> Vec<&'static str> {
        let mut languages: Vec<&'static str> = self
            .voices
            .iter()
            .filter_map(|id| model(id))
            .flat_map(|spec| spec.languages.iter().copied())
            .collect();
        languages.sort_unstable();
        languages.dedup();
        languages
    }
}

pub fn remaining_units() -> Vec<&'static str> {
    MODELS
        .iter()
        .filter(|spec| matches!(spec.source, Source::Voice(_) | Source::Speaker(_)))
        .filter(|spec| !non_commercial(spec.id))
        .map(|spec| spec.id)
        .collect()
}

/// A model carries non commercial terms either through the engine that owns it,
/// or, with no engine of its own, through the licence written on the model.
pub fn non_commercial(id: &str) -> bool {
    engine_of(id).is_some_and(|engine| !engine.commercial)
        || (engine_of(id).is_none()
            && model(id).is_some_and(|spec| {
                let licence = spec.licence.to_lowercase();
                licence.contains("non commercial")
                    || licence.contains("non-commercial")
                    || licence.contains("research licence")
            }))
}
