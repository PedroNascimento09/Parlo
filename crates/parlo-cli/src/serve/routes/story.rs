// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, header, percent_decode, respond_json};
use super::super::{respond_file, Flow};
use crate::serve::http::Stream;
use crate::story;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Option<Result<Flow, String>> {
    if path != "/stories" && !path.starts_with("/stories/") {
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
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    if method == "GET" && path == "/stories" {
        return match story::list() {
            Ok(stories) => {
                let body = serde_json::json!({ "stories": stories }).to_string();
                respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
            }
            Err(error) => failure(stream, "500 Internal Server Error", &error),
        };
    }
    if method == "GET" && path == "/stories/voices" {
        let body = serde_json::json!({ "voices": story::voices() }).to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }
    if method == "POST" && path == "/stories/import" {
        let request: serde_json::Value = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return failure(
                    stream,
                    "400 Bad Request",
                    &format!("this is not JSON: {error}"),
                )
            }
        };
        let Some(file) = request.get("path").and_then(|value| value.as_str()) else {
            return failure(
                stream,
                "400 Bad Request",
                "There is no file to import. Choose a file and try again.",
            );
        };
        let title = request.get("title").and_then(|value| value.as_str());
        let author = request.get("author").and_then(|value| value.as_str());
        let language = request
            .get("language")
            .and_then(|value| value.as_str())
            .unwrap_or("pt");
        return match crate::story::import(std::path::Path::new(file), title, author, language) {
            Ok(story) => respond_json(
                stream,
                "201 Created",
                &serde_json::to_string(&story).unwrap_or_default(),
            )
            .map(|()| Flow::Serve),
            Err(error) => failure(stream, "400 Bad Request", &error),
        };
    }
    if method == "POST" && path == "/stories/inspect" {
        if let Some(name) = header(headers, "x-parlo-filename") {
            return inspect_upload(stream, &percent_decode(&name), headers, body);
        }
        let request: serde_json::Value = match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => {
                return failure(
                    stream,
                    "400 Bad Request",
                    &format!("this is not JSON: {error}"),
                )
            }
        };
        let text_of = |name: &str| request.get(name).and_then(|value| value.as_str());
        let wanted = text_of("path").map(std::path::Path::new);
        return match story::preview(
            wanted,
            text_of("text"),
            text_of("title"),
            text_of("author"),
            text_of("language").unwrap_or("pt"),
        ) {
            Ok(story) => respond_json(
                stream,
                "200 OK",
                &serde_json::to_string(&story).unwrap_or_default(),
            )
            .map(|()| Flow::Serve),
            Err(error) => failure(stream, "400 Bad Request", &error),
        };
    }
    if method == "POST" && path == "/stories" {
        let request = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return failure(
                    stream,
                    "400 Bad Request",
                    &format!("the story request is not valid JSON: {error}"),
                )
            }
        };
        return match story::create(request) {
            Ok(story) => {
                let body = serde_json::to_string(&story).unwrap_or_else(|_| "{}".to_string());
                respond_json(stream, "201 Created", &body).map(|()| Flow::Serve)
            }
            Err(error) => failure(stream, "400 Bad Request", &error),
        };
    }
    let rest = &path["/stories/".len()..];
    if method == "POST" && rest.ends_with("/render") && !rest.contains("/lines/") {
        let id = rest.trim_end_matches("/render");
        return match story::start(id) {
            Ok(story) => {
                let body = serde_json::to_string(&story).unwrap_or_else(|_| "{}".to_string());
                respond_json(stream, "202 Accepted", &body).map(|()| Flow::Serve)
            }
            Err(error) => failure(stream, "409 Conflict", &error),
        };
    }
    if (method == "PUT" || method == "POST") && !rest.contains('/') {
        let request = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return failure(
                    stream,
                    "400 Bad Request",
                    &format!("the story request is not valid JSON: {error}"),
                )
            }
        };
        return match story::update(rest, request) {
            Ok(story) => {
                let body = serde_json::to_string(&story).unwrap_or_else(|_| "{}".to_string());
                respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
            }
            Err(error) => failure(stream, "400 Bad Request", &error),
        };
    }
    if method == "POST" {
        if let Some(id) = rest.strip_suffix("/chapters/reorder") {
            let request: serde_json::Value = match serde_json::from_slice(body) {
                Ok(value) => value,
                Err(error) => {
                    return failure(
                        stream,
                        "400 Bad Request",
                        &format!("the chapter order is not valid JSON: {error}"),
                    )
                }
            };
            let Some(order) = request.get("order").and_then(|value| value.as_array()) else {
                return failure(
                    stream,
                    "400 Bad Request",
                    "send the chapter order as a list",
                );
            };
            let Some(order) = order
                .iter()
                .map(|value| value.as_u64())
                .collect::<Option<Vec<u64>>>()
            else {
                return failure(
                    stream,
                    "400 Bad Request",
                    "a chapter order is a list of numbers",
                );
            };
            let order: Vec<usize> = order.into_iter().map(|index| index as usize).collect();
            return match story::reorder_chapters(id, &order) {
                Ok(story) => {
                    let body = serde_json::to_string(&story).unwrap_or_else(|_| "{}".to_string());
                    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
                }
                Err(error) => failure(stream, "400 Bad Request", &error),
            };
        }
        if let Some((id, line)) = rest.split_once("/lines/") {
            if let Some(line) = line.strip_suffix("/render") {
                return match story::render_line(id, line) {
                    Ok(render) => {
                        let body = serde_json::json!({
                            "seconds": render.seconds,
                            "lines": render.lines,
                        })
                        .to_string();
                        respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
                    }
                    Err(error) => failure(stream, "400 Bad Request", &error),
                };
            }
            if let Some(line) = line.strip_suffix("/take") {
                let request: serde_json::Value = match serde_json::from_slice(body) {
                    Ok(value) => value,
                    Err(_) => serde_json::Value::Null,
                };
                let Some(index) = request.get("index").and_then(|value| value.as_u64()) else {
                    return failure(stream, "400 Bad Request", "a take is a number");
                };
                return match story::pick_take(id, line, index as usize) {
                    Ok(()) => respond_json(stream, "200 OK", "{\"ok\":true}").map(|()| Flow::Serve),
                    Err(error) => failure(stream, "400 Bad Request", &error),
                };
            }
        }
    }
    if method == "DELETE" && !rest.is_empty() && !rest.contains('/') {
        return match story::remove(rest) {
            Ok(()) => respond_json(stream, "200 OK", "{\"ok\":true}").map(|()| Flow::Serve),
            Err(error) => failure(stream, "404 Not Found", &error),
        };
    }
    if method == "DELETE" {
        if let Some((id, chapter)) = rest.split_once("/chapters/") {
            return match story::remove_chapter(id, chapter) {
                Ok(story) => {
                    let body = serde_json::to_string(&story).unwrap_or_else(|_| "{}".to_string());
                    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
                }
                Err(error) => failure(stream, "400 Bad Request", &error),
            };
        }
        if let Some((id, line)) = rest.split_once("/lines/") {
            if let Some((line, take)) = line.split_once("/take/") {
                let Ok(index) = take.parse::<usize>() else {
                    return failure(stream, "400 Bad Request", "a take is a number");
                };
                return match story::drop_take(id, line, index) {
                    Ok(()) => respond_json(stream, "200 OK", "{\"ok\":true}").map(|()| Flow::Serve),
                    Err(error) => failure(stream, "400 Bad Request", &error),
                };
            }
        }
    }
    if method == "GET" {
        if let Some(id) = rest.strip_suffix("/epub") {
            return match story::epub(id) {
                Ok((path, name)) => respond_file(stream, &path, &name).map(|()| Flow::Serve),
                Err(error) => failure(stream, "404 Not Found", &error),
            };
        }
        if let Some(id) = rest.strip_suffix("/audiobook") {
            return match story::audiobook(id) {
                Ok((path, name)) => respond_file(stream, &path, &name).map(|()| Flow::Serve),
                Err(error) => failure(stream, "409 Conflict", &error),
            };
        }
        if let Some((id, line)) = rest.split_once("/lines/") {
            if let Some((line, take)) = line.split_once("/takes/") {
                let Ok(index) = take.parse::<usize>() else {
                    return failure(stream, "400 Bad Request", "a take is a number");
                };
                return match story::take_audio(id, line, index) {
                    Ok((path, name)) => respond_file(stream, &path, &name).map(|()| Flow::Serve),
                    Err(error) => failure(stream, "404 Not Found", &error),
                };
            }
            return match story::line_audio(id, line) {
                Ok((path, name)) => respond_file(stream, &path, &name).map(|()| Flow::Serve),
                Err(error) => failure(stream, "404 Not Found", &error),
            };
        }
        if rest.is_empty() || rest.contains('/') {
            return missing(stream);
        }
        return match story::get(rest) {
            Ok(story) => {
                let body = serde_json::to_string(&story).unwrap_or_else(|_| "{}".to_string());
                respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
            }
            Err(error) => failure(stream, "404 Not Found", &error),
        };
    }
    missing(stream)
}

fn inspect_upload(
    stream: &mut dyn Stream,
    name: &str,
    headers: &[(String, String)],
    body: &[u8],
) -> Result<Flow, String> {
    if body.is_empty() {
        return failure(
            stream,
            "400 Bad Request",
            "That file has no words in it. Pick another file.",
        );
    }
    let book = std::path::Path::new(name)
        .file_name()
        .map(|part| part.to_string_lossy().to_string())
        .unwrap_or_else(|| "book.txt".to_string());
    let language = header(headers, "x-parlo-language")
        .map(|value| percent_decode(&value))
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "pt".to_string());
    let folder = std::env::temp_dir().join(format!("parlo-book-{}", std::process::id()));
    let temporary = folder.join(&book);
    let ready = std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&temporary, body));
    if let Err(error) = ready {
        return failure(
            stream,
            "500 Internal Server Error",
            &format!("That file could not be read: {error}. Pick another file."),
        );
    }
    let outcome = crate::story::preview(Some(&temporary), None, None, None, &language);
    let _ = std::fs::remove_dir_all(&folder);
    match outcome {
        Ok(mut story) => {
            story.comment = Some(format!("imported from {book}"));
            respond_json(
                stream,
                "200 OK",
                &serde_json::to_string(&story).unwrap_or_default(),
            )
            .map(|()| Flow::Serve)
        }
        Err(error) => failure(stream, "400 Bad Request", &error),
    }
}

fn failure(stream: &mut dyn Stream, status: &str, error: &str) -> Result<Flow, String> {
    respond_json(stream, status, &error_json(error)).map(|()| Flow::Serve)
}

fn missing(stream: &mut dyn Stream) -> Result<Flow, String> {
    failure(stream, "404 Not Found", "story not found")
}
