// SPDX-License-Identifier: AGPL-3.0-only

use crate::dub_jobs;
use crate::serve::auth::authorised;
use crate::serve::dub_exports::{dub_files, projects_body};
use crate::serve::http::{error_json, respond_json, Stream};
use crate::serve::{project_json, Flow};
use crate::store::Store as ProjectStore;
use std::fs;

pub(crate) fn get_project(
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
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
    }
}

pub(crate) fn get_projects(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    _body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    match projects_body() {
        Ok(body) => respond_json(stream, "200 OK", &body).map(|()| Flow::Serve),
        Err(error) => respond_json(
            stream,
            "500 Internal Server Error",
            &error_json(&format!("cannot list the projects: {error}")),
        )
        .map(|()| Flow::Serve),
    }
}

pub(crate) fn delete_project(
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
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
    respond_json(stream, "200 OK", "{\"removed\":true}").map(|()| Flow::Serve)
}
