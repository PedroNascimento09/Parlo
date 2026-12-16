// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{respond, respond_json};
use super::super::{meeting_json, respond_file, respond_named, Flow};
use crate::serve::http::Stream;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Option<Result<Flow, String>> {
    let other = path == "/meeting/live"
        || path.starts_with("/meeting/clips/")
        || path.starts_with("/meeting/clip/");
    if method != "GET" || (path != "/meetings" && !path.starts_with("/meetings/") && !other) {
        return None;
    }
    if !authorised(headers, token) {
        return Some(
            respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve),
        );
    }
    if other {
        return Some(clips(stream, path));
    }
    if path == "/meetings" {
        let meetings: Vec<serde_json::Value> = crate::meeting::list()
            .into_iter()
            .map(meeting_json)
            .collect();
        return Some(
            respond_json(stream, "200 OK", &serde_json::json!(meetings).to_string())
                .map(|()| Flow::Serve),
        );
    }
    if let Some(id) = path.strip_prefix("/meetings/") {
        if !id.is_empty() && !id.contains('/') {
            return Some(match crate::meeting::load(id) {
                Ok(meeting) => respond_json(stream, "200 OK", &meeting_json(meeting).to_string())
                    .map(|()| Flow::Serve),
                Err(error) => {
                    let body = serde_json::json!({ "error": error }).to_string();
                    respond_json(stream, "404 Not Found", &body).map(|()| Flow::Serve)
                }
            });
        }
    }
    Some(export(stream, path))
}

fn clips(stream: &mut dyn Stream, path: &str) -> Result<Flow, String> {
    if path == "/meeting/live" {
        let body = super::meeting_live::live_json().to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }
    if let Some(id) = path.strip_prefix("/meeting/clips/") {
        let moments = crate::meeting::clips(id);
        let body = serde_json::json!({ "moments": moments }).to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }
    let rest = path.trim_start_matches("/meeting/clip/");
    let (id, at) = match rest.split_once('/') {
        Some(pair) => pair,
        None => {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"a clip needs a moment\"}",
            )
            .map(|()| Flow::Serve)
        }
    };
    let at_ms = at.trim_end_matches('/').parse::<u64>().unwrap_or(0);
    match crate::meeting::clip(id, at_ms) {
        Ok(wav) => respond(stream, "200 OK", "audio/wav", &wav).map(|()| Flow::Serve),
        Err(error) => {
            let body = serde_json::json!({ "error": error }).to_string();
            respond_json(stream, "404 Not Found", &body).map(|()| Flow::Serve)
        }
    }
}

fn export(stream: &mut dyn Stream, path: &str) -> Result<Flow, String> {
    let rest = path.trim_start_matches("/meetings/");
    let Some((id, kind)) = rest.split_once('/') else {
        let body = serde_json::json!({ "error": "no such meeting file" }).to_string();
        return respond_json(stream, "404 Not Found", &body).map(|()| Flow::Serve);
    };
    let kind = kind.trim_end_matches('/');
    if kind == "audio" {
        return match crate::meeting::recording(id) {
            Ok((file, extension)) => {
                let name = format!("recording.{extension}");
                respond_file(stream, &file, &name).map(|()| Flow::Serve)
            }
            Err(error) => {
                let body = serde_json::json!({ "error": error }).to_string();
                respond_json(stream, "404 Not Found", &body).map(|()| Flow::Serve)
            }
        };
    }
    let meeting = match crate::meeting::load(id) {
        Ok(meeting) => meeting,
        Err(error) => {
            let body = serde_json::json!({ "error": error }).to_string();
            return respond_json(stream, "404 Not Found", &body).map(|()| Flow::Serve);
        }
    };
    let (name, body) = match kind {
        "markdown" => (
            crate::notes::file_name(&meeting),
            crate::notes::markdown(&meeting),
        ),
        "srt" => (
            crate::notes::export_name(&meeting, "srt"),
            crate::notes::srt(&meeting),
        ),
        "vtt" => (
            crate::notes::export_name(&meeting, "vtt"),
            crate::notes::vtt(&meeting),
        ),
        "html" => (
            crate::notes::export_name(&meeting, "html"),
            crate::notes::html(&meeting),
        ),
        _ => {
            let body = serde_json::json!({ "error": "no such meeting file" }).to_string();
            return respond_json(stream, "404 Not Found", &body).map(|()| Flow::Serve);
        }
    };
    respond_named(stream, &name, body.as_bytes()).map(|()| Flow::Serve)
}
