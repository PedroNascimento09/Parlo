// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

use crate::registry;

pub fn design(name: &str, language: &str, words: &Words) -> Result<Preset, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("a preset needs a name between 1 and 40 characters".to_string());
    }
    let language = language.trim().to_ascii_lowercase().replace('_', "-");
    let (engine, voice) = catalogue_voice(&language)?;
    let instruction = words.instruction(&language);
    Ok(Preset {
        name: name.to_string(),
        language,
        engine: engine.to_string(),
        voice: voice.to_string(),
        speed: words.speed(),
        instruction,
        words: words.clone(),
    })
}

pub fn note(preset: &Preset) -> String {
    note_with(preset, crate::voice::design_engine())
}

pub fn note_with(preset: &Preset, engine: Option<&registry::SynthSpec>) -> String {
    let render = match engine {
        Some(engine) => format!(
            "{} ({}) designs the voice from those words, {}",
            engine.name,
            engine.id,
            if engine.commercial {
                "commercial use ok"
            } else {
                "non commercial"
            }
        ),
        None => format!(
            "No engine here designs a voice until PARLO_TTS_DESIGN=1 turns on voxcpm (VoxCPM2) and cosyvoice (CosyVoice-2 Instruct), both Apache-2.0, or PARLO_TTS_OMNIVOICE=1 turns on omnivoice; until then the preset reads with {} {} at {:.2} speed",
            preset.engine, preset.voice, preset.speed
        ),
    };
    format!(
        "The words it sends are \"{}\" {}",
        preset.instruction, render
    )
}

/// A preset can carry words of its own instead of the four axes, which is what
/// the reference calls a free description.
pub fn set_instruction(preset: &mut Preset, text: &str) -> Result<(), String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("an instruction cannot be empty".to_string());
    }
    if text.chars().count() > MAX_INSTRUCTION {
        return Err(format!(
            "the instruction is longer than {MAX_INSTRUCTION} characters, which is more than a voice needs"
        ));
    }
    preset.instruction = text.to_string();
    Ok(())
}

pub(crate) fn installed(model: &registry::ModelSpec) -> bool {
    match model.source {
        registry::Source::Voice(file) => crate::config::data_root()
            .join("models")
            .join(file)
            .is_file(),
        _ => false,
    }
}

pub(crate) fn base(language: &str) -> &str {
    language.split('-').next().unwrap_or("")
}

/// The engine and voice a language reads with when nothing is designed:
/// the fallback the design page offers and a preset falls back to.
pub fn catalogue_voice(language: &str) -> Result<(&'static str, &'static str), String> {
    let code = base(language);
    let mut read: Vec<&'static str> = Vec::new();
    let mut stood_in: Option<(&'static str, &'static str)> = None;
    for engine in registry::SYNTHESIS {
        if registry::flag_for(engine.id).is_some() && !registry::enabled(engine) {
            continue;
        }
        for id in engine.voices {
            let Some(model) = registry::MODELS.iter().find(|model| model.id == *id) else {
                continue;
            };
            for tag in model.languages {
                if !read.contains(tag) {
                    read.push(tag);
                }
            }
            if model.languages.contains(&code) {
                // A voice whose weights are already here reads now; one that
                // would have to be downloaded first is only the stand in.
                if installed(model) {
                    return Ok((engine.id, id));
                }
                if stood_in.is_none() {
                    stood_in = Some((engine.id, id));
                }
            }
        }
    }
    if let Some(choice) = stood_in {
        return Ok(choice);
    }
    read.sort_unstable();
    Err(format!(
        "no voice in this build reads {language}; it reads {}",
        read.join(", ")
    ))
}
