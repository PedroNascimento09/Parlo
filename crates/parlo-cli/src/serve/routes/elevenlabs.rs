// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{header, respond, respond_json};
use super::super::{Flow, Session};
use crate::serve::http::Stream;

const FORMATS: [&str; 4] = ["mp3_44100_128", "mp3_44100_192", "wav_16000", "pcm_16000"];

pub(crate) struct Ask<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub query: &'a str,
}

pub(crate) fn route(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    if ask.path != "/v1/voices"
        && ask.path != "/v1/models"
        && !ask.path.starts_with("/v1/text-to-speech/")
    {
        return None;
    }
    Some(handle(ask, stream, headers, token, body, session))
}

fn voices() -> Vec<serde_json::Value> {
    let mut ids: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .flat_map(|engine| engine.voices.iter().copied())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .map(|id| {
            serde_json::json!({
                "voice_id": id,
                "name": id,
                "category": "premade",
                "labels": { "source": "parlo" },
            })
        })
        .collect()
}

fn voices_here() -> String {
    let mut ids: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .flat_map(|engine| engine.voices.iter().copied())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.join(", ")
}

fn format_of(query: &str, body: &serde_json::Value) -> String {
    if let Some(value) = body.get("output_format").and_then(|value| value.as_str()) {
        return value.to_ascii_lowercase();
    }
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == "output_format")
        .map(|(_, value)| value.to_ascii_lowercase())
        .unwrap_or_else(|| "mp3_44100_128".to_string())
}

fn handle(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if ask.method == "GET" && ask.path == "/v1/voices" {
        let payload = serde_json::json!({ "voices": voices() });
        return respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve);
    }
    if ask.method == "GET" && ask.path == "/v1/models" {
        let payload = serde_json::json!({
            "models": [{
                "model_id": "parlo_tts",
                "name": "Parlo speech",
                "can_do_text_to_speech": true,
                "languages": [],
            }]
        });
        return respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve);
    }
    if ask.method != "POST" {
        return respond_json(
            stream,
            "405 Method Not Allowed",
            "{\"error\":\"ask with POST\"}",
        )
        .map(|()| Flow::Serve);
    }
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let voice_id = ask
        .path
        .trim_start_matches("/v1/text-to-speech/")
        .trim_end_matches("/stream")
        .trim_matches('/')
        .to_string();
    let request: serde_json::Value =
        match serde_json::from_slice(body) {
            Ok(value) => value,
            Err(error) => return respond_json(
                stream,
                "400 Bad Request",
                &serde_json::json!({ "error": format!("the request is not valid json: {error}") })
                    .to_string(),
            )
            .map(|()| Flow::Serve),
        };
    let text = match request.get("text").and_then(|value| value.as_str()) {
        Some(text) if !text.trim().is_empty() => text.trim().to_string(),
        _ => {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"detail\":{\"status\":\"invalid\",\"message\":\"text must not be empty\",\"param\":\"text\"}}",
            )
            .map(|()| Flow::Serve)
        }
    };
    if !crate::voice::known(&voice_id) {
        return respond_json(
            stream,
            "400 Bad Request",
            &serde_json::json!({
                "detail": {
                    "status": "invalid",
                    "message": format!("there is no voice named {voice_id}; ask for one of {}", voices_here()),
                    "param": "voice_id",
                }
            })
            .to_string(),
        )
        .map(|()| Flow::Serve);
    }
    let format = format_of(ask.query, &request);
    if !FORMATS.contains(&format.as_str()) {
        return respond_json(
            stream,
            "400 Bad Request",
            &serde_json::json!({
                "detail": {
                    "status": "invalid",
                    "message": format!("there is no {} writer here; ask for one of {}", format, FORMATS.join(", ")),
                    "param": "output_format",
                }
            })
            .to_string(),
        )
        .map(|()| Flow::Serve);
    }
    let speed = request
        .get("voice_settings")
        .and_then(|settings| settings.get("speed"))
        .and_then(|value| value.as_f64())
        .map(|value| value as f32);
    if let Some(pace) = speed {
        if !(0.5..=2.0).contains(&pace) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"detail\":{\"status\":\"invalid\",\"message\":\"speed must be between 0.5 and 2\",\"param\":\"voice_settings.speed\"}}",
            )
            .map(|()| Flow::Serve);
        }
    }
    let (pcm16, rate) = match session.speak_with_voice_reading(&voice_id, &text, speed, None) {
        Ok(speech) => speech,
        Err(error) => {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &serde_json::json!({ "detail": { "status": "error", "message": error } })
                    .to_string(),
            )
            .map(|()| Flow::Serve)
        }
    };
    let audio_type = header(headers, "accept").unwrap_or_default();
    let _ = audio_type;
    if format.starts_with("pcm") {
        return respond(stream, "200 OK", "audio/pcm", &pcm16).map(|()| Flow::Serve);
    }
    let format_of_audio = match parlo_core::AudioFormat::mono(rate) {
        Ok(format) => format,
        Err(error) => return respond_json(
            stream,
            "500 Internal Server Error",
            &serde_json::json!({ "detail": { "status": "error", "message": error.to_string() } })
                .to_string(),
        )
        .map(|()| Flow::Serve),
    };
    let samples = pcm16
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32_768.0)
        .collect();
    let wav = parlo_core::wav::write_pcm16(&parlo_core::Wav {
        format: format_of_audio,
        samples,
    });
    if format.starts_with("wav") {
        return respond(stream, "200 OK", "audio/wav", &wav).map(|()| Flow::Serve);
    }
    match super::openai::encode_mp3(&wav) {
        Ok(audio) => respond(stream, "200 OK", "audio/mpeg", &audio).map(|()| Flow::Serve),
        Err(error) => respond_json(
            stream,
            "500 Internal Server Error",
            &serde_json::json!({ "detail": { "status": "error", "message": error } }).to_string(),
        )
        .map(|()| Flow::Serve),
    }
}
