// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::auth::authorised;
use crate::serve::http::{error_json, respond_json, Stream};
use crate::serve::{respond_named, Flow};

pub(crate) fn get_voice_packs(stream: &mut dyn Stream) -> Result<Flow, String> {
    match crate::packs::list() {
        Ok(packs) => respond_json(
            stream,
            "200 OK",
            &serde_json::json!({ "packs": packs }).to_string(),
        )
        .map(|()| Flow::Serve),
        Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
            .map(|()| Flow::Serve),
    }
}

pub(crate) fn post_voice_packs(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    match crate::packs::import(body, crate::compare::revoked_in_store) {
        Ok(pack) => respond_json(
            stream,
            "201 Created",
            &serde_json::to_string(&pack).unwrap_or_else(|_| "{}".to_string()),
        )
        .map(|()| Flow::Serve),
        Err(error) => {
            respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
        }
    }
}

pub(crate) fn get_voice_packs_one(path: &str, stream: &mut dyn Stream) -> Result<Flow, String> {
    let name = path["/voice/packs/".len()..].trim();
    match crate::packs::export(name) {
        Ok(bytes) => respond_named(stream, &format!("{name}.json"), &bytes).map(|()| Flow::Serve),
        Err(error) => {
            respond_json(stream, "404 Not Found", &error_json(&error)).map(|()| Flow::Serve)
        }
    }
}
