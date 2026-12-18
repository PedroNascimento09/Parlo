// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::auth::authorised;
use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow};

pub(crate) fn get_autostart(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    respond_json(stream, "200 OK", &crate::autostart_cmd::state_json()).map(|()| Flow::Serve)
}

pub(crate) fn get_huggingface(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let saved = !crate::config::load().hf_token.trim().is_empty();
    respond_json(stream, "200 OK", &format!("{{\"saved\":{saved}}}")).map(|()| Flow::Serve)
}

pub(crate) fn post_huggingface(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    #[derive(serde::Deserialize)]
    struct HuggingFace {
        #[serde(default)]
        token: String,
    }
    let request: HuggingFace = match serde_json::from_slice(body) {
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
    let clean = request.token.trim().to_string();
    let mut config = crate::config::load();
    config.hf_token = clean.clone();
    if let Err(error) = crate::config::save(&config) {
        return respond_json(
            stream,
            "500 Internal Server Error",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve);
    }
    respond_json(
        stream,
        "200 OK",
        &format!("{{\"saved\":{}}}", !clean.is_empty()),
    )
    .map(|()| Flow::Serve)
}

pub(crate) fn get_remote(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let config = crate::config::load();
    let saved = !config.stt_url.trim().is_empty();
    respond_json(
        stream,
        "200 OK",
        &format!(
            "{{\"url\":\"{}\",\"model\":\"{}\",\"saved\":{saved}}}",
            json_string(config.stt_url.trim()),
            json_string(config.stt_model.trim())
        ),
    )
    .map(|()| Flow::Serve)
}

pub(crate) fn post_remote(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    #[derive(serde::Deserialize)]
    struct Remote {
        #[serde(default)]
        url: String,
        #[serde(default)]
        model: String,
        #[serde(default)]
        key: String,
    }
    let request: Remote = match serde_json::from_slice(body) {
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
    let url = request.url.trim().trim_end_matches('/').to_string();
    if !url.is_empty() && !(url.starts_with("http://") || url.starts_with("https://")) {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"the server address must start with http:// or https://\"}",
        )
        .map(|()| Flow::Serve);
    }
    if let Err(error) = crate::intelligence::check_url("the server address", &url) {
        return respond_json(
            stream,
            "400 Bad Request",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve);
    }
    if url.chars().any(char::is_whitespace) {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"The server address has spaces. Remove them and save again.\"}",
        )
        .map(|()| Flow::Serve);
    }
    let mut config = crate::config::load();
    config.stt_url = url.clone();
    config.stt_model = request.model.trim().to_string();
    config.stt_key = request.key.trim().to_string();
    if let Err(error) = crate::config::save(&config) {
        return respond_json(
            stream,
            "500 Internal Server Error",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve);
    }
    respond_json(
        stream,
        "200 OK",
        &format!("{{\"saved\":{}}}", !url.is_empty()),
    )
    .map(|()| Flow::Serve)
}

pub(crate) fn post_autostart(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let wanted: Autostart = match serde_json::from_slice(body) {
        Ok(wanted) => wanted,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
            )
            .map(|()| Flow::Serve)
        }
    };
    match crate::autostart_cmd::turn(wanted.on) {
        Ok(state) => respond_json(stream, "200 OK", &state).map(|()| Flow::Serve),
        Err(error) => respond_json(
            stream,
            "400 Bad Request",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve),
    }
}

#[derive(serde::Deserialize)]
pub(crate) struct Autostart {
    on: bool,
}
