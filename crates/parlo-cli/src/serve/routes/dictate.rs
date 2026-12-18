// SPDX-License-Identifier: AGPL-3.0-only
use super::super::auth::authorised;
use super::super::http::{error_json, header, respond_json, Stream};
use super::super::session::Session;
use super::super::{absorb, dictation_target, json_string, respond_audio, Flow};
use parlo_core::wav::{read_pcm16, write_pcm16};
use parlo_core::{AudioFormat, Wav};
use std::time::{Duration, Instant};

#[derive(serde::Deserialize)]
struct StreamedRequest {
    text: String,
    #[serde(default)]
    seconds: f64,
}

#[derive(serde::Deserialize)]
struct InsertRequest {
    text: String,
    #[serde(default)]
    replace: String,
    #[serde(default)]
    latency_ms: u64,
    #[serde(default)]
    polish: bool,
    #[serde(default)]
    live: bool,
    #[serde(default)]
    double_enter: bool,
}

const POLISH_GRACE_MS: u64 = 400;
/// The first seconds of a recording are enough for the language guess, so a
/// ten minute file pays for one short decode and not a second full one.
const DETECT_SECONDS: usize = 10;

struct PairGuard<'a> {
    session: &'a Session,
    from: String,
    to: String,
    active: bool,
}

impl Drop for PairGuard<'_> {
    fn drop(&mut self) {
        if self.active {
            let _ = self.session.pipeline().set_languages(&self.from, &self.to);
        }
    }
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
    if !matches!(
        (method, path),
        ("POST", "/dictate/begin")
            | ("POST", "/undo")
            | ("POST", "/insert")
            | ("POST", "/warm")
            | ("POST", "/dictate")
            | ("POST", "/translate")
    ) {
        return None;
    }
    Some(handle(method, path, stream, headers, token, body, session))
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
    if !crate::config::load().dictation_enabled && matches!(path, "/dictate" | "/dictate/begin") {
        return respond_json(stream, "409 Conflict", "{\"error\":\"dictation is off\"}")
            .map(|()| Flow::Serve);
    }
    if method == "POST" && path == "/dictate/begin" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        return match session.capture_target() {
            Ok(()) => respond_json(stream, "200 OK", "{\"target\":true}").map(|()| Flow::Serve),
            Err(error) => respond_json(
                stream,
                "409 Conflict",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve),
        };
    }

    if method == "POST" && path == "/undo" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        return match session.undo() {
            Ok(swapped) => respond_json(
                stream,
                "200 OK",
                &format!("{{\"undone\":true,\"swapped\":{swapped}}}"),
            )
            .map(|()| Flow::Serve),
            Err(error) => {
                respond_json(stream, "409 Conflict", &error_json(&error)).map(|()| Flow::Serve)
            }
        };
    }

    if method == "POST" && path == "/warm" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let asked: serde_json::Value =
            serde_json::from_slice(body).unwrap_or(serde_json::Value::Null);
        let voice = asked.get("voice").and_then(|value| value.as_str());
        let language = asked.get("language").and_then(|value| value.as_str());
        let tone = session.warm_tone(voice, language);
        session.mark_ready();
        let body = serde_json::json!({ "warm": true, "tone": tone }).to_string();
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/insert" {
        return insert(stream, headers, token, body, session);
    }

    if method == "POST" && path == "/dictate" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let streamed: Option<StreamedRequest> = serde_json::from_slice(body)
            .ok()
            .filter(|request: &StreamedRequest| !request.text.trim().is_empty());
        let wav = if streamed.is_some() {
            None
        } else {
            match read_pcm16(body) {
                Ok(wav) => Some(wav),
                Err(error) => {
                    return respond_json(
                        stream,
                        "400 Bad Request",
                        &format!("{{\"error\":\"bad wav: {error}\"}}"),
                    )
                    .map(|()| Flow::Serve);
                }
            }
        };
        if let Some(wav) = &wav {
            if wav.format.channels() != 1 || wav.format.sample_rate() != 16_000 {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    "{\"error\":\"input must be 16 kHz mono pcm16\"}",
                )
                .map(|()| Flow::Serve);
            }
            if wav.samples.is_empty() {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    "{\"error\":\"That audio file is empty. Record again and send a new one.\"}",
                )
                .map(|()| Flow::Serve);
            }
        }

        let seconds = match (&streamed, &wav) {
            (Some(request), _) => request.seconds.clamp(0.0, 3_600.0) as f32,
            (_, Some(wav)) => wav.samples.len() as f32 / 16_000.0,
            (None, None) => 0.0,
        };
        let mut pcm16 = Vec::new();
        if let Some(wav) = &wav {
            pcm16.reserve(wav.samples.len() * 2);
            for sample in &wav.samples {
                let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                pcm16.extend_from_slice(&value.to_le_bytes());
            }
        }
        let floor = crate::chunk::floor(crate::config::load().silence_db);
        let kept = crate::chunk::trim(&pcm16, floor);
        let pcm16 = if kept.is_empty() {
            pcm16
        } else {
            pcm16[kept.start * 2..kept.end * 2].to_vec()
        };
        let write = header(headers, "x-parlo-write")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if !write.is_empty() && !crate::config::check_language(&write) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"x-parlo-write needs a two letter language code\"}",
            )
            .map(|()| Flow::Serve);
        }
        let clean_header = header(headers, "x-parlo-clean")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if !clean_header.is_empty() && !["on", "off"].contains(&clean_header.as_str()) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"x-parlo-clean needs on or off\"}",
            )
            .map(|()| Flow::Serve);
        }
        let source = header(headers, "x-parlo-source")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if !source.is_empty() && !["dictate", "file"].contains(&source.as_str()) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"x-parlo-source needs dictate or file\"}",
            )
            .map(|()| Flow::Serve);
        }
        let file_source = source == "file";
        let wanted_language = header(headers, "x-parlo-language")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if !wanted_language.is_empty()
            && wanted_language != "auto"
            && !crate::recommend::PRESENTED.contains(&wanted_language.as_str())
        {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json(&format!(
                    "x-parlo-language needs auto or a language Parlo writes down: {}",
                    crate::recommend::PRESENTED.join(", ")
                )),
            )
            .map(|()| Flow::Serve);
        }
        if seconds > MAX_RECORDING_SECONDS {
            return respond_json(
                stream,
                "400 Bad Request",
                &error_json(&format!(
                    "the recording is {seconds:.0} s; Parlo writes down up to {MAX_RECORDING_SECONDS:.0} s at a time"
                )),
            )
            .map(|()| Flow::Serve);
        }
        let want_capture = matches!(
            header(headers, "x-parlo-capture")
                .unwrap_or_default()
                .trim(),
            "on" | "1" | "true"
        );
        let stored = crate::config::load();
        let clean = Some(requested_clean(&clean_header, &stored.intelligence.clean));
        let style_header = header(headers, "x-parlo-style")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if !style_header.is_empty() && !crate::style::is_known(&style_header) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"x-parlo-style needs formal, casual or excited\"}",
            )
            .map(|()| Flow::Serve);
        }
        let app = session
            .target_app()
            .unwrap_or_else(|| "unknown".to_string());
        let style = if !style_header.is_empty() {
            style_header
        } else {
            style_for(&app, &stored)
        };
        let punctuation = punctuation_for(&app, &stored);
        let profile = stored.profiles.get(&app.to_ascii_lowercase());
        let write = if !write.is_empty() {
            write
        } else {
            profile
                .map(|profile| profile.write.clone())
                .unwrap_or_default()
        };
        let chosen = session.chosen();
        let from = chosen.from.clone();
        let to = chosen.to.clone();
        let preferred = stored.preferred_languages();
        let automatic =
            wanted_language == "auto" || (wanted_language.is_empty() && stored.auto_language);
        let mut detected: Option<crate::language::Guess> = None;
        let explicit = !wanted_language.is_empty() && wanted_language != "auto";
        let mut source = if explicit {
            wanted_language
        } else if automatic {
            match detect(session, &pcm16, &preferred) {
                Some(guess) => {
                    let language = guess.language.clone();
                    detected = Some(guess);
                    language
                }
                None => from.clone(),
            }
        } else {
            from.clone()
        };
        // The engine refuses a pair of the same language twice, so a dictation
        // already in the language they hear is read against the one it came
        // from and written without a translation step.
        let pair_to = if source == to {
            from.clone()
        } else {
            to.clone()
        };
        let mut target = dictation_target(&write, &source, &to, stored.features.translation);
        let mut stays_spoken = false;
        let mut fallback_note = String::new();
        if target != source && !crate::models::translate::covers(&source, &target) {
            if explicit {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &error_json(&format!(
                        "Parlo has no model from {source} to {target}; turn translation off for this dictation or name another language"
                    )),
                )
                .map(|()| Flow::Serve);
            }
            let other = if target == to {
                from.clone()
            } else {
                to.clone()
            };
            if other != source && crate::models::translate::covers(&source, &other) {
                println!(
                    "translation: {target} has no model from {source}, so the words go to {other}"
                );
                fallback_note = format!(
                    "Parlo used {other} because it has no model from {source} to {target}."
                );
                target = other;
            } else {
                println!(
                    "translation: off, because Parlo has no model from {source} to {target}; the words stay as spoken"
                );
                stays_spoken = true;
                target = source.clone();
            }
        }
        let mut switched = source != from;
        if switched {
            if let Err(error) = session.pipeline().set_languages(&source, &pair_to) {
                // A guess is a convenience: an engine that cannot change its
                // pair for one request still writes the sentence down, in the
                // language the pair already holds.
                println!("the engine cannot read {source} for one dictation: {error}");
                source = from.clone();
                switched = false;
                detected = None;
                target = dictation_target(&write, &source, &to, stored.features.translation);
                stays_spoken = false;
            }
        }
        if streamed.is_some() && target != source {
            return respond_json(
                stream,
                "409 Conflict",
                "{\"error\":\"a text body can only be written in the language it was spoken\"}",
            )
            .map(|()| Flow::Serve);
        }
        let _pair = PairGuard {
            session,
            from: from.clone(),
            to: to.clone(),
            active: switched,
        };
        let started = Instant::now();
        let _ = stream.set_write_timeout(Some(Duration::from_secs(120 + seconds as u64)));
        let (text, mut translation, mut note, mut written, blocks) = match streamed
            .as_ref()
            .filter(|_| target == source)
        {
            Some(request) => match session.clean_text(request.text.trim(), clean.as_deref()) {
                Ok(edited) => (
                    edited,
                    String::new(),
                    String::new(),
                    target.clone(),
                    vec![seconds],
                ),
                Err(error) => {
                    return respond_json(
                        stream,
                        "500 Internal Server Error",
                        &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                    )
                    .map(|()| Flow::Serve);
                }
            },
            None => match transcribe(session, &pcm16, &target, stored.chunk, clean.as_deref()) {
                Ok((text, translation, blocks)) => {
                    (text, translation, String::new(), target.clone(), blocks)
                }
                Err(error) if target != source && error.contains("no translation model") => {
                    println!(
                            "translation: off, because the model from {source} to {target} did not load: {error}; the words stay as spoken"
                        );
                    match transcribe(
                            session,
                            &pcm16,
                            &source,
                            stored.chunk,
                            clean.as_deref(),
                        ) {
                            Ok((text, translation, blocks)) => (
                                text,
                                translation,
                                "The translation model is missing, so the sentence stayed in the language spoken. Open Models and install it, or turn translation off in Settings."
                                    .to_string(),
                                source.clone(),
                                blocks,
                            ),
                            Err(error) => {
                                return respond_json(
                                    stream,
                                    "500 Internal Server Error",
                                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                                )
                                .map(|()| Flow::Serve);
                            }
                        }
                }
                Err(error) => {
                    return respond_json(
                        stream,
                        "500 Internal Server Error",
                        &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                    )
                    .map(|()| Flow::Serve);
                }
            },
        };
        let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
        if note.is_empty() && !fallback_note.is_empty() {
            note = fallback_note;
        }
        if stays_spoken {
            note =
                "The translation model is missing, so the sentence stayed in the language spoken. Open Models and install it, or turn translation off in Settings."
                    .to_string();
        }
        if written != source && translation.trim().is_empty() && !text.trim().is_empty() {
            println!(
                "translation: off, because the model from {source} to {written} gave nothing back; the words stay as spoken"
            );
            note =
                "The translation was unavailable, so the sentence stayed in the language spoken. Try again, or open Models to check the translation model."
                    .to_string();
            written = source.clone();
        }
        if written == source {
            translation.clear();
        }
        let cleaned = finish(&text, &source, &stored.snippets, &style, &punctuation);
        let tuned = serde_json::json!({
            "app": app,
            "style": style,
            "write": written,
            "punctuation": punctuation,
        })
        .to_string();
        let cleared = crate::cleanup::as_json(&cleaned.changes);
        let text = cleaned.text;
        let mode = if file_source { "file" } else { "dictate" };
        let mut entry =
            crate::history::Entry::now(&text, &translation, &source, &written, &app, mode);
        entry.seconds = f64::from(seconds);
        entry.project = crate::project::active();
        if let Err(error) = crate::history::append(&entry) {
            println!("could not store the dictation: {error}");
        }
        let captured = if want_capture {
            if pcm16.is_empty() {
                return respond_json(
                    stream,
                    "409 Conflict",
                    "{\"error\":\"a capture needs the audio, and this request carried text\"}",
                )
                .map(|()| Flow::Serve);
            }
            let id = crate::history::recent(1)
                .first()
                .map(|entry| entry.id.clone())
                .unwrap_or_default();
            if id.is_empty() {
                String::new()
            } else {
                match crate::captures::store(&id, &pcm16) {
                    Ok(_) => id,
                    Err(error) => {
                        return respond_json(
                            stream,
                            "500 Internal Server Error",
                            &error_json(&error),
                        )
                        .map(|()| Flow::Serve);
                    }
                }
            }
        } else {
            String::new()
        };
        println!(
            "dictated {seconds:.1} s in {} ms",
            started.elapsed().as_millis()
        );
        let block_count = blocks.len();
        let blocks = serde_json::to_string(&blocks).unwrap_or_else(|_| "[]".to_string());
        let detected_json = match &detected {
            Some(guess) => serde_json::to_string(guess).unwrap_or_else(|_| "null".to_string()),
            None => "null".to_string(),
        };
        let body = format!(
            "{{\"text\":\"{}\",\"translation\":\"{}\",\"seconds\":{seconds:.3},\"latency_ms\":{},\"note\":\"{}\",\"cleaned\":{cleared},\"capture\":\"{}\",\"profile\":{tuned},\"language\":\"{}\",\"detected\":{detected_json},\"blocks\":{blocks},\"chunks\":{block_count}}}",
            json_string(&text),
            json_string(&translation),
            started.elapsed().as_millis(),
            json_string(&note),
            json_string(&captured),
            json_string(&source)
        );
        return respond_json(stream, "200 OK", &body).map(|()| Flow::Serve);
    }

    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }

    let wav = match read_pcm16(body) {
        Ok(wav) => wav,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"bad wav: {error}\"}}"),
            )
            .map(|()| Flow::Serve);
        }
    };
    if wav.format.channels() != 1 || wav.format.sample_rate() != 16_000 {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"input must be 16 kHz mono pcm16\"}",
        )
        .map(|()| Flow::Serve);
    }

    let mut samples = Vec::new();
    let mut transcript = String::new();
    let _working = session.working();
    let mut pipeline = session.pipeline();
    for chunk in wav.samples.chunks(320) {
        for output in pipeline.push(chunk) {
            if let Some(error) = absorb(output, &mut samples, &mut transcript) {
                return respond_json(
                    stream,
                    "500 Internal Server Error",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                )
                .map(|()| Flow::Serve);
            }
        }
    }
    for output in pipeline.finish() {
        if let Some(error) = absorb(output, &mut samples, &mut transcript) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve);
        }
    }

    let translated = Wav {
        format: AudioFormat::mono(16_000).map_err(|error| error.to_string())?,
        samples,
    };
    respond_audio(stream, &write_pcm16(&translated), &transcript).map(|()| Flow::Serve)
}

#[cfg(test)]
mod tests {
    use super::{requested_clean, within_grace};

    #[test]
    fn the_island_switch_overrides_a_saved_original_mode() {
        assert_eq!(requested_clean("on", "original"), "light");
        assert_eq!(requested_clean("on", "intelligent"), "intelligent");
        assert_eq!(requested_clean("off", "intelligent"), "original");
        assert_eq!(requested_clean("", "original"), "original");
    }

    #[test]
    fn the_polish_is_replaced_only_inside_its_grace() {
        assert!(within_grace(0));
        assert!(within_grace(150));
        assert!(within_grace(400));
        assert!(!within_grace(401));
        assert!(!within_grace(1_200));
    }
}

mod helpers;
pub(crate) use helpers::*;

mod insert;
pub(crate) use insert::*;
