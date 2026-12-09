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

/// The voices the design engine builds from tags, listed only once its weights
/// are on disk: a row the engine cannot read is not a voice, it is a promise.
/// These are the only voices Parlo offers. The older engine voices stay on disk
/// as the internal fallback and never appear in a list a person can choose from.
pub fn catalogue() -> Value {
    let engine = active();
    let design = crate::voice::design_engine();
    let ready = weights_on_disk();
    let voice_model = crate::registry::engine("omnivoice").filter(|spec| spec.design);
    let voices: Vec<Value> = if voice_model.is_some() {
        crate::design::all()
            .iter()
            .map(|voice| {
                json!({
                    "id": voice.id,
                    "name": voice.name,
                    "character": voice.character,
                    "tags": voice.tags,
                    "engine": voice_model.map(|spec| spec.id).unwrap_or("omnivoice"),
                    "tier": voice_model.map(crate::registry::tier).unwrap_or("read"),
                    "gender": voice.gender,
                    "age": voice.age,
                    "pitch": voice.pitch,
                    "accent": voice.accent,
                    "dialect": voice.dialect,
                    "whisper": voice.whisper,
                    "languages": [voice.language],
                    "licence": voice_model.map(|spec| spec.licence).unwrap_or("CC-BY-NC-4.0"),
                    "installed": ready,
                })
            })
            .collect()
    } else {
        Vec::new()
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
        "voices": voices,
        "best": {},
        "presets": presets().iter().map(Preset::value).collect::<Vec<_>>(),
        "notice": if ready {
            "Parlo builds each of these from words with one voice model. A row speaks any language you give it."
        } else {
            "The voice model is not installed yet, so Parlo reads with the last voice on disk."
        },
    })
}

fn weights_on_disk() -> bool {
    crate::voice::design_engine().is_some_and(|engine| {
        engine
            .voices
            .iter()
            .copied()
            .filter_map(crate::registry::model)
            .any(|model| crate::voice::model_path(model).is_file())
    })
}
