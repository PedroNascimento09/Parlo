// SPDX-License-Identifier: AGPL-3.0-only
use std::time::{SystemTime, UNIX_EPOCH};

use super::super::auth::authorised;
use super::super::http::{error_json, header, respond_json, Stream};
use super::super::{
    consent_for, json_string, now_seconds, respond_audio, respond_audio_with, respond_named,
    synthesized_wav, voice_store, wav_seconds, Flow, Session, VoiceRequest, VoiceTarget,
    DEFAULT_VOICE_TEXT, MAX_REFERENCE_SECONDS, MAX_SAMPLE_SECONDS, MIN_SAMPLE_SECONDS,
};

pub(crate) fn route(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    if !(path == "/voice" || path.starts_with("/voice/")) {
        return None;
    }
    Some(handle(method, path, stream, headers, token, body, session))
}

/// The voice a language reads with when no engine designs one, for the refusal
/// that offers the reader a way to hear the text anyway.
fn design_fallback(language: &str) -> serde_json::Value {
    match crate::design::catalogue_voice(language) {
        Ok((engine, voice)) => serde_json::json!({
            "engine": engine,
            "voice": voice,
            "language": language,
        }),
        Err(_) => serde_json::Value::Null,
    }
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
    if method == "GET" && path == "/voice" {
        return match voice_store().list() {
            Ok(profiles) => {
                let listed = serde_json::to_string(&profiles).unwrap_or_else(|_| "[]".to_string());
                respond_json(stream, "200 OK", &format!("{{\"profiles\":{listed}}}"))
                    .map(|()| Flow::Serve)
            }
            Err(error) => respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/voice" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: VoiceRequest = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
                )
                .map(|()| Flow::Serve)
            }
        };
        let purpose = request
            .purpose
            .unwrap_or_else(|| "local voice cloning and playback".to_string());
        let scope = request
            .scope
            .unwrap_or_else(|| "on this computer".to_string());
        let consent = match consent_for(
            request.origin.as_deref(),
            request.declared_authorisation,
            purpose,
            scope,
            now_seconds(),
        ) {
            Ok(consent) => consent,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                )
                .map(|()| Flow::Serve)
            }
        };
        let language = request.language.unwrap_or_else(|| "pt-PT".to_string());
        let store = voice_store();
        let created = store
            .create(&request.label, &language, consent)
            .and_then(|profile| {
                if request.encrypt {
                    store.set_encryption(&profile.id, true)
                } else {
                    Ok(profile)
                }
            });
        return match created {
            Ok(profile) => {
                let body = serde_json::to_string(&profile).unwrap_or_else(|_| "{}".to_string());
                respond_json(stream, "201 Created", &body).map(|()| Flow::Serve)
            }
            Err(error) => respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && (path == "/voice/revoke" || path == "/voice/delete") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let target: VoiceTarget = match serde_json::from_slice(body) {
            Ok(target) => target,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
                )
                .map(|()| Flow::Serve)
            }
        };
        let store = voice_store();
        let outcome = if path == "/voice/revoke" {
            store
                .revoke(&target.id, now_seconds())
                .map(|profile| serde_json::to_string(&profile).unwrap_or_else(|_| "{}".to_string()))
        } else {
            let removed = store
                .get(&target.id)
                .map(|profile| profile.artefacts)
                .unwrap_or_default();
            store.delete(&target.id).map(|()| {
            serde_json::json!({
                "deleted": true,
                "removed": removed,
                "message": "Deleted. The sample and everything made from it are gone; copies in system backups are outside Parlo's reach.",
            })
            .to_string()
        })
        };
        return match outcome {
            Ok(body) => respond_json(stream, "200 OK", &body).map(|()| Flow::Serve),
            Err(error) => {
                let status = match error {
                    parlo_core::VoiceError::NotFound(_) => "404 Not Found",
                    _ => "400 Bad Request",
                };
                respond_json(
                    stream,
                    status,
                    &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
                )
                .map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path == "/voice/sample" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let Some(id) = header(headers, "x-parlo-voice") else {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"the sample needs a voice profile id\"}",
            )
            .map(|()| Flow::Serve);
        };
        let audio = match parlo_core::wav::read_pcm16(body) {
            Ok(audio) => audio,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json(&format!("the sample is not a readable wav: {error}")),
                )
                .map(|()| Flow::Serve)
            }
        };
        let seconds = wav_seconds(body);
        if !(MIN_SAMPLE_SECONDS..=MAX_REFERENCE_SECONDS).contains(&seconds) {
            return respond_json(
            stream,
            "400 Bad Request",
            &error_json(&format!(
                "the sample is {seconds:.1} s; a voice profile takes between {MIN_SAMPLE_SECONDS:.0} and {MAX_REFERENCE_SECONDS:.0} s of speech"
            )),
        )
        .map(|()| Flow::Serve);
        }
        // The engine that will clone this voice decides which part of the
        // recording it learns from, and the profile keeps where that was.
        let profile = match voice_store().get(&id) {
            Ok(profile) => profile,
            Err(error) => {
                return respond_json(stream, "404 Not Found", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        let (engine, window) = crate::voice::window_for(&profile.language);
        let rate = audio.format.sample_rate();
        let kept_range = crate::voice::keep(&audio.samples, rate, window);
        let whole = kept_range.start == 0 && kept_range.length == audio.samples.len();
        let kept = if whole {
            body.to_vec()
        } else {
            parlo_core::wav::write_pcm16(&parlo_core::wav::Wav {
                format: audio.format,
                samples: audio.samples[kept_range.start..kept_range.start + kept_range.length]
                    .to_vec(),
            })
        };
        let kept_audio = match parlo_core::wav::read_pcm16(&kept) {
            Ok(audio) => audio,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json(&format!("the sample is not a readable wav: {error}")),
                )
                .map(|()| Flow::Serve)
            }
        };
        if let Some(problem) = crate::sample::problem(&kept_audio.samples, wav_seconds(&kept)) {
            return respond_json(stream, "400 Bad Request", &error_json(&problem))
                .map(|()| Flow::Serve);
        }
        return match voice_store().save_sample(&id, &kept) {
            Ok(_) => {
                let kept = parlo_core::voice::Window {
                    start_ms: millis(kept_range.start, rate),
                    length_ms: millis(kept_range.length, rate),
                    total_ms: millis(audio.samples.len(), rate),
                    strategy: window.id().to_string(),
                    engine: engine.to_string(),
                };
                let profile = match voice_store().set_window(&id, kept) {
                    Ok(profile) => profile,
                    Err(error) => {
                        return respond_json(
                            stream,
                            "400 Bad Request",
                            &error_json(&error.to_string()),
                        )
                        .map(|()| Flow::Serve)
                    }
                };
                let saved = serde_json::to_string(&profile).unwrap_or_else(|_| "{}".to_string());
                respond_json(stream, "200 OK", &saved).map(|()| Flow::Serve)
            }
            Err(error) => {
                let status = match error {
                    parlo_core::VoiceError::NotFound(_) => "404 Not Found",
                    _ => "400 Bad Request",
                };
                respond_json(stream, status, &error_json(&error.to_string())).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path == "/voice/consent" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let Some(id) = header(headers, "x-parlo-voice") else {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"the permission needs a voice profile id\"}",
            )
            .map(|()| Flow::Serve);
        };
        if parlo_core::wav::read_pcm16(body).is_err() {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json("the permission is not a readable wav"),
            )
            .map(|()| Flow::Serve);
        }
        let seconds = wav_seconds(body);
        if !(1.0..=MAX_SAMPLE_SECONDS).contains(&seconds) {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json(&format!(
                    "the permission is {seconds:.1} s; it takes up to {MAX_SAMPLE_SECONDS:.0} s of speech"
                )),
            )
            .map(|()| Flow::Serve);
        }
        return match voice_store().save_consent(&id, body, now_seconds()) {
            Ok(profile) => {
                let saved = serde_json::to_string(&profile).unwrap_or_else(|_| "{}".to_string());
                respond_json(stream, "200 OK", &saved).map(|()| Flow::Serve)
            }
            Err(error) => {
                let status = match error {
                    parlo_core::VoiceError::NotFound(_) => "404 Not Found",
                    _ => "400 Bad Request",
                };
                respond_json(stream, status, &error_json(&error.to_string())).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path == "/voice/consent/play" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let target: VoiceTarget = match serde_json::from_slice(body) {
            Ok(target) => target,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        return match voice_store().consent(&target.id) {
            Ok(bytes) => respond_audio(stream, &bytes, "").map(|()| Flow::Serve),
            Err(error) => respond_json(stream, "404 Not Found", &error_json(&error.to_string()))
                .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/voice/sample/play" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let target: VoiceTarget = match serde_json::from_slice(body) {
            Ok(target) => target,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        let store = voice_store();
        match store.sample(&target.id) {
            Ok(bytes) => return respond_audio(stream, &bytes, "").map(|()| Flow::Serve),
            Err(error) => {
                let revoked = store
                    .get(&target.id)
                    .map(|profile| !profile.usable())
                    .unwrap_or(false);
                if !revoked {
                    return respond_json(stream, "404 Not Found", &error_json(&error.to_string()))
                        .map(|()| Flow::Serve);
                }
            }
        }
        return match session
            .speak(DEFAULT_VOICE_TEXT)
            .and_then(|(pcm, rate)| synthesized_wav(&pcm, rate))
        {
            Ok(audio) => respond_audio(stream, &audio, "").map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("the default voice did not answer: {error}")),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/voice/export" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let target: VoiceTarget = match serde_json::from_slice(body) {
            Ok(target) => target,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        let store = voice_store();
        let profile = match store.get(&target.id) {
            Ok(profile) => profile,
            Err(error) => {
                return respond_json(stream, "404 Not Found", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        let sample = store.sample(&target.id).unwrap_or_default();
        let exported = crate::voicefile::export(&profile, &sample);
        return respond_named(stream, &format!("parlo-voice-{}.txt", target.id), &exported)
            .map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/voice/import" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        return match crate::voicefile::import_into(&voice_store(), body) {
            Ok(profile) => {
                let text = serde_json::to_string(&profile).unwrap_or_else(|_| "{}".to_string());
                respond_json(stream, "201 Created", &text).map(|()| Flow::Serve)
            }
            Err(error) => respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/voice/compare" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        #[derive(serde::Deserialize)]
        struct CompareRequest {
            text: String,
            #[serde(default)]
            voices: Vec<String>,
            #[serde(default)]
            pack: Option<String>,
        }
        let request: CompareRequest = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
                )
                .map(|()| Flow::Serve)
            }
        };
        let voices = match request.pack.as_deref() {
            Some(name) => {
                if !request.voices.is_empty() {
                    return respond_json(
                        stream,
                        "400 Bad Request",
                        &error_json("send either two voices or a pack, not both"),
                    )
                    .map(|()| Flow::Serve);
                }
                match crate::packs::read(name) {
                    Ok(pack) => pack.voices,
                    Err(error) => {
                        return respond_json(stream, "400 Bad Request", &error_json(&error))
                            .map(|()| Flow::Serve)
                    }
                }
            }
            None => request.voices.clone(),
        };
        let specs =
            match crate::compare::plan(&request.text, &voices, crate::compare::revoked_in_store) {
                Ok(specs) => specs,
                Err(error) => {
                    return respond_json(
                        stream,
                        "400 Bad Request",
                        &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                    )
                    .map(|()| Flow::Serve)
                }
            };
        let (readings, samples, rate) =
            match crate::compare::render(&specs, &request.text, |spec, text| {
                session.speak_with_voice(&spec.id, text)
            }) {
                Ok(result) => result,
                Err(error) => {
                    return respond_json(
                        stream,
                        "500 Internal Server Error",
                        &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                    )
                    .map(|()| Flow::Serve)
                }
            };
        let wav = match crate::compare::to_wav(&samples, rate) {
            Ok(wav) => wav,
            Err(error) => {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                )
                .map(|()| Flow::Serve)
            }
        };
        use base64::Engine as _;
        let body = serde_json::json!({
            "text": request.text.trim(),
            "readings": readings,
            "sample_rate": rate,
            "audio": base64::engine::general_purpose::STANDARD.encode(&wav),
        })
        .to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "GET" && path == "/voice/design" {
        let root = crate::config::data_root();
        let presets: Vec<serde_json::Value> = crate::design::load(&root)
            .unwrap_or_default()
            .into_iter()
            .map(|preset| {
                serde_json::json!({
                    "name": preset.name,
                    "language": preset.language,
                    "instruction": preset.instruction,
                    "engine": preset.engine,
                    "voice": preset.voice,
                    "speed": preset.speed,
                })
            })
            .collect();
        let engines: Vec<serde_json::Value> = crate::registry::SYNTHESIS
            .iter()
            .filter(|engine| engine.design)
            .map(|engine| {
                serde_json::json!({
                    "id": engine.id,
                    "name": engine.name,
                    "licence": engine.licence,
                    "terms": engine.terms,
                    "licence_text": crate::licence::licence_text(engine),
                    "notice": crate::licence::notice(engine),
                    "commercial": engine.commercial,
                    "on": crate::registry::enabled(engine),
                })
            })
            .collect();
        let fallback = design_fallback(crate::config::load().to.as_str());
        let body = serde_json::json!({
            "presets": presets,
            "engines": engines,
            "fallback": fallback,
        })
        .to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/voice/design" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        #[derive(serde::Deserialize)]
        struct DesignRequest {
            text: String,
            #[serde(default)]
            instruction: Option<String>,
            #[serde(default)]
            language: Option<String>,
            #[serde(default)]
            speed: Option<f32>,
            #[serde(default)]
            mode: Option<String>,
        }
        let request: DesignRequest = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
                )
                .map(|()| Flow::Serve)
            }
        };
        let text = request.text.trim().to_string();
        if text.is_empty() {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json("write something to read aloud first"),
            )
            .map(|()| Flow::Serve);
        }
        if let Some(pace) = request.speed {
            if !(0.5..=2.0).contains(&pace) {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json("the speed must be between 0.5 and 2.0"),
                )
                .map(|()| Flow::Serve);
            }
        }
        let language = request
            .language
            .clone()
            .unwrap_or_else(|| crate::config::load().to);
        let catalogue = request.mode.as_deref() == Some("catalogue");
        let (engine, voice, licence, designed, instruction) = if catalogue {
            let (engine, voice) = match crate::design::catalogue_voice(&language) {
                Ok(found) => found,
                Err(error) => {
                    return respond_json(stream, "400 Bad Request", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            };
            let licence = crate::registry::engine(engine)
                .map(|spec| spec.licence)
                .unwrap_or("");
            (
                engine.to_string(),
                voice.to_string(),
                licence.to_string(),
                false,
                String::new(),
            )
        } else {
            let instruction = request
                .instruction
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .to_string();
            if instruction.is_empty() {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json("the voice needs words that describe it"),
                )
                .map(|()| Flow::Serve);
            }
            if instruction.chars().count() > crate::design::MAX_INSTRUCTION {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json(&format!(
                        "the description is longer than {} characters",
                        crate::design::MAX_INSTRUCTION
                    )),
                )
                .map(|()| Flow::Serve);
            }
            let Some(spec) = crate::voice::design_engine() else {
                let body = serde_json::json!({
                    "error": "voice design needs an engine this build can run: voxcpm (VoxCPM2) and cosyvoice (CosyVoice-2 Instruct) are Apache-2.0, and PARLO_TTS_DESIGN=1 turns them on",
                    "code": "no_design_engine",
                    "hint": "The installed voice still reads your text, with the button beside this one.",
                    "fallback": design_fallback(&language),
                })
                .to_string();
                return respond_json(stream, "409 Conflict", &body).map(|()| Flow::Serve);
            };
            (
                spec.id.to_string(),
                String::new(),
                spec.licence.to_string(),
                true,
                instruction,
            )
        };
        let speech = if designed {
            session.speak_designed(&instruction, &text, request.speed)
        } else {
            session.speak_with_voice_reading(&voice, &text, request.speed, None)
        };
        let (pcm16, rate) = match speech {
            Ok(speech) => speech,
            Err(error) => {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                )
                .map(|()| Flow::Serve)
            }
        };
        if pcm16.is_empty() {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &error_json("the voice produced no audio"),
            )
            .map(|()| Flow::Serve);
        }
        let wav = match synthesized_wav(&pcm16, rate) {
            Ok(wav) => wav,
            Err(error) => {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                )
                .map(|()| Flow::Serve)
            }
        };
        use base64::Engine as _;
        let seconds = pcm16.len() as f32 / 2.0 / rate as f32;
        let body = serde_json::json!({
            "audio": base64::engine::general_purpose::STANDARD.encode(&wav),
            "engine": engine,
            "voice": voice,
            "licence": licence,
            "designed": designed,
            "instruction": instruction,
            "seconds": seconds,
            "rate": rate,
            "sample_rate": rate,
        })
        .to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "GET" && path == "/voice/engines" {
        let config = crate::config::load();
        let installed = crate::models::status();
        let rows: Vec<serde_json::Value> = crate::setup::engines()
            .map(|engine| {
                let ready = engine.voices.iter().any(|voice| {
                    installed
                        .iter()
                        .any(|model| model.installed && model.id == *voice)
                });
                serde_json::json!({
                    "id": engine.id,
                    "name": engine.name,
                    "licence": engine.licence,
                    "terms": engine.terms,
                    "licence_text": crate::licence::licence_text(engine),
                    "notice": crate::licence::notice(engine),
                    "commercial": engine.commercial,
                    "languages": engine.languages(),
                    "installed": ready,
                    "switch": crate::licence::switch_on_in(&config, engine.id),
                    "accepted": crate::licence::accepted_in(&config, engine),
                    "bytes": engine.voices.iter().filter_map(|voice| crate::registry::model(voice)).map(|spec| spec.bytes).sum::<u64>(),
                })
            })
            .collect();
        let body = serde_json::json!({ "engines": rows }).to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/voice/accept" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        #[derive(serde::Deserialize)]
        struct AcceptRequest {
            engine: String,
        }
        let request: AcceptRequest = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        let Some(engine) = crate::registry::engine(request.engine.trim()) else {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json("that engine is not in this build"),
            )
            .map(|()| Flow::Serve);
        };
        return match crate::licence::accept(engine) {
            Ok(receipt) => {
                let body = serde_json::json!({
                    "engine": engine.id,
                    "accepted": receipt.is_some(),
                    "accepted_at": receipt.map(|receipt| receipt.accepted_at),
                    "notice": crate::licence::notice(engine),
                })
                .to_string();
                respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
            }
            Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
                .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/voice/switch" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        #[derive(serde::Deserialize)]
        struct SwitchRequest {
            engine: String,
            on: bool,
        }
        let request: SwitchRequest = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        return match crate::licence::turn(&request.engine, request.on) {
            Ok(engine) => {
                let body = serde_json::json!({ "engine": engine.id, "on": request.on }).to_string();
                respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
            }
            Err(error) => {
                respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "GET" && path == "/voice/setup" {
        let body = serde_json::json!({
            "progress": crate::models::setup_progress(),
            "running": crate::models::download_running(),
            "demo": demo_clone(),
        })
        .to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/voice/setup/cancel" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        return match crate::models::cancel() {
            Ok(()) => respond_json(stream, "200 OK", "{\"canceled\":true}").map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "GET" && path == "/voice/takes" {
        let body = serde_json::json!({ "takes": crate::clone_takes::list() }).to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "GET" && path.starts_with("/voice/takes/") {
        let id = path["/voice/takes/".len()..].trim();
        return match crate::clone_takes::audio(id) {
            Ok(bytes) => respond_audio(stream, &bytes, "").map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "404 Not Found", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path.starts_with("/voice/takes/") {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let id = path["/voice/takes/".len()..]
            .trim_end_matches("/delete")
            .trim();
        return match crate::clone_takes::delete(id) {
            Ok(()) => respond_json(stream, "200 OK", "{\"deleted\":true}").map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "404 Not Found", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path == "/voice/setup" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        #[derive(serde::Deserialize)]
        struct SetupRequest {
            engine: String,
            #[serde(default)]
            accept_noncommercial: bool,
        }
        let request: SetupRequest = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        let plan = match crate::setup::plan(&request.engine, request.accept_noncommercial) {
            Ok(plan) => plan,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error))
                    .map(|()| Flow::Serve)
            }
        };
        std::thread::spawn(move || {
            if let Err(error) = crate::setup::run(&plan) {
                eprintln!("voice setup: {error}");
            }
        });
        return respond_json(stream, "202 Accepted", "{\"started\":true}").map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/voice/clone" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        #[derive(serde::Deserialize)]
        struct CloneRequest {
            profile: String,
            text: String,
            #[serde(default)]
            accept_noncommercial: bool,
            /// 1.0 reads at the voice's own pace; a little under or over is
            /// how a slow take or a hurried one is asked for.
            #[serde(default = "one_speed")]
            speed: f32,
        }
        let request: CloneRequest = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(error) => {
                return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        if !(0.75..=1.5).contains(&request.speed) {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json(&format!(
                    "the speed is {}; it goes between 0.75 and 1.5",
                    request.speed
                )),
            )
            .map(|()| Flow::Serve);
        }
        if request.text.trim().is_empty() {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json("the clone needs a sentence to read"),
            )
            .map(|()| Flow::Serve);
        }
        let store = voice_store();
        let profile = match store.get(&request.profile) {
            Ok(profile) => profile,
            Err(error) => {
                return respond_json(stream, "404 Not Found", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        if !profile.usable() {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json(&format!(
                    "voice profile {} was revoked, so it cannot speak",
                    profile.id
                )),
            )
            .map(|()| Flow::Serve);
        }
        if demo_clone() {
            let audio = match demo_clone_audio(&request.text) {
                Ok(audio) => audio,
                Err(error) => {
                    return respond_json(stream, "500 Internal Server Error", &error_json(&error))
                        .map(|()| Flow::Serve)
                }
            };
            let take = keep_clip(
                &profile,
                DEMO_ENGINE_NAME,
                &request.text,
                request.speed,
                &audio,
                None,
            );
            return respond_clip(stream, &audio, take, None);
        }
        let sample = match store.sample(&profile.id) {
            Ok(sample) => sample,
            Err(error) => {
                return respond_json(stream, "404 Not Found", &error_json(&error.to_string()))
                    .map(|()| Flow::Serve)
            }
        };
        let cloner = match crate::voice::cloner(&profile.language) {
            Ok(cloner) => cloner,
            Err(reason) => {
                return respond_json(stream, "400 Bad Request", &error_json(&reason))
                    .map(|()| Flow::Serve)
            }
        };
        if !cloner.engine.commercial && !request.accept_noncommercial {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json(&format!(
                    "{} is non commercial: read {} and send accept_noncommercial with the request",
                    cloner.engine.name,
                    crate::licence::licence_text(cloner.engine)
                )),
            )
            .map(|()| Flow::Serve);
        }
        let folder = std::env::temp_dir().join(format!(
            "parlo-clone-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|elapsed| elapsed.as_nanos())
                .unwrap_or_default()
        ));
        if let Err(error) = std::fs::create_dir_all(&folder) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot prepare the reference: {error}")),
            )
            .map(|()| Flow::Serve);
        }
        let reference = folder.join("reference.wav");
        if let Err(error) = std::fs::write(&reference, &sample) {
            let _ = std::fs::remove_dir_all(&folder);
            return respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot write the reference: {error}")),
            )
            .map(|()| Flow::Serve);
        }
        let voice = crate::clone::Voice {
            engine: cloner.engine.id,
            engine_name: cloner.engine.name,
            commercial: cloner.engine.commercial,
            model: cloner.model.id,
            voice: crate::clone::voice_id(&profile.id),
            reference: reference.clone(),
            language: profile.language.clone(),
            speed: request.speed,
        };
        let sentence = crate::narration::Request {
            text: request.text.clone(),
            language: profile.language.clone(),
            voice: None,
            profile: Some(profile.label.clone()),
            cloning: Some(cloner.engine.name.to_string()),
            reference: Some(reference),
            licence: if cloner.engine.commercial {
                None
            } else {
                Some(crate::licence::licence_text(cloner.engine))
            },
        };
        let out = folder.join("clone.wav");
        let outcome = crate::narration::narrate(&voice, &sentence, &out)
            .and_then(|_| std::fs::read(&out).map_err(|error| error.to_string()));
        let _ = std::fs::remove_dir_all(&folder);
        return match outcome {
            Ok(audio) => {
                let voice_match = crate::voice_match::score(&sample, &audio);
                let take = keep_clip(
                    &profile,
                    cloner.engine.name,
                    &request.text,
                    request.speed,
                    &audio,
                    voice_match,
                );
                respond_clip(stream, &audio, take, voice_match)
            }
            Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
                .map(|()| Flow::Serve),
        };
    }

    if method == "GET" && path == "/voice/packs" {
        return match crate::packs::list() {
            Ok(packs) => respond_json(
                stream,
                "200 OK",
                &serde_json::json!({ "packs": packs }).to_string(),
            )
            .map(|()| Flow::Serve),
            Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
                .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/voice/packs" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        return match crate::packs::import(body, crate::compare::revoked_in_store) {
            Ok(pack) => respond_json(
                stream,
                "201 Created",
                &serde_json::to_string(&pack).unwrap_or_else(|_| "{}".to_string()),
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "400 Bad Request", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "GET" && path.starts_with("/voice/packs/") {
        let name = path["/voice/packs/".len()..].trim();
        return match crate::packs::export(name) {
            Ok(bytes) => {
                respond_named(stream, &format!("{name}.json"), &bytes).map(|()| Flow::Serve)
            }
            Err(error) => {
                respond_json(stream, "404 Not Found", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }
    respond_json(stream, "404 Not Found", "{\"error\":\"not found\"}").map(|()| Flow::Serve)
}

/// The harness the tests drive when no weights are on this computer: the route
/// answers with a made up clip so the takes, the player and the download can be
/// exercised without a cloning engine. It never runs unless the environment asks
/// for it, and the take it keeps says where it came from.
const DEMO_ENGINE_NAME: &str = "demo";

fn demo_clone() -> bool {
    std::env::var("PARLO_CLONE_DEMO")
        .map(|value| !value.is_empty() && value != "0")
        .unwrap_or(false)
}

fn demo_clone_audio(text: &str) -> Result<Vec<u8>, String> {
    let rate: u32 = 22_050;
    let seconds = (0.4 + 0.05 * text.chars().count() as f64).clamp(0.6, 3.0);
    let frames = (seconds * f64::from(rate)) as usize;
    let mut pcm = Vec::with_capacity(frames * 2);
    for index in 0..frames {
        let moment = index as f64 / f64::from(rate);
        let fading = 1.0 - moment / seconds;
        let tone = (0.18 * (2.0 * std::f64::consts::PI * 180.0 * moment).sin() * fading) * 32_767.0;
        pcm.extend_from_slice(&(tone as i16).to_le_bytes());
    }
    synthesized_wav(&pcm, rate)
}

fn one_speed() -> f32 {
    1.0
}

fn keep_clip(
    profile: &parlo_core::voice::Profile,
    engine: &str,
    text: &str,
    speed: f32,
    audio: &[u8],
    voice_match: Option<f64>,
) -> Option<String> {
    let created_at = now_seconds();
    let quality = parlo_core::wav::read_pcm16(audio).ok().map(|wav| {
        let measured = crate::sample::quality(&wav.samples, wav_seconds(audio));
        crate::clone_takes::Quality {
            peak_db: measured.peak_db,
            clipped: measured.clipped_share,
            silent: measured.silent_share,
        }
    });
    let id = crate::clone_takes::id_for(created_at, crate::clone_takes::list().len());
    let take = crate::clone_takes::Take {
        id: id.clone(),
        profile: profile.id.clone(),
        label: profile.label.clone(),
        language: profile.language.clone(),
        engine: engine.to_string(),
        text: text.trim().to_string(),
        seconds: wav_seconds(audio),
        bytes: audio.len() as u64,
        created_at,
        // To the hundredth: the clip was read at 1.15, not at 1.1499999.
        speed: (speed * 100.0).round() / 100.0,
        quality,
        voice_match,
    };
    crate::clone_takes::save(&take, audio).ok().map(|()| id)
}

fn millis(samples: usize, rate: u32) -> u32 {
    if rate == 0 {
        return 0;
    }
    (samples as f64 * 1_000.0 / f64::from(rate)).round() as u32
}

fn respond_clip(
    stream: &mut dyn Stream,
    audio: &[u8],
    take: Option<String>,
    voice_match: Option<f64>,
) -> Result<Flow, String> {
    let mut exposed: Vec<&str> = Vec::new();
    let mut extra = String::new();
    if let Some(id) = take {
        extra.push_str(&format!("X-Parlo-Take: {id}\n"));
        exposed.push("X-Parlo-Take");
    }
    if let Some(value) = voice_match {
        extra.push_str(&format!("X-Parlo-Match: {value:.2}\n"));
        exposed.push("X-Parlo-Match");
    }
    if !exposed.is_empty() {
        extra.push_str(&format!(
            "Access-Control-Expose-Headers: {}\n",
            exposed.join(", ")
        ));
    }
    respond_audio_with(stream, audio, "", &extra).map(|()| Flow::Serve)
}
