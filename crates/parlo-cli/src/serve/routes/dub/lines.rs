// SPDX-License-Identifier: AGPL-3.0-only

use super::help::*;

use crate::serve::auth::authorised;
use crate::serve::dub_exports::{dub_files, recall};
use crate::serve::http::{error_json, header, respond_json, Stream};
use crate::serve::{respond_file, Flow, DUB_TIMEOUT};
use crate::{dub, dub_jobs};
use std::time::Duration;

pub(crate) fn post_line(
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    _body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let rest = path.trim_start_matches("/dub/");
    let Some((head, chosen)) = rest.rsplit_once("/take/") else {
        return respond_json(stream, "404 Not Found", &error_json("not found"))
            .map(|()| Flow::Serve);
    };
    let Some((id, line_id)) = head.split_once("/lines/") else {
        return respond_json(stream, "404 Not Found", &error_json("not found"))
            .map(|()| Flow::Serve);
    };
    let state = match dub_files().lock() {
        Ok(files) => files.iter().find(|file| file.id == id).cloned(),
        Err(_) => None,
    };
    let Some(state) = state else {
        return respond_json(stream, "404 Not Found", &error_json("not found"))
            .map(|()| Flow::Serve);
    };
    let Some(active) = state
        .lines
        .iter()
        .find(|line| line.id.as_deref() == Some(line_id))
        .and_then(|line| line.file.clone())
    else {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json(&format!("line {line_id} has no audio in this render")),
        )
        .map(|()| Flow::Serve);
    };
    let Ok(number) = chosen.parse::<u32>() else {
        return respond_json(stream, "400 Bad Request", &error_json("a take is a number"))
            .map(|()| Flow::Serve);
    };
    match dub::promote_take(&state.lines_dir, &active, number) {
        Ok(takes) => {
            let body = serde_json::json!({
                "line": line_id,
                "active": active,
                "takes": takes,
            });
            respond_json(stream, "200 OK", &body.to_string()).map(|()| Flow::Serve)
        }
        Err(error) => {
            respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
        }
    }
}

pub(crate) fn post_dub(
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let rest = path.trim_start_matches("/dub/");
    let Some((id, action)) = rest.rsplit_once('/') else {
        return respond_json(stream, "404 Not Found", &error_json("not found"))
            .map(|()| Flow::Serve);
    };
    if action != "retry" && action != "skip" && action != "retry-flagged" {
        return respond_json(stream, "404 Not Found", &error_json("not found"))
            .map(|()| Flow::Serve);
    }
    let state = match dub_files().lock() {
        Ok(files) => files.iter().find(|file| file.id == id).cloned(),
        Err(_) => None,
    };
    let Some(state) = state else {
        return respond_json(stream, "404 Not Found", &error_json("not found"))
            .map(|()| Flow::Serve);
    };
    if action == "retry-flagged" {
        let flagged = flagged_ids(&state.lines);
        if flagged.is_empty() {
            return respond_json(
                stream,
                "409 Conflict",
                &error_json("there is nothing to retry in this run"),
            )
            .map(|()| Flow::Serve);
        }
        let _ = stream.set_write_timeout(Some(DUB_TIMEOUT));
        let request = render_request(&state, Some(flagged.join(",")), None);
        let result = dub::run(&request);
        let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
        return answered(stream, state, result);
    }
    let Some(line_id) = header(headers, "x-parlo-line")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json("a line id is required"),
        )
        .map(|()| Flow::Serve);
    };
    if !state
        .lines
        .iter()
        .any(|line| line.id.as_deref() == Some(line_id.as_str()))
    {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json(&format!("line {line_id} is not part of this render. Open the project again and pick the line from the list.")),
        )
        .map(|()| Flow::Serve);
    }
    let retry = (action == "retry").then(|| line_id.clone());
    let skip = (action == "skip").then(|| line_id.clone());
    let _ = stream.set_write_timeout(Some(DUB_TIMEOUT));
    let request = render_request(&state, retry, skip);
    let result = dub::run(&request);
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    answered(stream, state, result)
}

pub(crate) fn get_takes(
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    _body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let rest = path.trim_start_matches("/dub/");
    let Some(head) = rest.strip_suffix("/takes") else {
        return respond_json(stream, "404 Not Found", &error_json("not found"))
            .map(|()| Flow::Serve);
    };
    let Some((id, line_id)) = head.split_once("/lines/") else {
        return respond_json(stream, "404 Not Found", &error_json("not found"))
            .map(|()| Flow::Serve);
    };
    let state = match dub_files().lock() {
        Ok(files) => files.iter().find(|file| file.id == id).cloned(),
        Err(_) => None,
    };
    let Some(state) = state else {
        return respond_json(stream, "404 Not Found", &error_json("not found"))
            .map(|()| Flow::Serve);
    };
    let Some(active) = state
        .lines
        .iter()
        .find(|line| line.id.as_deref() == Some(line_id))
        .and_then(|line| line.file.clone())
    else {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json(&format!("line {line_id} has no audio in this render")),
        )
        .map(|()| Flow::Serve);
    };
    let takes = dub::takes(&state.lines_dir, &active);
    let body = serde_json::json!({
        "line": line_id,
        "active": active,
        "takes": takes,
    });
    respond_json(stream, "200 OK", &body.to_string()).map(|()| Flow::Serve)
}

pub(crate) fn get_dub(path: &str, stream: &mut dyn Stream) -> Result<Flow, String> {
    let rest = path.trim_start_matches("/dub/");
    if let Some((id, format)) = rest.split_once("/export/") {
        let found = match dub_files().lock() {
            Ok(files) => files.iter().find(|file| file.id == id).and_then(|file| {
                file.exports
                    .iter()
                    .find(|item| item.format == format)
                    .map(|item| (item.path.clone(), item.name.clone()))
            }),
            Err(_) => None,
        };
        let found = found.or_else(|| {
            dub_jobs::directory(id)
                .ok()
                .and_then(|directory| dub_jobs::export_path(&directory, format))
        });
        let Some((file, name)) = found else {
            return respond_json(stream, "404 Not Found", &error_json("not found"))
                .map(|()| Flow::Serve);
        };
        return respond_file(stream, &file, &name).map(|()| Flow::Serve);
    }
    let id = rest;
    let Some((file, name)) = recall(id) else {
        return respond_json(stream, "404 Not Found", "{\"error\":\"not found\"}")
            .map(|()| Flow::Serve);
    };
    respond_file(stream, &file, &name).map(|()| Flow::Serve)
}
