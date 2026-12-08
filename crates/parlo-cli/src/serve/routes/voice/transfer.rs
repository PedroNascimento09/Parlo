// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::auth::authorised;
use crate::serve::http::{error_json, respond_json, Stream};
use crate::serve::{json_string, respond_named, voice_store, Flow, Session, VoiceTarget};

pub(crate) fn post_voice_export(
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
    respond_named(stream, &format!("parlo-voice-{}.txt", target.id), &exported)
        .map(|()| Flow::Serve)
}

pub(crate) fn post_voice_import(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    match crate::voicefile::import_into(&voice_store(), body) {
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
    }
}

pub(crate) fn post_voice_compare(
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
    let specs = match crate::compare::plan(&request.text, &voices, crate::compare::revoked_in_store)
    {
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
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}
