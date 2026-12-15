// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::auth::{authorised, new_token};
use crate::serve::http::{error_json, header, percent_decode, respond_json, Stream};
use crate::serve::{project_json, Flow};
use crate::store::Store as ProjectStore;
use crate::{dub, dub_jobs, subtitles};

pub(crate) fn post_import(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let requested = header(headers, "x-parlo-filename")
        .map(|value| percent_decode(&value))
        .unwrap_or_else(|| "subtitles.srt".to_string());
    let name = dub::safe_name(&requested);
    let lower = name.to_ascii_lowercase();
    if !lower.ends_with(".srt") && !lower.ends_with(".vtt") {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json("choose an .srt or .vtt subtitle file"),
        )
        .map(|()| Flow::Serve);
    }
    let stored = crate::config::load();
    let from = header(headers, "x-parlo-from")
        .unwrap_or_else(|| stored.from.clone())
        .to_ascii_lowercase();
    let to = header(headers, "x-parlo-to")
        .unwrap_or_else(|| stored.to.clone())
        .to_ascii_lowercase();
    if let Err(error) = crate::config::check_pair(&from, &to) {
        return respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve);
    }
    let id = match new_token() {
        Ok(id) => id,
        Err(error) => {
            return respond_json(stream, "500 Internal Server Error", &error_json(&error))
                .map(|()| Flow::Serve);
        }
    };
    let mut project = match subtitles::project(id, &name, body, &from, &to) {
        Ok(project) => project,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &error_json(&error))
                .map(|()| Flow::Serve);
        }
    };
    let mut store = match ProjectStore::open_default() {
        Ok(store) => store,
        Err(error) => {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot open the project store: {error}")),
            )
            .map(|()| Flow::Serve);
        }
    };
    if let Err(error) = store.save_dub_project(&mut project) {
        return respond_json(
            stream,
            "500 Internal Server Error",
            &error_json(&format!("cannot save the imported project: {error}")),
        )
        .map(|()| Flow::Serve);
    }
    match project_json(&project) {
        Ok(answer) => respond_json(stream, "200 OK", &answer).map(|()| Flow::Serve),
        Err(error) => respond_json(
            stream,
            "500 Internal Server Error",
            &error_json(&format!("cannot encode the imported project: {error}")),
        )
        .map(|()| Flow::Serve),
    }
}

pub(crate) fn get_steps(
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
    let id = path
        .trim_start_matches("/dub/project/")
        .trim_end_matches("/steps")
        .trim_end_matches('/');
    let directory = match dub_jobs::directory(id) {
        Ok(directory) => directory,
        Err(error) => {
            return respond_json(stream, "404 Not Found", &error_json(&error))
                .map(|()| Flow::Serve);
        }
    };
    let job = match dub_jobs::read(&directory) {
        Ok(job) => job,
        Err(error) => {
            return respond_json(
                stream,
                "404 Not Found",
                &error_json(&format!("the render has no steps yet: {error}")),
            )
            .map(|()| Flow::Serve);
        }
    };
    let labels = [
        ("preparing", "Preparing the audio"),
        ("synthesizing", "Reading each cue"),
        ("mixing", "Mixing and fitting the track"),
        ("packaging", "Writing the files"),
    ];
    let done = job.state == dub_jobs::DONE;
    let key = job.stage.split_whitespace().next().unwrap_or_default();
    let detail = job
        .stage
        .split_once(' ')
        .map(|(_, rest)| rest)
        .unwrap_or("");
    let current = labels
        .iter()
        .position(|(name, _)| *name == key || job.stage.contains(name))
        .unwrap_or(0);
    let rows: Vec<serde_json::Value> = labels
        .iter()
        .enumerate()
        .map(|(index, (name, label))| {
            serde_json::json!({
                "key": name,
                "label": label,
                "done": done || index < current,
                "current": index == current && !done,
            })
        })
        .collect();
    let body = serde_json::json!({
        "id": id,
        "state": job.state,
        "stage": job.stage,
        "detail": detail,
        "step": current,
        "total": labels.len(),
        "progress": job.progress,
        "error": job.error,
        "steps": rows,
    })
    .to_string();
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}

pub(crate) fn get_segments(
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
    let id = path
        .trim_start_matches("/dub/project/")
        .trim_end_matches("/segments")
        .trim_end_matches('/');
    let store = match ProjectStore::open_default() {
        Ok(store) => store,
        Err(error) => {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot open the project store: {error}")),
            )
            .map(|()| Flow::Serve);
        }
    };
    match store.load_dub_project(id) {
        Ok(Some(project)) => {
            let body = serde_json::json!({
                "id": project.id,
                "cast": project.cast,
                "segments": project.segments,
            })
            .to_string();
            respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
        }
        Ok(None) => respond_json(stream, "404 Not Found", &error_json("project not found"))
            .map(|()| Flow::Serve),
        Err(error) => respond_json(
            stream,
            "500 Internal Server Error",
            &error_json(&format!("cannot load the project: {error}")),
        )
        .map(|()| Flow::Serve),
    }
}
