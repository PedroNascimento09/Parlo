// SPDX-License-Identifier: AGPL-3.0-only
use std::path::{Path, PathBuf};

use super::super::auth::authorised;
use super::super::http::respond_json;
use super::super::Flow;
use crate::project;
use crate::serve::http::Stream;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Option<Result<Flow, String>> {
    if path != "/projects" && !path.starts_with("/projects/") {
        return None;
    }
    Some(handle(method, path, stream, headers, token, body))
}

fn failure(stream: &mut dyn Stream, status: &str, error: &str) -> Result<Flow, String> {
    respond_json(
        stream,
        status,
        &serde_json::json!({ "error": error }).to_string(),
    )
    .map(|()| Flow::Serve)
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
        return failure(stream, "401 Unauthorized", "wrong token");
    }
    let folder = project::folder();
    let request: serde_json::Value = if body.is_empty() {
        serde_json::Value::Null
    } else {
        match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return failure(
                    stream,
                    "400 Bad Request",
                    &format!("this is not JSON: {error}"),
                )
            }
        }
    };
    let text = |key: &str| -> Option<String> {
        request
            .get(key)
            .and_then(|value| value.as_str())
            .map(str::to_string)
    };
    if method == "GET" && path == "/projects" {
        return match project::list_in(&folder) {
            Ok(names) => respond_json(
                stream,
                "200 OK",
                &serde_json::json!({ "projects": names, "active": project::active() }).to_string(),
            )
            .map(|()| Flow::Serve),
            Err(error) => failure(stream, "500 Internal Server Error", &error),
        };
    }
    if method == "POST" && path == "/projects/active" {
        let name = text("name").unwrap_or_default();
        return match project::set_active(&name) {
            Ok(active) => respond_json(
                stream,
                "200 OK",
                &serde_json::json!({ "active": active }).to_string(),
            )
            .map(|()| Flow::Serve),
            Err(error) => failure(stream, "400 Bad Request", &error),
        };
    }
    if method == "POST" && path == "/projects" {
        let Some(name) = text("name") else {
            return failure(
                stream,
                "400 Bad Request",
                "A project needs a name. Type one and create it again.",
            );
        };
        return match project::create_in(&folder, &name) {
            Ok(project) => respond_json(
                stream,
                "201 Created",
                &serde_json::to_string(&project).unwrap_or_default(),
            )
            .map(|()| Flow::Serve),
            Err(error) => failure(stream, "400 Bad Request", &error),
        };
    }
    let rest = path.trim_start_matches("/projects/");
    let (name, action) = match rest.split_once('/') {
        Some((name, action)) => (percent(name), Some(action)),
        None => (percent(rest), None),
    };
    if name.is_empty() {
        return failure(stream, "404 Not Found", "there is no project here");
    }
    match (method, action) {
        ("GET", None) => match project::open_in(&folder, &name) {
            Ok(project) => {
                let problems = project::problems_in(&folder, &name).unwrap_or_default();
                let payload = serde_json::json!({ "project": project, "problems": problems });
                respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve)
            }
            Err(error) => failure(stream, "404 Not Found", &error),
        },
        ("POST", Some("add")) => {
            let Some(file) = text("path") else {
                return failure(stream, "400 Bad Request", "add needs a path");
            };
            let role = text("role").unwrap_or_else(|| "audio".to_string());
            let notes = text("notes");
            match project::add_in(&folder, &name, Path::new(&file), &role, notes.as_deref()) {
                Ok(project) => respond_json(
                    stream,
                    "200 OK",
                    &serde_json::to_string(&project).unwrap_or_default(),
                )
                .map(|()| Flow::Serve),
                Err(error) => failure(stream, "400 Bad Request", &error),
            }
        }
        ("POST", Some("remove")) => {
            let Some(file) = text("path") else {
                return failure(stream, "400 Bad Request", "remove needs a path");
            };
            match project::remove_in(&folder, &name, Path::new(&file)) {
                Ok(project) => respond_json(
                    stream,
                    "200 OK",
                    &serde_json::to_string(&project).unwrap_or_default(),
                )
                .map(|()| Flow::Serve),
                Err(error) => failure(stream, "400 Bad Request", &error),
            }
        }
        ("POST", Some("export")) => {
            let Some(into) = text("to") else {
                return failure(stream, "400 Bad Request", "export needs a folder in to");
            };
            match project::export_in(&folder, &name, &PathBuf::from(&into)) {
                Ok(project) => respond_json(
                    stream,
                    "200 OK",
                    &serde_json::json!({ "exported": project, "into": into }).to_string(),
                )
                .map(|()| Flow::Serve),
                Err(error) => failure(stream, "400 Bad Request", &error),
            }
        }
        _ => failure(stream, "405 Method Not Allowed", "ask with GET or POST"),
    }
}

fn percent(value: &str) -> String {
    super::super::http::percent_decode(value)
}
