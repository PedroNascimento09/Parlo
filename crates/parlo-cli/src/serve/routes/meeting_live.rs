// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, header, respond_json};
use super::super::{json_string, meeting_json, rooms, Flow, Session};
use crate::serve::http::Stream;
use parlo_core::wav::read_pcm16;

struct Live {
    id: String,
    seen: std::time::Instant,
}

static LIVE: std::sync::Mutex<Option<Live>> = std::sync::Mutex::new(None);

pub(crate) fn touch_live(id: &str) {
    if let Ok(mut slot) = LIVE.lock() {
        *slot = Some(Live {
            id: id.to_string(),
            seen: std::time::Instant::now(),
        });
    }
}

pub(crate) fn end_live() {
    if let Ok(mut slot) = LIVE.lock() {
        *slot = None;
    }
}

pub(crate) fn live_json() -> serde_json::Value {
    let found = LIVE.lock().ok().and_then(|slot| {
        slot.as_ref()
            .filter(|live| live.seen.elapsed().as_secs() < 45)
            .map(|live| live.id.clone())
    });
    let Some(id) = found else {
        return serde_json::json!({ "live": false });
    };
    match crate::meeting::load(&id) {
        Ok(meeting) => serde_json::json!({
            "live": true,
            "id": meeting.id,
            "title": meeting.title,
            "started_at": meeting.started_at,
            "lines": meeting.segments.len(),
        }),
        Err(_) => serde_json::json!({ "live": false }),
    }
}

const PATHS: [&str; 20] = [
    "/meeting/manual",
    "/meeting/edit",
    "/meeting/track",
    "/meeting/done",
    "/meeting/system/start",
    "/meeting/system/stop",
    "/meeting/followup",
    "/meeting/window",
    "/meeting/title",
    "/meeting/summary",
    "/meetings/clear",
    "/meeting/finish",
    "/meeting/import",
    "/meeting/name",
    "/meeting/delete",
    "/meeting/start",
    "/meeting/segment",
    "/meeting/ask",
    "/meeting/audio",
    "/meeting/live",
];

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    if method != "POST" || !(PATHS.contains(&path) || path == "/memory/ask") {
        return None;
    }
    Some(handle(method, path, stream, headers, token, body, session))
}

fn handle(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if method == "POST" && path == "/meeting/window" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = header(headers, "x-parlo-meeting")
            .unwrap_or_default()
            .trim()
            .to_string();
        let at_ms = header(headers, "x-parlo-at")
            .unwrap_or_default()
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
        let mut meeting = match crate::meeting::load(&id) {
            Ok(meeting) => meeting,
            Err(error) => {
                return respond_json(stream, "404 Not Found", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
        };
        let wav = match read_pcm16(body) {
            Ok(wav) => wav,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json(&format!("bad wav: {error}")),
                )
                .map(|()| Flow::Serve);
            }
        };
        if wav.format.channels() != 1
            || wav.format.sample_rate() != 16_000
            || wav.samples.is_empty()
        {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json("input must be 16 kHz mono pcm16"),
            )
            .map(|()| Flow::Serve);
        }
        let mut pcm16 = Vec::with_capacity(wav.samples.len() * 2);
        for sample in &wav.samples {
            let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            pcm16.extend_from_slice(&value.to_le_bytes());
        }
        let text = match session.dictate(&pcm16) {
            Ok(text) => text.trim().to_string(),
            Err(error) => {
                return respond_json(stream, "500 Internal Server Error", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
        };
        if text.is_empty() {
            return respond_json(stream, "200 OK", "{\"text\":\"\",\"speaker\":\"\"}")
                .map(|()| Flow::Serve);
        }
        let hint = meeting.speaker_hint;
        let system = header(headers, "x-parlo-source")
            .map(|source| source.trim().eq_ignore_ascii_case("system"))
            .unwrap_or(false);
        let room = if system {
            format!("{id}/system")
        } else {
            id.clone()
        };
        let fallback = if system { "Them" } else { "Mic" };
        let label = match session.embed(&pcm16) {
            Ok(vector) => rooms()
                .lock()
                .ok()
                .and_then(|mut open| {
                    open.entry(room)
                        .or_insert_with(|| match hint {
                            Some(count) => crate::speakers::Room::with_limit(count),
                            None => crate::speakers::Room::new(),
                        })
                        .label(&vector)
                        .ok()
                })
                .map(|label| {
                    if system {
                        label.replace("Mic", fallback).replace("Speaker", fallback)
                    } else {
                        label
                    }
                })
                .unwrap_or_else(|| fallback.to_string()),
            Err(_) => fallback.to_string(),
        };
        if let Err(error) = crate::meeting::append(&mut meeting, &label, &text, at_ms) {
            return respond_json(stream, "400 Bad Request", &error_json(&error))
                .map(|()| Flow::Serve);
        }
        for named in crate::speakers::infer(&meeting.segments) {
            let _ = crate::meeting::name_speaker(
                &mut meeting,
                &named.speaker,
                Some(&named.name),
                &named.evidence,
            );
        }
        return match crate::meeting::save(&meeting) {
            Ok(()) => respond_json(
                stream,
                "200 OK",
                &format!(
                    "{{\"text\":\"{}\",\"speaker\":\"{}\",\"meeting\":{}}}",
                    json_string(&text),
                    json_string(&label),
                    meeting_json(meeting)
                ),
            )
            .map(|()| Flow::Serve),
            Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
                .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/meeting/system/start" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value =
            serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
        let id = request
            .get("id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        let started_at = match crate::meeting::load(id) {
            Ok(meeting) => meeting.started_at,
            Err(_) => {
                return respond_json(
                    stream,
                    "404 Not Found",
                    "{\"error\":\"there is no meeting to listen to\"}",
                )
                .map(|()| Flow::Serve);
            }
        };
        let host = header(headers, "host")
            .unwrap_or_default()
            .trim()
            .to_string();
        let host = if host.is_empty() {
            "127.0.0.1".to_string()
        } else {
            host
        };
        return match crate::meet_system::start(id, &host, token, started_at) {
            Ok(()) => respond_json(stream, "200 OK", "{\"capturing\":true}").map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "409 Conflict",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/meeting/live" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value =
            serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
        let id = request
            .get("id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if id.is_empty() {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json("no meeting is running"),
            )
            .map(|()| Flow::Serve);
        }
        touch_live(&id);
        return respond_json(stream, "200 OK", "{\"live\":true}").map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/meeting/track" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = header(headers, "x-parlo-meeting")
            .unwrap_or_default()
            .trim()
            .to_string();
        let at_ms = header(headers, "x-parlo-at")
            .unwrap_or_default()
            .trim()
            .parse::<u64>()
            .unwrap_or(u64::MAX);
        let track = header(headers, "x-parlo-track")
            .unwrap_or_default()
            .trim()
            .to_string();
        if id.is_empty() || at_ms == u64::MAX {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json("a track chunk needs the meeting, the track and the moment"),
            )
            .map(|()| Flow::Serve);
        }
        return match crate::meeting::live::save_track(&id, &track, at_ms, body) {
            Ok(()) => respond_json(
                stream,
                "200 OK",
                &format!("{{\"stored\":true,\"at_ms\":{at_ms}}}"),
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path == "/meeting/audio" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = header(headers, "x-parlo-meeting")
            .unwrap_or_default()
            .trim()
            .to_string();
        let at_ms = header(headers, "x-parlo-at")
            .unwrap_or_default()
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
        if id.is_empty() || at_ms == 0 {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json("a clip needs the meeting and the moment"),
            )
            .map(|()| Flow::Serve);
        }
        return match crate::meeting::save_clip(&id, at_ms, body) {
            Ok(()) => respond_json(
                stream,
                "200 OK",
                &format!("{{\"stored\":true,\"at_ms\":{at_ms}}}"),
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path == "/meeting/system/stop" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        return respond_json(
            stream,
            "200 OK",
            &format!("{{\"capturing\":{}}}", crate::meet_system::stop()),
        )
        .map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/meeting/summary" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value =
            serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
        let id = request
            .get("id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_string();
        let meeting = if id.is_empty() {
            crate::meeting::list().into_iter().next()
        } else {
            crate::meeting::load(&id).ok()
        };
        let Some(meeting) = meeting else {
            return respond_json(
                stream,
                "404 Not Found",
                "{\"error\":\"there is no meeting to summarise\"}",
            )
            .map(|()| Flow::Serve);
        };
        let settings = crate::config::load().intelligence;
        let model = if settings.local_model.trim().is_empty() {
            "local-model".to_string()
        } else {
            settings.local_model.clone()
        };
        let body = crate::summary::answer(&meeting, &settings.local_url, &model);
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/meeting/followup" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value =
            serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
        let id = request
            .get("id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        let Some(meeting) = crate::meeting::load(id).ok() else {
            return respond_json(
                stream,
                "404 Not Found",
                "{\"error\":\"there is no meeting to write a follow-up about\"}",
            )
            .map(|()| Flow::Serve);
        };
        let settings = crate::config::load().intelligence;
        let model = if settings.local_model.trim().is_empty() {
            "local-model".to_string()
        } else {
            settings.local_model.clone()
        };
        let body = crate::summary::followup_answer(&meeting, &settings.local_url, &model);
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/meetings/clear" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        return match crate::meeting::clear() {
            Ok(()) => respond_json(stream, "200 OK", "{\"cleared\":true}").map(|()| Flow::Serve),
            Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
                .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/meeting/finish" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value =
            serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
        let id = request
            .get("id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        crate::meet_system::stop_for(&id);
        end_live();
        let mut meeting = match crate::meeting::load(&id) {
            Ok(meeting) => meeting,
            Err(error) => {
                return respond_json(stream, "404 Not Found", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
        };
        if meeting.title == "Meeting" {
            if let Some(title) = crate::meeting::suggested_title(&meeting) {
                meeting.title = title;
                let _ = crate::meeting::save(&meeting);
            }
        }
        if meeting.segments.is_empty() {
            return match crate::meeting::delete(&id) {
                Ok(()) => respond_json(stream, "200 OK", "{\"kept\":false}").map(|()| Flow::Serve),
                Err(error) => {
                    respond_json(stream, "500 Internal Server Error", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            };
        }
        if let Err(error) = crate::meeting::live::mix(&id) {
            println!("meeting recording: {error}");
        }
        let answer =
            serde_json::json!({ "kept": true, "id": meeting.id, "lines": meeting.segments.len() });
        return respond_json(stream, "200 OK", &answer.to_string()).map(|()| Flow::Serve);
    }

    if method == "POST"
        && (path == "/meeting/import"
            || path == "/meeting/name"
            || path == "/meeting/delete"
            || path == "/meeting/title"
            || path == "/meeting/edit"
            || path == "/meeting/done"
            || path == "/meeting/manual")
    {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve);
            }
        };
        let field = |name: &str| {
            request
                .get(name)
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .trim()
                .to_string()
        };

        if path == "/meeting/import" {
            let mut meeting = match crate::meeting::import(&field("title"), &field("text")) {
                Ok(meeting) => meeting,
                Err(error) => {
                    return respond_json(stream, "400 Bad Request", &error_json(&error))
                        .map(|()| Flow::Serve);
                }
            };
            crate::meeting::infer_names(&mut meeting);
            if let Err(error) = crate::meeting::save(&meeting) {
                return respond_json(stream, "500 Internal Server Error", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
            return respond_json(stream, "200 OK", &meeting_json(meeting).to_string())
                .map(|()| Flow::Serve);
        }

        if path == "/meeting/title" {
            let mut meeting = match crate::meeting::load(&field("id")) {
                Ok(meeting) => meeting,
                Err(error) => {
                    return respond_json(stream, "404 Not Found", &error_json(&error))
                        .map(|()| Flow::Serve);
                }
            };
            let title = field("title");
            if title.is_empty() {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json("A meeting needs a name. Type one and start it again."),
                )
                .map(|()| Flow::Serve);
            }
            meeting.title = title;
            return match crate::meeting::save(&meeting) {
                Ok(()) => respond_json(stream, "200 OK", &meeting_json(meeting).to_string())
                    .map(|()| Flow::Serve),
                Err(error) => {
                    respond_json(stream, "500 Internal Server Error", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            };
        }

        if path == "/meeting/edit" {
            let mut meeting = match crate::meeting::load(&field("id")) {
                Ok(meeting) => meeting,
                Err(error) => {
                    return respond_json(stream, "404 Not Found", &error_json(&error))
                        .map(|()| Flow::Serve);
                }
            };
            let at_ms = request
                .get("at_ms")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or_default();
            if let Err(error) = meeting.edit_segment(at_ms, &field("speaker"), &field("text")) {
                let status = if error == "no line carries that moment" {
                    "404 Not Found"
                } else {
                    "400 Bad Request"
                };
                return respond_json(stream, status, &error_json(&error)).map(|()| Flow::Serve);
            }
            crate::meeting::infer_names(&mut meeting);
            return match crate::meeting::save(&meeting) {
                Ok(()) => respond_json(stream, "200 OK", &meeting_json(meeting).to_string())
                    .map(|()| Flow::Serve),
                Err(error) => {
                    respond_json(stream, "500 Internal Server Error", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            };
        }

        if path == "/meeting/manual" {
            let mut meeting = match crate::meeting::load(&field("id")) {
                Ok(meeting) => meeting,
                Err(error) => {
                    return respond_json(stream, "404 Not Found", &error_json(&error))
                        .map(|()| Flow::Serve);
                }
            };
            let kind = match crate::meeting::ManualKind::parse(&field("kind")) {
                Ok(kind) => kind,
                Err(error) => {
                    return respond_json(stream, "400 Bad Request", &error_json(&error))
                        .map(|()| Flow::Serve);
                }
            };
            let index = request
                .get("index")
                .and_then(serde_json::Value::as_u64)
                .map(|value| value as usize);
            let outcome = match field("op").as_str() {
                "add" => meeting.add_manual(kind, &field("text")),
                "done" => match index {
                    Some(index) => {
                        let done = request
                            .get("done")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(true);
                        meeting.set_manual_done(kind, index, done)
                    }
                    None => Err("no added task carries that number".to_string()),
                },
                "remove" => match index {
                    Some(index) => meeting.remove_manual(kind, index),
                    None => Err("no added item carries that number".to_string()),
                },
                _ => Err("an added item action is add, done or remove".to_string()),
            };
            if let Err(error) = outcome {
                return respond_json(stream, "400 Bad Request", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
            return match crate::meeting::save(&meeting) {
                Ok(()) => respond_json(stream, "200 OK", &meeting_json(meeting).to_string())
                    .map(|()| Flow::Serve),
                Err(error) => {
                    respond_json(stream, "500 Internal Server Error", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            };
        }

        if path == "/meeting/done" {
            let mut meeting = match crate::meeting::load(&field("id")) {
                Ok(meeting) => meeting,
                Err(error) => {
                    return respond_json(stream, "404 Not Found", &error_json(&error))
                        .map(|()| Flow::Serve);
                }
            };
            let at_ms = request
                .get("at_ms")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or_default();
            if !meeting.segments.iter().any(|line| line.at_ms == at_ms) {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json("no line carries that moment"),
                )
                .map(|()| Flow::Serve);
            }
            let done = request
                .get("done")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(true);
            meeting.set_done(at_ms, done);
            return match crate::meeting::save(&meeting) {
                Ok(()) => respond_json(stream, "200 OK", &meeting_json(meeting).to_string())
                    .map(|()| Flow::Serve),
                Err(error) => {
                    respond_json(stream, "500 Internal Server Error", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            };
        }

        if path == "/meeting/delete" {
            end_live();
            return match crate::meeting::delete(&field("id")) {
                Ok(()) => {
                    respond_json(stream, "200 OK", "{\"deleted\":true}").map(|()| Flow::Serve)
                }
                Err(error) => respond_json(stream, "400 Bad Request", &error_json(&error))
                    .map(|()| Flow::Serve),
            };
        }

        let mut meeting = match crate::meeting::load(&field("id")) {
            Ok(meeting) => meeting,
            Err(error) => {
                return respond_json(stream, "404 Not Found", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
        };
        let name = field("name");
        let label = if name.is_empty() {
            None
        } else {
            Some(name.as_str())
        };
        let outcome = crate::meeting::name_speaker(
            &mut meeting,
            &field("speaker"),
            label,
            &field("evidence"),
        );
        return match outcome {
            Ok(_) => match crate::meeting::save(&meeting) {
                Ok(()) => respond_json(stream, "200 OK", &meeting_json(meeting).to_string())
                    .map(|()| Flow::Serve),
                Err(error) => {
                    respond_json(stream, "500 Internal Server Error", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            },
            Err(error) => {
                respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && (path == "/meeting/start" || path == "/meeting/segment") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve);
            }
        };
        let field = |name: &str| {
            request
                .get(name)
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .trim()
                .to_string()
        };

        if path == "/meeting/start" {
            let speakers = request
                .get("speakers")
                .and_then(|value| value.as_u64())
                .map(|count| count as usize);
            let meeting = match crate::meeting::start_with(&field("title"), speakers) {
                Ok(meeting) => meeting,
                Err(error) => {
                    return respond_json(stream, "400 Bad Request", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            };
            if let Ok(mut open) = rooms().lock() {
                open.remove(&meeting.id);
            }
            touch_live(&meeting.id);
            if let Err(error) = crate::meeting::save(&meeting) {
                return respond_json(stream, "500 Internal Server Error", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
            return respond_json(stream, "200 OK", &meeting_json(meeting).to_string())
                .map(|()| Flow::Serve);
        }

        let mut meeting = match crate::meeting::load(&field("id")) {
            Ok(meeting) => meeting,
            Err(error) => {
                return respond_json(stream, "404 Not Found", &error_json(&error))
                    .map(|()| Flow::Serve);
            }
        };
        let at_ms = request
            .get("at_ms")
            .and_then(|value| value.as_u64())
            .unwrap_or_default();
        if let Err(error) =
            crate::meeting::append(&mut meeting, &field("speaker"), &field("text"), at_ms)
        {
            return respond_json(stream, "400 Bad Request", &error_json(&error))
                .map(|()| Flow::Serve);
        }
        crate::meeting::infer_names(&mut meeting);
        return match crate::meeting::save(&meeting) {
            Ok(()) => respond_json(stream, "200 OK", &meeting_json(meeting).to_string())
                .map(|()| Flow::Serve),
            Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
                .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && (path == "/meeting/ask" || path == "/memory/ask") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: serde_json::Value = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve);
            }
        };
        let question = request
            .get("question")
            .and_then(|value| value.as_str())
            .unwrap_or("")
            .trim();
        if question.is_empty() {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json(
                    "There is no question yet. Write one under the transcript, then send it.",
                ),
            )
            .map(|()| Flow::Serve);
        }
        let meetings = if path == "/memory/ask" {
            crate::meeting::list()
        } else {
            let id = request
                .get("id")
                .and_then(|value| value.as_str())
                .unwrap_or("");
            let chosen = if id.is_empty() {
                crate::meeting::list().into_iter().next()
            } else {
                crate::meeting::load(id).ok()
            };
            chosen.into_iter().collect()
        };
        let settings = crate::config::load().intelligence;
        let model_ready = settings.mode != "off" && !settings.local_url.trim().is_empty();
        let body = if model_ready && !meetings.is_empty() {
            let url = settings.local_url.clone();
            let model = if settings.local_model.trim().is_empty() {
                "local-model".to_string()
            } else {
                settings.local_model.clone()
            };
            crate::ask::grounded(question, &meetings, &model, |prompt| {
                crate::summary::chat(&url, &model, crate::ask::ASK_SYSTEM, prompt, 60).map_err(
                    |_| {
                        "The local model did not answer, so this comes from the transcript."
                            .to_string()
                    },
                )
            })
            .to_string()
        } else {
            let answer = crate::ask::ask(question, &meetings);
            serde_json::to_string(&answer).unwrap_or_else(|error| error_json(&error.to_string()))
        };
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    respond_json(
        stream,
        "404 Not Found",
        &error_json("unknown meeting route"),
    )
    .map(|()| Flow::Serve)
}
