// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, respond_json, Stream};
use super::super::session::Session;
use super::super::{sse, Flow};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

enum WriteEvent {
    Preparing(String),
    Step(String),
    Token(String),
    Done(String, String),
    Confirm(String),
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
    session: &Session,
) -> Option<Result<Flow, String>> {
    if !matches!(
        (method, path),
        ("POST", "/write")
            | ("POST", "/write/prepare")
            | ("POST", "/write/install")
            | ("POST", "/write/use")
            | ("POST", "/write/cancel")
            | ("POST", "/write/confirm")
            | ("POST", "/write/decline")
            | ("GET", "/screen/rect")
            | ("GET", "/write/state")
    ) {
        return None;
    }
    Some(handle(path, stream, headers, token, body, session))
}

fn handle(
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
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
        let asked: serde_json::Value =
            serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
        let target = asked
            .get("id")
            .and_then(|value| value.as_str())
            .and_then(|value| crate::generate::model(value))
            .map(|entry| entry.id)
            .unwrap_or(crate::generate::active().id);
        if crate::generate::state()["ready"].as_bool().unwrap_or(false) {
            return respond_json(stream, "200 OK", "{\"ready\":true}").map(|()| Flow::Serve);
        }
        if let Some(reason) = crate::generate::missing() {
            return respond_json(stream, "409 Conflict", &error_json(&reason))
                .map(|()| Flow::Serve);
        }
        std::thread::spawn(move || {
            let _ = crate::generate::ensure_for(target);
        });
        return respond_json(stream, "202 Accepted", "{\"started\":true}").map(|()| Flow::Serve);
    }
    if path == "/write/install" {
        let asked: serde_json::Value =
            serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
        let id = asked
            .get("id")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        if crate::generate::model(id).is_none() {
            return respond_json(
                stream,
                "404 Not Found",
                &serde_json::json!({ "error": "there is no writer model called that" }).to_string(),
            )
            .map(|()| Flow::Serve);
        }
        if crate::generate::download_active() {
            return respond_json(
                stream,
                "409 Conflict",
                &serde_json::json!({ "error": "another download is already running" }).to_string(),
            )
            .map(|()| Flow::Serve);
        }
        let target = crate::generate::model(id).expect("checked above").id;
        std::thread::spawn(move || {
            let _ = crate::generate::download_model(target);
        });
        return respond_json(
            stream,
            "202 Accepted",
            &serde_json::json!({ "started": true, "id": id }).to_string(),
        )
        .map(|()| Flow::Serve);
    }
    if path == "/write/use" {
        let asked: serde_json::Value =
            serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
        let id = asked
            .get("id")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        match crate::generate::set_active(id) {
            Ok(()) => {
                std::thread::spawn(|| {
                    let _ = crate::generate::ensure();
                });
                return respond_json(
                    stream,
                    "200 OK",
                    &serde_json::json!({ "active": crate::generate::active().id }).to_string(),
                )
                .map(|()| Flow::Serve);
            }
            Err(error) => {
                return respond_json(
                    stream,
                    "409 Conflict",
                    &serde_json::json!({ "error": error }).to_string(),
                )
                .map(|()| Flow::Serve);
            }
        }
    }
    if path == "/screen/rect" {
        let asked = crate::screen::pending_rect().or_else(|_| crate::screen::marked_rect());
        return match asked {
            Ok(rect) => respond_json(
                stream,
                "200 OK",
                &serde_json::json!({
                    "x": rect.x,
                    "y": rect.y,
                    "width": rect.width,
                    "height": rect.height,
                })
                .to_string(),
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "409 Conflict", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }
    if path == "/write/confirm" {
        return match crate::screen::confirm() {
            Ok(done) => respond_json(
                stream,
                "200 OK",
                &serde_json::json!({ "text": done }).to_string(),
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "409 Conflict", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }
    if path == "/write/decline" {
        return respond_json(
            stream,
            "200 OK",
            &serde_json::json!({ "text": crate::screen::decline() }).to_string(),
        )
        .map(|()| Flow::Serve);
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
    if let Some(reason) = crate::generate::missing() {
        return respond_json(stream, "409 Conflict", &error_json(&reason)).map(|()| Flow::Serve);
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
    let context = crate::writer::collect(
        session.target_app().unwrap_or_default(),
        session.captured_window(),
        &text,
    );
    let (sender, receiver) = mpsc::channel::<WriteEvent>();
    std::thread::spawn(move || {
        let _ = sender.send(WriteEvent::Preparing(
            "Preparing the writer. The first time takes a few minutes.".to_string(),
        ));
        let outcome = crate::writer::write(
            &text,
            &context,
            || run.load(Ordering::Relaxed),
            |token| {
                let _ = sender.send(WriteEvent::Token(token.to_string()));
            },
            |step| {
                let _ = sender.send(WriteEvent::Step(step.to_string()));
            },
        );
        let _ = sender.send(match outcome {
            Ok(crate::writer::Turn::Answer(full)) if !full.trim().is_empty() => {
                WriteEvent::Done(full, String::new())
            }
            Ok(crate::writer::Turn::Answer(_)) => {
                WriteEvent::Error("the writer gave no words back. Try again.".to_string())
            }
            Ok(crate::writer::Turn::Done { text, action }) => {
                WriteEvent::Done(text, action.to_string())
            }
            Ok(crate::writer::Turn::Confirm(text)) => WriteEvent::Confirm(text),
            Err(error) => WriteEvent::Error(error),
        });
        BUSY.store(false, Ordering::Relaxed);
    });
    let outcome = sse::stream(stream, receiver, |event| match event {
        WriteEvent::Preparing(message) => (
            serde_json::json!({ "preparing": message }).to_string(),
            false,
        ),
        WriteEvent::Step(step) => (serde_json::json!({ "step": step }).to_string(), false),
        WriteEvent::Token(token) => (serde_json::json!({ "token": token }).to_string(), false),
        WriteEvent::Done(full, action) => {
            let mut answer = serde_json::json!({ "text": full, "done": true });
            if !action.is_empty() {
                answer["action"] = serde_json::json!(action);
            }
            (answer.to_string(), true)
        }
        WriteEvent::Confirm(text) => (
            serde_json::json!({ "confirm": text, "done": true }).to_string(),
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
