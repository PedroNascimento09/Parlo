use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use parlo_core::wav::write_pcm16;
use parlo_core::{AudioFormat, Wav};

use super::super::auth::authorised;
use super::super::http::{header, respond, respond_json};
use super::super::multipart::{self, Part};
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
    /// The client field for a voice built from words, which is design.
    #[serde(default)]
    instructions: Option<String>,
}

fn spoken_language(request: &SpeechRequest) -> Option<&'static str> {
    [request.voice.as_deref(), request.model.as_deref()]
        .into_iter()
        .flatten()
        .find_map(|id| {
            crate::registry::model(id)
                .filter(|spec| spec.kind == "voice")
                .and_then(|spec| spec.languages.first().copied())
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

pub(crate) fn speech(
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
    let request: SpeechRequest = match serde_json::from_slice(body) {
        Ok(request) => request,
        Err(error) => {
            return fail(
                stream,
                "400 Bad Request",
                &format!("the request is not valid json: {error}"),
                "invalid_request_error",
                None,
            )
            .map(|()| Flow::Serve)
        }
    };
    let input = request.input.trim();
    if input.is_empty() {
        return fail(
            stream,
            "400 Bad Request",
            "input must not be empty",
            "invalid_request_error",
            Some("input"),
        )
        .map(|()| Flow::Serve);
    }
    if input.chars().count() > MAX_INPUT {
        return fail(
            stream,
            "400 Bad Request",
            &format!("input must be at most {MAX_INPUT} characters"),
            "invalid_request_error",
            Some("input"),
        )
        .map(|()| Flow::Serve);
    }
    if let Some(level) = request.emotion {
        if !(0.0..=2.0).contains(&level) {
            return fail(
                stream,
                "400 Bad Request",
                "emotion must be between 0.0 and 2.0",
                "invalid_request_error",
                Some("emotion"),
            )
            .map(|()| Flow::Serve);
        }
    }
    if let Some(speed) = request.speed {
        if !(0.5..=2.0).contains(&speed) {
            return fail(
                stream,
                "400 Bad Request",
                "speed must be between 0.5 and 2, which is what the engines read",
                "invalid_request_error",
                Some("speed"),
            )
            .map(|()| Flow::Serve);
        }
    }
    let format = request
        .response_format
        .as_deref()
        .unwrap_or("mp3")
        .to_ascii_lowercase();
    if !matches!(format.as_str(), "wav" | "pcm" | "mp3") {
        return fail(
            stream,
            "400 Bad Request",
            "response_format must be wav, pcm or mp3 in this build",
            "invalid_request_error",
            Some("response_format"),
        )
        .map(|()| Flow::Serve);
    }
    if let Some(name) = request
        .effects
        .as_deref()
        .filter(|name| !name.trim().is_empty())
    {
        if crate::effects::filter(name).is_none() {
            return fail(
                stream,
                "400 Bad Request",
                &format!(
                    "there is no {name} effect; ask for one of {}",
                    crate::effects::names().join(", ")
                ),
                "invalid_request_error",
                Some("effects"),
            )
            .map(|()| Flow::Serve);
        }
    }
    let asked = request
        .voice
        .as_deref()
        .map(str::trim)
        .filter(|voice| !voice.is_empty());
    if let Some(voice) = asked {
        if !is_client_voice(voice) && !crate::voice::known(voice) {
            return fail(
                stream,
                "400 Bad Request",
                &format!(
                    "there is no voice named {voice}; ask for a voice this build offers ({}), a saved profile, or one of {} for the configured voice",
                    offered(),
                    CLIENT_VOICES.join(", ")
                ),
                "invalid_request_error",
                Some("voice"),
            )
            .map(|()| Flow::Serve);
        }
    }
    if request.emotion.is_some() && !matches!(asked, Some(voice) if !is_client_voice(voice)) {
        return fail(
            stream,
            "400 Bad Request",
            "emotion needs a voice this build offers, so the level has a voice and an engine to act on",
            "invalid_request_error",
            Some("emotion"),
        )
        .map(|()| Flow::Serve);
    }
    let pace = request.speed;
    let asks_for_a_pace = pace.is_some_and(|level| (level - 1.0).abs() > 0.01);
    if asks_for_a_pace && !matches!(asked, Some(voice) if !is_client_voice(voice)) {
        return fail(
            stream,
            "400 Bad Request",
            "speed needs a voice this build offers, because the pace is the engine's",
            "invalid_request_error",
            Some("speed"),
        )
        .map(|()| Flow::Serve);
    }
    if request.stream == Some(true) && matches!(format.as_str(), "wav" | "pcm") {
        let voice = match asked {
            Some(voice) if !is_client_voice(voice) => voice,
            _ => {
                return fail(
                    stream,
                    "400 Bad Request",
                    "a stream needs a voice this build offers, because it names the engine that streams",
                    "invalid_request_error",
                    Some("voice"),
                )
                .map(|()| Flow::Serve);
            }
        };
        let content_type = if format == "pcm" {
            "audio/pcm"
        } else {
            "audio/wav"
        };
        let mut opened = false;
        let mut wrote = 0usize;
        let segments = crate::directive::parse(input, pace, request.emotion);
        let mut outcome: Result<u32, String> = Err("there is nothing to speak".to_string());
        let mut streamed_rate = 0u32;
        let mut pending_pause_ms = 0u32;
        for segment in &segments {
            if segment.pause_ms > 0 {
                pending_pause_ms += segment.pause_ms;
                continue;
            }
            if segment.text.trim().is_empty() {
                continue;
            }
            if opened && pending_pause_ms > 0 && streamed_rate > 0 {
                let silence =
                    vec![0u8; (streamed_rate as usize * pending_pause_ms as usize / 1000) * 2];
                wrote += silence.len();
                if let Err(error) = crate::serve::http::stream_chunk(stream, &silence) {
                    outcome = Err(error);
                    break;
                }
                pending_pause_ms = 0;
            }
            let takes_emotion = crate::voice::engine_for(voice)
                .map(|engine| engine.emotion)
                .unwrap_or(true);
            outcome = session.speak_each_with_voice(
                voice,
                &segment.text,
                segment.speed,
                segment.emotion.filter(|_| takes_emotion),
                &mut |pcm, rate| {
                    if !opened {
                        crate::serve::http::stream_audio_head(stream, content_type)?;
                        if format == "wav" {
                            crate::serve::http::stream_wav_head(stream, rate)?;
                        }
                        opened = true;
                    }
                    streamed_rate = rate;
                    wrote += pcm.len();
                    crate::serve::http::stream_chunk(stream, pcm)
                },
            );
            if outcome.is_err() {
                break;
            }
        }
        return match outcome {
            Ok(_) => {
                if !opened {
                    return fail(
                        stream,
                        "500 Internal Server Error",
                        "the voice produced no audio",
                        "server_error",
                        None,
                    )
                    .map(|()| Flow::Serve);
                }
                crate::serve::http::stream_end(stream)?;
                let _ = wrote;
                Ok(Flow::Serve)
            }
            Err(error) => {
                if opened {
                    // The client already has audio; a status line can no longer
                    // be sent, so the stream simply ends where the failure was.
                    let _ = crate::serve::http::stream_end(stream);
                    Ok(Flow::Serve)
                } else {
                    fail(
                        stream,
                        "500 Internal Server Error",
                        &error,
                        "server_error",
                        None,
                    )
                    .map(|()| Flow::Serve)
                }
            }
        };
    }
    let description = request
        .instructions
        .as_deref()
        .map(str::trim)
        .filter(|words| !words.is_empty());
    if let Some(words) = description {
        if words.chars().count() > 600 {
            return fail(
                stream,
                "400 Bad Request",
                "instructions is longer than 600 characters, which is more than a voice needs",
                "invalid_request_error",
                Some("instructions"),
            )
            .map(|()| Flow::Serve);
        }
        if request.stream == Some(true) {
            return fail(
                stream,
                "400 Bad Request",
                "a designed voice reads in one piece; ask without stream",
                "invalid_request_error",
                Some("stream"),
            )
            .map(|()| Flow::Serve);
        }
        if crate::voice::design_engine().is_none() {
            return fail(
                stream,
                "409 Conflict",
                "voice design needs an engine this build can run: voxcpm or cosyvoice, both Apache-2.0, switched on with PARLO_TTS_DESIGN",
                "invalid_request_error",
                Some("instructions"),
            )
            .map(|()| Flow::Serve);
        }
    }
    let speech = match (description, asked) {
        (Some(words), _) => session.speak_designed(words, input, pace),
        (None, Some(voice)) if !is_client_voice(voice) => {
            session.speak_directives(voice, input, pace, request.emotion)
        }
        (None, _) => match spoken_language(&request) {
            Some(language) => session.speak_in(input, language),
            None => session.speak(input),
        },
    };
    let (pcm16, rate) = match speech {
        Ok(speech) => speech,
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
    if pcm16.is_empty() {
        return fail(
            stream,
            "500 Internal Server Error",
            "the voice produced no audio",
            "server_error",
            None,
        )
        .map(|()| Flow::Serve);
    }
    if format == "pcm" {
        return respond(stream, "200 OK", "audio/pcm", &pcm16).map(|()| Flow::Serve);
    }
    let audio_format = match AudioFormat::mono(rate) {
        Ok(format) => format,
        Err(error) => {
            return fail(
                stream,
                "500 Internal Server Error",
                &error.to_string(),
                "server_error",
                None,
            )
            .map(|()| Flow::Serve)
        }
    };
    let samples = pcm16
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32_768.0)
        .collect();
    let wav = write_pcm16(&Wav {
        format: audio_format,
        samples,
    });
    let wav = match request.effects.as_deref() {
        Some(name) if !name.trim().is_empty() => match crate::effects::apply(&wav, name) {
            Ok(wav) => wav,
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
        },
        _ => wav,
    };
    if format == "mp3" {
        return match encode_mp3(&wav) {
            Ok(audio) => respond(stream, "200 OK", "audio/mpeg", &audio).map(|()| Flow::Serve),
            Err(error) => fail(
                stream,
                "500 Internal Server Error",
                &error,
                "server_error",
                None,
            )
            .map(|()| Flow::Serve),
        };
    }
    respond(stream, "200 OK", "audio/wav", &wav).map(|()| Flow::Serve)
}

pub(crate) fn encode_mp3(wav: &[u8]) -> Result<Vec<u8>, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!("parlo-speech-{}-{stamp}", std::process::id()));
    let source = base.with_extension("wav");
    let target = base.with_extension("mp3");
    if let Err(error) = std::fs::write(&source, wav) {
        let _ = std::fs::remove_file(&source);
        return Err(format!("the mp3 encoder could not read the audio: {error}"));
    }
    let output = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(&source)
        .args([
            "-ac",
            "1",
            "-ar",
            "24000",
            "-codec:a",
            "libmp3lame",
            "-b:a",
            "128k",
            "-f",
            "mp3",
        ])
        .arg(&target)
        .output();
    let _ = std::fs::remove_file(&source);
    let result = match output {
        Ok(output) if output.status.success() => std::fs::read(&target)
            .map_err(|error| format!("the mp3 encoder produced no readable audio: {error}"))
            .and_then(|audio| {
                if audio.is_empty() {
                    Err("the mp3 encoder produced no audio".to_string())
                } else {
                    Ok(audio)
                }
            }),
        Ok(output) => Err(format!(
            "the mp3 encoder failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )),
        Err(error) => Err(format!("the mp3 encoder could not start: {error}")),
    };
    let _ = std::fs::remove_file(&target);
    result
}

fn prepare(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    body: &[u8],
) -> Result<(Vec<u8>, f32, String), ()> {
    let content_type = header(headers, "content-type").unwrap_or_default();
    let parts = match multipart::parse(&content_type, body) {
        Ok(parts) => parts,
        Err(error) => {
            let _ = fail(
                stream,
                "400 Bad Request",
                &error,
                "invalid_request_error",
                None,
            );
            return Err(());
        }
    };
    let Some(file) = parts.iter().find(|part| part.name == "file") else {
        let _ = fail(
            stream,
            "400 Bad Request",
            "the form needs a file",
            "invalid_request_error",
            Some("file"),
        );
        return Err(());
    };
    if file.data.is_empty() {
        let _ = fail(
            stream,
            "400 Bad Request",
            "the file is empty",
            "invalid_request_error",
            Some("file"),
        );
        return Err(());
    }
    let Some(model) = field(&parts, "model") else {
        let _ = fail(
            stream,
            "400 Bad Request",
            "the form needs a model",
            "invalid_request_error",
            Some("model"),
        );
        return Err(());
    };
    if !OPENAI_AUDIO_MODELS.contains(&model) {
        let _ = fail(
            stream,
            "400 Bad Request",
            "model must be whisper-1, whisper or parakeet in this build",
            "invalid_request_error",
            Some("model"),
        );
        return Err(());
    }

    let format = field(&parts, "response_format")
        .unwrap_or("json")
        .to_string();
    if !matches!(
        format.as_str(),
        "json" | "text" | "verbose_json" | "srt" | "vtt"
    ) {
        let _ = fail(
            stream,
            "400 Bad Request",
            "response_format must be json, text, verbose_json, srt or vtt",
            "invalid_request_error",
            Some("response_format"),
        );
        return Err(());
    }

    let (pcm16, seconds) = match super::super::audio::decode(&file.data) {
        Ok(decoded) => decoded,
        Err(error) => {
            let _ = fail(
                stream,
                "400 Bad Request",
                &error,
                "invalid_request_error",
                Some("file"),
            );
            return Err(());
        }
    };
    Ok((pcm16, seconds, format))
}

fn answer(
    stream: &mut dyn Stream,
    text: &str,
    seconds: f32,
    language: &str,
    format: &str,
    task: &str,
    words: &[parlo_core::engine::TranscriptWord],
) -> Result<Flow, String> {
    match format {
        "text" => respond(
            stream,
            "200 OK",
            "text/plain; charset=utf-8",
            text.as_bytes(),
        )
        .map(|()| Flow::Serve),
        "srt" => {
            let body = format!(
                "1\n{} --> {}\n{}\n",
                timestamp(0.0, ','),
                timestamp(seconds, ','),
                text
            );
            respond(
                stream,
                "200 OK",
                "application/x-subrip; charset=utf-8",
                body.as_bytes(),
            )
            .map(|()| Flow::Serve)
        }
        "vtt" => {
            let body = format!(
                "WEBVTT\n\n{} --> {}\n{}\n",
                timestamp(0.0, '.'),
                timestamp(seconds, '.'),
                text
            );
            respond(stream, "200 OK", "text/vtt; charset=utf-8", body.as_bytes())
                .map(|()| Flow::Serve)
        }
        "verbose_json" => {
            let words = words_json(words);
            let body = serde_json::json!({
                "task": task,
                "language": language,
                "duration": seconds,
                "text": text,
                "segments": [{
                    "id": 0,
                    "seek": 0,
                    "start": 0.0,
                    "end": seconds,
                    "text": text,
                }],
                "words": words,
            })
            .to_string();
            respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
        }
        _ => respond_json(
            stream,
            "200 OK",
            &serde_json::json!({ "text": text }).to_string(),
        )
        .map(|()| Flow::Serve),
    }
}

fn words_json(words: &[parlo_core::engine::TranscriptWord]) -> Vec<serde_json::Value> {
    words
        .iter()
        .map(|word| {
            serde_json::json!({
                "word": word.word.clone(),
                "start": word.start,
                "end": word.end,
            })
        })
        .collect()
}

fn field<'a>(parts: &'a [Part], name: &str) -> Option<&'a str> {
    parts
        .iter()
        .find(|part| part.name == name)
        .and_then(|part| std::str::from_utf8(&part.data).ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn timestamp(seconds: f32, separator: char) -> String {
    let total_ms = (seconds.max(0.0) * 1000.0).round() as u64;
    let milliseconds = total_ms % 1000;
    let total_seconds = total_ms / 1000;
    let secs = total_seconds % 60;
    let minutes = (total_seconds / 60) % 60;
    let hours = total_seconds / 3600;
    format!("{hours:02}:{minutes:02}:{secs:02}{separator}{milliseconds:03}")
}

fn fail(
    stream: &mut dyn Stream,
    status: &str,
    message: &str,
    kind: &str,
    param: Option<&str>,
) -> Result<(), String> {
    let body = serde_json::json!({
        "error": {
            "message": message,
            "type": kind,
            "param": param,
            "code": serde_json::Value::Null,
        }
    })
    .to_string();
    respond_json(stream, status, &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use parlo_core::engine::TranscriptWord;

    #[test]
    fn every_word_carries_its_own_span() {
        let words = words_json(&[
            TranscriptWord {
                word: "Bom".to_string(),
                start: 0.0,
                end: 0.24,
            },
            TranscriptWord {
                word: "dia".to_string(),
                start: 0.24,
                end: 0.56,
            },
        ]);
        assert_eq!(words.len(), 2);
        assert_eq!(words[0]["word"], "Bom");
        assert!((words[1]["end"].as_f64().unwrap() - 0.56).abs() < 1e-6);
    }
}
