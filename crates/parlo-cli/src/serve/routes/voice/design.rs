// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::serve::auth::authorised;
use crate::serve::http::{error_json, respond_json, Stream};
use crate::serve::{json_string, synthesized_wav, Flow, Session};

fn preview_key(engine: &str, voice: &str, instruction: &str, text: &str, language: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for part in [engine, voice, instruction, text, language] {
        for byte in part.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn wav_rate(wav: &[u8]) -> u32 {
    wav.get(24..28)
        .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        .unwrap_or_default()
}

pub(crate) fn get_voice_design(stream: &mut dyn Stream, _body: &[u8]) -> Result<Flow, String> {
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
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}

pub(crate) fn post_voice_design(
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
                "error": "voice design needs an engine this build can run: voxcpm (VoxCPM2) and cosyvoice (CosyVoice-2 Instruct) are Apache-2.0 and PARLO_TTS_DESIGN=1 turns them on, and omnivoice designs a voice from tags once PARLO_TTS_OMNIVOICE=1 is set and its terms are accepted",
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
    let cache = preview_key(&engine, &voice, &instruction, &text, &language);
    let caching = crate::config::load().voice_previews;
    if caching {
        if let Some(cached) = crate::voices::read_preview(&cache, &language) {
            if wav_rate(&cached) > 0 {
                use base64::Engine as _;
                let rate = wav_rate(&cached);
                let seconds = cached.len().saturating_sub(44) as f32 / 2.0 / rate as f32;
                let body = serde_json::json!({
                    "audio": base64::engine::general_purpose::STANDARD.encode(&cached),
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
        }
    }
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
    if caching {
        let _ = crate::voices::write_preview(&cache, &language, &wav);
    }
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
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}

pub(crate) fn get_voice_engines(stream: &mut dyn Stream, _body: &[u8]) -> Result<Flow, String> {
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
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_preview_asks_for_the_same_key_and_another_line_does_not() {
        let key = preview_key(
            "omnivoice",
            "design-female-adult-low",
            "female, adult, low pitch",
            "Hello there.",
            "en",
        );
        assert_eq!(
            key,
            preview_key(
                "omnivoice",
                "design-female-adult-low",
                "female, adult, low pitch",
                "Hello there.",
                "en"
            )
        );
        assert_ne!(
            key,
            preview_key(
                "omnivoice",
                "design-female-adult-low",
                "female, adult, low pitch",
                "Hello there!",
                "en"
            )
        );
        assert_ne!(
            key,
            preview_key(
                "omnivoice",
                "design-male-adult-low",
                "female, adult, low pitch",
                "Hello there.",
                "en"
            )
        );
    }

    #[test]
    fn a_cached_wave_keeps_the_rate_the_engine_wrote() {
        let wav = crate::voices::wav(&[0u8; 400], 24000);
        assert_eq!(wav_rate(&wav), 24000);
        assert_eq!(wav_rate(&[]), 0);
    }
}
