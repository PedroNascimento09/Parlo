use super::super::auth::authorised;
use super::super::http::{respond, respond_json};
use super::super::{Flow, Session};
use crate::serve::http::Stream;

const FORMATS: [&str; 5] = [
    "mp3_44100_128",
    "mp3_44100_192",
    "wav_16000",
    "pcm_16000",
    "wav_44100",
];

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
    if ask.method == "GET" && ask.path == "/v1/voices/preview-stats" {
        return Some(preview_stats(ask, stream, headers, token, body, session));
    }
    if ask.method == "POST" && ask.path == "/v1/voices/preview-clear" {
        return Some(preview_clear(ask, stream, headers, token, body, session));
    }
    if ask.method == "GET" && ask.path == "/v1/voices" {
        return Some(voices_page(ask, stream, headers, token, body, session));
    }
    if ask.method == "GET" && ask.path.starts_with("/v1/voices/") {
        if ask.path.ends_with("/preview") {
            return Some(preview(ask, stream, headers, token, body, session));
        }
        return Some(voice_detail(ask, stream, headers, token, body, session));
    }
    if ask.method == "GET" && ask.path == "/v1/models" {
        return Some(models(ask, stream, headers, token, body, session));
    }
    if ask.method == "POST" && ask.path == "/v1/text-to-dialogue" {
        return Some(dialogue(ask, stream, headers, token, body, session));
    }
    if ask.method == "POST" && ask.path.starts_with("/v1/text-to-speech/") {
        return Some(speech(ask, stream, headers, token, body, session));
    }
    None
}

mod listing;
pub(crate) use listing::*;
mod preview;
pub(crate) use preview::*;
mod models;
pub(crate) use models::*;
mod settings;
pub(crate) use settings::*;
mod speech;
pub(crate) use speech::*;
