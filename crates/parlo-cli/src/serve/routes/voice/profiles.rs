// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::serve::auth::authorised;
use crate::serve::http::{error_json, header, respond_json, Stream};
use crate::serve::{
    consent_for, json_string, now_seconds, voice_store, wav_seconds, Flow, VoiceRequest,
    VoiceTarget, MAX_REFERENCE_SECONDS, MIN_SAMPLE_SECONDS,
};

pub(crate) fn get_voice(stream: &mut dyn Stream) -> Result<Flow, String> {
    match voice_store().list() {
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
    }
}

pub(crate) fn post_voice(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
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
    match created {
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
    }
}

pub(crate) fn post_voice_revoke(
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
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
    match outcome {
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
    }
}

pub(crate) fn post_voice_sample(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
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
    let profile = match voice_store().get(&id) {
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
            &error_json("the voice profile was revoked, so it takes no more samples"),
        )
        .map(|()| Flow::Serve);
    }
    let mut clips = 1;
    let joined =
        if header(headers, "x-parlo-sample-append").as_deref() == Some("1") && profile.clips > 0 {
            match voice_store().sample(&id) {
                Ok(previous) => match crate::sample::join(&previous, body) {
                    Ok(joined) => {
                        clips = profile.clips + 1;
                        joined
                    }
                    Err(error) => {
                        return respond_json(stream, "400 Bad Request", &error_json(&error))
                            .map(|()| Flow::Serve)
                    }
                },
                Err(_) => body.to_vec(),
            }
        } else {
            body.to_vec()
        };
    let audio = match parlo_core::wav::read_pcm16(&joined) {
        Ok(audio) => audio,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json(&format!(
                "The sample is not a readable wav: {error}. Record it again and save it as a wav."
            )),
            )
            .map(|()| Flow::Serve)
        }
    };
    let seconds = wav_seconds(&joined);
    if !(MIN_SAMPLE_SECONDS..=MAX_REFERENCE_SECONDS).contains(&seconds) {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json(&format!(
                "the samples add up to {seconds:.1} s; a voice profile takes between {MIN_SAMPLE_SECONDS:.0} and {MAX_REFERENCE_SECONDS:.0} s of speech"
            )),
        )
        .map(|()| Flow::Serve);
    }
    let (engine, window) = crate::voice::window_for(&profile.language);
    let rate = audio.format.sample_rate();
    let kept_range = crate::voice::keep(&audio.samples, rate, window);
    let whole = kept_range.start == 0 && kept_range.length == audio.samples.len();
    let kept = if whole {
        joined.clone()
    } else {
        parlo_core::wav::write_pcm16(&parlo_core::wav::Wav {
            format: audio.format,
            samples: audio.samples[kept_range.start..kept_range.start + kept_range.length].to_vec(),
        })
    };
    let kept_audio = match parlo_core::wav::read_pcm16(&kept) {
        Ok(audio) => audio,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json(&format!(
                "The sample is not a readable wav: {error}. Record it again and save it as a wav."
            )),
            )
            .map(|()| Flow::Serve)
        }
    };
    if let Some(problem) = crate::sample::problem(&kept_audio.samples, wav_seconds(&kept)) {
        return respond_json(stream, "400 Bad Request", &error_json(&problem))
            .map(|()| Flow::Serve);
    }
    match voice_store().save_sample(&id, &kept) {
        Ok(_) => {
            let kept_window = parlo_core::voice::Window {
                start_ms: millis(kept_range.start, rate),
                length_ms: millis(kept_range.length, rate),
                total_ms: millis(audio.samples.len(), rate),
                strategy: window.id().to_string(),
                engine: engine.to_string(),
            };
            let profile = match voice_store()
                .set_window(&id, kept_window)
                .and_then(|_| voice_store().set_clips(&id, clips))
            {
                Ok(profile) => profile,
                Err(error) => {
                    return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                        .map(|()| Flow::Serve)
                }
            };
            let quality = crate::sample::assess(
                &kept_audio.samples,
                kept_audio.format.sample_rate(),
                kept_audio.format.channels(),
                clips,
            );
            let mut saved =
                serde_json::to_value(&profile).unwrap_or_else(|_| serde_json::json!({}));
            saved["quality"] =
                serde_json::to_value(&quality).unwrap_or_else(|_| serde_json::json!({}));
            respond_json(stream, "200 OK", &saved.to_string()).map(|()| Flow::Serve)
        }
        Err(error) => {
            let status = match error {
                parlo_core::VoiceError::NotFound(_) => "404 Not Found",
                _ => "400 Bad Request",
            };
            respond_json(stream, status, &error_json(&error.to_string())).map(|()| Flow::Serve)
        }
    }
}
