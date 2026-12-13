// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, respond_json};
use super::super::{json_string, Flow, Session};
use crate::models;
use crate::serve::http::Stream;

mod actions;
use actions::handle_action;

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
                "languages": spec.languages(),
                "tone": crate::voice::TONE_ENGINES.contains(&spec.id),
                "licence": spec.licence,
                "terms": spec.terms,
                "accepted": spec.commercial || crate::licence::accepted(spec),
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
        if let Some(spec) = crate::registry::engine(voice) {
            let on_disk = spec
                .voices
                .iter()
                .copied()
                .filter_map(crate::registry::model)
                .any(|model| crate::voice::model_path(model).is_file());
            if on_disk && crate::registry::flag_for(voice).is_some() {
                let _ = crate::licence::turn(voice, true);
            }
        }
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
