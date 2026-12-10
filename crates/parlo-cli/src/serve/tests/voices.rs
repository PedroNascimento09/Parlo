// SPDX-License-Identifier: AGPL-3.0-only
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
    assert!(catalogue["voices"]
        .as_array()
        .unwrap()
        .iter()
        .all(|voice| voice["installed"] == true));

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
        error.contains("espeak-ng") && error.contains("not on this computer"),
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

    stop.store(false, Ordering::SeqCst);
    std::env::remove_var("PARLO_VOICES_TEST_DIR");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_voice_list_offers_the_installed_voices_and_filters_them() {
    let (port, stop) = start_server();
    let all = body_json(&send(port, "GET", "/v1/voices", ""));
    let rows = all["voices"].as_array().unwrap();
    let installed = crate::models::status();
    assert!(!rows.is_empty(), "no voice is installed on this machine");
    for row in rows {
        let id = row["voice_id"].as_str().unwrap();
        let designed = id.starts_with("design-");
        let here = installed
            .iter()
            .any(|model| model.id == id && model.installed);
        assert!(designed || here, "{id} is offered without its weights");
        assert_eq!(row["labels"]["installed"], true, "{id}");
    }

    let women = body_json(&send(port, "GET", "/v1/voices?gender=female", ""))["voices"].clone();
    let women = women.as_array().unwrap();
    assert!(women.iter().all(|row| row["labels"]["gender"] == "female"));

    let british = body_json(&send(port, "GET", "/v1/voices?accent=British", ""))["voices"].clone();
    let british = british.as_array().unwrap();
    assert!(british
        .iter()
        .all(|row| row["labels"]["accent"] == "british"));

    let men_british = body_json(&send(
        port,
        "GET",
        "/v1/voices?accent=british&gender=male",
        "",
    ))["voices"]
        .clone();
    let men_british = men_british.as_array().unwrap();
    assert!(men_british.len() <= british.len());
    assert!(men_british
        .iter()
        .all(|row| row["labels"]["gender"] == "male"));

    let henan = send(port, "GET", "/v1/voices?dialect=henan", "");
    if status(&henan).contains("200") {
        let henan = body_json(&henan)["voices"].clone();
        assert!(henan
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["labels"]["dialect"] == "Henan"));
    } else {
        assert!(status(&henan).contains("400"), "{henan}");
    }

    let refused = send(port, "GET", "/v1/voices?gender=neutral", "");
    assert!(status(&refused).contains("400"), "{refused}");
    assert!(refused.contains("\"param\":\"gender\""), "{refused}");

    let retired = send(port, "GET", "/v1/voices/voice-moss-v15", "");
    assert!(status(&retired).contains("404"), "{retired}");

    stop.store(false, Ordering::SeqCst);
}

#[test]
fn the_catalogue_offers_only_the_voices_whose_weights_are_here() {
    let (port, stop) = start_server();
    let catalogue = body_json(&send(port, "GET", "/voices/catalogue", ""));
    let voices = catalogue["voices"].as_array().unwrap();
    let installed = crate::models::status();
    let designed = voices
        .iter()
        .filter(|voice| voice["id"].as_str().unwrap().starts_with("design-"))
        .count();
    let weights = crate::voice::design_engine().is_some_and(|engine| {
        engine
            .voices
            .iter()
            .copied()
            .filter_map(crate::registry::model)
            .any(|model| crate::voice::model_path(model).is_file())
    });
    assert_eq!(designed, if weights { 1_098 } else { 0 });
    for voice in voices {
        let id = voice["id"].as_str().unwrap();
        assert_eq!(
            voice["installed"], true,
            "{id} is offered without its weights"
        );
        assert!(
            !voice["engine"].as_str().unwrap().is_empty(),
            "{id} names its engine"
        );
        if !id.starts_with("design-") {
            assert!(
                installed
                    .iter()
                    .any(|model| model.id == id && model.installed),
                "{id} is offered without its weights"
            );
        }
    }
    for old in ["voice-parlo-v1", "voice-fish", "voice-moss-v15"] {
        assert!(
            !voices.iter().any(|voice| voice["id"] == old),
            "{old} is offered without its weights"
        );
    }
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn a_non_commercial_engine_asks_for_its_licence_before_it_reads() {
    let (port, stop) = start_server();
    let gated = crate::registry::SYNTHESIS
        .iter()
        .find(|spec| !spec.commercial && !crate::licence::accepted(spec));
    let Some(engine) = gated else {
        stop.store(false, Ordering::SeqCst);
        return;
    };
    let voice = engine
        .voices
        .first()
        .copied()
        .expect("a gated engine names a voice");
    let request =
        format!("{{\"input\":\"hello\",\"voice\":\"{voice}\",\"response_format\":\"wav\"}}");
    let refused = send(port, "POST", "/v1/audio/speech", &request);
    assert!(status(&refused).contains("403"), "{refused}");
    let refused = body_json(&refused);
    assert_eq!(refused["licence_required"], true);
    assert_eq!(refused["engine"], engine.id);
    assert_eq!(refused["name"], engine.name);
    assert!(!refused["licence"].as_str().unwrap().is_empty());

    let said = send(
        port,
        "POST",
        "/voices/say",
        &format!("{{\"text\":\"hello\",\"voice\":\"{voice}\"}}"),
    );
    assert!(status(&said).contains("403"), "{said}");
    assert_eq!(body_json(&said)["licence_required"], true);

    let claimed = send(
        port,
        "POST",
        "/v1/audio/speech",
        &format!("{{\"input\":\"hello\",\"voice\":\"{voice}\",\"response_format\":\"wav\",\"accept_noncommercial\":true}}"),
    );
    assert!(
        status(&claimed).contains("403"),
        "a request may not accept the terms for the user: {claimed}"
    );

    let receipt = send(
        port,
        "POST",
        "/voices/engines/licence",
        &format!("{{\"id\":\"{}\",\"accept\":true}}", engine.id),
    );
    assert!(status(&receipt).contains("200"), "{receipt}");
    let said = send(
        port,
        "POST",
        "/v1/audio/speech",
        &format!("{{\"input\":\"hello\",\"voice\":\"{voice}\",\"response_format\":\"wav\"}}"),
    );
    assert!(
        !status(&said).contains("403"),
        "the accepted licence lets it read: {said}"
    );
    stop.store(false, Ordering::SeqCst);
}

#[test]
fn speech_settings_are_checked_before_a_voice_reads() {
    let (port, stop) = start_server();
    let voice = crate::registry::SYNTHESIS
        .iter()
        .flat_map(|engine| engine.voices.iter())
        .copied()
        .find(|id| crate::voice::known(id))
        .expect("the registry names a voice this build offers");
    let path = format!("/v1/text-to-speech/{voice}");

    for (body, param) in [
        (
            r#"{"text":"hello","voice_settings":{"stability":2}}"#,
            "voice_settings",
        ),
        (
            r#"{"text":"hello","voice_settings":{"similarity_boost":-0.2}}"#,
            "voice_settings",
        ),
        (
            r#"{"text":"hello","voice_settings":{"style":3}}"#,
            "voice_settings",
        ),
        (
            r#"{"text":"hello","voice_settings":{"use_speaker_boost":"on"}}"#,
            "voice_settings",
        ),
        (r#"{"text":"hello","seed":-1}"#, "seed"),
        (r#"{"text":"hello","seed":1.5}"#, "seed"),
        (r#"{"text":"hello","seed":4294967296}"#, "seed"),
    ] {
        let answer = send(port, "POST", &path, body);
        assert!(status(&answer).contains("400"), "{body} answered {answer}");
        assert!(
            answer.contains(&format!("\"param\":\"{param}\"")),
            "{body} named the wrong parameter: {answer}"
        );
    }

    let body = r#"{"text":"hello","voice_settings":{"stability":0.4,"similarity_boost":0.7,"style":0.2,"speed":1.1,"use_speaker_boost":true},"seed":7}"#;
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: t0ken\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let accepted = String::from_utf8_lossy(&ask_raw(port, request.as_bytes())).to_string();
    assert!(
        !accepted.starts_with("HTTP/1.1 400"),
        "the client's settings are inside their ranges: {accepted}"
    );

    stop.store(false, Ordering::SeqCst);
}
