// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::serve::auth::authorised;
use crate::serve::http::{error_json, respond_json, Stream};
use crate::serve::{respond_audio, Flow};

pub(crate) fn post_voice_accept(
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
    struct AcceptRequest {
        engine: String,
    }
    let request: AcceptRequest = match serde_json::from_slice(body) {
        Ok(request) => request,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                .map(|()| Flow::Serve)
        }
    };
    let Some(engine) = crate::registry::engine(request.engine.trim()) else {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json("This build has no such engine. Pick one from the list."),
        )
        .map(|()| Flow::Serve);
    };
    match crate::licence::accept(engine) {
        Ok(receipt) => {
            let body = serde_json::json!({
                "engine": engine.id,
                "accepted": receipt.is_some(),
                "accepted_at": receipt.map(|receipt| receipt.accepted_at),
                "notice": crate::licence::notice(engine),
            })
            .to_string();
            respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
        }
        Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
            .map(|()| Flow::Serve),
    }
}

pub(crate) fn post_voice_switch(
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
    struct SwitchRequest {
        engine: String,
        on: bool,
    }
    let request: SwitchRequest = match serde_json::from_slice(body) {
        Ok(request) => request,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                .map(|()| Flow::Serve)
        }
    };
    match crate::licence::turn(&request.engine, request.on) {
        Ok(engine) => {
            let body = serde_json::json!({ "engine": engine.id, "on": request.on }).to_string();
            respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
        }
        Err(error) => {
            respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
        }
    }
}

pub(crate) fn get_voice_setup(stream: &mut dyn Stream, _body: &[u8]) -> Result<Flow, String> {
    let body = serde_json::json!({
        "progress": crate::models::setup_progress(),
        "running": crate::models::download_running(),
        "demo": demo_clone(),
    })
    .to_string();
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}

pub(crate) fn post_voice_setup_cancel(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    match crate::models::cancel() {
        Ok(()) => respond_json(stream, "200 OK", "{\"canceled\":true}").map(|()| Flow::Serve),
        Err(error) => {
            respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
        }
    }
}

pub(crate) fn get_voice_takes(stream: &mut dyn Stream, _body: &[u8]) -> Result<Flow, String> {
    let body = serde_json::json!({ "takes": crate::clone_takes::list() }).to_string();
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}

pub(crate) fn get_voice_takes_one(path: &str, stream: &mut dyn Stream) -> Result<Flow, String> {
    let id = path["/voice/takes/".len()..].trim();
    match crate::clone_takes::audio(id) {
        Ok(bytes) => respond_audio(stream, &bytes, "").map(|()| Flow::Serve),
        Err(error) => {
            respond_json(stream, "404 Not Found", &error_json(&error)).map(|()| Flow::Serve)
        }
    }
}

pub(crate) fn post_voice_takes_one(
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let id = path["/voice/takes/".len()..]
        .trim_end_matches("/delete")
        .trim();
    match crate::clone_takes::delete(id) {
        Ok(()) => respond_json(stream, "200 OK", "{\"deleted\":true}").map(|()| Flow::Serve),
        Err(error) => {
            respond_json(stream, "404 Not Found", &error_json(&error)).map(|()| Flow::Serve)
        }
    }
}

pub(crate) fn post_voice_setup(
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
    struct SetupRequest {
        engine: String,
    }
    let request: SetupRequest = match serde_json::from_slice(body) {
        Ok(request) => request,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                .map(|()| Flow::Serve)
        }
    };
    let already = crate::registry::engine(&request.engine)
        .map(crate::licence::accepted)
        .unwrap_or(false);
    let plan = match crate::setup::plan(&request.engine, already) {
        Ok(plan) => plan,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &error_json(&error))
                .map(|()| Flow::Serve)
        }
    };
    std::thread::spawn(move || {
        if let Err(error) = crate::setup::run(&plan) {
            eprintln!("voice setup: {error}");
        }
    });
    respond_json(stream, "202 Accepted", "{\"started\":true}").map(|()| Flow::Serve)
}
