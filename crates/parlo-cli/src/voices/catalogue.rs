use super::*;

pub fn engines() -> Value {
    let chosen = active().map(|spec| spec.id);
    let rows: Vec<Value> = crate::registry::SYNTHESIS
        .iter()
        .map(|spec| {
            let status = crate::synth::status_of(spec);
            json!({
                "id": spec.id,
                "name": spec.name,
                "licence": spec.licence,
                "languages": spec.languages(),
                "voices": spec.voices,
                "commercial": spec.commercial,
                "accepted": crate::licence::accepted(spec),
                "licence_text": crate::licence::licence_text(spec),
                "switched_on": crate::licence::switch_on(spec.id),
                "cloning": crate::registry::flag_for(spec.id).is_some(),
                "design": spec.design,
                "running": status.running,
                "installed": status.installed,
                "detail": status.detail,
                "selected": chosen == Some(spec.id),
            })
        })
        .collect();
    json!({
        "engines": rows,
        "selected": chosen,
        "count": rows.len(),
    })
}

/// The receipt the app writes when a person accepts a non commercial engine.
/// Accepting also turns the engine on, because the switch is the thing the
/// licence gates and a second hidden step would leave it looking broken.
pub fn accept_licence(id: &str) -> Result<Value, String> {
    let Some(spec) = crate::registry::engine(id.trim()) else {
        return Err(format!(
            "this build has no {id} speech engine; it offers {}",
            ids()
        ));
    };
    if spec.commercial {
        return Ok(json!({
            "accepted": true,
            "already": true,
            "licence": spec.licence,
        }));
    }
    let receipt = crate::licence::accept(spec)?;
    if crate::registry::flag_for(spec.id).is_some() {
        crate::licence::turn(spec.id, true)?;
    }
    Ok(json!({
        "accepted": true,
        "already": false,
        "licence": spec.licence,
        "accepted_at": receipt.map(|receipt| receipt.accepted_at),
        "switched_on": crate::licence::switch_on(spec.id),
    }))
}

/// The voices the design engine builds from tags, listed only once its weights
/// are on disk: a row the engine cannot read is not a voice, it is a promise.
pub(crate) fn designed(engine: Option<&'static crate::registry::SynthSpec>) -> Vec<Value> {
    let Some(engine) = engine else {
        return Vec::new();
    };
    let installed = engine
        .voices
        .iter()
        .copied()
        .filter_map(crate::registry::model)
        .any(|model| crate::voice::model_path(model).is_file());
    if !installed {
        return Vec::new();
    }
    crate::design::gallery()
        .into_iter()
        .map(|voice| {
            json!({
                "id": voice.id,
                "name": voice.name,
                "tags": voice.tags,
                "engine": engine.id,
                "gender": voice.gender,
                "age": voice.age,
                "pitch": voice.pitch,
                "accent": voice.accent,
                "dialect": voice.dialect,
                "whisper": voice.whisper,
                "languages": [voice.language],
                "installed": true,
            })
        })
        .collect()
}

pub(crate) fn carries_the_pack(models: &[&crate::registry::ModelSpec]) -> Vec<&'static str> {
    models
        .iter()
        .filter(|model| {
            matches!(model.source, crate::registry::Source::Voice(_))
                && models.iter().any(|other| {
                    !std::ptr::eq(*other, **model)
                        && crate::voice::model_path(other) == crate::voice::model_path(model)
                })
        })
        .map(|model| model.id)
        .collect()
}

pub fn catalogue() -> Value {
    let engine = active();
    let ordered: Vec<&crate::registry::SynthSpec> = engine
        .into_iter()
        .chain(
            crate::registry::SYNTHESIS
                .iter()
                .filter(move |spec| Some(spec.id) != engine.map(|engine| engine.id)),
        )
        .filter(|spec| crate::registry::enabled(spec) && !spec.cloning())
        .collect();
    let mut voices: Vec<Value> = Vec::new();
    for spec in ordered {
        let models: Vec<&crate::registry::ModelSpec> = spec
            .voices
            .iter()
            .filter_map(|id| crate::registry::model(id))
            .collect();
        let carriers = carries_the_pack(&models);
        for model in models {
            if carriers.contains(&model.id) {
                continue;
            }
            let meta = crate::voice_meta::of(model.id, model);
            let mut voice = json!({
                "id": model.id,
                "name": model.name,
                "languages": model.languages,
                "licence": model.licence,
                "engine": spec.id,
                "tier": crate::registry::tier(spec),
                "size_mb": model.bytes / 1_000_000,
                // A built in voice is the build itself, so it is installed on
                // every machine the build runs on.
                "installed": matches!(model.source, crate::registry::Source::Builtin)
                    || crate::voice::model_path(model).is_file(),
            });
            if let Some(accent) = meta.accent {
                voice["accent"] = accent.into();
            }
            if let Some(gender) = meta.gender {
                voice["gender"] = gender.into();
            }
            if let Some(tone) = meta.tone {
                voice["tone"] = tone.into();
            }
            if let Some(variant) = meta.variant {
                voice["variant"] = variant.into();
            }
            voices.push(voice);
        }
    }
    let best: serde_json::Map<String, Value> = voices
        .iter()
        .filter_map(|voice| voice.get("languages")?.as_array())
        .flatten()
        .filter_map(|language| language.as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter_map(|language| {
            crate::voice::best_for_language(language)
                .map(|choice| (language.to_string(), json!(choice.model.id)))
        })
        .collect();
    let designs = designed(crate::voice::design_engine());
    json!({
        "engine": engine.map(|spec| json!({
            "id": spec.id,
            "name": spec.name,
            "licence": spec.licence,
            "design": spec.design,
        })),
        "voices": voices,
        "designs": designs,
        "best": best,
        "presets": presets().iter().map(Preset::value).collect::<Vec<_>>(),
    })
}
