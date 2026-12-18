// SPDX-License-Identifier: AGPL-3.0-only
use serde_json::{json, Value};

use super::{chosen, probe, ready};
use crate::serve::auth::authorised;
use crate::serve::http::{respond, respond_json, Stream, SECURITY_HEADERS};
use crate::serve::{json_string, Flow, Session};
use crate::translation_store as store;

fn refused(message: &str) -> String {
    format!("{{\"error\":\"{}\"}}", json_string(message))
}

fn parse(body: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(body).map_err(|error| error.to_string())
}

fn pair_for(
    config: &parlo_core::settings::Config,
    request: &Value,
) -> Result<(String, String), String> {
    let (mut from, mut to) = store::direction(&config.from, &config.to);
    if let Some(value) = request.get("from").and_then(Value::as_str) {
        from = value.trim().to_ascii_lowercase();
    }
    if let Some(value) = request.get("to").and_then(Value::as_str) {
        to = value.trim().to_ascii_lowercase();
    }
    if !crate::config::check_language(&from) || !crate::config::check_language(&to) || from == to {
        return Err("Pick two different languages.".to_string());
    }
    Ok((from, to))
}

pub(super) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    match (method, path) {
        ("GET", "/translate/history") => Some(history_get(stream, headers, token)),
        ("POST", "/translate/history") => Some(history_post(stream, headers, token, body)),
        ("POST", "/translate/glossary") => Some(glossary_post(stream, headers, token, body)),
        ("POST", "/translate/stream") => Some(stream_post(stream, headers, token, body, session)),
        ("GET", "/translate/pending") => Some(pending_get(stream, headers, token)),
        ("POST", "/translate/pending") => Some(pending_post(stream, headers, token, body)),
        ("GET", "/translate/clipboard") => Some(clipboard_get(stream, headers, token)),
        _ => None,
    }
}

fn history_get(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", &refused("wrong token"))
            .map(|()| Flow::Serve);
    }
    let entries = store::history();
    respond_json(stream, "200 OK", &json!({ "entries": entries }).to_string()).map(|()| Flow::Serve)
}

fn history_post(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", &refused("wrong token"))
            .map(|()| Flow::Serve);
    }
    let request = match parse(body) {
        Ok(request) => request,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &refused(&error)).map(|()| Flow::Serve)
        }
    };
    let op = request.get("op").and_then(Value::as_str).unwrap_or("");
    let result = match op {
        "favorite" => {
            let id = request.get("id").and_then(Value::as_str).unwrap_or("");
            let favorite = request
                .get("favorite")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            store::favorite(id, favorite)
        }
        "remove" => {
            let id = request.get("id").and_then(Value::as_str).unwrap_or("");
            store::remove(id)
        }
        "clear" => store::clear_history(),
        _ => Err("That history action is not known.".to_string()),
    };
    match result {
        Ok(entries) => respond_json(stream, "200 OK", &json!({ "entries": entries }).to_string())
            .map(|()| Flow::Serve),
        Err(error) => {
            respond_json(stream, "400 Bad Request", &refused(&error)).map(|()| Flow::Serve)
        }
    }
}

fn glossary_post(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", &refused("wrong token"))
            .map(|()| Flow::Serve);
    }
    let request = match parse(body) {
        Ok(request) => request,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &refused(&error)).map(|()| Flow::Serve)
        }
    };
    let config = crate::config::load();
    let (from, to) = match pair_for(&config, &request) {
        Ok(pair) => pair,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &refused(&error)).map(|()| Flow::Serve)
        }
    };
    let term = request.get("term").and_then(Value::as_str).unwrap_or("");
    let op = request.get("op").and_then(Value::as_str).unwrap_or("");
    let result = match op {
        "add" => {
            let translation = request
                .get("translation")
                .and_then(Value::as_str)
                .unwrap_or("");
            store::add_term(&from, &to, term, translation)
        }
        "remove" => store::remove_term(&from, &to, term),
        _ => Err("That glossary action is not known.".to_string()),
    };
    match result {
        Ok(terms) => respond_json(stream, "200 OK", &json!({ "terms": terms }).to_string())
            .map(|()| Flow::Serve),
        Err(error) => {
            respond_json(stream, "400 Bad Request", &refused(&error)).map(|()| Flow::Serve)
        }
    }
}

fn stream_post(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", &refused("wrong token"))
            .map(|()| Flow::Serve);
    }
    let request = match parse(body) {
        Ok(request) => request,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &refused(&error)).map(|()| Flow::Serve)
        }
    };
    let text = request
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if text.is_empty() {
        return respond_json(
            stream,
            "400 Bad Request",
            &refused("Type a sentence first."),
        )
        .map(|()| Flow::Serve);
    }
    if text.chars().count() > store::MAX_DOCUMENT {
        return respond_json(
            stream,
            "400 Bad Request",
            &refused("Keep the document under 20000 characters."),
        )
        .map(|()| Flow::Serve);
    }
    let config = crate::config::load();
    let (from, to) = match pair_for(&config, &request) {
        Ok(pair) => pair,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &refused(&error)).map(|()| Flow::Serve)
        }
    };
    let id = chosen(&config);
    if let Err(error) = ready(&config, &id) {
        return respond_json(stream, "400 Bad Request", &refused(&error)).map(|()| Flow::Serve);
    }
    let chunks = if id == "mymemory" {
        store::segments_with_limit(text, 400)
    } else {
        store::segments(text)
    };
    if chunks.is_empty() {
        return respond_json(
            stream,
            "400 Bad Request",
            &refused("Type a sentence first."),
        )
        .map(|()| Flow::Serve);
    }
    let remember = request
        .get("remember")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let terms = store::terms(&from, &to);
    let total = chunks.len();
    stream
        .write_all(
            format!("HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nCache-Control: no-store\r\n{SECURITY_HEADERS}Connection: close\r\n\r\n").as_bytes(),
        )
        .map_err(|error| error.to_string())?;
    let _ = stream.flush();
    let mut translated = String::new();
    for (index, chunk) in chunks.iter().enumerate() {
        let part = store::translate_chunk(&chunk.text, &terms, |protected| {
            probe(session, &config, &id, &from, &to, protected)
        });
        let part = match part {
            Ok(value) if !value.trim().is_empty() => value.trim().to_string(),
            Ok(_) => {
                let line = json!({
                    "error": "The translator gave no words back. Try again, or choose another model in Models."
                });
                let _ = stream.write_all(format!("{line}\n").as_bytes());
                let _ = stream.flush();
                return Ok(Flow::Serve);
            }
            Err(error) => {
                let line = json!({ "error": error });
                let _ = stream.write_all(format!("{line}\n").as_bytes());
                let _ = stream.flush();
                return Ok(Flow::Serve);
            }
        };
        if translated.is_empty() {
            translated.push_str(&part);
        } else {
            translated.push_str(chunk.joiner);
            translated.push_str(&part);
        }
        let line = json!({
            "translation": translated,
            "progress": index + 1,
            "total": total,
            "from": from,
            "to": to,
            "engine": id,
        });
        if stream.write_all(format!("{line}\n").as_bytes()).is_err() {
            return Ok(Flow::Serve);
        }
        let _ = stream.flush();
    }
    let entry = if remember {
        store::record(&from, &to, &id, text, &translated).ok()
    } else {
        None
    };
    let line = json!({
        "translation": translated,
        "progress": total,
        "total": total,
        "from": from,
        "to": to,
        "engine": id,
        "complete": true,
        "entry": entry,
    });
    let _ = stream.write_all(format!("{line}\n").as_bytes());
    let _ = stream.flush();
    Ok(Flow::Serve)
}

fn pending_get(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", &refused("wrong token"))
            .map(|()| Flow::Serve);
    }
    let text = store::take_pending();
    respond(
        stream,
        "200 OK",
        "text/plain; charset=utf-8",
        text.as_bytes(),
    )
    .map(|()| Flow::Serve)
}

fn pending_post(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", &refused("wrong token"))
            .map(|()| Flow::Serve);
    }
    let text = String::from_utf8_lossy(body);
    match store::set_pending(&text) {
        Ok(_) => respond_json(stream, "200 OK", "{\"pending\":true}").map(|()| Flow::Serve),
        Err(error) => {
            respond_json(stream, "400 Bad Request", &refused(&error)).map(|()| Flow::Serve)
        }
    }
}

fn clipboard_get(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", &refused("wrong token"))
            .map(|()| Flow::Serve);
    }
    let text = crate::clipboard::current()
        .ok()
        .flatten()
        .unwrap_or_default();
    respond(
        stream,
        "200 OK",
        "text/plain; charset=utf-8",
        text.as_bytes(),
    )
    .map(|()| Flow::Serve)
}
