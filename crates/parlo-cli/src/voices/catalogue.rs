use super::*;

const NOT_OFFERED: &[&str] = &["pocket"];

fn declared_languages() -> &'static Value {
    use std::sync::OnceLock;
    static DECLARED: OnceLock<Value> = OnceLock::new();
    DECLARED.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../engines/tts-omnivoice/languages.json"
        ))
        .unwrap_or_else(|_| json!([]))
    })
}

fn engine_ready(spec: &SynthSpec) -> bool {
    spec.voices
        .iter()
        .copied()
        .filter_map(crate::registry::model)
        .any(|model| crate::voice::model_path(model).is_file())
}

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
        return match crate::registry::model(id.trim())
            .filter(|_| crate::registry::non_commercial(id.trim()))
        {
            Some(model) => {
                let receipt = crate::licence::accept_model(model)?;
                Ok(json!({
                    "accepted": true,
                    "already": false,
                    "model": model.id,
                    "licence": model.licence,
                    "accepted_at": receipt.accepted_at,
                }))
            }
            None => Err(format!(
                "this build has no {id} speech engine; it offers {}",
                ids()
            )),
        };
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

pub fn catalogue() -> Value {
    let engine = active();
    let design = engine
        .filter(|spec| {
            spec.design
                && crate::registry::enabled(spec)
                && (spec.commercial || crate::licence::accepted(spec))
        })
        .or_else(crate::voice::design_engine);
    let ready = design.is_some_and(engine_ready);
    let declared = design
        .filter(|spec| spec.id == "omnivoice")
        .map(|_| declared_languages());
    let installed = crate::models::status();
    let on_disk = |id: &str| {
        installed
            .iter()
            .any(|model| model.id == id && model.installed)
            || crate::registry::model(id)
                .is_some_and(|model| crate::voice::model_path(model).is_file())
    };
    let stored = crate::config::load();
    let mode = crate::models::packs::find(&stored.mode);
    let mode_voice = mode
        .and_then(|pack| pack.voice)
        .and_then(crate::registry::engine);
    let mut voices = std::collections::HashSet::<String>::new();
    let mut rows = Vec::new();
    for spec in crate::registry::SYNTHESIS.iter().filter(|spec| {
        !spec.design
            && !NOT_OFFERED.contains(&spec.id)
            && crate::registry::enabled(spec)
            && (spec.commercial || crate::licence::accepted(spec))
    }) {
        for id in spec.voices {
            let Some(model) = crate::registry::model(id) else {
                continue;
            };
            if model.unit.is_none() || !on_disk(model.id) {
                continue;
            }
            if !voices.insert(model.id.to_string()) {
                continue;
            }
            let language = model.languages.first().copied().unwrap_or("").to_string();
            rows.push(json!({
                "id": model.id,
                "name": model.name,
                "character": "",
                "tags": "",
                "locale": locale_of(model),
                "engine": spec.id,
                "tier": crate::registry::tier(spec),
                "mode": mode_voice.is_some_and(|chosen| chosen.id == spec.id),
                "gender": "",
                "age": "",
                "pitch": "",
                "accent": "",
                "dialect": "",
                "whisper": false,
                "languages": model.languages,
                "language": language,
                "speak": model.capabilities.contains(&"speak"),
                "licence": model.licence,
                "installed": true,
            }));
        }
    }
    if ready {
        if let Some(spec) = design {
            for voice in crate::design::all() {
                if !voices.insert(voice.id.clone()) {
                    continue;
                };
                rows.push(json!({
                    "id": voice.id,
                    "name": voice.name,
                    "character": voice.character,
                    "tags": voice.tags,
                    "engine": spec.id,
                    "tier": crate::registry::tier(spec),
                    "mode": mode_voice.is_some_and(|chosen| chosen.id == spec.id),
                    "gender": voice.gender,
                    "age": voice.age,
                    "pitch": voice.pitch,
                    "accent": voice.accent,
                    "dialect": voice.dialect,
                    "whisper": voice.whisper,
                    "languages": spec.languages(),
                    "language": voice.language,
                    "any_language": spec.id == "omnivoice",
                    "licence": spec.licence,
                    "installed": true,
                }));
            }
        }
    }
    let blocked: Vec<Value> = crate::registry::SYNTHESIS
        .iter()
        .filter(|spec| !NOT_OFFERED.contains(&spec.id) && engine_ready(spec))
        .filter_map(|spec| {
            let reason = if !crate::registry::enabled(spec) {
                "off"
            } else if !spec.commercial && !crate::licence::accepted(spec) {
                "licence"
            } else {
                return None;
            };
            Some(json!({
                "id": spec.id,
                "name": spec.name,
                "reason": reason,
                "licence": crate::licence::licence_text(spec),
            }))
        })
        .collect();
    let speaks: std::collections::HashSet<&str> = rows
        .iter()
        .filter_map(|voice| voice["id"].as_str())
        .filter(|id| {
            crate::registry::model(id).is_some_and(|model| model.capabilities.contains(&"speak"))
        })
        .collect();
    let mut best = serde_json::Map::new();
    for voice in &rows {
        if !voice["id"].as_str().is_some_and(|id| speaks.contains(id)) {
            continue;
        }
        let Some(langs) = voice.get("languages").and_then(|l| l.as_array()) else {
            continue;
        };
        for lang in langs {
            let Some(code) = lang.as_str() else { continue };
            best.entry(code.to_string())
                .or_insert_with(|| voice["id"].clone());
        }
    }
    let notice = if rows.is_empty() {
        "No voice is installed yet. Choose a mode in Models and Parlo installs it."
    } else if ready {
        "Parlo builds each of these from words with one voice model. A row speaks any language you give it."
    } else {
        "Parlo reads with the voices installed on this computer."
    };
    json!({
        "engine": engine.map(|spec| json!({
            "id": spec.id,
            "name": spec.name,
            "licence": spec.licence,
            "design": spec.design,
        })),
        "design": design.map(|spec| json!({
            "id": spec.id,
            "name": spec.name,
            "licence": spec.licence,
            "commercial": spec.commercial,
        })),
        "mode": mode.map(|pack| json!({
            "id": pack.id,
            "name": pack.name,
            "voice": mode_voice.map(|spec| json!({
                "id": spec.id,
                "name": spec.name,
                "installed": engine_ready(spec),
                "accepted": crate::licence::accepted(spec),
                "switched_on": crate::licence::switch_on(spec.id),
            })),
        })),
        "blocked": blocked,
        "declared_languages": declared.cloned().unwrap_or_else(|| json!([])),
        "declared_engine": declared.map(|_| "omnivoice"),
        "voices": rows,
        "best": best,
        "presets": presets().iter().map(Preset::value).collect::<Vec<_>>(),
        "notice": notice,
    })
}

fn locale_of(model: &crate::registry::ModelSpec) -> String {
    match model.source {
        crate::registry::Source::Voice(file) => file
            .rsplit('/')
            .next()
            .and_then(|name| name.split('-').next())
            .map(|part| part.replace('_', "-"))
            .unwrap_or_default(),
        _ => String::new(),
    }
}
