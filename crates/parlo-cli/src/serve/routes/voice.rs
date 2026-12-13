// SPDX-License-Identifier: AGPL-3.0-only

use super::super::http::{respond_json, Stream};
use super::super::{Flow, Session};

mod clone;
mod consent;
mod design;
mod engines;
mod help;
mod match_score;
mod packs;
mod profiles;
mod transfer;

pub(crate) use help::*;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    if !(path == "/voice" || path.starts_with("/voice/")) {
        return None;
    }
    Some(handle(method, path, stream, headers, token, body, session))
}

/// The voice a language reads with when no engine designs one, for the refusal
/// that offers the reader a way to hear the text anyway.
fn design_fallback(language: &str) -> serde_json::Value {
    match crate::design::catalogue_voice(language) {
        Ok((engine, voice)) => serde_json::json!({
            "engine": engine,
            "voice": voice,
            "language": language,
        }),
        Err(_) => serde_json::Value::Null,
    }
}

fn handle(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if method == "GET" && path == "/voice" {
        return profiles::get_voice(stream);
    }

    if method == "POST" && path == "/voice" {
        return profiles::post_voice(stream, headers, token, body);
    }

    if method == "POST" && (path == "/voice/revoke" || path == "/voice/delete") {
        return profiles::post_voice_revoke(path, stream, headers, token, body);
    }

    if method == "POST" && path == "/voice/sample" {
        return profiles::post_voice_sample(stream, headers, token, body);
    }

    if method == "POST" && path == "/voice/consent" {
        return consent::post_voice_consent(stream, headers, token, body);
    }

    if method == "POST" && path == "/voice/consent/play" {
        return consent::post_voice_consent_play(stream, headers, token, body);
    }

    if method == "POST" && path == "/voice/sample/play" {
        return consent::post_voice_sample_play(stream, headers, token, body, session);
    }

    if method == "POST" && path == "/voice/export" {
        return transfer::post_voice_export(stream, headers, token, body);
    }

    if method == "POST" && path == "/voice/import" {
        return transfer::post_voice_import(stream, headers, token, body);
    }

    if method == "POST" && path == "/voice/compare" {
        return transfer::post_voice_compare(stream, headers, token, body, session);
    }

    if method == "GET" && path == "/voice/design" {
        return design::get_voice_design(stream, body);
    }

    if method == "POST" && path == "/voice/design" {
        return design::post_voice_design(stream, headers, token, body, session);
    }

    if method == "GET" && path == "/voice/engines" {
        return design::get_voice_engines(stream, body);
    }

    if method == "POST" && path == "/voice/accept" {
        return engines::post_voice_accept(stream, headers, token, body);
    }

    if method == "POST" && path == "/voice/switch" {
        return engines::post_voice_switch(stream, headers, token, body);
    }

    if method == "GET" && path == "/voice/setup" {
        return engines::get_voice_setup(stream, body);
    }

    if method == "POST" && path == "/voice/setup/cancel" {
        return engines::post_voice_setup_cancel(stream, headers, token);
    }

    if method == "GET" && path == "/voice/takes" {
        return engines::get_voice_takes(stream, body);
    }

    if method == "GET" && path.starts_with("/voice/takes/") {
        return engines::get_voice_takes_one(path, stream);
    }

    if method == "POST" && path.starts_with("/voice/takes/") {
        return engines::post_voice_takes_one(path, stream, headers, token);
    }

    if method == "POST" && path == "/voice/setup" {
        return engines::post_voice_setup(stream, headers, token, body);
    }

    if method == "POST" && path == "/voice/clone" {
        return clone::post_voice_clone(stream, headers, token, body);
    }

    if method == "POST" && path == "/voice/match" {
        return match_score::post_voice_match(stream, headers, token, body);
    }

    if method == "GET" && path == "/voice/packs" {
        return packs::get_voice_packs(stream);
    }

    if method == "POST" && path == "/voice/packs" {
        return packs::post_voice_packs(stream, headers, token, body);
    }

    if method == "GET" && path.starts_with("/voice/packs/") {
        return packs::get_voice_packs_one(path, stream);
    }
    respond_json(stream, "404 Not Found", "{\"error\":\"not found\"}").map(|()| Flow::Serve)
}

/// The harness the tests drive when no weights are on this computer: the route
/// answers with a made up clip so the takes, the player and the download can be
/// exercised without a cloning engine. It never runs unless the environment asks
/// for it, and the take it keeps says where it came from.
const DEMO_ENGINE_NAME: &str = "demo";
