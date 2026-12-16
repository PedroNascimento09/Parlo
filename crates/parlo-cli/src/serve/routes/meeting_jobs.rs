// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;

use super::super::auth::authorised;
use super::super::http::{error_json, header, percent_decode, respond_json, Stream};
use super::super::{json_string, Flow, Session};
use crate::meeting_jobs;

fn fail(stream: &mut dyn Stream, status: &str, message: &str) -> Result<Flow, String> {
    respond_json(stream, status, &error_json(message)).map(|()| Flow::Serve)
}

fn job_json(job: &meeting_jobs::Job) -> String {
    serde_json::to_string(job).unwrap_or_else(|_| "{}".to_string())
}

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    if method == "POST" && path == "/meeting/file" {
        return Some(upload(stream, headers, token, body, session));
    }
    if method == "GET" && path == "/meeting/jobs" {
        return Some(list(stream, headers, token));
    }
    if method == "GET" && path.starts_with("/meeting/jobs/") {
        return Some(read(stream, headers, token, path));
    }
    if method == "POST" && path.starts_with("/meeting/jobs/") {
        return Some(post_job(stream, headers, token, path, session));
    }
    if method == "DELETE" && path.starts_with("/meeting/jobs/") {
        return Some(delete(stream, headers, token, path));
    }
    None
}

fn upload(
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
    if body.is_empty() {
        return fail(
            stream,
            "400 Bad Request",
            "That file has no audio in it. Pick another file.",
        );
    }
    let filename = header(headers, "x-parlo-filename")
        .map(|value| percent_decode(&value))
        .unwrap_or_else(|| "recording.wav".to_string());
    let clean = filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("recording.wav")
        .trim()
        .to_string();
    let Some(extension) = meeting_jobs::extension(&clean) else {
        return fail(
            stream,
            "400 Bad Request",
            "Parlo reads wav, mp3, m4a, ogg, opus, flac and video files such as mp4, mov, webm and mkv.",
        );
    };
    let speakers = match header(headers, "x-parlo-speakers") {
        Some(raw) if !raw.trim().is_empty() => match raw.trim().parse::<usize>() {
            Ok(count) if (1..=20).contains(&count) => Some(count),
            _ => {
                return fail(
                    stream,
                    "400 Bad Request",
                    "a speaker count must be between 1 and 20",
                )
            }
        },
        _ => None,
    };
    let language = match header(headers, "x-parlo-language") {
        Some(raw) if !raw.trim().is_empty() && raw.trim() != "auto" => {
            let code = raw.trim().to_ascii_lowercase();
            if !crate::recommend::PRESENTED.contains(&code.as_str()) {
                return fail(
                    stream,
                    "400 Bad Request",
                    &format!(
                        "the language must be auto or one Parlo writes down: {}",
                        crate::recommend::PRESENTED.join(", ")
                    ),
                );
            }
            Some(code)
        }
        _ => None,
    };
    let requested = header(headers, "x-parlo-job")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let id = match requested {
        Some(value) => {
            if !meeting_jobs::valid_id(&value) {
                return fail(stream, "400 Bad Request", "the job id is not valid");
            }
            value
        }
        None => format!("j{}", &super::super::new_token()?[..16]),
    };
    let directory = match meeting_jobs::dir(&id) {
        Ok(directory) => directory,
        Err(error) => return fail(stream, "400 Bad Request", &error),
    };
    if directory.exists() {
        return fail(stream, "409 Conflict", "that job id is already in use");
    }
    let title = header(headers, "x-parlo-title")
        .map(|value| percent_decode(&value))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(120).collect::<String>())
        .unwrap_or_else(|| meeting_jobs::title_from(&clean));
    if let Err(error) = fs::create_dir_all(&directory) {
        return fail(
            stream,
            "500 Internal Server Error",
            &format!("cannot create the job folder: {error}"),
        );
    }
    let source = directory.join(format!("source.{extension}"));
    if let Err(error) = fs::write(&source, body) {
        let _ = fs::remove_dir_all(&directory);
        return fail(
            stream,
            "500 Internal Server Error",
            &format!("cannot keep the recording: {error}"),
        );
    }
    let mut job = meeting_jobs::new_job(&id, &title, &clean, &extension, speakers, language);
    if let Err(error) = meeting_jobs::write(&directory, &mut job) {
        let _ = fs::remove_dir_all(&directory);
        return fail(stream, "500 Internal Server Error", &error);
    }
    let flag = meeting_jobs::begin(&id);
    println!("meeting file {title}");
    meeting_jobs::run(session, &directory, &mut job, &source, &flag);
    respond_json(stream, "200 OK", &job_json(&job)).map(|()| Flow::Serve)
}

fn list(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let jobs = meeting_jobs::list();
    let body = serde_json::json!(jobs).to_string();
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}

fn read(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    path: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let id = path
        .trim_start_matches("/meeting/jobs/")
        .trim_end_matches('/');
    match meeting_jobs::read_job(id) {
        Ok(job) => respond_json(stream, "200 OK", &job_json(&job)).map(|()| Flow::Serve),
        Err(error) => fail(stream, "404 Not Found", &error),
    }
}

fn post_job(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    path: &str,
    session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let rest = path.trim_start_matches("/meeting/jobs/");
    if let Some(id) = rest.strip_suffix("/cancel") {
        let id = id.trim_end_matches('/');
        let _ = meeting_jobs::read_job(id);
        let cancelled = meeting_jobs::cancel(id);
        let body = serde_json::json!({ "id": id, "cancelling": cancelled }).to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }
    if let Some(id) = rest.strip_suffix("/retry") {
        let id = id.trim_end_matches('/');
        let directory = match meeting_jobs::dir(id) {
            Ok(directory) => directory,
            Err(error) => return fail(stream, "400 Bad Request", &error),
        };
        let mut job = match meeting_jobs::read_job(id) {
            Ok(job) => job,
            Err(error) => return fail(stream, "404 Not Found", &error),
        };
        if meeting_jobs::is_active(id) {
            return fail(stream, "409 Conflict", "that job is already working");
        }
        if job.state == "done" {
            return fail(stream, "409 Conflict", "that job is already done");
        }
        let Some(source) = meeting_jobs::source_file(&directory) else {
            return fail(
                stream,
                "404 Not Found",
                "the saved recording is gone; add the file again",
            );
        };
        job.state = "running".to_string();
        job.stage = "reading".to_string();
        job.progress = 0.02;
        job.steps = meeting_jobs::new_job(
            &job.id,
            &job.title,
            &job.filename,
            &job.source_ext,
            job.speakers,
            job.language.clone(),
        )
        .steps;
        job.meeting_id = None;
        job.error = None;
        job.note = None;
        if let Err(error) = meeting_jobs::write(&directory, &mut job) {
            return fail(stream, "500 Internal Server Error", &error);
        }
        let flag = meeting_jobs::begin(id);
        meeting_jobs::run(session, &directory, &mut job, &source, &flag);
        return respond_json(stream, "200 OK", &job_json(&job)).map(|()| Flow::Serve);
    }
    let body = format!(
        "{{\"error\":{},\"id\":{}}}",
        json_string("no such action for a job"),
        json_string(rest.trim_end_matches('/'))
    );
    respond_json(stream, "404 Not Found", &body).map(|()| Flow::Serve)
}

fn delete(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    path: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let id = path
        .trim_start_matches("/meeting/jobs/")
        .trim_end_matches('/');
    match meeting_jobs::remove(id) {
        Ok(()) => {
            let body = serde_json::json!({ "deleted": true, "id": id }).to_string();
            respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
        }
        Err(error) => fail(stream, "409 Conflict", &error),
    }
}
