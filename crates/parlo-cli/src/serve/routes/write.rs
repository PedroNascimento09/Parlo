// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{respond_json, Stream};
use super::super::{sse, Flow};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

enum WriteEvent {
    Preparing(String),
    Token(String),
    Done(String),
    Error(String),
}

static BUSY: AtomicBool = AtomicBool::new(false);

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Option<Result<Flow, String>> {
    if !matches!(
        (method, path),
        ("POST", "/write")
            | ("POST", "/write/prepare")
            | ("POST", "/write/cancel")
            | ("GET", "/write/state")
    ) {
        return None;
    }
    Some(handle(path, stream, headers, token, body))
}

fn handle(
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    if path == "/write/state" {
        return respond_json(stream, "200 OK", &crate::generate::state().to_string())
            .map(|()| Flow::Serve);
    }
    if path == "/write/prepare" {
        if crate::generate::state()["ready"].as_bool().unwrap_or(false) {
            return respond_json(stream, "200 OK", "{\"ready\":true}").map(|()| Flow::Serve);
        }
        std::thread::spawn(crate::generate::ensure);
        return respond_json(stream, "202 Accepted", "{\"started\":true}").map(|()| Flow::Serve);
    }
    if path == "/write/cancel" {
        if crate::generate::cancel_download() {
            return respond_json(stream, "200 OK", "{\"cancelled\":true}").map(|()| Flow::Serve);
        }
        return respond_json(
            stream,
            "409 Conflict",
            "{\"error\":\"no download is running\"}",
        )
        .map(|()| Flow::Serve);
    }
    let asked: serde_json::Value = serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
    let text = asked
        .get("text")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .to_string();
    if text.trim().is_empty() {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"nothing to write\"}",
        )
        .map(|()| Flow::Serve);
    }
    if BUSY.swap(true, Ordering::Relaxed) {
        return respond_json(
            stream,
            "409 Conflict",
            "{\"error\":\"the writer is already writing\"}",
        )
        .map(|()| Flow::Serve);
    }
    let keep = Arc::new(AtomicBool::new(true));
    let run = Arc::clone(&keep);
    let (sender, receiver) = mpsc::channel::<WriteEvent>();
    std::thread::spawn(move || {
        let _ = sender.send(WriteEvent::Preparing(
            "Preparing the writer. The first time takes a few minutes.".to_string(),
        ));
        let outcome = crate::generate::generate(
            &text,
            || run.load(Ordering::Relaxed),
            |token| {
                let _ = sender.send(WriteEvent::Token(token.to_string()));
            },
        );
        let _ = sender.send(match outcome {
            Ok(full) if !full.trim().is_empty() => WriteEvent::Done(full),
            Ok(_) => WriteEvent::Error("the writer gave no words back. Try again.".to_string()),
            Err(error) => WriteEvent::Error(error),
        });
        BUSY.store(false, Ordering::Relaxed);
    });
    let outcome = sse::stream(stream, receiver, |event| match event {
        WriteEvent::Preparing(message) => (
            serde_json::json!({ "preparing": message }).to_string(),
            false,
        ),
        WriteEvent::Token(token) => (serde_json::json!({ "token": token }).to_string(), false),
        WriteEvent::Done(full) => (
            serde_json::json!({ "text": full, "done": true }).to_string(),
            true,
        ),
        WriteEvent::Error(message) => (
            serde_json::json!({ "error": message, "done": true }).to_string(),
            true,
        ),
    });
    keep.store(false, Ordering::Relaxed);
    outcome.map(|()| Flow::Serve)
}
