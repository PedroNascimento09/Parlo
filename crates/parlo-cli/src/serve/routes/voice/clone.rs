// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::serve::auth::authorised;
use crate::serve::http::{error_json, respond_json, Stream};
use crate::serve::{voice_store, Flow};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn post_voice_clone(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    #[derive(serde::Deserialize)]
    struct CloneRequest {
        profile: String,
        text: String,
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
                "voice profile {} was revoked, so it cannot speak. Make a new clone, or pick another voice.",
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
            None,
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
    if !cloner.engine.commercial && !crate::licence::accepted(cloner.engine) {
        let body = serde_json::json!({
            "error": format!(
                "{} is non commercial; accept its licence before it clones. Read {} and accept it in Parlo first.",
                cloner.engine.name,
                crate::licence::licence_text(cloner.engine)
            ),
            "licence_required": true,
            "engine": cloner.engine.id,
            "name": cloner.engine.name,
            "licence": crate::licence::licence_text(cloner.engine),
        });
        return respond_json(stream, "403 Forbidden", &body.to_string()).map(|()| Flow::Serve);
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
    let reference =
        match crate::voices::keep_reference(&crate::clone::voice_id(&profile.id), &sample) {
            Ok(path) => path,
            Err(error) => {
                let _ = std::fs::remove_dir_all(&folder);
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &error_json(&format!("cannot keep the reference: {error}")),
                )
                .map(|()| Flow::Serve);
            }
        };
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
    match outcome {
        Ok(audio) => {
            let voice_match = crate::voice_match::score(&sample, &audio);
            let take = keep_clip(
                &profile,
                cloner.engine.name,
                &request.text,
                request.speed,
                None,
                &audio,
                voice_match,
            );
            respond_clip(stream, &audio, take, voice_match)
        }
        Err(error) => respond_json(stream, "500 Internal Server Error", &error_json(&error))
            .map(|()| Flow::Serve),
    }
}
