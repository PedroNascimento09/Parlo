use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn streamed(
    stream: &mut dyn Stream,
    session: &Session,
    voice: &str,
    text: &str,
    language: Option<&str>,
    speed: Option<f32>,
    emotion: Option<f32>,
    narration: crate::directive::Narration,
    format: &str,
) -> Result<Flow, String> {
    let content_type = if format.starts_with("pcm") {
        "audio/pcm"
    } else {
        "audio/wav"
    };
    let segments = crate::directive::parse_with(text, speed, emotion, narration.paragraph_gap_ms);
    let mut opened = false;
    let mut outcome: Result<u32, String> =
        Err("There is no text to read. Write a sentence first.".to_string());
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
            if let Err(error) = crate::serve::http::stream_chunk(stream, &silence) {
                outcome = Err(error);
                break;
            }
            pending_pause_ms = 0;
        }
        for piece in crate::synth::sentences_for_stream(&segment.text) {
            let piece = session.with_sound(voice, &piece, segment.sound);
            outcome = speak_piece(
                session,
                stream,
                voice,
                &piece,
                language,
                segment,
                content_type,
                &mut opened,
                &mut streamed_rate,
                narration.trim,
            );
            if outcome.is_err() {
                break;
            }
        }
    }
    match outcome {
        Ok(_) if opened => {
            crate::serve::http::stream_end(stream)?;
            Ok(Flow::Serve)
        }
        _ if opened => {
            let _ = crate::serve::http::stream_end(stream);
            Ok(Flow::Serve)
        }
        _ => respond_json(
            stream,
            "500 Internal Server Error",
            "{\"detail\":{\"status\":\"error\",\"message\":\"the voice produced no audio\"}}",
        )
        .map(|()| Flow::Serve),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn speak_piece(
    session: &Session,
    stream: &mut dyn Stream,
    voice: &str,
    text: &str,
    language: Option<&str>,
    segment: &crate::directive::Segment,
    content_type: &str,
    opened: &mut bool,
    streamed_rate: &mut u32,
    trim: bool,
) -> Result<u32, String> {
    session.speak_each_with_voice_in(
        voice,
        text,
        language,
        segment.speed,
        segment.emotion,
        &mut |pcm, rate| {
            let mut trimmed;
            let pcm = if trim {
                trimmed = pcm.to_vec();
                crate::serve::session::trim_edges(&mut trimmed, rate);
                trimmed.as_slice()
            } else {
                pcm
            };
            if !*opened {
                crate::serve::http::stream_audio_head(stream, content_type)?;
                if content_type == "audio/wav" {
                    crate::serve::http::stream_wav_head(stream, rate)?;
                }
                *opened = true;
            }
            *streamed_rate = rate;
            let mut shaped;
            let audio = match (segment.volume_db, segment.brightness) {
                (None, None) => pcm,
                _ => {
                    shaped = pcm.to_vec();
                    session.shape_piece(&mut shaped, rate, segment.volume_db, segment.brightness);
                    shaped.as_slice()
                }
            };
            crate::serve::http::stream_chunk(stream, audio)
        },
    )
}

pub(crate) fn refuse(
    stream: &mut dyn Stream,
    status: &str,
    param: &str,
    message: &str,
) -> Result<Flow, String> {
    respond_json(
        stream,
        status,
        &serde_json::json!({
            "detail": { "status": "invalid", "message": message, "param": param }
        })
        .to_string(),
    )
    .map(|()| Flow::Serve)
}

/// The sample rate a format name promises, so a client that asks for
/// `wav_44100` or `pcm_16000` gets audio at that rate and not the engine's.
fn target_rate(format: &str) -> Option<u32> {
    match format {
        "wav_16000" | "pcm_16000" => Some(16_000),
        "wav_44100" => Some(44_100),
        _ => None,
    }
}

pub(crate) fn audio(
    stream: &mut dyn Stream,
    format: &str,
    pcm16: &[u8],
    rate: u32,
    effects: Option<&str>,
) -> Result<Flow, String> {
    let moved;
    let (pcm16, rate) = match target_rate(format) {
        Some(target) if target != rate => {
            moved = crate::serve::session::resample(pcm16, rate, target);
            (moved.as_slice(), target)
        }
        _ => (pcm16, rate),
    };
    if format.starts_with("pcm") {
        return respond(stream, "200 OK", "audio/pcm", pcm16).map(|()| Flow::Serve);
    }
    let wav = match encode_wav(pcm16, rate) {
        Ok(wav) => wav,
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
    let wav = match effects {
        Some(name) => match crate::effects::apply(&wav, name) {
            Ok(wav) => wav,
            Err(error) => {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &serde_json::json!({ "detail": { "status": "error", "message": error } })
                        .to_string(),
                )
                .map(|()| Flow::Serve)
            }
        },
        None => wav,
    };
    if format.starts_with("wav") {
        return respond(stream, "200 OK", "audio/wav", &wav).map(|()| Flow::Serve);
    }
    match crate::serve::routes::audio_api::encode_mp3(&wav) {
        Ok(audio) => respond(stream, "200 OK", "audio/mpeg", &audio).map(|()| Flow::Serve),
        Err(error) => respond_json(
            stream,
            "500 Internal Server Error",
            &serde_json::json!({ "detail": { "status": "error", "message": error } }).to_string(),
        )
        .map(|()| Flow::Serve),
    }
}

pub(crate) fn encode_wav(pcm16: &[u8], rate: u32) -> Result<Vec<u8>, String> {
    let format = parlo_core::AudioFormat::mono(rate).map_err(|error| error.to_string())?;
    let samples = pcm16
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32_768.0)
        .collect();
    Ok(parlo_core::wav::write_pcm16(&parlo_core::Wav {
        format,
        samples,
    }))
}

/// The paragraph gap and the silence trim a request asks for, or the defaults.
fn narration_of(request: &serde_json::Value) -> Result<crate::directive::Narration, String> {
    let default = crate::directive::Narration::default();
    let gap = request
        .get("paragraph_gap_ms")
        .and_then(|value| value.as_u64())
        .unwrap_or(default.paragraph_gap_ms as u64);
    if gap > crate::directive::MAX_PARAGRAPH_GAP_MS as u64 {
        return Err(format!(
            "paragraph_gap_ms must be at most {}",
            crate::directive::MAX_PARAGRAPH_GAP_MS
        ));
    }
    let trim = request
        .get("trim_silence")
        .and_then(|value| value.as_bool())
        .unwrap_or(default.trim);
    Ok(crate::directive::Narration {
        paragraph_gap_ms: gap as u32,
        trim,
    })
}

pub(crate) fn request_of(body: &[u8]) -> Result<serde_json::Value, String> {
    serde_json::from_slice(body).map_err(|error| format!("the request is not valid json: {error}"))
}

pub(crate) fn speech(
    ask: Ask<'_>,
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
    let voice_id = ask
        .path
        .trim_start_matches("/v1/text-to-speech/")
        .trim_end_matches("/stream")
        .trim_matches('/')
        .to_string();
    let request = match request_of(body) {
        Ok(request) => request,
        Err(error) => return refuse(stream, "400 Bad Request", "text", &error),
    };
    let text = match request.get("text").and_then(|value| value.as_str()) {
        Some(text) if !text.trim().is_empty() => text.trim().to_string(),
        _ => {
            return refuse(
                stream,
                "400 Bad Request",
                "text",
                "There is no text to read. Write a sentence first.",
            )
        }
    };
    if !crate::voice::known(&voice_id) {
        return refuse(
            stream,
            "400 Bad Request",
            "voice_id",
            &format!(
                "there is no voice named {voice_id}; ask for one of {}",
                voices_here()
            ),
        );
    }
    let format = format_of(ask.query, &request);
    if !FORMATS.contains(&format.as_str()) {
        return refuse(
            stream,
            "400 Bad Request",
            "output_format",
            &format!(
                "there is no {format} writer here; ask for one of {}",
                FORMATS.join(", ")
            ),
        );
    }
    let (speed, emotion) = match voice_settings(&request) {
        Ok(settings) => settings,
        Err(error) => return refuse(stream, "400 Bad Request", error.param, &error.message),
    };
    let narration = match narration_of(&request) {
        Ok(narration) => narration,
        Err(message) => return refuse(stream, "400 Bad Request", "paragraph_gap_ms", &message),
    };
    if let Some(refusal) =
        crate::licence::reader(Some(&voice_id), None).and_then(crate::licence::demand)
    {
        return respond_json(stream, "403 Forbidden", &refusal.to_string()).map(|()| Flow::Serve);
    }
    let language = request
        .get("language")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|language| !language.is_empty());
    if let Some(refusal) = session
        .tone_engine_for(&text, language)
        .and_then(crate::licence::demand)
    {
        return respond_json(stream, "403 Forbidden", &refusal.to_string()).map(|()| Flow::Serve);
    }
    if ask.path.ends_with("/stream") {
        return streamed(
            stream, session, &voice_id, &text, language, speed, emotion, narration, &format,
        );
    }
    let (pcm16, rate) =
        match session.speak_directives_in(&voice_id, &text, language, speed, emotion, narration) {
            Ok(speech) => (speech.pcm, speech.rate),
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
    let effects = request
        .get("audio_effects")
        .and_then(|value| value.as_str())
        .or_else(|| request.get("effects").and_then(|value| value.as_str()));
    if let Some(name) = effects {
        if crate::effects::filter(name).is_none() {
            return refuse(
                stream,
                "400 Bad Request",
                "audio_effects",
                &format!(
                    "there is no {name} effect; ask for one of {}",
                    crate::effects::names().join(", ")
                ),
            );
        }
    }
    audio(stream, &format, &pcm16, rate, effects)
}

pub(crate) fn dialogue(
    ask: Ask<'_>,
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
    let request = match request_of(body) {
        Ok(request) => request,
        Err(error) => return refuse(stream, "400 Bad Request", "inputs", &error),
    };
    let inputs = match request.get("inputs").and_then(|value| value.as_array()) {
        Some(inputs) if !inputs.is_empty() => inputs.clone(),
        _ => {
            return refuse(
                stream,
                "400 Bad Request",
                "inputs",
                "There is no line to read. Write one first.",
            )
        }
    };
    let mut turns: Vec<(String, String, Option<f32>, Option<f32>)> = Vec::new();
    for (position, input) in inputs.iter().enumerate() {
        let text = match input.get("text").and_then(|value| value.as_str()) {
            Some(text) if !text.trim().is_empty() => text.trim().to_string(),
            _ => {
                return refuse(
                    stream,
                    "400 Bad Request",
                    "inputs",
                    &format!("turn {} has no text", position + 1),
                )
            }
        };
        let voice = match input.get("voice_id").and_then(|value| value.as_str()) {
            Some(voice) if !voice.trim().is_empty() => voice.trim().to_string(),
            _ => {
                return refuse(
                    stream,
                    "400 Bad Request",
                    "inputs",
                    &format!("turn {} names no voice_id", position + 1),
                )
            }
        };
        if !crate::voice::known(&voice) {
            return refuse(
                stream,
                "400 Bad Request",
                "voice_id",
                &format!(
                    "turn {} names {voice}; ask for one of {}",
                    position + 1,
                    voices_here()
                ),
            );
        }
        let (turn_speed, turn_emotion) = match voice_settings(input) {
            Ok(settings) => settings,
            Err(error) => {
                return refuse(
                    stream,
                    "400 Bad Request",
                    error.param,
                    &format!("turn {}: {}", position + 1, error.message),
                )
            }
        };
        turns.push((voice, text, turn_speed, turn_emotion));
    }
    let format = format_of(ask.query, &request);
    if !FORMATS.contains(&format.as_str()) {
        return refuse(
            stream,
            "400 Bad Request",
            "output_format",
            &format!(
                "there is no {format} writer here; ask for one of {}",
                FORMATS.join(", ")
            ),
        );
    }
    let (speed, emotion) = match voice_settings(&request) {
        Ok(settings) => settings,
        Err(error) => return refuse(stream, "400 Bad Request", error.param, &error.message),
    };
    let (pcm16, rate) = match session.speak_dialogue(&turns, speed, emotion) {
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
    let effects = request
        .get("audio_effects")
        .and_then(|value| value.as_str())
        .or_else(|| request.get("effects").and_then(|value| value.as_str()));
    if let Some(name) = effects {
        if crate::effects::filter(name).is_none() {
            return refuse(
                stream,
                "400 Bad Request",
                "audio_effects",
                &format!(
                    "there is no {name} effect; ask for one of {}",
                    crate::effects::names().join(", ")
                ),
            );
        }
    }
    audio(stream, &format, &pcm16, rate, effects)
}
