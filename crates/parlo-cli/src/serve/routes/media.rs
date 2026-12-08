// SPDX-License-Identifier: AGPL-3.0-only
use std::path::PathBuf;

use super::super::auth::authorised;
use super::super::http::respond_json;
use super::super::Flow;
use crate::media;
use crate::serve::http::Stream;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Option<Result<Flow, String>> {
    if path == "/media/separate" {
        return Some(separate(stream, headers, token, body));
    }
    if path != "/media/trim"
        && path != "/media/convert"
        && path != "/media/normalise"
        && path != "/media/denoise"
    {
        return None;
    }
    Some(handle(method, path, stream, headers, token, body))
}

/// The voice and the background of a recording, in two files. This is the
/// page behind "separate voice": the engine does the work and the answer says
/// where each half went.
fn separate(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let request: serde_json::Value = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"the request is not valid json: {error}\"}}"),
            )
            .map(|()| Flow::Serve)
        }
    };
    let input = match request.get("input").and_then(|value| value.as_str()) {
        Some(path) if !path.trim().is_empty() => PathBuf::from(path),
        _ => {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"input is the recording to separate\",\"param\":\"input\"}",
            )
            .map(|()| Flow::Serve)
        }
    };
    if !input.is_file() {
        return respond_json(
            stream,
            "400 Bad Request",
            &serde_json::json!({ "error": format!("there is no file at {}", input.display()) })
                .to_string(),
        )
        .map(|()| Flow::Serve);
    }
    let out_dir = request
        .get("output")
        .and_then(|value| value.as_str())
        .filter(|path| !path.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| media::stems_dir(&input));
    match media::separate(&input, &out_dir) {
        Ok(done) => {
            let payload = serde_json::json!({
                "vocals": done.vocals.to_string_lossy(),
                "background": done.background.to_string_lossy(),
                "note": done.note,
                "provenance": [
                    crate::provenance::path_of(&done.vocals).to_string_lossy(),
                    crate::provenance::path_of(&done.background).to_string_lossy(),
                ],
            });
            respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve)
        }
        Err(error) => respond_json(
            stream,
            "409 Conflict",
            &serde_json::json!({ "error": error }).to_string(),
        )
        .map(|()| Flow::Serve),
    }
}

fn handle(
    method: &str,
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
    if method != "POST" {
        return respond_json(
            stream,
            "405 Method Not Allowed",
            "{\"error\":\"ask with POST\"}",
        )
        .map(|()| Flow::Serve);
    }
    let request: serde_json::Value = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"the request is not valid json: {error}\"}}"),
            )
            .map(|()| Flow::Serve)
        }
    };
    let input = match request.get("input").and_then(|value| value.as_str()) {
        Some(path) if !path.trim().is_empty() => PathBuf::from(path),
        _ => {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"input is the file to work on\",\"param\":\"input\"}",
            )
            .map(|()| Flow::Serve)
        }
    };
    let output = request
        .get("output")
        .and_then(|value| value.as_str())
        .filter(|path| !path.trim().is_empty())
        .map(PathBuf::from);
    let done = match path {
        "/media/trim" => {
            let start = request.get("start_ms").and_then(|value| value.as_u64());
            let end = request.get("end_ms").and_then(|value| value.as_u64());
            match (start, end) {
                (Some(start), Some(end)) => media::trim(&input, start, end, output.as_deref()),
                _ => Err("a trim needs start_ms and end_ms in milliseconds".to_string()),
            }
        }
        "/media/convert" => match request.get("format").and_then(|value| value.as_str()) {
            Some(format) => media::convert(&input, &format.to_ascii_lowercase(), output.as_deref()),
            None => Err(format!(
                "a convert needs a format, one of {}",
                media::FORMATS.join(", ")
            )),
        },
        "/media/denoise" => media::denoise(&input, output.as_deref()),
        _ => media::normalise(&input, output.as_deref()),
    };
    match done {
        Ok(file) => {
            let bytes = std::fs::metadata(&file).map(|meta| meta.len()).unwrap_or(0);
            let payload = serde_json::json!({
                "output": file.to_string_lossy(),
                "bytes": bytes,
                "provenance": crate::provenance::path_of(&file).to_string_lossy(),
            });
            respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve)
        }
        Err(error) => respond_json(
            stream,
            "400 Bad Request",
            &serde_json::json!({ "error": error }).to_string(),
        )
        .map(|()| Flow::Serve),
    }
}
