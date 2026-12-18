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

#[cfg(windows)]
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
