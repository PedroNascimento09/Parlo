use super::*;

pub fn resolve(engine: &str, voice: &str) -> Result<Choice<'static>, String> {
    switched_on(engine)?;
    resolve_in(registry::SYNTHESIS, engine, voice)
}

pub(crate) fn switched_on(engine: &str) -> Result<(), String> {
    let Some(flag) = registry::flag_for(engine) else {
        return Ok(());
    };
    let Some(spec) = registry::engine(engine) else {
        return Ok(());
    };
    if !registry::enabled(spec) {
        return Err(format!(
            "the {engine} speech engine stays off until the switch is on: {flag}=1, or `parlo voice switch on {engine}`"
        ));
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

pub(crate) const PREFERENCE: &[&str] = &["kokoro", "pocket", "sherpa", "piper"];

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

pub(crate) const EUROPEAN_PORTUGUESE_FIRST: &[&str] = &["piper", "pocket", "sherpa", "kokoro"];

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
    let Some(model) = chosen
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .find(|spec| spec.languages.contains(&language))
    else {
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
