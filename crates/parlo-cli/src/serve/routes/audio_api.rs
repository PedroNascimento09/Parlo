use super::super::auth::authorised;
use super::super::multipart::{self};
use super::super::{Flow, Session};
use crate::serve::http::Stream;

const OPENAI_AUDIO_MODELS: [&str; 3] = ["whisper-1", "whisper", "parakeet"];

/// A chapter, a page or a subtitle track in one request: the client cuts it
/// into parts the engine can hold, so the route only has to refuse the absurd.
const MAX_INPUT: usize = 32_000;

const CLIENT_VOICES: [&str; 11] = [
    "alloy", "ash", "ballad", "coral", "echo", "fable", "onyx", "nova", "sage", "shimmer", "verse",
];

fn is_client_voice(voice: &str) -> bool {
    CLIENT_VOICES.contains(&voice.trim().to_ascii_lowercase().as_str())
}

fn offered() -> String {
    let mut ids: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .flat_map(|engine| engine.voices.iter().copied())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.join(", ")
}

#[derive(serde::Deserialize)]
struct SpeechRequest {
    input: String,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    voice: Option<String>,
    #[serde(default)]
    response_format: Option<String>,
    #[serde(default)]
    speed: Option<f32>,
    #[serde(default)]
    emotion: Option<f32>,
    #[serde(default)]
    stream: Option<bool>,
    #[serde(default)]
    effects: Option<String>,
    /// How the voice reads: tone, pacing, emotion, character and context.
    #[serde(default)]
    direction: Option<crate::direction::Direction>,
    /// The client field for a voice built from words, which is design.
    #[serde(default)]
    instructions: Option<String>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    paragraph_gap_ms: Option<u32>,
    #[serde(default)]
    trim_silence: Option<bool>,
}

fn spoken_language(request: &SpeechRequest) -> Option<&str> {
    request
        .language
        .as_deref()
        .map(str::trim)
        .filter(|language| !language.is_empty())
        .or_else(|| {
            [request.voice.as_deref(), request.model.as_deref()]
                .into_iter()
                .flatten()
                .find_map(|id| {
                    crate::registry::model(id)
                        .filter(|spec| spec.kind == "voice")
                        .and_then(|spec| spec.languages.first().copied())
                })
        })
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
    if method == "POST" && path == "/v1/audio/transcriptions" {
        return Some(transcriptions(stream, headers, token, body, session));
    }
    if method == "POST" && path == "/v1/audio/translations" {
        return Some(translations(stream, headers, token, body, session));
    }
    if method == "POST" && path == "/v1/audio/speech" {
        return Some(speech(stream, headers, token, body, session));
    }
    None
}

pub(crate) fn transcriptions(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return fail(
            stream,
            "401 Unauthorized",
            "wrong token",
            "invalid_request_error",
            None,
        )
        .map(|()| Flow::Serve);
    }
    let (pcm16, seconds, format) = match prepare(stream, headers, body) {
        Ok(prepared) => prepared,
        Err(()) => return Ok(Flow::Serve),
    };
    let (text, words) = match session.dictate_timed(&pcm16) {
        Ok((text, words)) => (text.trim().to_string(), words),
        Err(error) => {
            return fail(
                stream,
                "500 Internal Server Error",
                &error,
                "server_error",
                None,
            )
            .map(|()| Flow::Serve)
        }
    };
    let language = session.chosen().from.clone();
    answer(
        stream,
        &text,
        seconds,
        &language,
        &format,
        "transcribe",
        &words,
    )
}

pub(crate) fn translations(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return fail(
            stream,
            "401 Unauthorized",
            "wrong token",
            "invalid_request_error",
            None,
        )
        .map(|()| Flow::Serve);
    }
    let (pcm16, seconds, format) = match prepare(stream, headers, body) {
        Ok(prepared) => prepared,
        Err(()) => return Ok(Flow::Serve),
    };
    let text = match session.translate_audio(&pcm16) {
        Ok(text) => text,
        Err(error) => {
            return fail(
                stream,
                "500 Internal Server Error",
                &error,
                "server_error",
                None,
            )
            .map(|()| Flow::Serve)
        }
    };
    let language = session.chosen().from.clone();
    answer(stream, &text, seconds, &language, &format, "translate", &[])
}

mod encode;
mod prepare;
mod reply;
mod speech;

#[cfg(test)]
mod tests;

pub(crate) use encode::*;
pub(crate) use prepare::*;
pub(crate) use reply::*;
pub(crate) use speech::*;
