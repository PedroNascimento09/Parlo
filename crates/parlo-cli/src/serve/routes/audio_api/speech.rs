// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::serve::auth::authorised;
use crate::serve::http::{respond, respond_marked, Stream};
use crate::serve::{Flow, Session};
use parlo_core::wav::write_pcm16;
use parlo_core::{AudioFormat, Wav};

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
            "There is no text to read. Write a sentence first.",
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
    if let Some(gap) = request.paragraph_gap_ms {
        if gap > crate::directive::MAX_PARAGRAPH_GAP_MS {
            return fail(
                stream,
                "400 Bad Request",
                &format!(
                    "paragraph_gap_ms must be at most {}",
                    crate::directive::MAX_PARAGRAPH_GAP_MS
                ),
                "invalid_request_error",
                Some("paragraph_gap_ms"),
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
    if let Some(refusal) = crate::licence::reader(asked, None).and_then(crate::licence::demand) {
        return respond(
            stream,
            "403 Forbidden",
            "application/json",
            refusal.to_string().as_bytes(),
        )
        .map(|()| Flow::Serve);
    }
    if let Some(refusal) = session
        .tone_engine_for(input, spoken_language(&request))
        .and_then(crate::licence::demand)
    {
        return respond(
            stream,
            "403 Forbidden",
            "application/json",
            refusal.to_string().as_bytes(),
        )
        .map(|()| Flow::Serve);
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
    let narration = crate::directive::Narration {
        paragraph_gap_ms: request
            .paragraph_gap_ms
            .unwrap_or(crate::directive::Narration::default().paragraph_gap_ms),
        trim: request.trim_silence.unwrap_or(false),
    };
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
    let plan = match request
        .direction
        .as_ref()
        .map(crate::direction::Direction::plan)
        .transpose()
    {
        Ok(plan) => plan,
        Err(error) => {
            return fail(
                stream,
                "400 Bad Request",
                &error,
                "invalid_request_error",
                Some("direction"),
            )
            .map(|()| Flow::Serve)
        }
    };
    if plan.is_some() && request.stream == Some(true) {
        return fail(
            stream,
            "400 Bad Request",
            "a direction shapes the whole read, so ask without stream",
            "invalid_request_error",
            Some("direction"),
        )
        .map(|()| Flow::Serve);
    }
    if plan.is_some() && !matches!(asked, Some(voice) if !is_client_voice(voice)) {
        return fail(
            stream,
            "400 Bad Request",
            "a direction needs a voice this build offers, because it changes how that voice reads",
            "invalid_request_error",
            Some("direction"),
        )
        .map(|()| Flow::Serve);
    }
    let pace = match plan {
        Some(plan) => Some(((request.speed.unwrap_or(1.0) * plan.speed) * 100.0).round() / 100.0),
        None => request.speed,
    };
    let emotion = request
        .emotion
        .or_else(|| plan.and_then(|plan| plan.emotion));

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
        let language = spoken_language(&request);
        let segments =
            crate::directive::parse_with(input, pace, emotion, narration.paragraph_gap_ms);
        let mut outcome: Result<u32, String> =
            Err("There is no text to read. Write a sentence first.".to_string());
        let mut streamed_rate = 0u32;
        let mut pending_pause_ms = 0u32;
        'segments: for segment in &segments {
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
            for piece in crate::synth::sentences_for_stream(&segment.text) {
                let piece = session.with_sound(voice, &piece, segment.sound);
                outcome = session.speak_each_with_voice_in(
                    voice,
                    &piece,
                    language,
                    segment.speed,
                    segment.emotion.filter(|_| takes_emotion),
                    &mut |pcm, rate| {
                        if !opened {
                            crate::serve::http::stream_audio_head(stream, content_type)?;
                            if format == "wav" {
                                crate::serve::http::stream_wav_head(stream, rate)?;
                            }
                            opened = true;
                        } else if rate != streamed_rate {
                            return Err(format!(
                                "the voice changed its sample rate from {streamed_rate} to {rate} inside one request"
                            ));
                        } else {
                            let silence = vec![0u8; (rate as usize * 120 / 1000) * 2];
                            crate::serve::http::stream_chunk(stream, &silence)?;
                        }
                        streamed_rate = rate;
                        let mut shaped;
                        let mut trimmed;
                        let audio = match (segment.volume_db, segment.brightness) {
                            (None, None) => pcm,
                            _ => {
                                shaped = pcm.to_vec();
                                session.shape_piece(
                                    &mut shaped,
                                    rate,
                                    segment.volume_db,
                                    segment.brightness,
                                );
                                shaped.as_slice()
                            }
                        };
                        let audio = if narration.trim {
                            trimmed = audio.to_vec();
                            crate::serve::session::trim_edges(&mut trimmed, rate);
                            trimmed.as_slice()
                        } else {
                            audio
                        };
                        wrote += audio.len();
                        crate::serve::http::stream_chunk(stream, audio)
                    },
                );
                if outcome.is_err() {
                    break 'segments;
                }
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
    let (speech, acted, note) = match (description, asked) {
        (Some(words), _) => (
            session.speak_designed_in(words, input, spoken_language(&request), pace),
            None,
            None,
        ),
        (None, Some(voice)) if !is_client_voice(voice) => {
            let outcome = session.speak_directives_in(
                voice,
                input,
                spoken_language(&request),
                pace,
                emotion,
                narration,
            );
            match outcome {
                Ok(read) => (Ok((read.pcm, read.rate)), read.acted, read.note),
                Err(error) => (Err(error), None, None),
            }
        }
        (None, _) => (
            match spoken_language(&request) {
                Some(language) => session.speak_in(input, language),
                None => session.speak(input),
            },
            None,
            None,
        ),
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
    let (pcm16, rate) = match plan {
        Some(plan) => crate::direction::shape(pcm16, rate, plan),
        None => (pcm16, rate),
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
        return marked(stream, "audio/pcm", &pcm16, acted, note.as_deref()).map(|()| Flow::Serve);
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
            Ok(audio) => {
                marked(stream, "audio/mpeg", &audio, acted, note.as_deref()).map(|()| Flow::Serve)
            }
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
    marked(stream, "audio/wav", &wav, acted, note.as_deref()).map(|()| Flow::Serve)
}

/// The audio, and the engine that acted the emotion in it when one did, so the
/// app can tell the person why the voice sounds the way it does.
fn marked(
    stream: &mut dyn Stream,
    content_type: &str,
    body: &[u8],
    acted: Option<&'static str>,
    note: Option<&str>,
) -> Result<(), String> {
    let clean =
        |text: &str| -> String { text.chars().filter(|letter| !letter.is_control()).collect() };
    let acted = acted.map(clean);
    let note = note.map(clean);
    let mut headers: Vec<(&str, &str)> = Vec::new();
    if let Some(name) = acted.as_deref() {
        headers.push(("x-parlo-emotion", name));
    }
    if let Some(reason) = note.as_deref() {
        headers.push(("x-parlo-emotion-note", reason));
    }
    if headers.is_empty() {
        return respond(stream, "200 OK", content_type, body);
    }
    respond_marked(stream, "200 OK", content_type, body, &headers)
}
