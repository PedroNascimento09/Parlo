// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

fn wav(seconds: f32) -> Vec<u8> {
    let count = (16_000.0 * seconds) as usize;
    let samples: Vec<f32> = (0..count)
        .map(|index| ((index as f32) * 0.02).sin() * 0.2)
        .collect();
    parlo_core::wav::write_pcm16(&parlo_core::Wav {
        format: AudioFormat::mono(16_000).unwrap(),
        samples,
    })
}

fn post_audio(port: u16, path: &str, headers: &str, body: &[u8]) -> String {
    let mut request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: t0ken\r\n{headers}Content-Length: {}\r\n\r\n",
        body.len()
    )
    .into_bytes();
    request.extend_from_slice(body);
    ask_bytes(port, &request)
}

fn status(answer: &str) -> &str {
    answer.split("\r\n").next().unwrap_or("")
}

#[test]
fn the_live_state_names_a_recogniser_the_settings_can_hold() {
    let (port, stop) = start_server();
    let answer = send(port, "GET", "/live/state", "");
    assert!(status(&answer).contains("200"), "{answer}");
    let state = body_json(&answer);
    let recogniser = state["recogniser"].as_str().unwrap();
    assert!(
        crate::config::RECOGNISERS.contains(&recogniser),
        "{recogniser} is not a recogniser the app offers"
    );
    let (backend, size) = crate::config::recogniser(recogniser);
    assert_eq!(state["backend"], backend);
    assert_eq!(state["model"], serde_json::json!(size));
    assert!(state["translation"].is_boolean());
    assert!(state["captions"].is_boolean());
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn a_live_translation_answers_with_the_words_and_the_translation() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let (port, stop) = start_server_with(Session::with_engine(
        Box::new(RecordingEngine {
            heard: Arc::clone(&heard),
        }),
        "pt",
        "en",
    ));
    let body = wav(1.0);
    let answer = post_audio(
        port,
        "/live/translate",
        "x-parlo-from: pt\r\nx-parlo-to: en\r\n",
        &body,
    );
    assert!(status(&answer).contains("200"), "{answer}");
    let translated = body_json(&answer);
    assert_eq!(translated["text"], "ola");
    assert_eq!(translated["translation"], "hello");
    assert_eq!(translated["from"], "pt");
    assert_eq!(translated["to"], "en");
    assert_eq!(
        heard.lock().unwrap().len(),
        body.len() - 44,
        "the engine heard the whole window"
    );
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn a_pair_with_no_model_is_refused_before_the_engine_runs() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let (port, stop) = start_server_with(Session::with_engine(
        Box::new(RecordingEngine {
            heard: Arc::clone(&heard),
        }),
        "pt",
        "en",
    ));
    let answer = post_audio(
        port,
        "/live/translate",
        "x-parlo-from: pt\r\nx-parlo-to: ja\r\n",
        &wav(0.5),
    );
    assert!(status(&answer).contains("409"), "{answer}");
    assert!(body_json(&answer)["error"]
        .as_str()
        .unwrap()
        .contains("no model from pt to ja"));
    assert!(heard.lock().unwrap().is_empty());
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn a_window_that_is_not_sixteen_kilohertz_mono_is_refused() {
    let (port, stop) = start_server();
    let answer = post_audio(port, "/live/translate", "", b"not a wav");
    assert!(status(&answer).contains("400"), "{answer}");
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn live_captions_carry_the_partials_the_engine_returns() {
    let (port, stop) = start_server_with(Session::with_engine(
        Box::new(StreamingEngine::default()),
        "pt",
        "en",
    ));
    let body = wav(1.0);
    let first = post_audio(port, "/live/captions", "x-parlo-window: 2.5\r\n", &body);
    assert!(status(&first).contains("200"), "{first}");
    let heard = body_json(&first);
    assert_eq!(heard["window"], 2.5);
    assert_eq!(heard["pieces"][0]["state"], "partial");
    assert_eq!(heard["pieces"][0]["text"], "bom");
    assert_eq!(heard["pieces"][0]["audio_ms"], 1000);

    let second = post_audio(port, "/live/captions", "x-parlo-window: 2.5\r\n", &body);
    let heard = body_json(&second);
    assert_eq!(heard["pieces"][0]["state"], "stable");
    assert_eq!(heard["pieces"][0]["text"], "bom dia");
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn a_recogniser_that_cannot_stream_says_so_instead_of_going_quiet() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let (port, stop) = start_server_with(Session::with_engine(
        Box::new(RecordingEngine { heard }),
        "pt",
        "en",
    ));
    let answer = post_audio(port, "/live/captions", "", &wav(0.5));
    assert!(status(&answer).contains("500"), "{answer}");
    assert!(body_json(&answer)["error"]
        .as_str()
        .unwrap()
        .contains("does not stream"));
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn the_virtual_microphone_route_names_what_the_system_allows() {
    let (port, stop) = start_server();
    let answer = send(port, "GET", "/live/device", "");
    assert!(status(&answer).contains("200"), "{answer}");
    let device = body_json(&answer);
    assert!(device["available"].is_boolean());
    assert_eq!(device["platform"], std::env::consts::OS);
    assert!(
        !device["instruction"]
            .as_str()
            .unwrap_or("")
            .trim()
            .is_empty(),
        "{device}"
    );
    if !device["available"].as_bool().unwrap() {
        assert!(device["device"].is_null(), "{device}");
    }
    stop.store(false, Ordering::SeqCst);
}
