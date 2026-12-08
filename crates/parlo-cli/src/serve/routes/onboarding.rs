// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, respond_json, Stream};
use super::super::Flow;
use crate::onboarding::{self, Choice};

#[derive(serde::Deserialize)]
struct Features {
    #[serde(default)]
    features: Vec<String>,
}

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Option<Result<Flow, String>> {
    if !(path == "/onboarding" || path.starts_with("/onboarding/")) {
        return None;
    }
    Some(handle(method, path, stream, headers, token, body))
}

fn ok(stream: &mut dyn Stream, value: &serde_json::Value) -> Result<Flow, String> {
    respond_json(stream, "200 OK", &value.to_string()).map(|()| Flow::Serve)
}

fn bad(stream: &mut dyn Stream, status: &str, message: &str) -> Result<Flow, String> {
    respond_json(stream, status, &error_json(message)).map(|()| Flow::Serve)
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
        ("GET", "/onboarding") => ok(stream, &onboarding::value()),
        ("POST", "/onboarding/features") => {
            let features: Features = match serde_json::from_slice(body) {
                Ok(request) => request,
                Err(error) => {
                    return bad(
                        stream,
                        "400 Bad Request",
                        &format!("the request is not valid JSON: {error}"),
                    )
                }
            };
            match onboarding::choose(features.features) {
                Ok(state) => ok(
                    stream,
                    &serde_json::json!({
                        "chosen": state.features,
                        "setup": onboarding::value(),
                    }),
                ),
                Err(Choice::Unknown(id)) if id.is_empty() => {
                    bad(stream, "400 Bad Request", "choose at least one feature")
                }
                Err(Choice::Unknown(id)) => bad(
                    stream,
                    "400 Bad Request",
                    &format!("this Parlo has no {id} feature to set up"),
                ),
                Err(Choice::Licence(engine, text)) => respond_json(
                    stream,
                    "409 Conflict",
                    &serde_json::json!({
                        "error": format!("{engine} asks for its licence before it can be chosen: {text}"),
                        "licence_required": true,
                        "engine": engine,
                        "licence": text,
                    })
                    .to_string(),
                )
                .map(|()| Flow::Serve),
                Err(Choice::Failed(error)) => bad(stream, "500 Internal Server Error", &error),
            }
        }
        ("POST", "/onboarding/start") => match onboarding::start() {
            Ok(value) => ok(stream, &value),
            Err(error) => bad(stream, "400 Bad Request", &error),
        },
        ("POST", "/onboarding/skip") => match onboarding::skip() {
            Ok(_) => ok(stream, &onboarding::value()),
            Err(error) => bad(stream, "500 Internal Server Error", &error),
        },
        ("POST", "/onboarding/finish") => match onboarding::finish() {
            Ok(_) => ok(stream, &onboarding::value()),
            Err(error) => bad(stream, "500 Internal Server Error", &error),
        },
        ("POST", "/onboarding/reset") => match onboarding::reset() {
            Ok(()) => ok(stream, &onboarding::value()),
            Err(error) => bad(stream, "500 Internal Server Error", &error),
        },
        _ => bad(stream, "404 Not Found", "no such setup route"),
    }
}
