// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, respond_json, Stream};
use super::super::{inventory, VERSION};
use super::super::{record, tokens, Flow};
use crate::activity;

pub(crate) struct Context {
    pub port: u16,
    pub uptime: u64,
}

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    context: &Context,
) -> Option<Result<Flow, String>> {
    if path.starts_with("/api/") {
        return Some(handle(method, path, stream, headers, token, body, context));
    }
    None
}

fn handle(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    context: &Context,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", &error_json("wrong token"))
            .map(|()| Flow::Serve);
    }

    match (method, path) {
        ("GET", "/api/endpoints") => {
            let value = endpoints();
            respond_json(stream, "200 OK", &value.to_string()).map(|()| Flow::Serve)
        }
        ("GET", "/api/tokens") => {
            let items: Vec<serde_json::Value> =
                tokens::list().iter().map(tokens::Token::value).collect();
            let body = serde_json::json!({ "items": items, "count": items.len() });
            respond_json(stream, "200 OK", &body.to_string()).map(|()| Flow::Serve)
        }
        ("POST", "/api/tokens") => {
            let label = label_of(body);
            match tokens::create(&label) {
                Ok((token, secret)) => {
                    let body = serde_json::json!({ "item": token.value(), "secret": secret });
                    respond_json(stream, "201 Created", &body.to_string()).map(|()| Flow::Serve)
                }
                Err(error) => respond_json(stream, "400 Bad Request", &error_json(&error))
                    .map(|()| Flow::Serve),
            }
        }
        ("POST", "/api/tokens/revoke") => {
            let Some(id) = id_of(body) else {
                return respond_json(stream, "400 Bad Request", &error_json("no token id"))
                    .map(|()| Flow::Serve);
            };
            match tokens::revoke(&id) {
                Ok(token) => {
                    let body = serde_json::json!({ "revoked": true, "item": token.value() });
                    respond_json(stream, "200 OK", &body.to_string()).map(|()| Flow::Serve)
                }
                Err(error) => {
                    let status = if error.starts_with("no token") {
                        "404 Not Found"
                    } else {
                        "409 Conflict"
                    };
                    respond_json(stream, status, &error_json(&error)).map(|()| Flow::Serve)
                }
            }
        }
        ("GET", "/api/requests") => {
            let entries = record::entries(context.port);
            let mut by_status = std::collections::BTreeMap::new();
            for entry in &entries {
                let bucket = format!("{}xx", entry.status / 100);
                *by_status.entry(bucket).or_insert(0_usize) += 1;
            }
            let items: Vec<serde_json::Value> = entries.iter().map(record::Entry::value).collect();
            let body = serde_json::json!({
                "items": items,
                "count": items.len(),
                "limit": record::LIMIT,
                "by_status": by_status,
            });
            respond_json(stream, "200 OK", &body.to_string()).map(|()| Flow::Serve)
        }
        ("POST", "/api/requests/clear") => {
            record::clear(context.port);
            respond_json(stream, "200 OK", "{\"cleared\":true}").map(|()| Flow::Serve)
        }
        ("GET", "/api/diagnostics") => {
            let models = crate::models::status();
            let installed = models.iter().filter(|model| model.installed).count();
            let jobs = crate::jobs::manager().list();
            let mut states = std::collections::BTreeMap::new();
            for job in &jobs {
                *states.entry(job.state.as_str()).or_insert(0_usize) += 1;
            }
            let body = serde_json::json!({
                "version": VERSION,
                "port": context.port,
                "uptime_seconds": context.uptime,
                "data_dir": crate::config::data_root().display().to_string(),
                "routes": inventory::ROUTES.len(),
                "tokens": tokens::count(),
                "requests": record::count(context.port),
                "sessions_log": parlo_core::sessions::Log::default_log().recent(activity::LIMIT).len(),
                "history": crate::history::recent(5000).len(),
                "models": { "installed": installed, "total": models.len() },
                "jobs": { "total": jobs.len(), "states": states },
            });
            respond_json(stream, "200 OK", &body.to_string()).map(|()| Flow::Serve)
        }
        ("POST", "/api/ping") => {
            let body = serde_json::json!({
                "pong": true,
                "version": VERSION,
                "at": std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|elapsed| elapsed.as_millis() as u64)
                    .unwrap_or_default(),
            });
            respond_json(stream, "200 OK", &body.to_string()).map(|()| Flow::Serve)
        }
        _ => respond_json(
            stream,
            "405 Method Not Allowed",
            &error_json("that api route has no such method"),
        )
        .map(|()| Flow::Serve),
    }
}

fn endpoints() -> serde_json::Value {
    let mut groups = std::collections::BTreeMap::new();
    let mut guarded = 0_usize;
    let items: Vec<serde_json::Value> = inventory::ROUTES
        .iter()
        .map(|(method, path, auth)| {
            if *auth {
                guarded += 1;
            }
            let group = path
                .trim_start_matches('/')
                .split(['/', '?'])
                .next()
                .unwrap_or("")
                .to_string();
            *groups.entry(group.clone()).or_insert(0_usize) += 1;
            serde_json::json!({
                "method": method,
                "path": path,
                "auth": *auth,
                "group": if group.is_empty() { "pages".to_string() } else { group },
                "summary": inventory::summary(path),
            })
        })
        .collect();
    serde_json::json!({
        "items": items,
        "count": items.len(),
        "auth": guarded,
        "open": items.len() - guarded,
        "groups": groups,
    })
}

fn label_of(body: &[u8]) -> String {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("label")
                .and_then(|label| label.as_str())
                .map(str::to_string)
        })
        .unwrap_or_default()
}

fn id_of(body: &[u8]) -> Option<String> {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("id")
                .and_then(|id| id.as_str())
                .map(str::to_string)
        })
}
