// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::http::{respond_json, Stream};
use crate::serve::{Flow, Session};

mod access;
mod engine;
mod intelligence;
mod keys;
mod preferences;
mod read;
mod share;
mod write;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    if !matches!(
        path,
        "/settings"
            | "/intelligence"
            | "/intelligence/key"
            | "/intelligence/key/delete"
            | "/intelligence/test"
            | "/autostart"
            | "/huggingface"
            | "/translate/engines"
            | "/translate/text"
            | "/translate/history"
            | "/translate/glossary"
            | "/translate/stream"
            | "/translate/pending"
            | "/translate/clipboard"
            | "/remote"
    ) {
        return None;
    }
    Some(handle(method, path, stream, headers, token, body, session))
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
    if method == "GET" && path == "/settings" {
        return read::get_settings(stream, headers, token, session);
    }

    if method == "POST" && path == "/settings" {
        return write::post_settings(stream, headers, token, body, session);
    }

    if method == "GET" && path == "/autostart" {
        return access::get_autostart(stream, headers, token);
    }

    if method == "GET" && path == "/translate/engines" {
        return crate::serve::routes::translate::get(stream, headers, token);
    }

    if method == "POST" && path == "/translate/engines" {
        return crate::serve::routes::translate::post(stream, headers, token, body, session);
    }

    if method == "POST" && path == "/translate/text" {
        return crate::serve::routes::translate::text(stream, headers, token, body, session);
    }

    if let Some(answer) =
        crate::serve::routes::translate::extras(method, path, stream, headers, token, body, session)
    {
        return answer;
    }

    if method == "GET" && path == "/huggingface" {
        return access::get_huggingface(stream, headers, token);
    }

    if method == "POST" && path == "/huggingface" {
        return access::post_huggingface(stream, headers, token, body);
    }

    if method == "GET" && path == "/remote" {
        return access::get_remote(stream, headers, token);
    }

    if method == "POST" && path == "/remote" {
        return access::post_remote(stream, headers, token, body);
    }

    if method == "POST" && path == "/autostart" {
        return access::post_autostart(stream, headers, token, body);
    }

    if method == "GET" && path == "/intelligence" {
        return intelligence::get_intelligence(stream);
    }

    if method == "POST" && path == "/intelligence" {
        return intelligence::post_intelligence(stream, headers, token, body);
    }

    if method == "POST" && path == "/intelligence/key" {
        return intelligence::post_key(stream, headers, token, body);
    }

    if method == "POST" && path == "/intelligence/key/delete" {
        return intelligence::delete_key(stream, headers, token, body);
    }

    if method == "POST" && path == "/intelligence/test" {
        return intelligence::test_connection(stream, headers, token);
    }
    respond_json(stream, "404 Not Found", "{\"error\":\"not found\"}").map(|()| Flow::Serve)
}
