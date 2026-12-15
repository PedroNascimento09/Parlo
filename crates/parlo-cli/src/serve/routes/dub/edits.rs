// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::auth::authorised;
use crate::serve::dub_exports::{dub_body, dub_exports, remember, DubFile};
use crate::serve::http::{error_json, respond_json, Stream};
use crate::serve::{
    apply_dub, apply_project_edits, project_json, write_cues, Flow, ProjectEdit, DUB_TIMEOUT,
};
use crate::store::Store as ProjectStore;
use crate::{dub, dub_jobs};
use std::fs;
use std::time::Duration;

pub(crate) fn post_project(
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
    let id = path
        .trim_start_matches("/dub/project/")
        .trim_end_matches('/');
    if id.is_empty() {
        return respond_json(stream, "404 Not Found", &error_json("project not found"))
            .map(|()| Flow::Serve);
    }
    let rerender = match id.strip_suffix("/recover") {
        Some(project_id) => Some((project_id, false)),
        None => id
            .strip_suffix("/render")
            .map(|project_id| (project_id, true)),
    };
    if let Some((project_id, force)) = rerender {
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
        if job.state == dub_jobs::DONE && !force {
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
        let cues = if force {
            match write_cues(&directory, project_id, Some(&project)) {
                Ok(path) => path,
                Err(error) => {
                    return respond_json(
                        stream,
                        "500 Internal Server Error",
                        &error_json(&format!("cannot store the edited lines: {error}")),
                    )
                    .map(|()| Flow::Serve);
                }
            }
        } else {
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
            cues
        };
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
        job.stage = "preparing".to_string();
        job.progress = 0.02;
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
        let from = job.from.clone();
        let to = job.to.clone();
        let timing = job.timing.clone();
        let keep_background = job.keep_background;
        let clean_voice = job.clean_voice;
        let duck_floor = job.duck_floor;
        let fastest = job.fastest;
        let slowest = job.slowest;
        let mut on_progress = |stage: &str, progress: f64| {
            job.stage = stage.to_string();
            job.progress = progress;
            if let Err(error) = dub_jobs::write(&directory, &mut job) {
                eprintln!("cannot save the render progress: {error}");
            }
        };
        let result = dub::run_with_progress(
            &dub::Request {
                source: &source,
                from: &from,
                to: &to,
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
                keep_background,
                clean_voice,
                duck_floor,
                timing: &timing,
                fastest,
                slowest,
            },
            Some(&mut on_progress),
        );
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
        return respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve);
    }
    if let Err(error) = store.save_dub_project(&mut project) {
        return respond_json(
            stream,
            "500 Internal Server Error",
            &error_json(&format!("cannot save the project: {error}")),
        )
        .map(|()| Flow::Serve);
    }
    match project_json(&project) {
        Ok(answer) => respond_json(stream, "200 OK", &answer).map(|()| Flow::Serve),
        Err(error) => respond_json(
            stream,
            "500 Internal Server Error",
            &error_json(&format!("cannot encode the project: {error}")),
        )
        .map(|()| Flow::Serve),
    }
}
