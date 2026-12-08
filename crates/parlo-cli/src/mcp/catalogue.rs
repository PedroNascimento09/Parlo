use super::*;

pub(crate) fn list_models() -> String {
    let models: Vec<Value> = crate::models::status()
        .iter()
        .map(|model| {
            let spec = crate::registry::model(model.id);
            json!({
                "id": model.id,
                "name": model.name,
                "kind": model.kind,
                "feature": model.feature,
                "installed": model.installed,
                "installed_bytes": model.bytes,
                "download_bytes": spec.map(|spec| spec.bytes).unwrap_or(0),
                "licence": spec.map(|spec| spec.licence).unwrap_or(""),
                "languages": spec.map(|spec| spec.languages).unwrap_or(&[]),
                "devices": spec.map(|spec| spec.devices).unwrap_or(&[]),
                "capabilities": spec.map(|spec| spec.capabilities).unwrap_or(&[]),
                "default": spec.map(|spec| spec.default).unwrap_or(false),
            })
        })
        .collect();
    json!(models).to_string()
}

pub(crate) fn list_voices(arguments: &Value) -> String {
    let language = arguments
        .get("language")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let installed: std::collections::HashMap<&str, bool> = crate::models::status()
        .into_iter()
        .map(|model| (model.id, model.installed))
        .collect();
    let mut voices: Vec<Value> = Vec::new();
    for engine in crate::registry::SYNTHESIS {
        for id in engine.voices {
            let Some(spec) = crate::registry::model(id) else {
                continue;
            };
            if !language.is_empty()
                && !spec
                    .languages
                    .iter()
                    .any(|code| code.starts_with(&language))
            {
                continue;
            }
            voices.push(json!({
                "id": id,
                "name": spec.name,
                "engine": engine.id,
                "languages": spec.languages,
                "licence": spec.licence,
                "installed": installed.get(id).copied().unwrap_or(false),
                "preview": format!("/v1/voices/{id}/preview"),
            }));
        }
    }
    json!(voices).to_string()
}

pub(crate) fn list_engines() -> String {
    let engines: Vec<Value> = crate::registry::PIPELINES
        .iter()
        .map(|spec| {
            json!({
                "id": spec.id,
                "name": spec.name,
                "licence": spec.licence,
                "hardware": spec.hardware,
                "requires_gpu": spec.requires_gpu,
                "available": spec.available,
                "default": spec.default,
                "fidelity": spec.fidelity,
            })
        })
        .collect();
    json!(engines).to_string()
}

pub(crate) fn capabilities() -> String {
    json!({
        "name": "Parlo",
        "version": env!("CARGO_PKG_VERSION"),
        "api": "v1",
        "local": true,
        "transports": ["http", "websocket", "mcp-http", "mcp-stdio"],
        "authentication": "x-parlo-token or Authorization: Bearer",
        "capabilities": ["dictation", "translation", "meetings", "voices", "dubbing", "diarisation"],
        "privacy": "audio stays on this computer",
    })
    .to_string()
}

pub(crate) fn render_meeting(
    arguments: &Value,
    tool: &str,
    render: fn(&crate::meeting::Meeting) -> String,
) -> Result<String, String> {
    let id = arguments
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{tool} needs a meeting id"))?;
    let meeting = crate::meeting::load(id)?;
    Ok(render(&meeting))
}

pub(crate) fn transcript_json(meeting: &crate::meeting::Meeting) -> String {
    let segments: Vec<Value> = meeting
        .segments
        .iter()
        .map(|segment| {
            json!({
                "at_ms": segment.at_ms,
                "speaker": segment.speaker,
                "name": segment.name.as_ref().map(|name| name.name.as_str()),
                "text": segment.text,
            })
        })
        .collect();
    json!({
        "id": meeting.id,
        "title": meeting.title,
        "started_at": meeting.started_at,
        "segments": segments,
    })
    .to_string()
}

pub(crate) fn actions_json(meeting: &crate::meeting::Meeting) -> String {
    let actions: Vec<Value> = crate::actions::for_meeting(meeting)
        .iter()
        .map(|action| {
            json!({
                "at_ms": action.at_ms,
                "speaker": action.speaker,
                "owner": action.owner,
                "due": action.due,
                "text": action.text,
            })
        })
        .collect();
    json!(actions).to_string()
}

pub(crate) fn decisions_json(meeting: &crate::meeting::Meeting) -> String {
    let decisions: Vec<Value> = crate::decisions::for_meeting(meeting)
        .iter()
        .map(|decision| {
            json!({
                "at_ms": decision.at_ms,
                "speaker": decision.speaker,
                "text": decision.text,
                "supersedes": decision.supersedes,
            })
        })
        .collect();
    json!(decisions).to_string()
}
