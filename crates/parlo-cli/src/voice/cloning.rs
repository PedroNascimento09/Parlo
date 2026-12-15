use super::*;

pub struct Cloner<'a> {
    pub engine: &'a SynthSpec,
    pub model: &'static ModelSpec,
}

impl std::fmt::Debug for Cloner<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Cloner")
            .field("engine", &self.engine.id)
            .field("model", &self.model.id)
            .finish()
    }
}

pub fn cloner(language: &str) -> Result<Cloner<'static>, String> {
    cloner_in(registry::SYNTHESIS, language)
}

pub(crate) fn clone_quality(engine: &SynthSpec) -> u8 {
    match engine.id {
        "fish" => 1,
        "qwen3" => 2,
        "indextts" => 3,
        "moss" => 4,
        "chatterbox" => 5,
        "xtts" => 6,
        "outetts" => 7,
        "voxcpm" => 8,
        "cosyvoice" => 9,
        _ => 10,
    }
}

pub fn cloner_in<'a>(engines: &'a [SynthSpec], language: &str) -> Result<Cloner<'a>, String> {
    let code = language.trim().split('-').next().unwrap_or("");
    let mut ready: Vec<(&SynthSpec, &'static ModelSpec)> = Vec::new();
    let mut switched_off: Vec<String> = Vec::new();
    let mut read: Vec<&'static str> = Vec::new();
    for engine in engines {
        if !engine.cloning() {
            continue;
        }
        let mut matched: Option<&'static ModelSpec> = None;
        for id in engine.voices {
            let Some(spec) = registry::model(id) else {
                continue;
            };
            if !spec.capabilities.contains(&"clone") {
                continue;
            }
            for language in spec.languages {
                if !read.contains(language) {
                    read.push(language);
                }
            }
            if matched.is_none() && spec.languages.contains(&code) {
                matched = Some(spec);
            }
        }
        let Some(model) = matched else {
            continue;
        };
        if !engine.commercial && !crate::licence::accepted(engine) {
            switched_off.push(format!(
                "{} reads {code} but its non commercial licence was not accepted on this machine: run `parlo voice setup {} --accept-non-commercial`, or accept it in Parlo",
                engine.name, engine.id
            ));
            continue;
        }
        if let Some(flag) = registry::flag_for(engine.id) {
            if !registry::enabled(engine) {
                switched_off.push(format!(
                    "{} reads {code} but stays off until the switch is on ({flag}=1, or `parlo voice switch on {}`), because its weights are {}",
                    engine.name,
                    engine.id,
                    if engine.commercial {
                        "commercial"
                    } else {
                        "non commercial"
                    }
                ));
                continue;
            }
        }
        ready.push((engine, model));
    }
    // Design engines lead because they build the voice from words. Among the
    // cloners, Fish and Qwen3 read first, then the fast small ones. The
    // licence no longer ranks them: it only gates use above, so an accepted
    // non commercial engine is offered like any other, and an unaccepted one
    // is named in `switched_off` instead of silently passed over.
    // Design engines lead because they build the voice from words. Among the
    // cloners, Fish and Qwen3 read first, then the fast small ones. The
    // licence no longer ranks them: it only gates use above, so an accepted
    // non commercial engine is offered like any other, and an unaccepted one
    // is named in `switched_off` instead of silently passed over.
    ready.sort_by_key(|(engine, _)| (!engine.design, clone_quality(engine)));
    if let Some((engine, model)) = ready.first().copied() {
        return Ok(Cloner { engine, model });
    }
    if !switched_off.is_empty() {
        return Err(switched_off.join("; "));
    }
    read.sort_unstable();
    Err(format!(
        "no cloning engine in this build reads {language}; cloning reads {}",
        read.join(", ")
    ))
}

/// The saved profile a spoken voice name asks for: `clone-ana`, `ana` or the
/// name the profile was given, in any case. `None` means the name belongs to no
/// profile, so it keeps the meaning the registry gives it.
pub fn profile_named_in(
    base: &Path,
    voice: &str,
) -> Result<Option<parlo_core::voice::Profile>, String> {
    let asked = voice.trim().to_lowercase();
    if asked.is_empty() {
        return Ok(None);
    }
    let asked = asked
        .strip_prefix("clone-")
        .unwrap_or(asked.as_str())
        .to_string();
    let store = parlo_core::voice::Store::new(base.join("voices"));
    let profiles = store
        .list()
        .map_err(|error| format!("cannot read the voice profiles: {error}"))?;
    let found = profiles.into_iter().find(|profile| {
        profile.id.to_lowercase() == asked || profile.label.to_lowercase() == asked
    });
    match found {
        Some(profile) if !profile.usable() => Err(format!(
            "the profile {} was revoked, so it cannot read aloud; record its consent again",
            profile.label
        )),
        other => Ok(other),
    }
}

pub fn profile_named(voice: &str) -> Result<Option<parlo_core::voice::Profile>, String> {
    profile_named_in(&crate::config::data_root(), voice)
}

/// Whether a spoken voice name means anything here: a voice the registry offers,
/// under its id, the stem of its file or the name it is shown with, a voice the
/// design engine builds from its tags, or a saved profile.
pub fn known(voice: &str) -> bool {
    registry::SYNTHESIS
        .iter()
        .any(|engine| matching(engine, voice.trim()).is_some())
        || crate::design::by_id(voice.trim()).is_some()
        || profile_named(voice).ok().flatten().is_some()
}
