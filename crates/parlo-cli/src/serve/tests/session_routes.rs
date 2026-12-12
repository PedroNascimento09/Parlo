// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

#[test]
fn a_speaker_count_is_kept_with_the_meeting() {
    let (port, stop) = start_server();
    let started = send(
        port,
        "POST",
        "/meeting/start",
        "{\"title\":\"Retro\",\"speakers\":3}",
    );
    assert!(started.starts_with("HTTP/1.1 200"), "{started}");
    assert_eq!(body_json(&started)["speaker_hint"], 3);
    let listed = send(port, "GET", "/meetings", "");
    assert!(listed.contains("\"speaker_hint\":3"), "{listed}");
    let refused = send(
        port,
        "POST",
        "/meeting/start",
        "{\"title\":\"Retro\",\"speakers\":21}",
    );
    assert!(refused.starts_with("HTTP/1.1 400"), "{refused}");
    stop.store(false, Ordering::Relaxed);
}

#[test]
fn a_dictation_without_audio_is_compared_and_its_capture_refused() {
    let entry = crate::history::Entry::now(
        "uma frase capturada",
        "",
        "pt",
        "pt",
        "capturetest",
        "dictate",
    );
    crate::history::append(&entry).unwrap();
    let id = crate::history::recent(50)
        .into_iter()
        .find(|entry| entry.app == "capturetest")
        .map(|entry| entry.id)
        .expect("the dictation was not stored");
    let (port, stop) = start_server();
    let compared = send(
        port,
        "POST",
        "/history/compare",
        &format!("{{\"id\":\"{id}\",\"text\":\"outra frase\"}}"),
    );
    assert!(compared.starts_with("HTTP/1.1 200"), "{compared}");
    let answer = body_json(&compared);
    assert_eq!(answer["changed"], true, "{answer}");
    assert_eq!(answer["before"], "uma frase capturada", "{answer}");
    assert_eq!(answer["after"], "outra frase", "{answer}");
    let refused = send(
        port,
        "POST",
        "/history/retranscribe",
        &format!("{{\"id\":\"{id}\"}}"),
    );
    assert!(refused.starts_with("HTTP/1.1 409"), "{refused}");
    assert!(refused.contains("has no audio"), "{refused}");
    let unknown = send(port, "POST", "/history/retranscribe", "{\"id\":\"nada\"}");
    assert!(unknown.starts_with("HTTP/1.1 404"), "{unknown}");
    let listed = send(port, "GET", "/history/captures", "");
    assert!(listed.starts_with("HTTP/1.1 200"), "{listed}");
    let captures = body_json(&listed);
    assert!(!captures
        .get("captures")
        .and_then(|captures| captures.as_array())
        .unwrap_or(&Vec::new())
        .iter()
        .any(|capture| capture["id"] == id));
    crate::history::remove(&id).unwrap();
    stop.store(false, Ordering::Relaxed);
}

#[cfg(windows)]
#[test]
fn a_captured_dictation_is_transcribed_again_over_http() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let session = Session::with_engine(
        Box::new(RecordingEngine {
            heard: Arc::clone(&heard),
        }),
        "pt",
        "en",
    );
    let (port, stop) = start_server_with(session);

    let format = AudioFormat::mono(16_000).unwrap();
    let samples: Vec<f32> = (0..1_600)
        .map(|index| (index as f32 * 0.07).sin() * 0.2)
        .collect();
    let wav = write_pcm16(&Wav { format, samples });
    let head = format!(
        "POST /dictate HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: t0ken\r\nx-parlo-capture: on\r\nContent-Length: {}\r\n\r\n",
        wav.len()
    );
    let mut request = head.into_bytes();
    request.extend_from_slice(&wav);
    let dictated = ask_bytes(port, &request);
    assert!(dictated.starts_with("HTTP/1.1 200"), "{dictated}");
    let first = body_json(&dictated);
    let id = first["capture"].as_str().unwrap_or("").to_string();
    assert!(!id.is_empty(), "{first}");
    let text = first["text"].as_str().unwrap_or("").to_string();
    assert_eq!(first["profile"]["app"], "unknown", "{first}");
    assert_eq!(first["profile"]["punctuation"], "auto", "{first}");
    assert!(crate::captures::stored(&id));
    assert!(heard.lock().unwrap().len() >= wav.len() - 44);

    let same = send(
        port,
        "POST",
        "/history/retranscribe",
        &format!("{{\"id\":\"{id}\"}}"),
    );
    assert!(same.starts_with("HTTP/1.1 200"), "{same}");
    let same = body_json(&same);
    assert_eq!(same["changed"], false, "{same}");
    assert_eq!(same["before"], text, "{same}");
    assert_eq!(same["after"], text, "{same}");

    let edited = send(
        port,
        "POST",
        "/history/edit",
        &format!("{{\"id\":\"{id}\",\"text\":\"uma frase antiga\"}}"),
    );
    assert!(edited.starts_with("HTTP/1.1 200"), "{edited}");
    let edited = body_json(&edited)["text"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let moved = send(
        port,
        "POST",
        "/history/retranscribe",
        &format!("{{\"id\":\"{id}\"}}"),
    );
    assert!(moved.starts_with("HTTP/1.1 200"), "{moved}");
    let moved = body_json(&moved);
    assert_eq!(moved["changed"], true, "{moved}");
    assert_eq!(moved["before"], edited, "{moved}");
    assert_eq!(moved["after"], text, "{moved}");

    let listed = send(port, "GET", "/history/captures", "");
    assert!(listed.starts_with("HTTP/1.1 200"), "{listed}");
    assert!(
        body_json(&listed)["captures"]
            .as_array()
            .unwrap()
            .iter()
            .any(|capture| capture["id"] == id),
        "{listed}"
    );

    let deleted = send(
        port,
        "POST",
        "/history/delete",
        &format!("{{\"id\":\"{id}\"}}"),
    );
    assert!(deleted.starts_with("HTTP/1.1 200"), "{deleted}");
    assert!(
        !crate::captures::stored(&id),
        "the audio survived the delete"
    );
    let _ = crate::history::remove(&id);
    stop.store(false, Ordering::Relaxed);
}

#[test]
fn every_model_card_carries_its_licence() {
    let (port, stop) = start_server();
    let answer = send(port, "GET", "/models", "");
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    let state = body_json(&answer);
    let models = state["models"].as_array().unwrap();
    assert!(!models.is_empty());
    for model in models {
        let licence = model["licence"].as_str().unwrap_or("");
        assert!(!licence.is_empty(), "{} has no licence", model["id"]);
    }
    stop.store(false, Ordering::Relaxed);
}

#[test]
fn a_meeting_window_frame_arrives_as_pcm16_and_answers_with_json() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let session = Session::with_engine(
        Box::new(RecordingEngine {
            heard: Arc::clone(&heard),
        }),
        "pt",
        "en",
    );
    let (port, stop) = start_server_with(session);
    let started = send(port, "POST", "/meeting/start", "{\"title\":\"Live\"}");
    let id = body_json(&started)["id"].as_str().unwrap().to_string();
    let format = AudioFormat::mono(16_000).unwrap();
    let samples: Vec<f32> = (0..1_600)
        .map(|index| (index as f32 * 0.07).sin() * 0.2)
        .collect();
    let wav = write_pcm16(&Wav { format, samples });
    let head = format!(
        "POST /meeting/window HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: t0ken\r\nx-parlo-meeting: {id}\r\nx-parlo-at: 1000\r\nContent-Length: {}\r\n\r\n",
        wav.len()
    );
    let mut request = head.into_bytes();
    request.extend_from_slice(&wav);
    let answer = ask_bytes(port, &request);
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    let body = body_json(&answer);
    assert_eq!(body["text"], "ola mundo", "{body}");
    assert!(body["speaker"].is_string(), "{body}");
    assert_eq!(
        heard.lock().unwrap().len(),
        3_200,
        "the engine heard bytes that are not 16 bit samples"
    );
    stop.store(false, Ordering::Relaxed);
}
