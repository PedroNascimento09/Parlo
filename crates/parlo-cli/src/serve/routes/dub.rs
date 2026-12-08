// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::time::Duration;

use super::super::auth::{authorised, new_token};
use super::super::dub_exports::{
    dub_body, dub_exports, dub_files, projects_body, recall, remember, DubFile,
};
use super::super::http::{error_json, header, percent_decode, respond_json, Stream};
use super::super::{
    apply_dub, apply_project_edits, project_json, respond_file, Flow, ProjectEdit, DUB_TIMEOUT,
};
use crate::dub;
use crate::dub_jobs;
use crate::store::Store as ProjectStore;
use crate::subtitles;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Option<Result<Flow, String>> {
    if !(path == "/dub/import" || path == "/dub/projects" || path.starts_with("/dub/")) {
        return None;
    }
    Some(handle(method, path, stream, headers, token, body))
}

fn handle(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if method == "POST" && path == "/dub/import" {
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
            return respond_json(stream, "400 Bad Request", &error_json(&error))
                .map(|()| Flow::Serve);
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
        return match project_json(&project) {
            Ok(answer) => respond_json(stream, "200 OK", &answer).map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot encode the imported project: {error}")),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "GET" && path.starts_with("/dub/project/") && path.ends_with("/steps") {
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
            ("transcribing", "Transcribing the cues"),
            ("translating", "Translating the cues"),
            ("synthesizing", "Reading each cue"),
            ("mixing", "Mixing the track"),
            ("packaging", "Writing the files"),
        ];
        let current = labels
            .iter()
            .position(|(key, _)| job.stage.contains(key))
            .unwrap_or(0);
        let rows: Vec<serde_json::Value> = labels
            .iter()
            .enumerate()
            .map(|(index, (key, label))| {
                serde_json::json!({
                    "key": key,
                    "label": label,
                    "done": index < current || job.state == dub_jobs::DONE,
                    "current": index == current && job.state != dub_jobs::DONE,
                })
            })
            .collect();
        let body = serde_json::json!({
            "id": id,
            "state": job.state,
            "stage": job.stage,
            "progress": job.progress,
            "error": job.error,
            "steps": rows,
        })
        .to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "GET" && path.starts_with("/dub/project/") && path.ends_with("/segments") {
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
        return match store.load_dub_project(id) {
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
        };
    }

    if method == "GET" && path.starts_with("/dub/project/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = path
            .trim_start_matches("/dub/project/")
            .trim_end_matches('/');
        if id.is_empty() {
            return respond_json(stream, "404 Not Found", &error_json("project not found"))
                .map(|()| Flow::Serve);
        }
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
        return match store.load_dub_project(id) {
            Ok(Some(project)) => match project_json(&project) {
                Ok(answer) => respond_json(stream, "200 OK", &answer).map(|()| Flow::Serve),
                Err(error) => respond_json(
                    stream,
                    "500 Internal Server Error",
                    &error_json(&format!("cannot encode the project: {error}")),
                )
                .map(|()| Flow::Serve),
            },
            Ok(None) => respond_json(stream, "404 Not Found", &error_json("project not found"))
                .map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot load the project: {error}")),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "GET" && path == "/dub/projects" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        return match projects_body() {
            Ok(body) => respond_json(stream, "200 OK", &body).map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot list the projects: {error}")),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "DELETE" && path.starts_with("/dub/project/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = path
            .trim_start_matches("/dub/project/")
            .trim_end_matches('/');
        if id.is_empty() || id.contains('/') {
            return respond_json(stream, "404 Not Found", &error_json("project not found"))
                .map(|()| Flow::Serve);
        }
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
        let deleted = match store.delete_dub_project(id) {
            Ok(deleted) => deleted,
            Err(error) => {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &error_json(&format!("cannot remove the project: {error}")),
                )
                .map(|()| Flow::Serve);
            }
        };
        let directory = dub_jobs::directory(id).ok();
        let existed = deleted || directory.as_ref().is_some_and(|path| path.is_dir());
        if let Some(directory) = directory {
            fs::remove_dir_all(directory).ok();
        }
        if let Ok(mut files) = dub_files().lock() {
            files.retain(|file| file.id != id);
        }
        if !existed {
            return respond_json(stream, "404 Not Found", &error_json("project not found"))
                .map(|()| Flow::Serve);
        }
        return respond_json(stream, "200 OK", "{\"removed\":true}").map(|()| Flow::Serve);
    }

    if method == "POST" && path.starts_with("/dub/project/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = path
            .trim_start_matches("/dub/project/")
            .trim_end_matches('/');
        if id.is_empty() {
            return respond_json(stream, "404 Not Found", &error_json("project not found"))
                .map(|()| Flow::Serve);
        }
        if let Some(project_id) = id.strip_suffix("/recover") {
            if project_id.is_empty() || project_id.contains('/') {
                return respond_json(stream, "404 Not Found", &error_json("project not found"))
                    .map(|()| Flow::Serve);
            }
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
            let mut project = match store.load_dub_project(project_id) {
                Ok(Some(project)) if !project.segments.is_empty() => project,
                Ok(Some(_)) => {
                    return respond_json(
                        stream,
                        "409 Conflict",
                        &error_json("the project has no cues to recover"),
                    )
                    .map(|()| Flow::Serve);
                }
                Ok(None) => {
                    return respond_json(stream, "404 Not Found", &error_json("project not found"))
                        .map(|()| Flow::Serve);
                }
                Err(error) => {
                    return respond_json(
                        stream,
                        "500 Internal Server Error",
                        &error_json(&format!("cannot load the project: {error}")),
                    )
                    .map(|()| Flow::Serve);
                }
            };
            let directory = match dub_jobs::directory(project_id) {
                Ok(directory) => directory,
                Err(error) => {
                    return respond_json(stream, "400 Bad Request", &error_json(&error))
                        .map(|()| Flow::Serve);
                }
            };
            let mut job = match dub_jobs::read(&directory) {
                Ok(job) => job,
                Err(error) => {
                    return respond_json(
                        stream,
                        "409 Conflict",
                        &error_json(&format!("the render cannot be recovered: {error}")),
                    )
                    .map(|()| Flow::Serve);
                }
            };
            if job.state == dub_jobs::DONE {
                return respond_json(
                    stream,
                    "409 Conflict",
                    &error_json("the render is already complete"),
                )
                .map(|()| Flow::Serve);
            }
            let Some(source) = dub_jobs::name(&directory, &job.source) else {
                return respond_json(
                    stream,
                    "409 Conflict",
                    &error_json("the saved source file is missing"),
                )
                .map(|()| Flow::Serve);
            };
            let cues = job
                .cues
                .as_deref()
                .and_then(|name| dub_jobs::name(&directory, name));
            if job.cues.is_some() && cues.is_none() {
                return respond_json(
                    stream,
                    "409 Conflict",
                    &error_json("the saved cues file is missing"),
                )
                .map(|()| Flow::Serve);
            }
            let Some(out) = dub_jobs::path(&directory, &job.out) else {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &error_json("the saved output name is invalid"),
                )
                .map(|()| Flow::Serve);
            };
            let Some(srt) = dub_jobs::path(&directory, &job.srt) else {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &error_json("the saved subtitle name is invalid"),
                )
                .map(|()| Flow::Serve);
            };
            dub_jobs::clean_outputs(&directory);
            job.state = dub_jobs::RENDERING.to_string();
            job.stage = "synthesizing".to_string();
            job.progress = 0.05;
            job.error = None;
            if let Err(error) = dub_jobs::write(&directory, &mut job) {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &error_json(&format!("cannot save the recovery: {error}")),
                )
                .map(|()| Flow::Serve);
            }
            let track = directory.join(format!("{}-track.wav", job.id));
            let lines_dir = directory.join("lines");
            let report = directory.join(format!("{}-report.json", job.id));
            let work = directory.join("work");
            let _ = stream.set_write_timeout(Some(DUB_TIMEOUT));
            let result = dub::run(&dub::Request {
                source: &source,
                from: &job.from,
                to: &job.to,
                out: Some(out.clone()),
                srt: Some(srt.clone()),
                cues: cues.clone(),
                track: Some(track.clone()),
                lines_dir: Some(lines_dir.clone()),
                work: Some(work.clone()),
                report: Some(report.clone()),
                previous: None,
                retry: None,
                skip: None,
                keep_background: job.keep_background,
                clean_voice: job.clean_voice,
                duck_floor: job.duck_floor,
                timing: &job.timing,
                fastest: job.fastest,
                slowest: job.slowest,
            });
            let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
            return match result {
                Ok(result) => {
                    apply_dub(&mut project, &result.lines, &job.to);
                    if let Err(error) = store.save_dub_project(&mut project) {
                        return respond_json(
                            stream,
                            "500 Internal Server Error",
                            &error_json(&format!("the project could not be saved: {error}")),
                        )
                        .map(|()| Flow::Serve);
                    }
                    let written = dub_exports(&result.exports);
                    job.state = dub_jobs::DONE.to_string();
                    job.stage = "done".to_string();
                    job.progress = 1.0;
                    job.seconds = result.seconds;
                    job.lines = result.lines.len();
                    job.separation = result.separation.clone();
                    job.separation_note = result.separation_note.clone();
                    job.error = None;
                    job.exports = written
                        .iter()
                        .map(|item| dub_jobs::Export {
                            format: item.format.clone(),
                            label: item.label.clone(),
                            name: item.name.clone(),
                        })
                        .collect();
                    if let Err(error) = dub_jobs::write(&directory, &mut job) {
                        return respond_json(
                            stream,
                            "500 Internal Server Error",
                            &error_json(&format!("cannot save the recovered render: {error}")),
                        )
                        .map(|()| Flow::Serve);
                    }
                    fs::remove_dir_all(&work).ok();
                    let file = DubFile {
                        id: job.id.clone(),
                        job_dir: directory.clone(),
                        upload: source,
                        dubbed: out,
                        srt,
                        track,
                        lines_dir,
                        report,
                        cues,
                        name: job.out.clone(),
                        from: job.from.clone(),
                        to: job.to.clone(),
                        timing: job.timing.clone(),
                        fastest: job.fastest,
                        slowest: job.slowest,
                        project_id: Some(project.id.clone()),
                        keep_background: job.keep_background,
                        clean_voice: job.clean_voice,
                        duck_floor: job.duck_floor,
                        separation: job.separation.clone(),
                        separation_note: job.separation_note.clone(),
                        seconds: result.seconds,
                        lines: result.lines,
                        exports: written,
                    };
                    let body = dub_body(&file);
                    remember(file);
                    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
                }
                Err(error) => {
                    job.state = dub_jobs::FAILED.to_string();
                    job.stage = "stopped".to_string();
                    job.error = Some(error.clone());
                    if let Err(write_error) = dub_jobs::write(&directory, &mut job) {
                        eprintln!("cannot save the failed recovery: {write_error}");
                    }
                    respond_json(stream, "500 Internal Server Error", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            };
        }
        if let Some((project_id, chosen)) = id.split_once("/segments/") {
            let Ok(index) = chosen.parse::<usize>() else {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json("a segment is a number"),
                )
                .map(|()| Flow::Serve);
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
            let mut project = match store.load_dub_project(project_id) {
                Ok(Some(project)) => project,
                Ok(None) => {
                    return respond_json(stream, "404 Not Found", &error_json("project not found"))
                        .map(|()| Flow::Serve);
                }
                Err(error) => {
                    return respond_json(
                        stream,
                        "500 Internal Server Error",
                        &error_json(&format!("cannot load the project: {error}")),
                    )
                    .map(|()| Flow::Serve);
                }
            };
            let edit: crate::serve::dub_project::SegmentEdit = match serde_json::from_slice(body) {
                Ok(edit) => edit,
                Err(error) => {
                    return respond_json(
                        stream,
                        "400 Bad Request",
                        &error_json(&format!("the segment edit is not valid JSON: {error}")),
                    )
                    .map(|()| Flow::Serve);
                }
            };
            let mut edits: Vec<crate::serve::dub_project::SegmentEdit> = project
                .segments
                .iter()
                .map(|segment| crate::serve::dub_project::SegmentEdit {
                    id: segment.id.clone(),
                    start_ms: segment.start_ms,
                    end_ms: segment.end_ms,
                    speaker: segment.speaker.clone(),
                    voice_id: segment.voice_id.clone(),
                    pace: None,
                    source_text: segment.source_text.clone(),
                })
                .collect();
            if index >= edits.len() {
                return respond_json(stream, "404 Not Found", &error_json("segment not found"))
                    .map(|()| Flow::Serve);
            }
            edits[index] = edit;
            let cast = project.cast.clone();
            if let Err(error) = apply_project_edits(&mut project, &edits, &cast) {
                return respond_json(stream, "400 Bad Request", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
            if let Err(error) = store.save_dub_project(&mut project) {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &error_json(&format!("cannot save the project: {error}")),
                )
                .map(|()| Flow::Serve);
            }
            return match project_json(&project) {
                Ok(answer) => respond_json(stream, "200 OK", &answer).map(|()| Flow::Serve),
                Err(error) => respond_json(
                    stream,
                    "500 Internal Server Error",
                    &error_json(&format!("cannot encode the project: {error}")),
                )
                .map(|()| Flow::Serve),
            };
        }

        let edit: ProjectEdit = match serde_json::from_slice(body) {
            Ok(edit) => edit,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json(&format!("the project edit is not valid JSON: {error}")),
                )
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
        let mut project = match store.load_dub_project(id) {
            Ok(Some(project)) => project,
            Ok(None) => {
                return respond_json(stream, "404 Not Found", &error_json("project not found"))
                    .map(|()| Flow::Serve);
            }
            Err(error) => {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &error_json(&format!("cannot load the project: {error}")),
                )
                .map(|()| Flow::Serve);
            }
        };
        if let Err(error) = apply_project_edits(&mut project, &edit.segments, &edit.cast) {
            return respond_json(stream, "400 Bad Request", &error_json(&error))
                .map(|()| Flow::Serve);
        }
        if let Err(error) = store.save_dub_project(&mut project) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot save the project: {error}")),
            )
            .map(|()| Flow::Serve);
        }
        return match project_json(&project) {
            Ok(answer) => respond_json(stream, "200 OK", &answer).map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot encode the project: {error}")),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path.starts_with("/dub/") && path.contains("/lines/") {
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
        return match dub::promote_take(&state.lines_dir, &active, number) {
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
        };
    }

    if method == "POST" && path.starts_with("/dub/") {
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
                &error_json(&format!("line {line_id} is not part of this render")),
            )
            .map(|()| Flow::Serve);
        }
        let retry = (action == "retry").then(|| line_id.clone());
        let skip = (action == "skip").then(|| line_id.clone());
        let _ = stream.set_write_timeout(Some(DUB_TIMEOUT));
        let request = render_request(&state, retry, skip);
        let result = dub::run(&request);
        let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
        return answered(stream, state, result);
    }

    if method == "GET" && path.starts_with("/dub/") && path.ends_with("/takes") {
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
        return respond_json(stream, "200 OK", &body.to_string()).map(|()| Flow::Serve);
    }

    if method == "GET" && path.starts_with("/dub/") {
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
        return respond_file(stream, &file, &name).map(|()| Flow::Serve);
    }
    respond_json(stream, "404 Not Found", "{\"error\":\"not found\"}").map(|()| Flow::Serve)
}

fn flagged_ids(lines: &[dub::Line]) -> Vec<String> {
    lines
        .iter()
        .filter(|line| !line.skipped && !line.issues.is_empty())
        .filter_map(|line| line.id.clone())
        .collect()
}

fn render_request<'a>(
    state: &'a DubFile,
    retry: Option<String>,
    skip: Option<String>,
) -> dub::Request<'a> {
    dub::Request {
        source: &state.upload,
        from: &state.from,
        to: &state.to,
        out: Some(state.dubbed.clone()),
        srt: Some(state.srt.clone()),
        cues: state.cues.clone(),
        track: Some(state.track.clone()),
        lines_dir: Some(state.lines_dir.clone()),
        work: Some(state.job_dir.join("work")),
        report: Some(state.report.clone()),
        previous: Some(state.report.clone()),
        retry,
        skip,
        keep_background: state.keep_background,
        clean_voice: state.clean_voice,
        duck_floor: state.duck_floor,
        timing: &state.timing,
        fastest: state.fastest,
        slowest: state.slowest,
    }
}

fn answered(
    stream: &mut dyn Stream,
    state: DubFile,
    result: Result<dub::Dub, String>,
) -> Result<Flow, String> {
    match result {
        Ok(result) => {
            let mut updated = state;
            updated.lines = result.lines;
            updated.seconds = result.seconds;
            updated.exports = dub_exports(&result.exports);
            if let Ok(mut job) = dub_jobs::read(&updated.job_dir) {
                job.state = dub_jobs::DONE.to_string();
                job.stage = "done".to_string();
                job.progress = 1.0;
                job.seconds = updated.seconds;
                job.lines = updated.lines.len();
                job.separation = updated.separation.clone();
                job.separation_note = updated.separation_note.clone();
                job.error = None;
                job.exports = updated
                    .exports
                    .iter()
                    .map(|item| dub_jobs::Export {
                        format: item.format.clone(),
                        label: item.label.clone(),
                        name: item.name.clone(),
                    })
                    .collect();
                if let Err(error) = dub_jobs::write(&updated.job_dir, &mut job) {
                    eprintln!("cannot save the line change: {error}");
                }
            }
            if let Ok(mut files) = dub_files().lock() {
                if let Some(slot) = files.iter_mut().find(|file| file.id == updated.id) {
                    *slot = updated.clone();
                }
            }
            if let Some(project_id) = updated.project_id.as_deref() {
                if let Ok(mut store) = ProjectStore::open_default() {
                    if let Ok(Some(mut project)) = store.load_dub_project(project_id) {
                        apply_dub(&mut project, &updated.lines, &updated.to);
                        if let Err(error) = store.save_dub_project(&mut project) {
                            return respond_json(
                                stream,
                                "500 Internal Server Error",
                                &error_json(&format!(
                                    "the line changed, but the project could not be saved: {error}"
                                )),
                            )
                            .map(|()| Flow::Serve);
                        }
                    }
                }
            }
            respond_json(stream, "200 OK", &dub_body(&updated)).map(|()| Flow::Serve)
        }
        Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
            .map(|()| Flow::Serve),
    }
}

#[cfg(test)]
mod tests {
    use super::{flagged_ids, render_request};
    use crate::dub::Line;

    fn line(id: &str, issues: &[&str], skipped: bool) -> Line {
        Line {
            id: Some(id.to_string()),
            issues: issues.iter().map(|one| one.to_string()).collect(),
            skipped,
            ..Line::default()
        }
    }

    #[test]
    fn the_retry_names_only_the_lines_that_were_flagged() {
        let lines = vec![
            line("a", &[], false),
            line("b", &["cut-short"], false),
            line("c", &["speed-capped", "overlong"], false),
            line("d", &["overlong"], true),
        ];
        assert_eq!(
            flagged_ids(&lines),
            vec!["b".to_string(), "c".to_string()],
            "a retry re-renders the flagged lines and nothing else"
        );
    }

    #[test]
    fn a_clean_run_has_nothing_to_retry() {
        assert!(flagged_ids(&[line("a", &[], false)]).is_empty());
    }

    #[test]
    fn a_saved_floor_reaches_the_next_render() {
        let directory = std::env::temp_dir().join(format!("parlo-floor-{}", std::process::id()));
        let file = crate::serve::dub_exports::DubFile {
            id: "j1".to_string(),
            job_dir: directory.clone(),
            upload: directory.join("in.mp4"),
            dubbed: directory.join("out.mp4"),
            srt: directory.join("out.srt"),
            track: directory.join("track.wav"),
            lines_dir: directory.join("lines"),
            report: directory.join("report.json"),
            cues: None,
            name: "out.mp4".to_string(),
            from: "pt".to_string(),
            to: "en".to_string(),
            timing: "natural".to_string(),
            fastest: 1.25,
            slowest: 0.9,
            project_id: None,
            keep_background: true,
            clean_voice: false,
            duck_floor: Some(0.2),
            separation: "off".to_string(),
            separation_note: None,
            seconds: 0.0,
            lines: Vec::new(),
            exports: Vec::new(),
        };
        let request = render_request(&file, Some("l1".to_string()), None);
        assert_eq!(
            request.duck_floor,
            Some(0.2),
            "the floor saved with the run is the one the next render is told"
        );
        assert_eq!(request.retry.as_deref(), Some("l1"));
    }
}
