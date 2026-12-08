// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

#[test]
fn edited_segments_survive_the_store_and_invalidate_the_translation() {
    let mut store = crate::store::Store::open_memory().unwrap();
    let mut project =
        crate::store::DubProject::new("p1".to_string(), "launch".to_string(), "pt", "en", None);
    project.segments.push(crate::store::DubSegment {
        id: "p1-0".to_string(),
        position: 0,
        start_ms: 1_250,
        end_ms: 3_500,
        speaker: Some("Ana".to_string()),
        voice_id: None,
        translations: std::collections::BTreeMap::new(),
        source_text: "Bom dia".to_string(),
        original_text: None,
        revisions: Vec::new(),
        pace: None,
        target_text: Some("Good morning".to_string()),
        state: "dubbed".to_string(),
    });
    store.save_dub_project(&mut project).unwrap();

    apply_project_edits(
        &mut project,
        &[SegmentEdit {
            id: "p1-0".to_string(),
            start_ms: 500,
            end_ms: 2_750,
            speaker: Some("Beatriz".to_string()),
            voice_id: None,
            pace: None,
            source_text: "Bom dia a todos".to_string(),
        }],
        &std::collections::BTreeMap::new(),
    )
    .unwrap();
    store.save_dub_project(&mut project).unwrap();
    let loaded = store.load_dub_project("p1").unwrap().unwrap();

    assert_eq!(loaded.segments[0].start_ms, 500);
    assert_eq!(loaded.segments[0].end_ms, 2_750);
    assert_eq!(loaded.segments[0].speaker.as_deref(), Some("Beatriz"));
    assert_eq!(loaded.segments[0].source_text, "Bom dia a todos");
    assert_eq!(loaded.segments[0].original_text.as_deref(), Some("Bom dia"));
    assert!(loaded.segments[0].target_text.is_none());
    assert_eq!(loaded.segments[0].state, "edited");

    apply_project_edits(
        &mut project,
        &[SegmentEdit {
            id: "p1-0".to_string(),
            start_ms: 500,
            end_ms: 2_750,
            speaker: Some("Beatriz".to_string()),
            voice_id: None,
            pace: None,
            source_text: "Bom dia a todos, bom ano".to_string(),
        }],
        &std::collections::BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(
        project.segments[0].revisions,
        ["Bom dia", "Bom dia a todos"]
    );
    assert_eq!(project.segments[0].source_text, "Bom dia a todos, bom ano");
    assert_eq!(
        project.segments[0].original_text.as_deref(),
        Some("Bom dia")
    );

    apply_project_edits(
        &mut project,
        &[SegmentEdit {
            id: "p1-0".to_string(),
            start_ms: 500,
            end_ms: 2_750,
            speaker: Some("Beatriz".to_string()),
            voice_id: None,
            pace: None,
            source_text: "Bom dia".to_string(),
        }],
        &std::collections::BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(
        project.segments[0].revisions,
        ["Bom dia", "Bom dia a todos", "Bom dia a todos, bom ano"]
    );
    assert_eq!(project.segments[0].source_text, "Bom dia");
    assert_eq!(
        project.segments[0].original_text.as_deref(),
        Some("Bom dia")
    );

    let published = serde_json::to_value(&project).unwrap();
    assert_eq!(published["segments"][0]["source_text"], "Bom dia");
    assert_eq!(published["segments"][0]["original_text"], "Bom dia");
    assert_eq!(
        published["segments"][0]["revisions"]
            .as_array()
            .map(|versions| versions.len()),
        Some(3)
    );

    store.save_dub_project(&mut project).unwrap();
    let reloaded = store.load_dub_project("p1").unwrap().unwrap();
    assert_eq!(
        reloaded.segments[0].revisions,
        project.segments[0].revisions
    );
    assert_eq!(reloaded.segments[0].source_text, "Bom dia");
}

#[test]
fn cue_documents_keep_segment_identity_and_timing() {
    let mut project =
        crate::store::DubProject::new("p1".to_string(), "launch".to_string(), "pt", "en", None);
    project.segments.push(crate::store::DubSegment {
        id: "p1-0".to_string(),
        position: 0,
        start_ms: 1_250,
        end_ms: 3_500,
        speaker: Some("Ana".to_string()),
        voice_id: None,
        translations: std::collections::BTreeMap::new(),
        source_text: "Bom dia".to_string(),
        original_text: None,
        revisions: Vec::new(),
        pace: Some(1.1),
        target_text: None,
        state: "imported".to_string(),
    });

    let json = cue_document(&project).unwrap();
    assert!(json.contains("\"pace\":1.1"), "{json}");
    let document: serde_json::Value = serde_json::from_str(&json).unwrap();

    assert_eq!(document["cues"][0]["id"], "p1-0");
    assert_eq!(document["cues"][0]["pace"], 1.1);
    assert_eq!(document["cues"][0]["start_ms"], 1_250);
    assert_eq!(document["cues"][0]["end_ms"], 3_500);
    assert_eq!(document["cues"][0]["source"], "Bom dia");
}

#[test]
fn casting_and_overrides_decide_the_voice_each_line_uses() {
    let mut project =
        crate::store::DubProject::new("p1".to_string(), "launch".to_string(), "pt", "en", None);
    project
        .cast
        .insert("Ana".to_string(), "voice-en".to_string());
    project
        .cast
        .insert("Bob".to_string(), "voice-de".to_string());
    project.segments.push(crate::store::DubSegment {
        id: "p1-0".to_string(),
        position: 0,
        start_ms: 1_250,
        end_ms: 3_500,
        speaker: Some("Ana".to_string()),
        voice_id: None,
        translations: std::collections::BTreeMap::new(),
        source_text: "Bom dia".to_string(),
        original_text: None,
        revisions: Vec::new(),
        pace: None,
        target_text: None,
        state: "imported".to_string(),
    });
    project.segments.push(crate::store::DubSegment {
        id: "p1-1".to_string(),
        position: 1,
        start_ms: 4_000,
        end_ms: 6_000,
        speaker: Some("Bob".to_string()),
        voice_id: Some("voice-fr".to_string()),
        translations: std::collections::BTreeMap::new(),
        source_text: "Até logo".to_string(),
        original_text: None,
        revisions: Vec::new(),
        pace: None,
        target_text: None,
        state: "imported".to_string(),
    });
    project.segments.push(crate::store::DubSegment {
        id: "p1-2".to_string(),
        position: 2,
        start_ms: 7_000,
        end_ms: 8_000,
        speaker: None,
        voice_id: None,
        translations: std::collections::BTreeMap::new(),
        source_text: "Sem voz".to_string(),
        original_text: None,
        revisions: Vec::new(),
        pace: None,
        target_text: None,
        state: "imported".to_string(),
    });

    let document: serde_json::Value =
        serde_json::from_str(&cue_document(&project).unwrap()).unwrap();

    assert_eq!(document["cues"][0]["voice"], "voice-en");
    assert_eq!(document["cues"][1]["voice"], "voice-fr");
    assert!(document["cues"][2]["voice"].is_null());
}

#[test]
fn project_edits_keep_the_cast_and_refuse_an_unknown_voice() {
    let mut store = crate::store::Store::open_memory().unwrap();
    let mut project =
        crate::store::DubProject::new("p1".to_string(), "launch".to_string(), "pt", "en", None);
    project.segments.push(crate::store::DubSegment {
        id: "p1-0".to_string(),
        position: 0,
        start_ms: 1_250,
        end_ms: 3_500,
        speaker: Some("Ana".to_string()),
        voice_id: None,
        translations: std::collections::BTreeMap::new(),
        source_text: "Bom dia".to_string(),
        original_text: None,
        revisions: Vec::new(),
        pace: None,
        target_text: Some("Good morning".to_string()),
        state: "dubbed".to_string(),
    });
    store.save_dub_project(&mut project).unwrap();
    let edit = [SegmentEdit {
        id: "p1-0".to_string(),
        start_ms: 1_250,
        end_ms: 3_500,
        speaker: Some("Ana".to_string()),
        voice_id: Some("voice-fr".to_string()),
        pace: Some(0.9),
        source_text: "Bom dia".to_string(),
    }];
    let mut cast = std::collections::BTreeMap::new();
    cast.insert("Ana".to_string(), "voice-en".to_string());

    apply_project_edits(&mut project, &edit, &cast).unwrap();
    store.save_dub_project(&mut project).unwrap();
    let loaded = store.load_dub_project("p1").unwrap().unwrap();

    assert_eq!(loaded.cast.get("Ana").map(String::as_str), Some("voice-en"));
    assert_eq!(loaded.segments[0].voice_id.as_deref(), Some("voice-fr"));
    assert_eq!(loaded.segments[0].pace, Some(0.9));
    assert_eq!(
        loaded.segments[0].target_text.as_deref(),
        Some("Good morning")
    );
    assert_eq!(loaded.segments[0].state, "edited");

    let mut wrong = std::collections::BTreeMap::new();
    wrong.insert("Ana".to_string(), "voice-klingon".to_string());
    let refused = apply_project_edits(&mut project, &edit, &wrong).unwrap_err();
    assert!(refused.contains("is not a voice"), "{refused}");

    let too_fast = [SegmentEdit {
        id: "p1-0".to_string(),
        start_ms: 1_250,
        end_ms: 3_500,
        speaker: Some("Ana".to_string()),
        voice_id: None,
        pace: Some(1.5),
        source_text: "Bom dia".to_string(),
    }];
    let refused = apply_project_edits(&mut project, &too_fast, &cast).unwrap_err();
    assert!(refused.contains("pace"), "{refused}");
}

#[test]
fn a_finished_dub_updates_matching_project_segments() {
    let mut project =
        crate::store::DubProject::new("p1".to_string(), "launch".to_string(), "pt", "en", None);
    project.segments.push(crate::store::DubSegment {
        id: "p1-0".to_string(),
        position: 0,
        start_ms: 1_250,
        end_ms: 3_500,
        speaker: Some("Ana".to_string()),
        voice_id: None,
        translations: std::collections::BTreeMap::new(),
        source_text: "Bom dia".to_string(),
        original_text: None,
        revisions: Vec::new(),
        pace: None,
        target_text: None,
        state: "imported".to_string(),
    });
    let lines = vec![
        dub::Line {
            start: 1.25,
            end: 2.0,
            source: "Bom dia".to_string(),
            translated: "Good morning".to_string(),
            id: Some("p1-0".to_string()),
            voice: None,
            ..Default::default()
        },
        dub::Line {
            start: 4.0,
            end: 5.0,
            source: "Até logo".to_string(),
            translated: "See you".to_string(),
            id: Some("missing".to_string()),
            voice: None,
            ..Default::default()
        },
    ];

    apply_dub(&mut project, &lines, "en");

    assert_eq!(
        project.segments[0].target_text.as_deref(),
        Some("Good morning")
    );
    assert_eq!(project.segments[0].state, "dubbed");
}

#[test]
fn a_project_keeps_one_translation_per_target_language() {
    let mut project =
        crate::store::DubProject::new("p1".to_string(), "launch".to_string(), "pt", "en", None);
    project.segments.push(crate::store::DubSegment {
        id: "p1-0".to_string(),
        position: 0,
        start_ms: 1_250,
        end_ms: 3_500,
        speaker: Some("Ana".to_string()),
        voice_id: Some("voice-en".to_string()),
        translations: std::collections::BTreeMap::new(),
        source_text: "Bom dia".to_string(),
        original_text: None,
        revisions: Vec::new(),
        pace: None,
        target_text: None,
        state: "imported".to_string(),
    });
    let line = |text: &str, voice: &str| dub::Line {
        start: 1.25,
        end: 2.0,
        source: "Bom dia".to_string(),
        translated: text.to_string(),
        id: Some("p1-0".to_string()),
        voice: Some(voice.to_string()),
        ..Default::default()
    };

    apply_dub(&mut project, &[line("Good morning", "voice-en")], "en");
    assert_eq!(project.targets, ["en"]);
    apply_dub(&mut project, &[line("Guten Morgen", "voice-de")], "de");

    assert_eq!(project.targets, ["en", "de"]);
    assert_eq!(
        project.segments[0]
            .translations
            .get("en")
            .map(String::as_str),
        Some("Good morning")
    );
    assert_eq!(
        project.segments[0]
            .translations
            .get("de")
            .map(String::as_str),
        Some("Guten Morgen")
    );
    assert_eq!(
        project.segments[0].target_text.as_deref(),
        Some("Good morning")
    );
}

#[test]
fn reads_the_filename_header_encoded() {
    assert_eq!(percent_decode("my%20clip.mp4"), "my clip.mp4");
    assert_eq!(percent_decode("a+b.mov"), "a b.mov");
    assert_eq!(percent_decode("plain.mp4"), "plain.mp4");
    assert_eq!(percent_decode("broken%zz.mp4"), "broken%zz.mp4");
}

#[test]
fn dubbed_names_keep_stem_and_suffix() {
    assert_eq!(dubbed_name("video.mp4", "en"), "video.en.mp4");
    assert_eq!(dubbed_name("talk.mkv", "pt"), "talk.pt.mkv");
    assert_eq!(dubbed_name("recording", "en"), "recording.en.wav");
}

#[test]
fn content_types_follow_the_suffix() {
    assert_eq!(content_type("a.en.mp4"), "video/mp4");
    assert_eq!(content_type("story.m4b"), "audio/mp4");
    assert_eq!(content_type("a.en.srt"), "text/plain; charset=utf-8");
    assert_eq!(content_type("a.en.weird"), "application/octet-stream");
}

#[test]
fn a_third_party_profile_cannot_skip_the_authorisation() {
    let refused = consent_for(
        Some("third-party"),
        false,
        "translation".into(),
        "local".into(),
        1,
    );
    assert!(refused.is_err());
    let allowed = consent_for(
        Some("third-party"),
        true,
        "translation".into(),
        "local".into(),
        1,
    )
    .unwrap();
    assert_eq!(allowed.origin.as_str(), "third-party");
    let own = consent_for(None, false, "translation".into(), "local".into(), 1).unwrap();
    assert_eq!(own.origin.as_str(), "own-voice");
}

#[test]
fn a_stream_piece_carries_its_state_and_text() {
    let pieces = [parlo_core::engine::StreamPiece {
        state: "partial".to_string(),
        text: "bom dia".to_string(),
        audio_ms: 640,
        latency_ms: 210,
    }];
    let answer = pieces_json(&pieces);
    assert!(answer.contains("\"partial\""));
    assert!(answer.contains("bom dia"));
}

#[test]
fn tokens_are_hex_and_unique_enough() {
    let token = new_token().unwrap();
    assert_eq!(token.len(), 48);
    assert!(token.chars().all(|character| character.is_ascii_hexdigit()));
    assert_ne!(token, new_token().unwrap());
}

fn takes_directory(name: &str) -> std::path::PathBuf {
    let directory = std::env::temp_dir().join(format!("parlo-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&directory).ok();
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

fn a_line_with_three_readings(directory: &std::path::Path) -> crate::serve::dub_exports::DubFile {
    std::fs::write(directory.join("l1.wav"), b"old!").unwrap();
    std::fs::write(directory.join("l1-take-1.wav"), b"news!!").unwrap();
    std::fs::write(directory.join("l1-take-2.wav"), b"x").unwrap();
    let file = crate::serve::dub_exports::DubFile {
        id: directory
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "takes".to_string()),
        job_dir: directory.to_path_buf(),
        upload: directory.join("in.mp4"),
        dubbed: directory.join("out.mp4"),
        srt: directory.join("out.srt"),
        track: directory.join("track.wav"),
        lines_dir: directory.to_path_buf(),
        report: directory.join("report.json"),
        cues: None,
        name: "out.mp4".to_string(),
        from: "pt".to_string(),
        to: "en".to_string(),
        timing: "natural".to_string(),
        fastest: 1.25,
        slowest: 0.9,
        project_id: None,
        keep_background: true,
        clean_voice: false,
        duck_floor: Some(0.2),
        separation: "off".to_string(),
        separation_note: None,
        seconds: 0.0,
        lines: vec![crate::dub::Line {
            id: Some("l1".to_string()),
            file: Some("l1.wav".to_string()),
            ..crate::dub::Line::default()
        }],
        exports: Vec::new(),
    };
    crate::serve::dub_exports::remember(file.clone());
    file
}

/// Calls the dubbing route the way the server does, over a stream that keeps
/// what was written, and answers the whole response.
fn dub_route(method: &str, path: &str) -> String {
    let token = "test-token";
    let headers = vec![("x-parlo-token".to_string(), token.to_string())];
    let mut stream = std::io::Cursor::new(Vec::new());
    let called = crate::serve::routes::dub::route(method, path, &mut stream, &headers, token, &[]);
    let called = called.unwrap_or_else(|| panic!("{method} {path} is not routed"));
    called.unwrap_or_else(|error| panic!("{method} {path} failed: {error}"));
    String::from_utf8_lossy(&stream.into_inner()).to_string()
}

fn body_of(response: &str) -> &str {
    response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body)
        .unwrap_or_else(|| panic!("a response with no body: {response}"))
}

#[test]
fn the_readings_of_a_line_are_listed_with_the_active_one_marked() {
    let directory = takes_directory("takes-get");
    let file = a_line_with_three_readings(&directory);
    let response = dub_route("GET", &format!("/dub/{}/lines/l1/takes", file.id));
    assert!(response.starts_with("HTTP/1.1 200 OK"), "{response}");
    let body: serde_json::Value = serde_json::from_str(body_of(&response)).unwrap();
    assert_eq!(body["active"], "l1.wav");
    assert_eq!(body["line"], "l1");
    let takes = body["takes"].as_array().expect("a list of readings");
    assert_eq!(takes.len(), 3);
    assert_eq!(takes[0]["number"].as_u64(), Some(0));
    assert_eq!(takes[0]["active"].as_bool(), Some(true));
    assert_eq!(takes[0]["bytes"].as_u64(), Some(4));
    assert_eq!(takes[1]["active"].as_bool(), Some(false));
    assert_eq!(takes[1]["bytes"].as_u64(), Some(6));
    assert_eq!(takes[2]["number"].as_u64(), Some(2));
    assert_eq!(takes[2]["bytes"].as_u64(), Some(1));
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn promoting_a_take_changes_what_the_next_mix_reads_and_keeps_the_old_reading() {
    let directory = takes_directory("takes-post");
    let file = a_line_with_three_readings(&directory);
    let response = dub_route("POST", &format!("/dub/{}/lines/l1/take/1", file.id));
    assert!(response.starts_with("HTTP/1.1 200 OK"), "{response}");
    // The mix reads the file the line names, so this is what it plays now.
    assert_eq!(
        std::fs::read(directory.join("l1.wav")).unwrap(),
        b"news!!",
        "the promoted take is the audio the next mix reads"
    );
    let body: serde_json::Value = serde_json::from_str(body_of(&response)).unwrap();
    assert_eq!(body["active"], "l1.wav");
    let takes = body["takes"].as_array().expect("a list of readings");
    assert_eq!(takes[0]["number"].as_u64(), Some(0));
    assert_eq!(takes[0]["active"].as_bool(), Some(true));
    assert_eq!(takes[0]["bytes"].as_u64(), Some(6));
    let kept = takes
        .iter()
        .find(|take| take["bytes"].as_u64() == Some(4))
        .expect("the reading that was replaced is still listed");
    assert_eq!(kept["active"].as_bool(), Some(false));
    assert_eq!(
        std::fs::read(directory.join(kept["name"].as_str().unwrap())).unwrap(),
        b"old!",
        "and it is still on disk"
    );
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn a_take_that_is_not_there_is_refused_and_nothing_moves() {
    let directory = takes_directory("takes-refused");
    let file = a_line_with_three_readings(&directory);
    let response = dub_route("POST", &format!("/dub/{}/lines/l1/take/9", file.id));
    assert!(
        response.starts_with("HTTP/1.1 400 Bad Request"),
        "{response}"
    );
    assert!(body_of(&response).contains("no take 9"), "{response}");
    assert_eq!(std::fs::read(directory.join("l1.wav")).unwrap(), b"old!");
    let active = dub_route("POST", &format!("/dub/{}/lines/l1/take/0", file.id));
    assert!(active.starts_with("HTTP/1.1 400 Bad Request"), "{active}");
    std::fs::remove_dir_all(&directory).ok();
}

fn dub_root_route(extra: &[(&str, &str)], body: &[u8]) -> String {
    let token = "test-token";
    let mut headers = vec![("x-parlo-token".to_string(), token.to_string())];
    headers.extend(
        extra
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string())),
    );
    let mut stream = std::io::Cursor::new(Vec::new());
    let called =
        crate::serve::routes::dub_root::route("POST", "/dub", &mut stream, &headers, token, body);
    let called = called.unwrap_or_else(|| panic!("POST /dub is not routed"));
    called.unwrap_or_else(|error| panic!("POST /dub failed: {error}"));
    String::from_utf8_lossy(&stream.into_inner()).to_string()
}

#[test]
fn a_floor_outside_the_range_is_refused_by_the_dubbing_route() {
    let refused = dub_root_route(&[("x-parlo-duck-floor", "1.5")], b"");
    assert!(refused.starts_with("HTTP/1.1 400 Bad Request"), "{refused}");
    assert!(
        body_of(&refused).contains("between 0 and 1"),
        "the route says why the floor is refused: {refused}"
    );
    let nonsense = dub_root_route(&[("x-parlo-duck-floor", "half")], b"");
    assert!(
        nonsense.starts_with("HTTP/1.1 400 Bad Request"),
        "{nonsense}"
    );
    assert!(body_of(&nonsense).contains("not a number"), "{nonsense}");
    // A floor inside the range is not what stops the request; the missing file
    // is, so the value itself was accepted.
    let accepted = dub_root_route(&[("x-parlo-duck-floor", "0.2")], b"");
    assert!(
        !body_of(&accepted).contains("duck floor"),
        "0.2 is a floor a render accepts: {accepted}"
    );
}
