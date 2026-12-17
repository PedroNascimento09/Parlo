use super::*;

pub fn resolve(engine: &str, voice: &str) -> Result<Choice<'static>, String> {
    switched_on(engine)?;
    resolve_in(registry::SYNTHESIS, engine, voice)
}

/// The sentence a switched off engine refuses with. It names the engine and the
/// switch, and it does not read the saved settings, so a person who turned the
/// engine on still knows what the message says.
pub(crate) fn off_sentence(engine: &str, flag: &str) -> String {
    format!(
        "the {engine} speech engine stays off until the switch is on: {flag}=1, or `parlo voice switch on {engine}`"
    )
}

pub(crate) fn switched_on(engine: &str) -> Result<(), String> {
    let Some(flag) = registry::flag_for(engine) else {
        return Ok(());
    };
    let Some(spec) = registry::engine(engine) else {
        return Ok(());
    };
    if !registry::enabled(spec) {
        return Err(off_sentence(engine, flag));
    }
    if !spec.commercial && !crate::licence::accepted(spec) {
        return Err(format!(
            "the {engine} speech engine is non commercial, so its licence has to be accepted first: run `parlo voice setup {engine} --accept-non-commercial`, or accept it in Parlo"
        ));
    }
    Ok(())
}

pub fn resolve_in<'a>(
    engines: &'a [SynthSpec],
    engine: &str,
    voice: &str,
) -> Result<Choice<'a>, String> {
    let Some(chosen) = engines.iter().find(|spec| spec.id == engine) else {
        return Err(format!(
            "there is no {engine} speech engine in this build; it offers {}",
            list(engines)
        ));
    };
    let offered = offered(chosen);
    let Some(model) = matching(chosen, voice) else {
        let elsewhere = engines
            .iter()
            .filter(|spec| spec.id != chosen.id)
            .find(|spec| matching(spec, voice).is_some());
        return Err(match elsewhere {
            Some(other) => format!(
                "{voice} is a {} voice, not a {engine} one; {engine} offers {offered}",
                other.id
            ),
            None => format!(
                "the {engine} speech engine has no voice named {voice}; it offers {offered}"
            ),
        });
    };
    let file = match model.source {
        Source::Voice(file) | Source::Preset(file, _) => file,
        Source::Builtin => model.id,
        _ => return Err(format!("{} is not a voice model", model.id)),
    };
    Ok(Choice {
        engine: chosen,
        model,
        file,
    })
}

/// The engine that builds a voice from words and can run here: one whose
/// weights are on disk first, then the first switched on engine, so a build
/// with two of them installed never sends the words to the one that cannot read.
pub fn design_engine() -> Option<&'static crate::registry::SynthSpec> {
    let mut switched_on = crate::registry::SYNTHESIS.iter().filter(|engine| {
        engine.design
            && crate::registry::enabled(engine)
            && (engine.commercial || crate::licence::accepted(engine))
    });
    let first = switched_on.clone().next();
    switched_on
        .find(|engine| {
            engine
                .voices
                .iter()
                .copied()
                .filter_map(crate::registry::model)
                .any(|model| model_path(model).is_file())
        })
        .or(first)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Blocked {
    Licence,
    Off,
    Weights,
}

fn gate_sentence(name: &str, blocked: Blocked) -> String {
    match blocked {
        Blocked::Licence => format!(
            "{name} builds these voices and is installed, but its licence is not accepted yet: accept it in Models, Licences, and every voice it builds reads again"
        ),
        Blocked::Off => format!(
            "{name} builds these voices and is installed, but it is switched off: turn it on in Models, Voice"
        ),
        Blocked::Weights => format!(
            "{name} builds a voice from words and its weights are not installed: download it in Models"
        ),
    }
}

/// Why no engine can build a voice from words right now, in a sentence a
/// person can act on. `None` when one of them can, so a caller never hides a
/// voice behind a reason it does not say.
pub fn design_blocked() -> Option<String> {
    let mut blocked: Vec<(&'static crate::registry::SynthSpec, Blocked, bool)> = Vec::new();
    for spec in crate::registry::SYNTHESIS.iter().filter(|spec| spec.design) {
        let installed = spec
            .voices
            .iter()
            .copied()
            .filter_map(crate::registry::model)
            .any(|model| model_path(model).is_file());
        let reason = if !crate::registry::enabled(spec) {
            Blocked::Off
        } else if !spec.commercial && !crate::licence::accepted(spec) {
            Blocked::Licence
        } else if !installed {
            Blocked::Weights
        } else {
            return None;
        };
        blocked.push((spec, reason, installed));
    }
    let chosen = blocked
        .iter()
        .find(|(_, reason, installed)| *installed && *reason != Blocked::Weights)
        .or_else(|| blocked.first())?;
    Some(gate_sentence(chosen.0.name, chosen.1))
}

/// The reading order: quality and effort first, licence never. A licence
/// only gates use -- an engine whose terms were accepted is offered like any
/// other, and one whose terms were not is skipped here and named by the
/// gate that refuses it. Only engines that read on their own belong here;
/// a cloning engine needs a reference recording, so it is reached through
/// a saved profile, a designed voice or an acted emotion, never bare.
/// The fallbacks stay last: a fast plain voice beats a slow expressive one
/// that cannot load on this machine, which is why piper sits behind kokoro.
pub(crate) const PREFERENCE: &[&str] = &[
    "phonon",
    "supertonic",
    "zonos3",
    "qwen3",
    "kokoro",
    "chatterbox",
    "moss-v15",
    "melotts",
    "dia",
    "csm",
    "kitten",
    "outetts",
    "mbrola",
    "pocket",
    "sherpa",
    "piper",
];

pub fn best_for_language(language: &str) -> Option<Choice<'static>> {
    let code = language.trim().split('-').next().unwrap_or("");
    if code.is_empty() {
        return None;
    }
    let status = crate::models::status();
    for engine in preference(code) {
        let Some(spec) = registry::engine(engine) else {
            continue;
        };
        if !registry::enabled(spec) {
            continue;
        }
        if !spec.commercial && !crate::licence::accepted(spec) {
            continue;
        }
        let Ok(choice) = for_language_in(registry::SYNTHESIS, spec.id, code) else {
            continue;
        };
        let installed = status
            .iter()
            .any(|model| model.id == choice.model.id && model.installed);
        // A built in voice is the build itself: there is no file on disk to
        // find. It still needs the package that runs it, and the adapter says
        // so when that package is missing rather than speaking silently.
        let resident = matches!(choice.model.source, Source::Builtin) || path(&choice).is_file();
        if installed && resident {
            return Some(choice);
        }
    }
    None
}

pub(crate) const EUROPEAN_PORTUGUESE_FIRST: &[&str] = &[
    "zonos3",
    "qwen3",
    "supertonic",
    "moss-v15",
    "piper",
    "pocket",
    "sherpa",
    "kokoro",
    "mbrola",
];

pub(crate) fn preference(language: &str) -> &'static [&'static str] {
    if language == "pt" {
        return EUROPEAN_PORTUGUESE_FIRST;
    }
    PREFERENCE
}

pub fn for_language(engine: &str, language: &str) -> Result<Choice<'static>, String> {
    switched_on(engine)?;
    for_language_in(registry::SYNTHESIS, engine, language)
}

pub fn for_language_in<'a>(
    engines: &'a [SynthSpec],
    engine: &str,
    language: &str,
) -> Result<Choice<'a>, String> {
    let Some(chosen) = engines.iter().find(|spec| spec.id == engine) else {
        return Err(format!(
            "there is no {engine} speech engine in this build; it offers {}",
            list(engines)
        ));
    };
    let candidates: Vec<&'static ModelSpec> = chosen
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .filter(|spec| spec.languages.contains(&language))
        .filter(|spec| spec.capabilities.contains(&"speak"))
        .collect();
    let speaks = |spec: &&ModelSpec| spec.capabilities.contains(&"speak");
    let native = |spec: &&ModelSpec| spec.languages.len() == 1;
    let model = candidates
        .iter()
        .find(|spec| speaks(spec) && native(spec))
        .or_else(|| candidates.iter().find(|spec| speaks(spec)))
        .or_else(|| candidates.iter().find(|spec| native(spec)))
        .or_else(|| candidates.first());
    let Some(model) = model else {
        return Err(format!(
            "the {engine} speech engine has no voice that reads {language}; it reads {}",
            chosen.languages().join(", ")
        ));
    };
    let file = match model.source {
        Source::Voice(file) | Source::Preset(file, _) => file,
        Source::Builtin => model.id,
        _ => return Err(format!("{} is not a voice model", model.id)),
    };
    Ok(Choice {
        engine: chosen,
        model,
        file,
    })
}

#[cfg(test)]
mod tests {
    use super::{gate_sentence, Blocked};

    #[test]
    fn english_prefers_the_fast_phonon_engine_first() {
        let order = super::preference("en");
        assert_eq!(order.first(), Some(&"phonon"));
        assert_eq!(order[1], "supertonic");
        assert_eq!(order[2], "zonos3");
        assert_eq!(order.last(), Some(&"piper"));
        for language in ["es", "fr", "de", "it"] {
            let order = super::preference(language);
            assert_eq!(order.first(), Some(&"phonon"), "{language}");
            assert_eq!(order[1], "supertonic", "{language}");
        }
    }

    #[test]
    fn every_gate_says_what_to_do_about_it() {
        let licence = gate_sentence("OmniVoice", Blocked::Licence);
        assert!(licence.contains("OmniVoice"), "{licence}");
        assert!(licence.contains("licence is not accepted"), "{licence}");
        assert!(licence.contains("Models"), "{licence}");
        let off = gate_sentence("OmniVoice", Blocked::Off);
        assert!(off.contains("switched off"), "{off}");
        assert!(off.contains("Models"), "{off}");
        let weights = gate_sentence("VoxCPM2", Blocked::Weights);
        assert!(weights.contains("weights are not installed"), "{weights}");
    }
}
