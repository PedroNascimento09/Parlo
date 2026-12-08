// SPDX-License-Identifier: AGPL-3.0-only

mod edits;
mod help;
mod import;
mod lines;
mod projects;

#[cfg(test)]
mod tests;

use super::super::http::{respond_json, Stream};
use super::super::Flow;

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
        return import::post_import(stream, headers, token, body);
    }

    if method == "GET" && path.starts_with("/dub/project/") && path.ends_with("/steps") {
        return import::get_steps(path, stream, headers, token, body);
    }

    if method == "GET" && path.starts_with("/dub/project/") && path.ends_with("/segments") {
        return import::get_segments(path, stream, headers, token, body);
    }

    if method == "GET" && path.starts_with("/dub/project/") {
        return projects::get_project(path, stream, headers, token);
    }

    if method == "GET" && path == "/dub/projects" {
        return projects::get_projects(stream, headers, token, body);
    }

    if method == "DELETE" && path.starts_with("/dub/project/") {
        return projects::delete_project(path, stream, headers, token);
    }

    if method == "POST" && path.starts_with("/dub/project/") {
        return edits::post_project(path, stream, headers, token, body);
    }

    if method == "POST" && path.starts_with("/dub/") && path.contains("/lines/") {
        return lines::post_line(path, stream, headers, token, body);
    }

    if method == "POST" && path.starts_with("/dub/") {
        return lines::post_dub(path, stream, headers, token);
    }

    if method == "GET" && path.starts_with("/dub/") && path.ends_with("/takes") {
        return lines::get_takes(path, stream, headers, token, body);
    }

    if method == "GET" && path.starts_with("/dub/") {
        return lines::get_dub(path, stream);
    }
    respond_json(stream, "404 Not Found", "{\"error\":\"not found\"}").map(|()| Flow::Serve)
}
