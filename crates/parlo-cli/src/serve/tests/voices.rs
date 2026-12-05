use super::*;

fn status(answer: &str) -> &str {
    answer.split("\r\n").next().unwrap_or("")
}

#[test]
fn the_voices_routes_list_choose_keep_speak_and_record() {
    let _guard = crate::voices::ENV
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let dir = std::env::temp_dir().join("parlo-voices-routes");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("PARLO_VOICES_TEST_DIR", &dir);
    let (port, stop) = start_server();

    let engines = send(port, "GET", "/voices/engines", "");
    assert!(status(&engines).contains("200"), "{engines}");
    let engines = body_json(&engines);
    let rows = engines["engines"].as_array().unwrap();
    assert_eq!(rows.len(), crate::registry::SYNTHESIS.len());
    assert!(
        rows.len() >= 23,
        "the catalogue still has {} engines",
        rows.len()
    );
    let espeak = rows
        .iter()
        .find(|row| row["id"] == "espeak-ng")
        .expect("espeak-ng is in the catalogue");
    assert_eq!(espeak["licence"], "GPL-3.0-or-later");
    assert_eq!(espeak["voices"][0], "voice-espeak-ng-pt");
    assert_eq!(engines["count"].as_u64().unwrap(), rows.len() as u64);
    assert!(engines["selected"].as_str().is_some());

    let chosen = send(port, "POST", "/voices/engines/select", "{\"id\":\"sapi\"}");
    assert!(status(&chosen).contains("200"), "{chosen}");
    assert_eq!(body_json(&chosen)["selected"], "sapi");
    let again = body_json(&send(port, "GET", "/voices/engines", ""));
    assert_eq!(again["selected"], "sapi");
    let chosen_row = again["engines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["selected"] == true)
        .unwrap();
    assert_eq!(chosen_row["id"], "sapi");

    let refused = send(port, "POST", "/voices/engines/select", "{\"id\":\"nope\"}");
    assert!(status(&refused).contains("404"), "{refused}");
    assert!(body_json(&refused)["error"]
        .as_str()
        .unwrap()
        .contains("no nope speech engine"));

    let gated = crate::registry::SYNTHESIS
        .iter()
        .find(|spec| !spec.commercial && !crate::licence::accepted(spec))
        .map(|spec| spec.id);
    if let Some(gated) = gated {
        let refused = send(
            port,
            "POST",
            "/voices/engines/select",
            &format!("{{\"id\":\"{gated}\"}}"),
        );
        assert!(status(&refused).contains("403"), "{refused}");
        let refused = body_json(&refused);
        assert_eq!(refused["licence_required"], true);
        assert_eq!(refused["engine"], gated);
        assert!(!refused["licence"].as_str().unwrap().is_empty());
        let declined = send(
            port,
            "POST",
            "/voices/engines/licence",
            &format!("{{\"id\":\"{gated}\",\"accept\":false}}"),
        );
        assert!(status(&declined).contains("200"), "{declined}");
        assert_eq!(body_json(&declined)["accepted"], false);
        assert_eq!(body_json(&declined)["cancelled"], true);
    }
    let no_licence = send(
        port,
        "POST",
        "/voices/engines/licence",
        "{\"id\":\"nope\",\"accept\":true}",
    );
    assert!(status(&no_licence).contains("404"), "{no_licence}");

    let catalogue = body_json(&send(port, "GET", "/voices/catalogue", ""));
    assert_eq!(catalogue["engine"]["id"], "sapi");
    assert_eq!(catalogue["voices"][0]["id"], "voice-sapi-pt");

    let unnamed = send(
        port,
        "POST",
        "/voices/presets",
        "{\"name\":\"\",\"voice\":\"voice-sapi-pt\"}",
    );
    assert!(status(&unnamed).contains("400"), "{unnamed}");
    let kept = send(
        port,
        "POST",
        "/voices/presets",
        "{\"name\":\"Route preset\",\"voice\":\"voice-sapi-pt\",\"speed\":0.9}",
    );
    assert!(status(&kept).contains("201"), "{kept}");
    let id = body_json(&kept)["id"].as_str().unwrap().to_string();
    let listed = body_json(&send(port, "GET", "/voices/presets", ""));
    assert_eq!(listed["presets"].as_array().unwrap().len(), 1);
    let removed = send(
        port,
        "POST",
        "/voices/presets/delete",
        &format!("{{\"id\":\"{id}\"}}"),
    );
    assert!(status(&removed).contains("200"), "{removed}");
    let missing = send(
        port,
        "POST",
        "/voices/presets/delete",
        &format!("{{\"id\":\"{id}\"}}"),
    );
    assert!(status(&missing).contains("404"), "{missing}");

    let empty = send(port, "POST", "/voices/say", "{\"text\":\"   \"}");
    assert!(status(&empty).contains("400"), "{empty}");

    let failed = send(
        port,
        "POST",
        "/voices/say",
        "{\"engine\":\"espeak-ng\",\"text\":\"bom dia\"}",
    );
    assert!(status(&failed).contains("502"), "{failed}");
    let error = body_json(&failed)["error"].as_str().unwrap().to_string();
    assert!(
        error.contains("espeak-ng") && error.contains("not installed"),
        "the engine failure is not concrete: {error}"
    );

    let history = body_json(&send(port, "GET", "/voices/history", ""));
    assert_eq!(history["entries"].as_array().unwrap().len(), 0);

    let native = send(
        port,
        "POST",
        "/voices/engines/select",
        "{\"id\":\"native\"}",
    );
    assert!(status(&native).contains("200"), "{native}");
    let spoken = send(port, "POST", "/voices/say", "{\"text\":\"bom dia\"}");
    assert!(status(&spoken).contains("200"), "{spoken}");
    let spoken = body_json(&spoken);
    let entry = &spoken["spoken"];
    assert_eq!(entry["engine"], "native");
    assert_eq!(entry["voice"], "voice-native-pt");
    assert!(entry["seconds"].as_f64().unwrap() > 0.0);
    assert!(spoken["bytes"].as_u64().unwrap() > 44);
    let path = std::path::PathBuf::from(spoken["path"].as_str().unwrap());
    assert!(path.is_file(), "the WAV is not at {}", path.display());
    let wav = std::fs::read(&path).unwrap();
    assert_eq!(&wav[..4], b"RIFF");

    let kept = body_json(&send(port, "GET", "/voices/history", ""));
    let entries = kept["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["id"], entry["id"]);
    let id = entry["id"].as_str().unwrap();
    let request = format!(
        "GET /voices/audio/{id} HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: t0ken\r\n\r\n"
    );
    let audio = ask_raw(port, request.as_bytes());
    let head = String::from_utf8_lossy(&audio[..audio.len().min(200)]).to_string();
    assert!(head.starts_with("HTTP/1.1 200 OK"), "{head}");
    assert!(head.contains("audio/wav"), "the audio is not served as WAV");
    let split = audio
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("the headers end");
    assert_eq!(
        &audio[split + 4..split + 8],
        b"RIFF",
        "the body is not a WAV"
    );
    let missing = send(port, "GET", "/voices/audio/say-nope", "");
    assert!(status(&missing).contains("404"), "{missing}");

    let cleared = send(port, "POST", "/voices/history/clear", "");
    assert!(status(&cleared).contains("200"), "{cleared}");
    assert_eq!(body_json(&cleared)["cleared"], 1);
    assert!(!path.is_file(), "the WAV outlived the history");

    let script = send(port, "GET", "/voices.js", "");
    assert!(status(&script).contains("200"), "{script}");
    assert!(
        script.contains("window.ParloVoices"),
        "the script is not served"
    );
    assert!(script.contains("text/javascript"), "the script has no type");

    stop.store(false, Ordering::SeqCst);
    std::env::remove_var("PARLO_VOICES_TEST_DIR");
    let _ = std::fs::remove_dir_all(dir);
}
