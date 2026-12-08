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

fn transcribe(
    session: &Session,
    pcm16: &[u8],
    target: &str,
    seconds: u32,
    clean: Option<&str>,
) -> Result<(String, String, usize), String> {
    let windows = crate::chunk::windows(pcm16, seconds);
    if windows.len() < 2 {
        let (text, translation) = session.write(pcm16, target, clean)?;
        return Ok((text, translation, 1));
    }
    let mut texts = Vec::with_capacity(windows.len());
    let mut translations = Vec::with_capacity(windows.len());
    for window in &windows {
        let (text, translation) =
            session.write(&pcm16[window.start * 2..window.end * 2], target, clean)?;
        texts.push(text);
        translations.push(translation);
    }
    Ok((
        crate::chunk::join(&texts),
        crate::chunk::join(&translations),
        windows.len(),
    ))
}

fn detect(session: &Session, pcm16: &[u8], preferred: &[String]) -> Option<crate::language::Guess> {
    if pcm16.len() < 32_000 {
        return None;
    }
    let mut end = (DETECT_SECONDS * 32_000).min(pcm16.len());
    end -= end % 2;
    let (heard, _) = session.write(&pcm16[..end], "", None).ok()?;
    crate::language::guess(&heard, preferred)
}
/// A recording is written down in one request up to this much audio; past the
/// chunk length it is read in blocks cut at pauses.
const MAX_RECORDING_SECONDS: f32 = 1_800.0;

pub(crate) fn within_grace(polish_ms: u64) -> bool {
    polish_ms <= POLISH_GRACE_MS
}

fn requested_clean(header: &str, configured: &str) -> String {
    match (header, configured) {
        ("off", _) => "original".to_string(),
        ("on", "original") => "light".to_string(),
        _ => configured.to_string(),
    }
}

pub(crate) fn style_for(app: &str, stored: &parlo_core::settings::Config) -> String {
    if let Some(profile) = stored.profiles.get(&app.to_ascii_lowercase()) {
        if crate::style::is_known(&profile.style) {
            return profile.style.clone();
        }
    }
    if crate::style::is_known(&stored.style) {
        stored.style.clone()
    } else {
        String::new()
    }
}

pub(crate) fn punctuation_for(app: &str, stored: &parlo_core::settings::Config) -> String {
    stored
        .profiles
        .get(&app.to_ascii_lowercase())
        .map(|profile| profile.punctuation_or_auto().to_string())
        .unwrap_or_else(|| "auto".to_string())
}

pub(crate) fn finish(
    text: &str,
    from: &str,
    snippets: &std::collections::BTreeMap<String, String>,
    style: &str,
    punctuation: &str,
) -> crate::cleanup::Cleaned {
    let text = crate::commands::apply(text, from);
    let text = crate::snippets::apply(&text, snippets);
    let text = crate::style::shape(&text, style);
    let text = crate::refine::text(&text);
    let fillers = crate::config::load().fillers;
    let cleaned = crate::cleanup::clean_more(&text, from, punctuation, &fillers);
    crate::cleanup::with_hook(
        cleaned,
        crate::cleanup::configured().as_deref(),
        crate::cleanup::HOOK_TIMEOUT,
    )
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
        session.warm();
        session.warm_speech();
        session.mark_ready();
        return respond_json(stream, "200 OK", "{\"warm\":true}").map(|()| Flow::Serve);
    }

    if method == "POST" && path == "/insert" {
        if !authorised(headers, token) {
            return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
                .map(|()| Flow::Serve);
        }
        let request: InsertRequest = match serde_json::from_slice(body) {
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
        if request.text.trim().is_empty() {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"nothing to write\"}",
            )
            .map(|()| Flow::Serve);
        }
        let latency = request.latency_ms.min(60_000);
        let stored = crate::config::load();
        let (text, send) = if request.live {
            (request.text.clone(), false)
        } else {
            crate::finish::compose(&request.text, stored.trailing_space, stored.submit)
        };
        let outcome = if request.live {
            session.live_text(&request.text, &request.replace)
        } else {
            session.insert_text(&text, &request.replace, latency)
        };
        return match outcome {
            Ok(()) => {
                let mut polished = String::new();
                let mut polish_ms = 0u64;
                if request.polish && !request.live {
                    let began = Instant::now();
                    if let Ok(cleaned) = session.clean_text(request.text.trim(), None) {
                        polish_ms = began.elapsed().as_millis() as u64;
                        let cleaned =
                            crate::finish::compose(cleaned.trim(), stored.trailing_space, false).0;
                        if within_grace(polish_ms)
                            && !cleaned.trim().is_empty()
                            && cleaned.trim() != request.text.trim()
                            && session.insert_text(&cleaned, &text, 0).is_ok()
                        {
                            polished = cleaned.trim().to_string();
                        }
                    }
                }
                let mut sent = false;
                let mut send_note = String::new();
                if send {
                    match session.press_enter() {
                        Ok(()) => sent = true,
                        Err(error) => {
                            println!("the dictation landed but Enter was not pressed: {error}");
                            send_note = error;
                        }
                    }
                }
                respond_json(
                    stream,
                    "200 OK",
                    &format!(
                        "{{\"inserted\":true,\"polished\":\"{}\",\"polish_ms\":{polish_ms},\"sent\":{sent},\"send_note\":\"{}\"}}",
                        json_string(&polished),
                        json_string(&send_note)
                    ),
                )
                .map(|()| Flow::Serve)
            }
            Err(error) => respond_json(
                stream,
                "409 Conflict",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve),
        };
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
                    "{\"error\":\"the file is empty\"}",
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
        if target != source && crate::registry::model(&format!("mt-{source}-{target}")).is_none() {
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
            println!(
                "translation: off, because Parlo has no model from {source} to {target}; the words stay as spoken"
            );
            stays_spoken = true;
            target = source.clone();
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
        let (text, mut translation, mut note, mut written, chunks) = match streamed
            .as_ref()
            .filter(|_| target == source)
        {
            Some(request) => match session.clean_text(request.text.trim(), clean.as_deref()) {
                Ok(edited) => (edited, String::new(), String::new(), target.clone(), 1),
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
                Ok((text, translation, chunks)) => {
                    (text, translation, String::new(), target.clone(), chunks)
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
                            Ok((text, translation, chunks)) => (
                                text,
                                translation,
                                "The translation model is missing, so the sentence stayed in the language spoken."
                                    .to_string(),
                                source.clone(),
                                chunks,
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
        if stays_spoken {
            note =
                "The translation model is missing, so the sentence stayed in the language spoken."
                    .to_string();
        }
        if written != source && translation.trim().is_empty() && !text.trim().is_empty() {
            println!(
                "translation: off, because the model from {source} to {written} gave nothing back; the words stay as spoken"
            );
            note =
                "The translation was unavailable, so the sentence stayed in the language spoken."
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
        let mode = if source == "file" { "file" } else { "dictate" };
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
        let detected_json = match &detected {
            Some(guess) => serde_json::to_string(guess).unwrap_or_else(|_| "null".to_string()),
            None => "null".to_string(),
        };
        let body = format!(
            "{{\"text\":\"{}\",\"translation\":\"{}\",\"seconds\":{seconds:.3},\"latency_ms\":{},\"note\":\"{}\",\"cleaned\":{cleared},\"capture\":\"{}\",\"profile\":{tuned},\"language\":\"{}\",\"detected\":{detected_json},\"chunks\":{chunks}}}",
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
