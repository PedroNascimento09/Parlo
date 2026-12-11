// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::auth::authorised;
use crate::serve::http::{error_json, header, respond_json, Stream};
use crate::serve::{
    now_seconds, respond_audio, synthesized_wav, voice_store, wav_seconds, Flow, Session,
    VoiceTarget, DEFAULT_VOICE_TEXT, MAX_SAMPLE_SECONDS,
};

pub(crate) fn post_voice_consent(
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
            "{\"error\":\"the permission needs a voice profile id\"}",
        )
        .map(|()| Flow::Serve);
    };
    if parlo_core::wav::read_pcm16(body).is_err() {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json(
                "That permission file is not a readable wav. Record it again and save it as a wav.",
            ),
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
    match voice_store().save_consent(&id, body, now_seconds()) {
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
    }
}

pub(crate) fn post_voice_consent_play(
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
            return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                .map(|()| Flow::Serve)
        }
    };
    match voice_store().consent(&target.id) {
        Ok(bytes) => respond_audio(stream, &bytes, "").map(|()| Flow::Serve),
        Err(error) => respond_json(stream, "404 Not Found", &error_json(&error.to_string()))
            .map(|()| Flow::Serve),
    }
}

pub(crate) fn post_voice_sample_play(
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
    match session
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
    }
}
