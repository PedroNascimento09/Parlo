// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::auth::authorised;
use crate::serve::http::{respond_json, Stream};
use crate::serve::{answer_with, json_string, Flow, KeyRequest};
use parlo_core::settings::Intelligence;

pub(crate) fn get_intelligence(stream: &mut dyn Stream) -> Result<Flow, String> {
    let settings = crate::config::load().intelligence;
    let state = crate::intelligence::state_json(&settings, &crate::intelligence::status());
    respond_json(stream, "200 OK", &state).map(|()| Flow::Serve)
}

pub(crate) fn post_intelligence(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let mut requested: Intelligence = match serde_json::from_slice(body) {
        Ok(settings) => settings,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
            )
            .map(|()| Flow::Serve)
        }
    };
    requested.mode = requested.mode.trim().to_ascii_lowercase();
    requested.clean = requested.clean.trim().to_ascii_lowercase();
    requested.provider = requested.provider.trim().to_ascii_lowercase();
    requested.model = requested.model.trim().to_string();
    requested.base_url = requested.base_url.trim().trim_end_matches('/').to_string();
    requested.local_url = requested.local_url.trim().to_string();
    requested.local_model = requested.local_model.trim().to_string();
    if let Err(error) = crate::intelligence::check(&requested) {
        return respond_json(
            stream,
            "400 Bad Request",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve);
    }
    let mut config = crate::config::load();
    config.intelligence = requested;
    if let Err(error) = crate::config::save(&config) {
        return respond_json(
            stream,
            "500 Internal Server Error",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve);
    }
    let state =
        crate::intelligence::state_json(&config.intelligence, &crate::intelligence::status());
    respond_json(stream, "200 OK", &state).map(|()| Flow::Serve)
}

pub(crate) fn post_key(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let request: KeyRequest = match serde_json::from_slice(body) {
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
    if !crate::intelligence::PROVIDERS.contains(&request.provider.as_str()) {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"choose a provider before saving a key\"}",
        )
        .map(|()| Flow::Serve);
    }
    if request.key.trim().is_empty() {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"a key is needed to store one\"}",
        )
        .map(|()| Flow::Serve);
    }
    let payload = serde_json::json!({
        "action": "store",
        "provider": request.provider,
        "key": request.key,
    });
    answer_with(
        stream,
        crate::intelligence::run(&payload),
        "{\"stored\":true}",
    )
}

pub(crate) fn delete_key(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let request: KeyRequest = match serde_json::from_slice(body) {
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
    if !crate::intelligence::PROVIDERS.contains(&request.provider.as_str()) {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"choose a provider before removing a key\"}",
        )
        .map(|()| Flow::Serve);
    }
    let payload = serde_json::json!({
        "action": "delete",
        "provider": request.provider,
    });
    answer_with(
        stream,
        crate::intelligence::run(&payload),
        "{\"deleted\":true}",
    )
}

pub(crate) fn test_connection(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let payload = serde_json::json!({ "action": "test" });
    match crate::intelligence::run(&payload) {
        Ok(reply) => match reply.get("error").and_then(serde_json::Value::as_str) {
            Some(error) => respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(error)),
            )
            .map(|()| Flow::Serve),
            None => respond_json(stream, "200 OK", &reply.to_string()).map(|()| Flow::Serve),
        },
        Err(error) => respond_json(
            stream,
            "500 Internal Server Error",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve),
    }
}
