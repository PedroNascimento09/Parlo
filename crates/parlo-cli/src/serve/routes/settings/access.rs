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
