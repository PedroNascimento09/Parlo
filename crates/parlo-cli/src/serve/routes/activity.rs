// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, respond_json, Stream};
use super::super::{json_string, Flow};
use crate::activity;

#[derive(serde::Deserialize)]
struct Target {
    id: String,
}

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Option<Result<Flow, String>> {
    if path.starts_with("/activity/") {
        return Some(handle(method, path, stream, headers, token, body));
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
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", &error_json("wrong token"))
            .map(|()| Flow::Serve);
    }

    match (method, path) {
        ("GET", "/activity/downloads") => {
            let value =
                activity::downloads(&crate::models::status(), &crate::jobs::manager().list());
            respond_json(stream, "200 OK", &value.to_string()).map(|()| Flow::Serve)
        }
        ("POST", "/activity/downloads/start") => {
            let running = crate::jobs::manager()
                .list()
                .into_iter()
                .find(|job| job.kind == crate::activity::DOWNLOAD_KIND && !job.state.terminal());
            if let Some(job) = running {
                let error = format!("a download is already running as job {}", job.id);
                return respond_json(stream, "409 Conflict", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
            let id = crate::jobs::start_models();
            let accepted = serde_json::json!({ "started": true, "id": id }).to_string();
            respond_json(stream, "202 Accepted", &accepted).map(|()| Flow::Serve)
        }
        ("POST", "/activity/downloads/cancel") => {
            let running = crate::jobs::manager()
                .list()
                .into_iter()
                .find(|job| job.kind == crate::activity::DOWNLOAD_KIND && !job.state.terminal());
            if let Some(job) = running {
                return match crate::jobs::manager().cancel(&job.id) {
                    Ok(()) => {
                        let value = serde_json::json!({ "cancelled": true, "id": job.id });
                        respond_json(stream, "200 OK", &value.to_string()).map(|()| Flow::Serve)
                    }
                    Err(error) => respond_json(stream, "409 Conflict", &error_json(&error))
                        .map(|()| Flow::Serve),
                };
            }
            match crate::models::cancel() {
                Ok(()) => respond_json(
                    stream,
                    "200 OK",
                    "{\"cancelled\":true,\"message\":\"Stopped. What already arrived stays on this machine.\"}",
                )
                .map(|()| Flow::Serve),
                Err(error) => {
                    respond_json(stream, "409 Conflict", &error_json(&error)).map(|()| Flow::Serve)
                }
            }
        }
        ("GET", "/activity/jobs") => {
            let value = activity::jobs(&crate::jobs::manager().list());
            respond_json(stream, "200 OK", &value.to_string()).map(|()| Flow::Serve)
        }
        ("POST", "/activity/jobs/cancel") => {
            let target: Target = match serde_json::from_slice(body) {
                Ok(target) => target,
                Err(_) => {
                    return respond_json(stream, "400 Bad Request", &error_json("no job id"))
                        .map(|()| Flow::Serve)
                }
            };
            match crate::jobs::manager().cancel(&target.id) {
                Ok(()) => {
                    let value = serde_json::json!({ "cancelled": true, "id": target.id });
                    respond_json(stream, "200 OK", &value.to_string()).map(|()| Flow::Serve)
                }
                Err(error) => {
                    let status = if error.starts_with("no job") {
                        "404 Not Found"
                    } else {
                        "409 Conflict"
                    };
                    respond_json(stream, status, &error_json(&error)).map(|()| Flow::Serve)
                }
            }
        }
        ("GET", "/activity/sessions") => {
            let value = activity::sessions(&crate::history::recent(50));
            respond_json(stream, "200 OK", &value.to_string()).map(|()| Flow::Serve)
        }
        ("POST", "/activity/sessions/open") => {
            let target: Target = match serde_json::from_slice(body) {
                Ok(target) => target,
                Err(_) => {
                    return respond_json(stream, "400 Bad Request", &error_json("no session id"))
                        .map(|()| Flow::Serve)
                }
            };
            match crate::history::get(&target.id) {
                Some(entry) => respond_json(stream, "200 OK", &crate::history::entry_json(&entry))
                    .map(|()| Flow::Serve),
                None => respond_json(
                    stream,
                    "404 Not Found",
                    &error_json(&format!("no session {}", target.id)),
                )
                .map(|()| Flow::Serve),
            }
        }
        ("POST", "/activity/sessions/clear") => match crate::history::clear() {
            Ok(()) => respond_json(stream, "200 OK", "{\"cleared\":true}").map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve),
        },
        ("GET", "/activity/errors") => {
            let entries = parlo_core::sessions::Log::default_log().recent(activity::LIMIT);
            let value = activity::errors(&entries);
            respond_json(stream, "200 OK", &value.to_string()).map(|()| Flow::Serve)
        }
        ("POST", "/activity/errors/clear") => {
            match parlo_core::sessions::Log::default_log().clear() {
                Ok(()) => {
                    respond_json(stream, "200 OK", "{\"cleared\":true}").map(|()| Flow::Serve)
                }
                Err(error) => respond_json(
                    stream,
                    "500 Internal Server Error",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                )
                .map(|()| Flow::Serve),
            }
        }
        _ => respond_json(
            stream,
            "405 Method Not Allowed",
            &error_json("that activity route has no such method"),
        )
        .map(|()| Flow::Serve),
    }
}
