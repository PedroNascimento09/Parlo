// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, respond_json, Stream};
use super::super::{json_string, respond_audio, Flow};
use crate::voices;

#[derive(serde::Deserialize)]
struct Engine {
    id: String,
}

#[derive(serde::Deserialize)]
struct Licence {
    id: String,
    accept: bool,
}

#[derive(serde::Deserialize)]
struct Preset {
    name: String,
    voice: String,
    #[serde(default)]
    speed: Option<f32>,
    #[serde(default)]
    instruction: String,
    #[serde(default)]
    language: String,
}

#[derive(serde::Deserialize)]
struct Target {
    id: String,
}

#[derive(serde::Deserialize)]
struct Say {
    text: String,
    #[serde(default)]
    engine: Option<String>,
    #[serde(default)]
    voice: Option<String>,
    #[serde(default)]
    speed: Option<f32>,
    #[serde(default)]
    accept_noncommercial: bool,
}

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Option<Result<Flow, String>> {
    if path.starts_with("/voices/") {
        return Some(handle(method, path, stream, headers, token, body));
    }
    None
}

fn read<T: serde::de::DeserializeOwned>(body: &[u8]) -> Result<T, String> {
    serde_json::from_slice(body).map_err(|error| format!("the request is not valid JSON: {error}"))
}

fn bad(stream: &mut dyn Stream, status: &str, message: &str) -> Result<Flow, String> {
    respond_json(stream, status, &error_json(message)).map(|()| Flow::Serve)
}

fn ok(stream: &mut dyn Stream, value: &serde_json::Value) -> Result<Flow, String> {
    respond_json(stream, "200 OK", &value.to_string()).map(|()| Flow::Serve)
}

fn handle(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return bad(stream, "401 Unauthorized", "wrong token");
    }

    match (method, path) {
        ("GET", "/voices/engines") => ok(stream, &voices::engines()),
        ("POST", "/voices/engines/select") => match read::<Engine>(body) {
            Ok(engine) => match crate::registry::engine(engine.id.trim()) {
                None => bad(
                    stream,
                    "404 Not Found",
                    &format!("this build has no {} speech engine", engine.id),
                ),
                Some(spec) if !crate::licence::accepted(spec) => respond_json(
                    stream,
                    "403 Forbidden",
                    &serde_json::json!({
                        "error": format!(
                            "{} asks for its licence to be accepted before it reads: {}",
                            spec.name,
                            crate::licence::licence_text(spec)
                        ),
                        "licence_required": true,
                        "engine": spec.id,
                        "name": spec.name,
                        "licence": crate::licence::licence_text(spec),
                    })
                    .to_string(),
                )
                .map(|()| Flow::Serve),
                Some(_) => match voices::select(&engine.id) {
                    Ok(spec) => ok(
                        stream,
                        &serde_json::json!({ "selected": spec.id, "name": spec.name }),
                    ),
                    Err(error) => bad(stream, "404 Not Found", &error),
                },
            },
            Err(error) => bad(stream, "400 Bad Request", &error),
        },
        ("POST", "/voices/engines/licence") => match read::<Licence>(body) {
            Ok(request) if request.accept => match voices::accept_licence(&request.id) {
                Ok(value) => ok(stream, &value),
                Err(error) => bad(stream, "404 Not Found", &error),
            },
            Ok(request) => ok(
                stream,
                &serde_json::json!({ "accepted": false, "cancelled": true, "engine": request.id }),
            ),
            Err(error) => bad(stream, "400 Bad Request", &error),
        },
        ("GET", "/voices/catalogue") => ok(stream, &voices::catalogue()),
        ("GET", "/voices/presets") => {
            let list: Vec<serde_json::Value> =
                voices::presets().iter().map(|p| p.value()).collect();
            ok(stream, &serde_json::json!({ "presets": list }))
        }
        ("POST", "/voices/presets") => match read::<Preset>(body) {
            Ok(request) => {
                let speed = request.speed.unwrap_or(1.0);
                match voices::create_preset(
                    &request.name,
                    &request.voice,
                    speed,
                    &request.instruction,
                    &request.language,
                ) {
                    Ok(preset) => respond_json(stream, "201 Created", &preset.value().to_string())
                        .map(|()| Flow::Serve),
                    Err(error) => bad(stream, "400 Bad Request", &error),
                }
            }
            Err(error) => bad(stream, "400 Bad Request", &error),
        },
        ("POST", "/voices/presets/delete") => match read::<Target>(body) {
            Ok(target) => match voices::remove_preset(&target.id) {
                Ok(true) => ok(stream, &serde_json::json!({ "removed": target.id })),
                Ok(false) => bad(
                    stream,
                    "404 Not Found",
                    &format!("there is no preset named {}", target.id),
                ),
                Err(error) => bad(stream, "500 Internal Server Error", &error),
            },
            Err(error) => bad(stream, "400 Bad Request", &error),
        },
        ("POST", "/voices/say") => match read::<Say>(body) {
            Ok(request) => {
                let reader =
                    crate::licence::reader(request.voice.as_deref(), request.engine.as_deref());
                if let Some(refusal) = reader
                    .and_then(|spec| crate::licence::demand(spec, request.accept_noncommercial))
                {
                    return respond_json(stream, "403 Forbidden", &refusal.to_string())
                        .map(|()| Flow::Serve);
                }
                let speed = request.speed.filter(|speed| (0.5..=2.0).contains(speed));
                match voices::say(
                    request.engine.as_deref(),
                    request.voice.as_deref(),
                    &request.text,
                    speed,
                ) {
                    Ok(rendered) => ok(
                        stream,
                        &serde_json::json!({
                            "spoken": rendered.entry.value(),
                            "path": rendered.entry.path().display().to_string(),
                            "bytes": rendered.audio.len(),
                        }),
                    ),
                    Err(error)
                        if error.contains("there is no text to read")
                            || error.contains("longer than") =>
                    {
                        bad(stream, "400 Bad Request", &error)
                    }
                    Err(error) => bad(stream, "502 Bad Gateway", &error),
                }
            }
            Err(error) => bad(stream, "400 Bad Request", &error),
        },
        ("GET", "/voices/history") => {
            let entries: Vec<serde_json::Value> =
                voices::history().iter().rev().map(|e| e.value()).collect();
            ok(stream, &serde_json::json!({ "entries": entries }))
        }
        ("POST", "/voices/history/clear") => match voices::clear_history() {
            Ok(cleared) => ok(stream, &serde_json::json!({ "cleared": cleared })),
            Err(error) => bad(stream, "500 Internal Server Error", &error),
        },
        ("GET", _) if path.starts_with("/voices/audio/") && path.ends_with("/peaks") => {
            let id = path
                .trim_start_matches("/voices/audio/")
                .trim_end_matches("/peaks")
                .trim_end_matches('/');
            match voices::peaks_of(id, 120) {
                Some(peaks) => ok(stream, &serde_json::json!({ "peaks": peaks })),
                None => bad(
                    stream,
                    "404 Not Found",
                    &format!("no readable wave is kept under {}", json_string(id)),
                ),
            }
        }
        ("GET", _) if path.starts_with("/voices/audio/") => {
            let id = &path["/voices/audio/".len()..];
            match voices::audio_of(id) {
                Some(audio) => respond_audio(stream, &audio, "").map(|()| Flow::Serve),
                None => bad(
                    stream,
                    "404 Not Found",
                    &format!("no synthesis is kept under {}", json_string(id)),
                ),
            }
        }
        _ => bad(
            stream,
            "404 Not Found",
            &format!("there is no voices route at {method} {path}"),
        ),
    }
}
