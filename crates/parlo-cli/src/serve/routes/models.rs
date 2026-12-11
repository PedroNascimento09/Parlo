// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, respond_json};
use super::super::{json_string, Flow, Session};
use crate::models;
use crate::serve::http::Stream;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    session: &Session,
) -> Option<Result<Flow, String>> {
    if method == "GET" && path == "/v1/models" {
        let data: Vec<serde_json::Value> = models::status()
            .iter()
            .map(|model| {
                let spec = crate::registry::model(model.id);
                serde_json::json!({
                    "id": model.id,
                    "object": "model",
                    "owned_by": "parlo",
                    "kind": model.kind,
                    "feature": model.feature,
                    "installed": model.installed,
                    "licence": spec.map(|spec| spec.licence).unwrap_or_default(),
                    "languages": spec.map(|spec| spec.languages).unwrap_or(&[]),
                    "devices": spec.map(|spec| spec.devices).unwrap_or(&[]),
                    "bytes": spec.map(|spec| spec.bytes).unwrap_or(0),
                    "capabilities": spec.map(|spec| spec.capabilities).unwrap_or(&[]),
                    "non_commercial": crate::registry::non_commercial(model.id),
                    "default": spec.map(|spec| spec.default).unwrap_or(false),
                })
            })
            .collect();
        let body = serde_json::json!({ "object": "list", "data": data }).to_string();
        return Some(respond_json(stream, "200 OK", &body).map(|()| Flow::Serve));
    }

    if method == "GET" && path == "/engines" {
        // Which engines are up right now, what they declared and what is
        // missing, so a client can show residency instead of guessing.
        let mut engines = Vec::new();
        for spec in crate::registry::SYNTHESIS {
            let status = crate::synth::status_of(spec);
            engines.push(serde_json::json!({
                "id": spec.id,
                "name": spec.name,
                "speed": match spec.speed {
                    crate::registry::Speed::Native => "native",
                    crate::registry::Speed::Stretched => "stretched",
                    crate::registry::Speed::Unsupported => "unsupported",
                },
                "emotion": spec.emotion,
                "resident": status.running,
                "declared": status.declared,
                "installed": status.installed,
                "detail": status.detail,
            }));
        }
        let payload = serde_json::json!({ "engines": engines });
        return Some(respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve));
    }
    if method == "GET" && path == "/models/space" {
        let installed = models::status();
        let mut families: std::collections::BTreeMap<&str, (u64, u64, usize)> =
            std::collections::BTreeMap::new();
        for model in &installed {
            let entry = families.entry(model.feature).or_insert((0, 0, 0));
            entry.0 += model.bytes;
            entry.2 += 1;
            if model.installed {
                entry.1 += model.bytes;
            }
        }
        let rows: Vec<serde_json::Value> = families
            .into_iter()
            .map(|(feature, (bytes, used, count))| {
                serde_json::json!({
                    "feature": feature,
                    "models": count,
                    "bytes": bytes,
                    "installed_bytes": used,
                })
            })
            .collect();
        let body = serde_json::json!({
            "free_bytes": models::free_space(),
            "installed_bytes": installed.iter().filter(|model| model.installed).map(|model| model.bytes).sum::<u64>(),
            "folder": models::models_root().display().to_string(),
            "families": rows,
        })
        .to_string();
        return Some(respond_json(stream, "200 OK", &body).map(|()| Flow::Serve));
    }

    if method == "GET" && path == "/models/packs" {
        let chosen = session.chosen();
        let payload = serde_json::json!({
            "packs": models::packs::list(),
            "from": chosen.from,
            "to": chosen.to,
        });
        return Some(respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve));
    }
    if method == "GET" && path == "/models" {
        let lifecycle = session.lifecycle_snapshot();
        let chosen = crate::config::load().translation;
        let body = models::as_json(&models::status(), &lifecycle, session.is_working(), &chosen);
        let mut document: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        document["recommendations"] = crate::recommend::as_json();
        let body = document.to_string();
        return Some(respond_json(stream, "200 OK", &body).map(|()| Flow::Serve));
    }

    if method == "POST" && path == "/models" {
        return Some(install(
            stream,
            headers,
            token,
            || models::ready(&models::status()),
            "{\"error\":\"models are already installed\"}",
            &[],
        ));
    }

    if method == "POST" && path == "/models/dictation" {
        return Some(install(
            stream,
            headers,
            token,
            || models::dictation_ready(&models::status()),
            "{\"error\":\"dictation is already installed\"}",
            models::DICTATION_UNITS,
        ));
    }

    None
}

#[derive(serde::Deserialize)]
struct Policy {
    id: String,
    #[serde(default)]
    minutes: Option<u32>,
}

pub(crate) fn route_actions(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    if !matches!(
        (method, path),
        (
            "POST",
            "/models/rest"
                | "/models/download"
                | "/models/quick-start"
                | "/models/relocate"
                | "/models/cancel"
                | "/models/policy"
        )
    ) && !(method == "POST"
        && [
            "/models/download/",
            "/models/mode/",
            "/models/packs/",
            "/models/rollback/",
            "/models/remove/",
            "/models/load/",
            "/models/unload/",
            "/models/use/",
        ]
        .iter()
        .any(|prefix| path.starts_with(prefix)))
    {
        return None;
    }
    Some(handle_action(
        method, path, stream, headers, token, body, session,
    ))
}

fn handle_action(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if method == "POST" && path.starts_with("/models/packs/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = path.trim_start_matches("/models/packs/");
        let Some(pack) = models::packs::find(id) else {
            let known: Vec<&str> = models::packs::PACKS.iter().map(|pack| pack.id).collect();
            return respond_json(
                stream,
                "404 Not Found",
                &error_json(&format!(
                    "there is no pack called {id}; the packs are {}",
                    known.join(", ")
                )),
            )
            .map(|()| Flow::Serve);
        };
        let skip: Vec<String> = serde_json::from_slice::<serde_json::Value>(body)
            .ok()
            .and_then(|value| value.get("skip").cloned())
            .and_then(|value| serde_json::from_value(value).ok())
            .unwrap_or_default();
        let missing = models::packs::absent(pack, &models::status(), &skip);
        if missing.is_empty() {
            return respond_json(
                stream,
                "409 Conflict",
                &error_json("every model in this pack is installed or left out"),
            )
            .map(|()| Flow::Serve);
        }
        if let Some(gate) = gated_engine(&missing) {
            return respond_json(stream, "403 Forbidden", &licence_json(&gate))
                .map(|()| Flow::Serve);
        }
        if let Err(error) = models::install(&missing) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve);
        }
        let body = serde_json::json!({ "started": true, "installing": missing });
        return respond_json(stream, "202 Accepted", &body.to_string()).map(|()| Flow::Serve);
    }
    if method == "POST" && path.starts_with("/models/mode/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", &error_json("wrong token"))
                .map(|()| Flow::Serve);
        }
        let id = &path["/models/mode/".len()..];
        let Some(pack) = models::packs::find(id) else {
            let known: Vec<&str> = models::packs::PACKS.iter().map(|pack| pack.id).collect();
            return respond_json(
                stream,
                "404 Not Found",
                &error_json(&format!(
                    "there is no mode called {id}; the modes are {}",
                    known.join(", ")
                )),
            )
            .map(|()| Flow::Serve);
        };
        if session.is_working() {
            return respond_json(
                stream,
                "409 Conflict",
                &error_json("a task is running; change the mode when it finishes"),
            )
            .map(|()| Flow::Serve);
        }
        let skip: Vec<String> = serde_json::from_slice::<serde_json::Value>(body)
            .ok()
            .and_then(|value| value.get("skip").cloned())
            .and_then(|value| serde_json::from_value(value).ok())
            .unwrap_or_default();
        let kept: Vec<&'static str> = models::packs::models(pack)
            .into_iter()
            .filter(|unit| !skip.iter().any(|left| left == unit))
            .collect();
        let status = models::status();
        let missing: Vec<&str> = kept
            .iter()
            .copied()
            .filter(|id| {
                !status
                    .iter()
                    .any(|model| model.id == *id && model.installed)
            })
            .collect();
        if !missing.is_empty() {
            let names: Vec<&str> = missing
                .iter()
                .map(|id| {
                    status
                        .iter()
                        .find(|model| model.id == *id)
                        .map(|model| model.name.as_str())
                        .unwrap_or(*id)
                })
                .collect();
            return respond_json(
                stream,
                "409 Conflict",
                &serde_json::json!({
                    "error": format!(
                        "{} needs these models first: {}.",
                        pack.name,
                        names.join(", ")
                    ),
                    "missing": missing,
                })
                .to_string(),
            )
            .map(|()| Flow::Serve);
        }
        return match activate_mode(session, pack, &kept) {
            Ok(answer) => respond_json(stream, "200 OK", &answer.to_string()).map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "409 Conflict", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path == "/models/rest" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        if let Err(error) = models::install(&models::remaining_units()) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve);
        }
        return respond_json(stream, "202 Accepted", "{\"started\":true}").map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/models/quick-start" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        if models::dictation_ready(&models::status()) {
            return respond_json(
                stream,
                "409 Conflict",
                "{\"error\":\"dictation is already installed\"}",
            )
            .map(|()| Flow::Serve);
        }
        std::thread::spawn(|| {
            let _ = models::quick_start(|_, _| {}, || false);
        });
        return respond_json(stream, "202 Accepted", "{\"started\":true}").map(|()| Flow::Serve);
    }

    if method == "POST" && path.starts_with("/models/download/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = &path["/models/download/".len()..];
        if crate::registry::model(id).is_none() {
            return respond_json(stream, "404 Not Found", "{\"error\":\"unknown model\"}")
                .map(|()| Flow::Serve);
        }
        if let Some(gate) = gated_engine(&[id]) {
            return respond_json(stream, "403 Forbidden", &licence_json(&gate))
                .map(|()| Flow::Serve);
        }
        if let Err(error) = models::install(&[id]) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve);
        }
        return respond_json(stream, "202 Accepted", "{\"started\":true}").map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/models/download" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve);
            }
        };
        let units: Vec<String> = request
            .get("units")
            .and_then(|value| value.as_array())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        if units.is_empty() {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"choose at least one model\"}",
            )
            .map(|()| Flow::Serve);
        }
        if let Some(unknown) = units
            .iter()
            .find(|unit| crate::registry::model(unit).is_none())
        {
            return respond_json(
                stream,
                "404 Not Found",
                &format!("{{\"error\":\"unknown model {}\"}}", json_string(unknown)),
            )
            .map(|()| Flow::Serve);
        }
        let chosen: Vec<&str> = units.iter().map(String::as_str).collect();
        if let Some(gate) = gated_engine(&chosen) {
            return respond_json(stream, "403 Forbidden", &licence_json(&gate))
                .map(|()| Flow::Serve);
        }
        if let Err(error) = models::install(&chosen) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve);
        }
        return respond_json(stream, "202 Accepted", "{\"started\":true}").map(|()| Flow::Serve);
    }

    handle_action_rest(method, path, stream, headers, token, body, session)
}

fn handle_action_rest(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if method == "POST" && path == "/models/relocate" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":{\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
        let target = request["path"].as_str().unwrap_or_default();
        if !request["confirm"].as_bool().unwrap_or(false) {
            return match models::relocate_plan(target) {
                Ok((needed, adopt)) => {
                    let size = models::describe_bytes(needed);
                    let message = if adopt {
                        format!(
                            "{size} are already in that folder. Press again to use them and remove the old copy."
                        )
                    } else {
                        format!(
                            "{size} will be copied to that folder. Nothing is deleted until the copy matches."
                        )
                    };
                    respond_json(
                        stream,
                        "200 OK",
                        &serde_json::json!({ "needed": needed, "adopt": adopt, "message": message })
                            .to_string(),
                    )
                    .map(|()| Flow::Serve)
                }
                Err(error) => respond_json(stream, "400 Bad Request", &error_json(&error))
                    .map(|()| Flow::Serve),
            };
        }
        return match models::relocate(target) {
            Ok(message) => respond_json(
                stream,
                "200 OK",
                &serde_json::json!({ "message": message }).to_string(),
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path.starts_with("/models/rollback/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", &error_json("wrong token"))
                .map(|()| Flow::Serve);
        }
        let id = &path["/models/rollback/".len()..];
        return match models::rollback(id) {
            Ok(message) => respond_json(
                stream,
                "200 OK",
                &serde_json::json!({ "message": message }).to_string(),
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    handle_action_tail(method, path, stream, headers, token, body, session)
}

fn handle_action_tail(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if method == "POST" && path == "/models/cancel" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        return match models::cancel() {
            Ok(()) => respond_json(
                stream,
                "200 OK",
                "{\"cancelled\":true,\"message\":\"Stopped. What already arrived stays on this machine.\"}",
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "409 Conflict", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path.starts_with("/models/remove/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = &path["/models/remove/".len()..];
        return match models::remove(id) {
            Ok(message) => respond_json(
                stream,
                "200 OK",
                &format!(
                    "{{\"removed\":true,\"message\":\"{}\"}}",
                    json_string(&message)
                ),
            )
            .map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "409 Conflict",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path.starts_with("/models/use/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = &path["/models/use/".len()..];
        let Some(spec) = crate::registry::model(id).filter(|spec| spec.kind == "translation")
        else {
            return respond_json(
                stream,
                "404 Not Found",
                "{\"error\":\"unknown translator\"}",
            )
            .map(|()| Flow::Serve);
        };
        let mut stored = crate::config::load();
        stored.translation = spec.id.to_string();
        if let Err(error) = crate::config::save(&stored) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve);
        }
        return respond_json(
            stream,
            "200 OK",
            &format!(
                "{{\"model\":\"{}\",\"state\":\"in use\"}}",
                json_string(spec.id)
            ),
        )
        .map(|()| Flow::Serve);
    }

    if method == "POST"
        && (path.starts_with("/models/load/") || path.starts_with("/models/unload/"))
    {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let loading = path.starts_with("/models/load/");
        let id = if loading {
            &path["/models/load/".len()..]
        } else {
            &path["/models/unload/".len()..]
        };
        let Some(unit) = models::unit_of(id) else {
            return respond_json(stream, "404 Not Found", "{\"error\":\"unknown model\"}")
                .map(|()| Flow::Serve);
        };
        if session.is_working() {
            return respond_json(
                stream,
                "409 Conflict",
                "{\"error\":\"a task is running; change this when it finishes\"}",
            )
            .map(|()| Flow::Serve);
        }
        let outcome = if loading {
            session.load_unit(unit)
        } else {
            session.unload_unit(unit)
        };
        return match outcome {
            Ok(()) => {
                let state = if loading { "loaded" } else { "unloaded" };
                let message = if loading {
                    "Loaded. It stays in memory until it sits idle too long or you unload it."
                } else {
                    "Freed from memory. The files stay on disk."
                };
                respond_json(
                    stream,
                    "200 OK",
                    &format!(
                        "{{\"model\":\"{}\",\"state\":\"{state}\",\"message\":\"{message}\"}}",
                        json_string(id)
                    ),
                )
                .map(|()| Flow::Serve)
            }
            Err(error) => respond_json(
                stream,
                "409 Conflict",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/models/policy" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: Policy = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
                )
                .map(|()| Flow::Serve)
            }
        };
        return match models::set_policy(&request.id, request.minutes) {
            Ok(message) => respond_json(
                stream,
                "200 OK",
                &format!("{{\"message\":\"{}\"}}", json_string(&message)),
            )
            .map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "409 Conflict",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve),
        };
    }

    respond_json(stream, "404 Not Found", &error_json("unknown model route")).map(|()| Flow::Serve)
}

fn activate_mode(
    session: &Session,
    pack: &models::packs::Pack,
    kept: &[&'static str],
) -> Result<serde_json::Value, String> {
    let mut units: Vec<&'static str> = Vec::new();
    let mut recogniser: Option<&'static str> = None;
    let mut translator: Option<&'static str> = None;
    for id in kept {
        let Some(spec) = crate::registry::model(id) else {
            continue;
        };
        match spec.kind {
            "voice" => {}
            "translation" => translator = Some(spec.id),
            _ => {
                let Some(unit) = spec.unit else {
                    continue;
                };
                if spec.kind == "recogniser" && crate::config::check_stt(unit).is_ok() {
                    recogniser = Some(unit);
                }
                if !units.contains(&unit) {
                    units.push(unit);
                }
            }
        }
    }
    if let Some(unit) = recogniser {
        let chosen = session.chosen();
        if chosen.stt != unit {
            let engine = chosen.engine.clone();
            let from = chosen.from.clone();
            let to = chosen.to.clone();
            let write = chosen.write.clone();
            drop(chosen);
            session.switch(engine, unit.to_string(), from, to, write)?;
        }
    }
    let mut stored = crate::config::load();
    let mut changed = false;
    if let Some(id) = translator {
        if stored.translation != id {
            stored.translation = id.to_string();
            changed = true;
        }
    }
    if let Some(unit) = recogniser {
        if stored.stt != unit {
            stored.stt = unit.to_string();
            changed = true;
        }
    }
    if stored.mode != pack.id {
        stored.mode = pack.id.to_string();
        changed = true;
    }
    if changed {
        crate::config::save(&stored)?;
    }
    let mut loaded: Vec<String> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    for unit in &units {
        match session.load_unit(unit) {
            Ok(()) => loaded.push(unit.to_string()),
            Err(error) => failed.push(format!("{unit}: {error}")),
        }
    }
    let released = session.release_unless(&units);
    let mut voice = pack.voice.unwrap_or_default();
    if !kept
        .iter()
        .any(|id| crate::registry::engine_of(id).is_some_and(|spec| spec.id == voice))
    {
        voice = "";
    }
    let mut engines = Vec::new();
    if !voice.is_empty() {
        match crate::voices::select(voice) {
            Ok(_) => engines = crate::synth::release_except(voice),
            Err(error) => failed.push(format!("{voice}: {error}")),
        }
    }
    Ok(serde_json::json!({
        "mode": pack.id,
        "name": pack.name,
        "voice": voice,
        "recogniser": recogniser,
        "translation": translator,
        "loaded": loaded,
        "released": released,
        "engines": engines,
        "failed": failed,
    }))
}

fn install(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    installed: impl FnOnce() -> bool,
    conflict: &str,
    units: &[&str],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    if installed() {
        return respond_json(stream, "409 Conflict", conflict).map(|()| Flow::Serve);
    }
    if let Err(error) = models::install(units) {
        return respond_json(
            stream,
            "500 Internal Server Error",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve);
    }
    respond_json(stream, "202 Accepted", "{\"started\":true}").map(|()| Flow::Serve)
}

struct Gate {
    id: &'static str,
    name: &'static str,
    licence: String,
}

fn gated_engine(units: &[&str]) -> Option<Gate> {
    units.iter().find_map(|unit| {
        if let Some(engine) = crate::registry::engine_of(unit) {
            return (!engine.commercial && !crate::licence::accepted(engine)).then(|| Gate {
                id: engine.id,
                name: engine.name,
                licence: crate::licence::licence_text(engine),
            });
        }
        let spec = crate::registry::model(unit)?;
        (!crate::licence::accepted_model(unit)).then(|| Gate {
            id: spec.id,
            name: spec.name,
            licence: spec.licence.to_string(),
        })
    })
}

fn licence_json(gate: &Gate) -> String {
    serde_json::json!({
        "error": format!(
            "{} is non commercial; accept its licence before the download",
            gate.name
        ),
        "licence_required": true,
        "engine": gate.id,
        "name": gate.name,
        "licence": gate.licence,
    })
    .to_string()
}
