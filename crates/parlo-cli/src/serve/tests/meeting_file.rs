// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

fn wav_bytes(seconds: usize) -> Vec<u8> {
    let samples = 16_000 * seconds;
    let data_len = samples * 2;
    let mut out = Vec::with_capacity(44 + data_len);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&16_000u32.to_le_bytes());
    out.extend_from_slice(&32_000u32.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());
    for index in 0..samples {
        let value: i16 = if index % 2 == 0 { 9_000 } else { -9_000 };
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

fn send_bytes_with_headers(
    port: u16,
    method: &str,
    path: &str,
    headers: &str,
    body: &[u8],
) -> String {
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: t0ken\r\n{headers}Content-Length: {}\r\n\r\n",
        body.len()
    );
    let mut request = head.into_bytes();
    request.extend_from_slice(body);
    String::from_utf8_lossy(&ask_raw(port, &request)).into_owned()
}

fn unique_job(prefix: &str) -> String {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    format!("{prefix}-{stamp}")
}

#[test]
fn an_uploaded_recording_becomes_a_meeting_with_sound_and_exports() {
    let (port, stop) = start_server_with(Session::with_engine(
        Box::new(RecordingEngine {
            heard: Arc::new(Mutex::new(Vec::new())),
        }),
        "pt",
        "en",
    ));
    let job_id = unique_job("upload");
    let headers = format!(
        "x-parlo-job: {job_id}\r\nx-parlo-filename: team-call.wav\r\nx-parlo-title: Team call\r\nx-parlo-speakers: 2\r\n"
    );
    let answer = send_bytes_with_headers(port, "POST", "/meeting/file", &headers, &wav_bytes(2));
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    let job = body_json(&answer);
    assert_eq!(job["state"], "done", "{job}");
    assert_eq!(job["title"], "Team call", "{job}");
    assert_eq!(job["speakers"], 2, "{job}");
    assert_eq!(job["progress"], 1.0, "{job}");
    assert_eq!(job["steps"].as_array().unwrap().len(), 4);
    assert!(job["steps"]
        .as_array()
        .unwrap()
        .iter()
        .all(|step| step["done"] == true));
    let meeting_id = job["meeting_id"].as_str().unwrap().to_string();

    let listed = send(port, "GET", "/meeting/jobs", "");
    assert!(listed.starts_with("HTTP/1.1 200"), "{listed}");
    assert!(listed.contains(&job_id), "{listed}");
    let read = send(port, "GET", &format!("/meeting/jobs/{job_id}"), "");
    assert!(read.starts_with("HTTP/1.1 200"), "{read}");
    assert_eq!(body_json(&read)["state"], "done");

    let meeting = send(port, "GET", &format!("/meetings/{meeting_id}"), "");
    assert!(meeting.starts_with("HTTP/1.1 200"), "{meeting}");
    let meeting = body_json(&meeting);
    assert_eq!(meeting["recording"], true, "{meeting}");
    let segments = meeting["segments"].as_array().unwrap();
    assert!(!segments.is_empty(), "{meeting}");
    assert_eq!(segments[0]["text"], "ola mundo", "{meeting}");

    for (kind, needle) in [
        ("srt", "-->"),
        ("vtt", "WEBVTT"),
        ("html", "<!doctype html>"),
        ("markdown", "# Team call"),
    ] {
        let file = send(port, "GET", &format!("/meetings/{meeting_id}/{kind}"), "");
        assert!(file.starts_with("HTTP/1.1 200"), "{kind}: {file}");
        assert!(file.contains(needle), "{kind}: {file}");
    }
    let audio = send_bytes_with_headers(
        port,
        "GET",
        &format!("/meetings/{meeting_id}/audio"),
        "",
        &[],
    );
    assert!(audio.starts_with("HTTP/1.1 200"), "{audio}");
    assert!(audio.contains("RIFF"), "the recording is served");

    let again = send_bytes_with_headers(
        port,
        "POST",
        &format!("/meeting/jobs/{job_id}/retry"),
        "",
        &[],
    );
    assert!(again.starts_with("HTTP/1.1 409"), "{again}");

    let removed =
        send_bytes_with_headers(port, "DELETE", &format!("/meeting/jobs/{job_id}"), "", &[]);
    assert!(removed.starts_with("HTTP/1.1 200"), "{removed}");
    let still = send(port, "GET", &format!("/meetings/{meeting_id}"), "");
    assert!(still.starts_with("HTTP/1.1 200"), "{still}");

    let deleted = send(
        port,
        "POST",
        "/meeting/delete",
        &format!("{{\"id\":\"{meeting_id}\"}}"),
    );
    assert!(deleted.starts_with("HTTP/1.1 200"), "{deleted}");
    let gone = send(port, "GET", &format!("/meetings/{meeting_id}/audio"), "");
    assert!(gone.starts_with("HTTP/1.1 404"), "{gone}");
    let cancelled = send_bytes_with_headers(
        port,
        "POST",
        &format!("/meeting/jobs/{job_id}/cancel"),
        "",
        &[],
    );
    assert!(cancelled.starts_with("HTTP/1.1 200"), "{cancelled}");
    stop.store(false, std::sync::atomic::Ordering::SeqCst);
}

#[test]
fn a_bad_upload_is_refused_by_name_and_keeps_no_job() {
    let (port, stop) = start_server();
    let bad_type = send_bytes_with_headers(
        port,
        "POST",
        "/meeting/file",
        &format!(
            "x-parlo-job: {}\r\nx-parlo-filename: notes.txt\r\n",
            unique_job("bad")
        ),
        b"hello",
    );
    assert!(bad_type.starts_with("HTTP/1.1 400"), "{bad_type}");
    assert!(bad_type.contains("wav, mp3"), "{bad_type}");
    let empty = send_bytes_with_headers(
        port,
        "POST",
        "/meeting/file",
        &format!(
            "x-parlo-job: {}\r\nx-parlo-filename: call.wav\r\n",
            unique_job("empty")
        ),
        b"",
    );
    assert!(empty.starts_with("HTTP/1.1 400"), "{empty}");
    let language = send_bytes_with_headers(
        port,
        "POST",
        "/meeting/file",
        &format!(
            "x-parlo-job: {}\r\nx-parlo-filename: call.wav\r\nx-parlo-language: xx\r\n",
            unique_job("lang")
        ),
        &wav_bytes(1),
    );
    assert!(language.starts_with("HTTP/1.1 400"), "{language}");
    let id = unique_job("broken");
    let broken = send_bytes_with_headers(
        port,
        "POST",
        "/meeting/file",
        &format!("x-parlo-job: {id}\r\nx-parlo-filename: call.wav\r\n"),
        b"not audio at all",
    );
    assert!(broken.starts_with("HTTP/1.1 200"), "{broken}");
    assert_eq!(body_json(&broken)["state"], "failed", "{broken}");
    let failed = send(port, "GET", &format!("/meeting/jobs/{id}"), "");
    assert!(failed.starts_with("HTTP/1.1 200"), "{failed}");
    assert_eq!(body_json(&failed)["state"], "failed");
    let removed = send_bytes_with_headers(port, "DELETE", &format!("/meeting/jobs/{id}"), "", &[]);
    assert!(removed.starts_with("HTTP/1.1 200"), "{removed}");
    stop.store(false, std::sync::atomic::Ordering::SeqCst);
}

struct LanguageEngine {
    switches: Arc<Mutex<Vec<(String, String)>>>,
}

impl Engine for LanguageEngine {
    fn id(&self) -> &str {
        "language"
    }

    fn target_languages(&self) -> Vec<String> {
        vec!["en".to_string(), "pt".to_string()]
    }

    fn latency_ms(&self) -> u32 {
        1
    }

    fn process(&mut self, _input: &parlo_core::audio::Frame) -> Result<EngineOutput, EngineError> {
        Ok(EngineOutput::empty())
    }

    fn dictate(&mut self, _pcm16: &[u8]) -> Result<String, EngineError> {
        Ok("The launch moves to Thursday.".to_string())
    }

    fn write(
        &mut self,
        _pcm16: &[u8],
        _target: Option<&str>,
        _clean: Option<&str>,
    ) -> Result<(String, String), EngineError> {
        Ok(("The launch moves to Thursday.".to_string(), String::new()))
    }

    fn set_languages(&mut self, from: &str, to: &str) -> Result<(), EngineError> {
        self.switches
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push((from.to_string(), to.to_string()));
        Ok(())
    }

    fn speak(&mut self, _text: &str) -> Result<(Vec<u8>, u32), EngineError> {
        let pcm: Vec<u8> = (0..1600i16)
            .flat_map(|sample| (sample / 2).to_le_bytes())
            .collect();
        Ok((pcm, 16_000))
    }
}

#[test]
fn an_auto_upload_switches_to_the_language_it_hears() {
    let switches = Arc::new(Mutex::new(Vec::new()));
    let (port, stop) = start_server_with(Session::with_engine(
        Box::new(LanguageEngine {
            switches: Arc::clone(&switches),
        }),
        "pt",
        "en",
    ));
    let id = unique_job("auto");
    let headers = format!("x-parlo-job: {id}\r\nx-parlo-filename: call.wav\r\n");
    let answer = send_bytes_with_headers(port, "POST", "/meeting/file", &headers, &wav_bytes(2));
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    let job = body_json(&answer);
    assert_eq!(job["state"], "done", "{job}");
    assert_eq!(job["language"], "en", "{job}");
    let seen = switches
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone();
    assert!(
        seen.contains(&("en".to_string(), "pt".to_string())),
        "{seen:?}"
    );
    assert!(
        seen.contains(&("pt".to_string(), "en".to_string())),
        "{seen:?}"
    );
    stop.store(false, std::sync::atomic::Ordering::SeqCst);
}

#[test]
fn a_pasted_subtitle_transcript_becomes_a_meeting_with_exports() {
    let (port, stop) = start_server();
    let text = "1\n00:00:05,000 --> 00:00:08,000\nAna: The launch moves to Thursday.\n\n2\n00:00:09,000 --> 00:00:12,000\nRui: Who owns the pricing page?\n\n3\n00:00:13,000 --> 00:00:16,000\nAna: I will send the deck on Friday.";
    let request = serde_json::json!({ "title": "Pasted call", "text": text }).to_string();
    let imported = send(port, "POST", "/meeting/import", &request);
    assert!(imported.starts_with("HTTP/1.1 200"), "{imported}");
    let meeting = body_json(&imported);
    let id = meeting["id"].as_str().unwrap().to_string();
    assert_eq!(
        meeting["segments"].as_array().unwrap().len(),
        3,
        "{meeting}"
    );
    assert_eq!(meeting["segments"][0]["at_ms"], 5_000, "{meeting}");
    assert_eq!(
        meeting["decisions"].as_array().unwrap().len(),
        1,
        "{meeting}"
    );
    assert_eq!(meeting["actions"].as_array().unwrap().len(), 1, "{meeting}");
    assert_eq!(
        meeting["questions"].as_array().unwrap().len(),
        1,
        "{meeting}"
    );
    let markdown = send(port, "GET", &format!("/meetings/{id}/markdown"), "");
    assert!(markdown.contains("## Questions"), "{markdown}");
    assert!(
        markdown.contains("Who owns the pricing page?"),
        "{markdown}"
    );
    let html = send(port, "GET", &format!("/meetings/{id}/html"), "");
    assert!(html.contains("<h2>Questions</h2>"), "{html}");
    let deleted = send(
        port,
        "POST",
        "/meeting/delete",
        &serde_json::json!({ "id": id }).to_string(),
    );
    assert!(deleted.starts_with("HTTP/1.1 200"), "{deleted}");
    stop.store(false, std::sync::atomic::Ordering::SeqCst);
}

#[test]
fn a_live_call_keeps_one_mixed_recording() {
    let (port, stop) = start_server();
    let started = send(
        port,
        "POST",
        "/meeting/start",
        &serde_json::json!({ "title": "Live call" }).to_string(),
    );
    assert!(started.starts_with("HTTP/1.1 200"), "{started}");
    let meeting = body_json(&started);
    let id = meeting["id"].as_str().unwrap().to_string();
    let line = send(
        port,
        "POST",
        "/meeting/segment",
        &serde_json::json!({
            "id": id,
            "speaker": "Ana",
            "text": "The launch moves to Thursday.",
            "at_ms": 0
        })
        .to_string(),
    );
    assert!(line.starts_with("HTTP/1.1 200"), "{line}");
    let mic = send_bytes_with_headers(
        port,
        "POST",
        "/meeting/track",
        &format!("x-parlo-meeting: {id}\r\nx-parlo-at: 0\r\nx-parlo-track: mic\r\n"),
        &wav_bytes(1),
    );
    assert!(mic.starts_with("HTTP/1.1 200"), "{mic}");
    let system = send_bytes_with_headers(
        port,
        "POST",
        "/meeting/track",
        &format!("x-parlo-meeting: {id}\r\nx-parlo-at: 500\r\nx-parlo-track: system\r\n"),
        &wav_bytes(1),
    );
    assert!(system.starts_with("HTTP/1.1 200"), "{system}");
    let bad = send_bytes_with_headers(
        port,
        "POST",
        "/meeting/track",
        &format!("x-parlo-meeting: {id}\r\nx-parlo-at: 0\r\nx-parlo-track: other\r\n"),
        &wav_bytes(1),
    );
    assert!(bad.starts_with("HTTP/1.1 400"), "{bad}");
    let finished = send(
        port,
        "POST",
        "/meeting/finish",
        &serde_json::json!({ "id": id }).to_string(),
    );
    assert!(finished.starts_with("HTTP/1.1 200"), "{finished}");
    let loaded = send(port, "GET", &format!("/meetings/{id}"), "");
    let detail = body_json(&loaded);
    assert_eq!(detail["recording"], true, "{detail}");
    let request = format!(
        "GET /meetings/{id}/audio HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: t0ken\r\n\r\n"
    );
    let raw = ask_raw(port, request.as_bytes());
    let split = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("headers");
    let wav = parlo_core::wav::read_pcm16(&raw[split + 4..]).expect("wav body");
    assert_eq!(wav.format.channels(), 1);
    assert_eq!(wav.format.sample_rate(), 16_000);
    assert_eq!(wav.samples.len(), 24_000);
    assert!(
        wav.samples[0] > 0.2 && wav.samples[0] < 0.35,
        "{}",
        wav.samples[0]
    );
    assert!(wav.samples[8_000] > 0.5, "{}", wav.samples[8_000]);
    let deleted = send(
        port,
        "POST",
        "/meeting/delete",
        &serde_json::json!({ "id": id }).to_string(),
    );
    assert!(deleted.starts_with("HTTP/1.1 200"), "{deleted}");
    stop.store(false, std::sync::atomic::Ordering::SeqCst);
}

#[test]
fn manual_items_join_the_meeting_and_its_exports() {
    let (port, stop) = start_server();
    let started = send(
        port,
        "POST",
        "/meeting/start",
        &serde_json::json!({ "title": "Product Sync" }).to_string(),
    );
    assert!(started.starts_with("HTTP/1.1 200"), "{started}");
    let id = body_json(&started)["id"].as_str().unwrap().to_string();
    let task = send(
        port,
        "POST",
        "/meeting/manual",
        &serde_json::json!({
            "id": id,
            "op": "add",
            "kind": "task",
            "text": " Book the room "
        })
        .to_string(),
    );
    assert!(task.starts_with("HTTP/1.1 200"), "{task}");
    let saved = body_json(&task);
    assert_eq!(saved["actions"][0]["text"], "Book the room", "{saved}");
    assert_eq!(saved["actions"][0]["manual"], 0, "{saved}");
    assert_eq!(saved["actions"][0]["done"], false, "{saved}");
    let decision = send(
        port,
        "POST",
        "/meeting/manual",
        &serde_json::json!({
            "id": id,
            "op": "add",
            "kind": "decision",
            "text": "Launch on Thursday"
        })
        .to_string(),
    );
    assert!(decision.starts_with("HTTP/1.1 200"), "{decision}");
    let question = send(
        port,
        "POST",
        "/meeting/manual",
        &serde_json::json!({
            "id": id,
            "op": "add",
            "kind": "question",
            "text": "Who signs off?"
        })
        .to_string(),
    );
    assert!(question.starts_with("HTTP/1.1 200"), "{question}");
    let done = send(
        port,
        "POST",
        "/meeting/manual",
        &serde_json::json!({
            "id": id,
            "op": "done",
            "kind": "task",
            "index": 0,
            "done": true
        })
        .to_string(),
    );
    assert!(done.starts_with("HTTP/1.1 200"), "{done}");
    assert_eq!(body_json(&done)["actions"][0]["done"], true);
    let empty = send(
        port,
        "POST",
        "/meeting/manual",
        &serde_json::json!({ "id": id, "op": "add", "kind": "task", "text": " " }).to_string(),
    );
    assert!(empty.starts_with("HTTP/1.1 400"), "{empty}");
    let wrong = send(
        port,
        "POST",
        "/meeting/manual",
        &serde_json::json!({
            "id": id,
            "op": "remove",
            "kind": "decision",
            "index": 0
        })
        .to_string(),
    );
    assert!(wrong.starts_with("HTTP/1.1 400"), "{wrong}");
    let markdown = send(port, "GET", &format!("/meetings/{id}/markdown"), "");
    assert!(
        markdown.contains("- [done] You · Book the room"),
        "{markdown}"
    );
    assert!(
        markdown.contains("- You · Launch on Thursday"),
        "{markdown}"
    );
    let page = send(port, "GET", &format!("/meetings/{id}/html"), "");
    assert!(
        page.contains("[done] <strong>You</strong>: Book the room"),
        "{page}"
    );
    let removed = send(
        port,
        "POST",
        "/meeting/manual",
        &serde_json::json!({
            "id": id,
            "op": "remove",
            "kind": "question",
            "index": 2
        })
        .to_string(),
    );
    assert!(removed.starts_with("HTTP/1.1 200"), "{removed}");
    let deleted = send(
        port,
        "POST",
        "/meeting/delete",
        &serde_json::json!({ "id": id }).to_string(),
    );
    assert!(deleted.starts_with("HTTP/1.1 200"), "{deleted}");
    stop.store(false, std::sync::atomic::Ordering::SeqCst);
}
