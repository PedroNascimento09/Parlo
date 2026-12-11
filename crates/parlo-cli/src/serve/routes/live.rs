// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, header, respond_json, Stream};
use super::super::session::Session;
use super::super::{json_string, Flow};
use parlo_core::wav::{read_pcm16, Wav};

const MAX_WINDOW_SECONDS: f32 = 30.0;
const DEFAULT_WINDOW: f32 = 2.5;

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    if method == "GET" && path == "/live/state" {
        return Some(handle(method, path, stream, headers, token, body, session));
    }
    if method == "GET" && path == "/live/device" {
        return Some(handle(method, path, stream, headers, token, body, session));
    }
    if method == "POST" && path == "/live/translate" {
        return Some(handle(method, path, stream, headers, token, body, session));
    }
    if method == "POST" && path == "/live/captions" {
        return Some(handle(method, path, stream, headers, token, body, session));
    }
    None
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
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }

    if method == "GET" && path == "/live/state" {
        let stored = crate::config::load();
        let (backend, size) = crate::config::recogniser(&stored.stt);
        let state = serde_json::json!({
            "pairs": Vec::<[&'static str; 2]>::new(),
            "recogniser": stored.stt,
            "backend": backend,
            "model": size,
            "stream_model": crate::config::stream_model(&stored.stt),
            "from": stored.from,
            "to": stored.to,
            "translation": stored.features.translation,
            "captions": stored.features.captions,
        });
        return respond_json(stream, "200 OK", &state.to_string()).map(|()| Flow::Serve);
    }

    if method == "GET" && path == "/live/device" {
        let found = crate::mic::virtual_microphone();
        let state = serde_json::json!({
            "available": found.available,
            "device": found.device,
            "cable": found.cable,
            "instruction": found.instruction,
            "outputs": found.outputs,
            "platform": std::env::consts::OS,
        });
        return respond_json(stream, "200 OK", &state.to_string()).map(|()| Flow::Serve);
    }

    let wav = match window(body) {
        Ok(wav) => wav,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &error_json(&error))
                .map(|()| Flow::Serve)
        }
    };
    let stored = crate::config::load();

    if path == "/live/translate" {
        let from = header(headers, "x-parlo-from")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let from = if from.is_empty() {
            stored.from.clone()
        } else {
            from
        };
        let to = header(headers, "x-parlo-to")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let to = if to.is_empty() { stored.to.clone() } else { to };
        for (name, value) in [("x-parlo-from", &from), ("x-parlo-to", &to)] {
            if !crate::config::check_language(value) {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json(&format!("{name} needs a two letter language code")),
                )
                .map(|()| Flow::Serve);
            }
        }
        if from != to && !crate::models::translate::covers(&from, &to) {
            return respond_json(
                stream,
                "409 Conflict",
                &error_json(&format!(
                    "Parlo has no model from {from} to {to}; choose another pair or leave the sentence in {from}"
                )),
            )
            .map(|()| Flow::Serve);
        }
        let pcm16 = pcm16(&wav);
        return match session.write_pair(&pcm16, &from, &to, None) {
            Ok((text, translation)) => {
                if from != to && translation.trim().is_empty() {
                    return respond_json(
                        stream,
                        "409 Conflict",
                        &error_json(&format!(
                            "Parlo could not translate from {from} to {to}: no translated text came back. Choose another pair or install its model"
                        )),
                    )
                    .map(|()| Flow::Serve);
                }
                let answer = serde_json::json!({
                    "text": text,
                    "translation": translation,
                    "from": from,
                    "to": to,
                    "recogniser": stored.stt,
                });
                respond_json(stream, "200 OK", &answer.to_string()).map(|()| Flow::Serve)
            }
            Err(error) => respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("the live translation stopped: {error}")),
            )
            .map(|()| Flow::Serve),
        };
    }

    let window = header(headers, "x-parlo-window")
        .unwrap_or_default()
        .trim()
        .parse::<f32>()
        .map(|value| value.clamp(0.5, 10.0))
        .unwrap_or(DEFAULT_WINDOW);
    match session.stream_window(&wav.samples, Some(window)) {
        Ok(pieces) => {
            let pieces: Vec<serde_json::Value> = pieces
                .iter()
                .map(|piece| {
                    serde_json::json!({
                        "state": piece.state,
                        "text": piece.text,
                        "audio_ms": piece.audio_ms,
                        "latency_ms": piece.latency_ms,
                    })
                })
                .collect();
            let answer = serde_json::json!({
                "pieces": pieces,
                "recogniser": stored.stt,
                "window": window,
            });
            respond_json(stream, "200 OK", &answer.to_string()).map(|()| Flow::Serve)
        }
        Err(error) => respond_json(
            stream,
            "500 Internal Server Error",
            &format!(
                "{{\"error\":\"the live captions stopped: {}\",\"recogniser\":\"{}\"}}",
                json_string(&error),
                json_string(&stored.stt)
            ),
        )
        .map(|()| Flow::Serve),
    }
}

fn window(body: &[u8]) -> Result<Wav, String> {
    let wav = read_pcm16(body).map_err(|error| format!("bad wav: {error}"))?;
    if wav.format.channels() != 1 || wav.format.sample_rate() != 16_000 {
        return Err("input must be 16 kHz mono pcm16".to_string());
    }
    if wav.samples.is_empty() {
        return Err("The window is empty. Speak first, then try again.".to_string());
    }
    if wav.samples.len() as f32 / 16_000.0 > MAX_WINDOW_SECONDS {
        return Err(format!(
            "a live window is at most {MAX_WINDOW_SECONDS:.0} s; send the audio in windows"
        ));
    }
    Ok(wav)
}

fn pcm16(wav: &Wav) -> Vec<u8> {
    let mut out = Vec::with_capacity(wav.samples.len() * 2);
    for sample in &wav.samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}
