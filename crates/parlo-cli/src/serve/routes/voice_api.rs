use super::super::auth::authorised;
use super::super::http::{respond, respond_json};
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

fn voice_rows() -> Vec<serde_json::Value> {
    let installed: std::collections::HashMap<&str, bool> = crate::models::status()
        .into_iter()
        .map(|model| (model.id, model.installed))
        .collect();
    let mut rows: Vec<serde_json::Value> = Vec::new();
    for engine in crate::registry::SYNTHESIS {
        for id in engine.voices {
            let Some(spec) = crate::registry::model(id) else {
                continue;
            };
            let meta = crate::voice_meta::of(id, spec);
            let mut labels = serde_json::Map::new();
            labels.insert("source".to_string(), "parlo".into());
            labels.insert("engine".to_string(), engine.id.into());
            labels.insert(
                "language".to_string(),
                spec.languages.first().copied().unwrap_or("").into(),
            );
            labels.insert(
                "installed".to_string(),
                installed.get(id).copied().unwrap_or(false).into(),
            );
            labels.insert("licence".to_string(), spec.licence.into());
            labels.insert("tier".to_string(), crate::registry::tier(engine).into());
            labels.insert("size_mb".to_string(), (spec.bytes / 1_000_000).into());
            let mut sources = serde_json::Map::new();
            if let Some(accent) = meta.accent {
                labels.insert("accent".to_string(), accent.into());
                sources.insert(
                    "accent".to_string(),
                    "kokoro speaker id: a_ American, b_ British".into(),
                );
            }
            if let Some(gender) = meta.gender {
                labels.insert("gender".to_string(), gender.into());
                sources.insert(
                    "gender".to_string(),
                    "kokoro speaker id: _f_ female, _m_ male".into(),
                );
            }
            if let Some(variant) = meta.variant {
                labels.insert("variant".to_string(), variant.into());
                sources.insert("variant".to_string(), "catalogue language tag".into());
            }
            let mut row = serde_json::json!({
                "voice_id": id,
                "name": spec.name,
                "category": "premade",
                "labels": serde_json::Value::Object(labels),
            });
            if !sources.is_empty() {
                row["metadata_sources"] = serde_json::Value::Object(sources);
            }
            rows.push(row);
        }
    }
    rows.sort_by(|left, right| left["voice_id"].as_str().cmp(&right["voice_id"].as_str()));
    rows
}

fn voice_row(id: &str) -> Option<serde_json::Value> {
    voice_rows()
        .into_iter()
        .find(|row| row["voice_id"].as_str() == Some(id))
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

fn query_value(query: &str, key: &str) -> Option<String> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value.replace('+', " ").replace("%20", " ").to_string())
}

fn carries(row: &serde_json::Value, key: &str, wanted: &str) -> bool {
    row["labels"][key]
        .as_str()
        .map(|value| value.eq_ignore_ascii_case(wanted))
        .unwrap_or(false)
}

fn variants(rows: &[serde_json::Value]) -> Vec<String> {
    let mut tags: Vec<String> = rows
        .iter()
        .filter_map(|row| row["labels"]["variant"].as_str().map(|tag| tag.to_string()))
        .collect();
    tags.sort_unstable();
    tags.dedup();
    tags
}

fn voices_page(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    _headers: &[(String, String)],
    _token: &str,
    _body: &[u8],
    _session: &Session,
) -> Result<Flow, String> {
    let mut rows = voice_rows();
    let tags = variants(&rows);
    for (key, allowed) in [
        ("gender", &["female", "male"][..]),
        ("accent", &["american", "british"][..]),
    ] {
        if let Some(wanted) = query_value(ask.query, key) {
            let wanted = wanted.trim().to_ascii_lowercase();
            if !allowed.contains(&wanted.as_str()) {
                return refuse(
                    stream,
                    "400 Bad Request",
                    key,
                    &format!(
                        "there is no {key} named {wanted}; ask for one of {}",
                        allowed.join(", ")
                    ),
                );
            }
            rows.retain(|row| carries(row, key, &wanted));
        }
    }
    if let Some(wanted) = query_value(ask.query, "variant") {
        if !tags.iter().any(|tag| tag.eq_ignore_ascii_case(&wanted)) {
            return refuse(
                stream,
                "400 Bad Request",
                "variant",
                &format!(
                    "there is no variant named {wanted}; ask for one of {}",
                    tags.join(", ")
                ),
            );
        }
        rows.retain(|row| carries(row, "variant", &wanted));
    }
    if let Some(search) = query_value(ask.query, "search") {
        let needle = search.trim().to_ascii_lowercase();
        if !needle.is_empty() {
            rows.retain(|row| {
                row["voice_id"]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase()
                    .contains(&needle)
                    || row["name"]
                        .as_str()
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                        .contains(&needle)
                    || row["labels"]["language"]
                        .as_str()
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                        .contains(&needle)
            });
        }
    }
    let payload = serde_json::json!({ "voices": rows });
    respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve)
}

fn voice_detail(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    _headers: &[(String, String)],
    _token: &str,
    _body: &[u8],
    _session: &Session,
) -> Result<Flow, String> {
    let id = ask.path.trim_start_matches("/v1/voices/").trim_matches('/');
    match voice_row(id) {
        Some(row) => respond_json(stream, "200 OK", &row.to_string()).map(|()| Flow::Serve),
        None => respond_json(
            stream,
            "404 Not Found",
            &serde_json::json!({
                "detail": {
                    "status": "not_found",
                    "message": format!("there is no voice named {id}; ask for one of {}", voices_here()),
                    "param": "voice_id",
                }
            })
            .to_string(),
        )
        .map(|()| Flow::Serve),
    }
}

fn preview(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    _headers: &[(String, String)],
    _token: &str,
    _body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    let id = ask
        .path
        .trim_start_matches("/v1/voices/")
        .trim_end_matches("/preview")
        .trim_matches('/');
    let Some(row) = voice_row(id) else {
        return respond_json(
            stream,
            "404 Not Found",
            &serde_json::json!({
                "detail": {
                    "status": "not_found",
                    "message": format!("there is no voice named {id}; ask for one of {}", voices_here()),
                    "param": "voice_id",
                }
            })
            .to_string(),
        )
        .map(|()| Flow::Serve);
    };
    let language = row["labels"]["language"]
        .as_str()
        .unwrap_or("")
        .to_ascii_lowercase();
    let sentence = match language.as_str() {
        "pt" | "br" => "Olá, esta é a minha voz.",
        "es" => "Hola, esta es mi voz.",
        "fr" => "Bonjour, c'est ma voix.",
        "de" => "Hallo, das ist meine Stimme.",
        "it" => "Ciao, questa è la mia voce.",
        "nl" => "Hallo, dit is mijn stem.",
        "pl" => "Cześć, to mój głos.",
        "sv" => "Hej, det här är min röst.",
        "da" => "Hej, det her er min stemme.",
        "fi" => "Hei, tämä on ääneni.",
        "el" => "Γεια, αυτή είναι η φωνή μου.",
        "ro" => "Salut, aceasta este vocea mea.",
        "hu" => "Szia, ez az én hangom.",
        "tr" => "Merhaba, bu benim sesim.",
        "uk" => "Привіт, це мій голос.",
        "cs" => "Ahoj, toto je můj hlas.",
        "ca" => "Hola, aquesta és la meva veu.",
        "ru" => "Привет, это мой голос.",
        "ja" => "こんにちは、これは私の声です。",
        "zh" => "你好，这是我的声音。",
        "hi" => "नमस्ते, यह मेरी आवाज़ है।",
        _ => "Hello, this is my voice.",
    };
    if let Some(cached) = crate::voices::read_preview(id, &language) {
        return respond(stream, "200 OK", "audio/wav", &cached).map(|()| Flow::Serve);
    }
    let (pcm16, rate) = match session.speak_with_voice_reading(id, sentence, None, None) {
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
    let wav = match encode_wav(&pcm16, rate) {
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
    let _ = crate::voices::write_preview(id, &language, &wav);
    respond(stream, "200 OK", "audio/wav", &wav).map(|()| Flow::Serve)
}

fn models(
    _ask: Ask<'_>,
    stream: &mut dyn Stream,
    _headers: &[(String, String)],
    _token: &str,
    _body: &[u8],
    _session: &Session,
) -> Result<Flow, String> {
    let payload = serde_json::json!({
        "models": [{
            "model_id": "parlo_tts",
            "name": "Parlo speech",
            "can_do_text_to_speech": true,
            "languages": [],
        }]
    });
    respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve)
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

struct SettingsError {
    param: &'static str,
    message: String,
}

fn invalid(param: &'static str, message: impl Into<String>) -> SettingsError {
    SettingsError {
        param,
        message: message.into(),
    }
}

fn setting(request: &serde_json::Value, key: &str) -> Option<f64> {
    request
        .get("voice_settings")
        .and_then(|settings| settings.get(key))
        .and_then(|value| value.as_f64())
}

fn setting_any(request: &serde_json::Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|key| setting(request, key))
}

fn voice_settings(
    request: &serde_json::Value,
) -> Result<(Option<f32>, Option<f32>), SettingsError> {
    let speed = setting(request, "speed").map(|value| value as f32);
    if let Some(pace) = speed {
        if !(0.5..=2.0).contains(&pace) {
            return Err(invalid("voice_settings", "speed must be between 0.5 and 2"));
        }
    }
    let style = setting_any(request, &["style_exaggeration", "style"]).map(|value| value as f32);
    if let Some(level) = style {
        if !(0.0..=2.0).contains(&level) {
            return Err(invalid(
                "voice_settings",
                "style must be between 0.0 and 2.0",
            ));
        }
    }
    for key in ["stability", "similarity", "similarity_boost"] {
        if let Some(value) = setting(request, key) {
            if !(0.0..=1.0).contains(&value) {
                return Err(invalid(
                    "voice_settings",
                    format!("{key} must be between 0.0 and 1.0"),
                ));
            }
        }
    }
    if let Some(value) = request
        .get("voice_settings")
        .and_then(|settings| settings.get("use_speaker_boost"))
    {
        if !value.is_boolean() {
            return Err(invalid(
                "voice_settings",
                "use_speaker_boost must be true or false",
            ));
        }
    }
    if let Some(value) = request.get("seed") {
        let valid = value
            .as_u64()
            .map(|seed| seed <= u32::MAX as u64)
            .unwrap_or(false);
        if !valid {
            return Err(invalid(
                "seed",
                "seed must be an integer between 0 and 4294967295",
            ));
        }
    }
    Ok((speed, style))
}

fn streamed(
    stream: &mut dyn Stream,
    session: &Session,
    voice: &str,
    text: &str,
    speed: Option<f32>,
    emotion: Option<f32>,
    format: &str,
) -> Result<Flow, String> {
    let content_type = if format.starts_with("pcm") {
        "audio/pcm"
    } else {
        "audio/wav"
    };
    let segments = crate::directive::parse(text, speed, emotion);
    let mut opened = false;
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
            if let Err(error) = crate::serve::http::stream_chunk(stream, &silence) {
                outcome = Err(error);
                break;
            }
            pending_pause_ms = 0;
        }
        for piece in crate::synth::sentences_for_stream(&segment.text) {
            outcome = speak_piece(
                session,
                stream,
                voice,
                &piece,
                segment.speed,
                segment.emotion,
                content_type,
                &mut opened,
                &mut streamed_rate,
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
fn speak_piece(
    session: &Session,
    stream: &mut dyn Stream,
    voice: &str,
    text: &str,
    speed: Option<f32>,
    emotion: Option<f32>,
    content_type: &str,
    opened: &mut bool,
    streamed_rate: &mut u32,
) -> Result<u32, String> {
    session.speak_each_with_voice(voice, text, speed, emotion, &mut |pcm, rate| {
        if !*opened {
            crate::serve::http::stream_audio_head(stream, content_type)?;
            if content_type == "audio/wav" {
                crate::serve::http::stream_wav_head(stream, rate)?;
            }
            *opened = true;
        }
        *streamed_rate = rate;
        crate::serve::http::stream_chunk(stream, pcm)
    })
}

fn refuse(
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

fn audio(
    stream: &mut dyn Stream,
    format: &str,
    pcm16: &[u8],
    rate: u32,
    effects: Option<&str>,
) -> Result<Flow, String> {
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
    match super::audio_api::encode_mp3(&wav) {
        Ok(audio) => respond(stream, "200 OK", "audio/mpeg", &audio).map(|()| Flow::Serve),
        Err(error) => respond_json(
            stream,
            "500 Internal Server Error",
            &serde_json::json!({ "detail": { "status": "error", "message": error } }).to_string(),
        )
        .map(|()| Flow::Serve),
    }
}

fn encode_wav(pcm16: &[u8], rate: u32) -> Result<Vec<u8>, String> {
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

fn request_of(body: &[u8]) -> Result<serde_json::Value, String> {
    serde_json::from_slice(body).map_err(|error| format!("the request is not valid json: {error}"))
}

fn speech(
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
        _ => return refuse(stream, "400 Bad Request", "text", "text must not be empty"),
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
    if ask.path.ends_with("/stream") {
        return streamed(stream, session, &voice_id, &text, speed, emotion, &format);
    }
    let (pcm16, rate) = match session.speak_directives(&voice_id, &text, speed, emotion) {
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

fn dialogue(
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
                "inputs must not be empty",
            )
        }
    };
    let mut turns: Vec<(String, String)> = Vec::new();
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
        turns.push((voice, text));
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
