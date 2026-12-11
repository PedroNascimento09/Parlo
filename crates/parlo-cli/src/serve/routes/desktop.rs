// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{respond_json, Stream};
use super::super::{parameter, Flow};

pub(crate) fn route(
    method: &str,
    path: &str,
    query: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Option<Result<Flow, String>> {
    if !matches!(
        (method, path),
        ("GET", "/call") | ("GET" | "POST", "/pronounce") | ("GET", "/pronounce-rules")
    ) {
        return None;
    }
    Some(handle(method, path, query, stream, headers, token, body))
}

fn handle(
    method: &str,
    path: &str,
    query: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if method == "GET" && path == "/call" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let answer = match crate::calls::detected() {
            Some((app, title)) => {
                serde_json::json!({ "app": app, "title": title.chars().take(80).collect::<String>() })
            }
            None => serde_json::json!({ "app": serde_json::Value::Null }),
        };
        return respond_json(stream, "200 OK", &answer.to_string()).map(|()| Flow::Serve);
    }

    if path == "/pronounce-rules" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let rules: Vec<serde_json::Value> = crate::pronounce_store::load()
            .into_iter()
            .map(|(word, respell)| serde_json::json!({ "word": word, "respell": respell }))
            .collect();
        return respond_json(
            stream,
            "200 OK",
            &serde_json::json!({ "rules": rules }).to_string(),
        )
        .map(|()| Flow::Serve);
    }
    let text = parameter(query, "text");
    let text = if text.trim().is_empty() {
        parameter(query, "word")
    } else {
        text
    };
    let text = text.trim();
    if method == "GET" && text.is_empty() {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"send a word or a sentence to pronounce\"}",
        )
        .map(|()| Flow::Serve);
    }
    if method == "POST" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", error.to_string().replace('"', "'")),
                )
                .map(|()| Flow::Serve)
            }
        };
        let word = request
            .get("word")
            .and_then(|value| value.as_str())
            .unwrap_or(text);
        let respell = request
            .get("respell")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        return match crate::pronounce_store::set(word, respell) {
            Ok(saved) => respond_json(
                stream,
                "200 OK",
                &serde_json::json!({
                    "word": word.trim().to_lowercase(),
                    "respell": saved,
                    "custom": saved.is_some(),
                })
                .to_string(),
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                let body = serde_json::json!({ "error": error }).to_string();
                respond_json(stream, "400 Bad Request", &body).map(|()| Flow::Serve)
            }
        };
    }

    let entry = parlo_core::pronounce::lookup(text);
    let custom = crate::pronounce_store::get(text);
    let body = serde_json::json!({
        "text": text,
        "respell": custom
            .clone()
            .unwrap_or_else(|| parlo_core::pronounce::respell_in(text, None)),
        "custom": custom.is_some(),
        "word": entry.map(|entry| entry.word.clone()),
        "ipa": entry.map(|entry| entry.ipa.clone()),
        "cmu": entry.map(|entry| entry.cmu.clone()),
    })
    .to_string();
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}
