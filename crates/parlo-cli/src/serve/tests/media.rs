// SPDX-License-Identifier: AGPL-3.0-only
fn separate_route(body: &str, token: &str) -> String {
    let headers = vec![("x-parlo-token".to_string(), token.to_string())];
    let mut stream = std::io::Cursor::new(Vec::new());
    let called = crate::serve::routes::media::route(
        "POST",
        "/media/separate",
        &mut stream,
        &headers,
        token,
        body.as_bytes(),
    );
    let called = called.unwrap_or_else(|| panic!("POST /media/separate is not routed"));
    called.unwrap_or_else(|error| panic!("POST /media/separate failed: {error}"));
    String::from_utf8_lossy(&stream.into_inner()).to_string()
}

fn body_of(response: &str) -> &str {
    response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body)
        .unwrap_or_default()
}

fn a_recording(name: &str) -> std::path::PathBuf {
    let directory = std::env::temp_dir().join(format!("parlo-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("song.wav");
    std::fs::write(&path, b"RIFF").unwrap();
    path
}

#[test]
fn a_separation_without_the_token_is_refused() {
    let headers = vec![("x-parlo-token".to_string(), "not-the-token".to_string())];
    let mut stream = std::io::Cursor::new(Vec::new());
    crate::serve::routes::media::route(
        "POST",
        "/media/separate",
        &mut stream,
        &headers,
        "test-token",
        b"{}",
    )
    .expect("the route is there")
    .expect("the route answers");
    let response = String::from_utf8_lossy(&stream.into_inner()).to_string();
    assert!(
        response.starts_with("HTTP/1.1 401 Unauthorized"),
        "{response}"
    );
}

#[test]
fn a_separation_needs_a_recording_that_exists() {
    let missing = std::env::temp_dir().join("parlo-not-here.wav");
    let request = serde_json::json!({ "input": missing.to_string_lossy() }).to_string();
    let response = separate_route(&request, "test-token");
    assert!(
        response.starts_with("HTTP/1.1 400 Bad Request"),
        "{response}"
    );
    assert!(body_of(&response).contains("no file at"), "{response}");
    let nonsense = separate_route("not json", "test-token");
    assert!(
        nonsense.starts_with("HTTP/1.1 400 Bad Request"),
        "{nonsense}"
    );
}

#[test]
fn voice_separation_stays_off_until_its_licence_is_accepted() {
    let recording = a_recording("separate-licence");
    let request = serde_json::json!({ "input": recording.to_string_lossy() }).to_string();
    let response = separate_route(&request, "test-token");
    let lower = response.to_lowercase();
    if std::env::var("PARLO_SEPARATOR_LICENCE").is_ok() {
        // Whoever runs the tests has accepted it, so the route answers as usual.
        assert!(
            response.starts_with("HTTP/1.1 200 OK")
                || response.starts_with("HTTP/1.1 409 Conflict"),
            "{response}"
        );
    } else {
        assert!(response.starts_with("HTTP/1.1 409 Conflict"), "{response}");
        assert!(lower.contains("not mit"), "{response}");
        assert!(lower.contains("scientific purposes"), "{response}");
    }
    std::fs::remove_dir_all(recording.parent().unwrap()).ok();
}

#[test]
fn the_route_names_the_separator_it_cannot_find() {
    // Whether the weights are here or not, this route answers with the reason a
    // person can act on: the script it looked for or the separator it needs.
    let recording = a_recording("separate-route");
    let request = serde_json::json!({ "input": recording.to_string_lossy() }).to_string();
    let response = separate_route(&request, "test-token");
    let lower = response.to_lowercase();
    if response.starts_with("HTTP/1.1 200 OK") {
        // The separator is installed here, so the answer carries the two halves.
        let body: serde_json::Value = serde_json::from_str(body_of(&response)).unwrap();
        assert!(body["vocals"].as_str().is_some(), "{response}");
        assert!(body["background"].as_str().is_some(), "{response}");
    } else {
        assert!(response.starts_with("HTTP/1.1 409 Conflict"), "{response}");
        assert!(lower.contains("separat"), "{response}");
    }
    std::fs::remove_dir_all(recording.parent().unwrap()).ok();
}
