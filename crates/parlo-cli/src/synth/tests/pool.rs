// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;

use super::super::*;
use super::fakes::*;

#[test]

fn a_streamed_reading_hands_over_one_part_at_a_time() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("stream");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[("FAKE_MODE", "ok".to_string())],
    )
    .expect("the fake engine starts");
    let text = format!("{}fim.\n", text_of(1_400)).repeat(4);
    let mut parts = 0;
    let mut bytes = 0;
    let mut first = 0_usize;
    let rate = synth
        .speak_each(
            &text,
            "a",
            Some(1.0),
            Expression::None,
            true,
            None,
            &mut |pcm, part_rate| {
                assert!(!pcm.is_empty(), "a part carries audio");
                assert_eq!(part_rate, 16_000, "every part reports one rate");
                parts += 1;
                bytes += pcm.len();
                if parts == 1 {
                    first = pcm.len();
                }
                Ok(())
            },
        )
        .expect("a long text streams");
    assert_eq!(parts, 3, "the first sentence, then the rest in two blocks");
    assert!(
        first > 0 && first < bytes / 2,
        "the first part is the short one"
    );
    assert!(bytes > 0);
    assert_eq!(rate, 16_000);
    assert!(synth.shutdown().is_ok());
}

#[test]
fn a_sentence_that_comes_back_clears_the_ladder() {
    let mut backoff = Backoff::default();
    backoff.record();
    backoff.record();
    assert_eq!(backoff.attempt(), 3);
    assert_eq!(backoff.wait(), Some(Duration::from_millis(500)));
    backoff.reset();
    assert_eq!(backoff.attempt(), 1);
    assert_eq!(backoff.wait(), Some(Duration::ZERO));
}

#[test]
fn the_ladder_never_waits_longer_than_the_cap() {
    for failed in 0..40 {
        assert!(delay(failed) <= LAST_WAIT, "{failed} waits too long");
    }
    assert_eq!(delay(1), FIRST_WAIT);
    assert_eq!(delay(2), FIRST_WAIT * 2);
}

#[test]
fn two_requests_share_one_engine_process() {
    if !python_available() {
        eprintln!("python is not on PATH, skipping the engine lifecycle test");
        return;
    }
    let fixture = Fixture::new("reuse");
    fs::create_dir_all(fixture.voices()).unwrap();
    let pid_file = fixture.file("pids");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[("FAKE_MODE", "ok".to_string())]
            .into_iter()
            .chain(extra(&[("FAKE_PID_FILE", &pid_file)]))
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let hello = synth.hello();
    assert_eq!(hello.protocol, PROTOCOL);
    assert_eq!(hello.voices.len(), 2);
    assert_eq!(hello.voices[0].id, "a");
    let (first, rate) = synth.speak("one", "a", 1.0).unwrap();
    let (second, _) = synth.speak("two", "b", 1.0).unwrap();
    assert_eq!(first.len(), 16);
    assert_eq!(second.len(), 16);
    assert_eq!(rate, 16_000);
    let pids = fs::read_to_string(&pid_file).unwrap();
    let lines: Vec<&str> = pids.lines().collect();
    assert_eq!(lines.len(), 2, "{pids}");
    assert_eq!(lines[0], lines[1], "{pids}");
    assert!(synth.shutdown().is_ok());
}

#[test]
fn a_missing_voice_model_is_a_readable_error() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("empty");
    let voices = fixture.voices();
    fs::create_dir_all(&voices).unwrap();
    let engine = piper();
    let mut synth = Synth::start_with(
        &script_for(engine),
        &voices,
        &[("PARLO_TTS_MODELS", models_with(engine, None))],
    )
    .unwrap();
    assert!(synth.hello().voices.is_empty());
    let detail = synth.hello().detail.clone().unwrap_or_default();
    assert!(detail.contains("no voice model is installed"), "{detail}");
    let error = synth.speak("hello", "voice-pt", 1.0).unwrap_err();
    assert!(error.contains("no voice named"), "{error}");
    assert!(error.contains("installed voices: none"), "{error}");
    assert!(synth.shutdown().is_ok());
}

#[test]
fn an_unknown_voice_names_the_installed_ones() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("unknown");
    fs::create_dir_all(fixture.voices()).unwrap();
    let synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[("FAKE_MODE", "ok".to_string())],
    )
    .unwrap();
    let error = synth.speak("hello", "zzz", 1.0).unwrap_err();
    assert!(error.contains("no voice named zzz"), "{error}");
    assert!(error.contains("a, b"), "{error}");
}

#[test]
fn cancel_ends_a_request_and_keeps_the_engine() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("cancel");
    fs::create_dir_all(fixture.voices()).unwrap();
    let started = fixture.file("started");
    let synth = Arc::new(
        Synth::start_with(
            &fixture.script(),
            &fixture.voices(),
            &[("FAKE_MODE", "slow".to_string())]
                .into_iter()
                .chain(extra(&[("FAKE_STARTED_FILE", &started)]))
                .collect::<Vec<_>>(),
        )
        .unwrap(),
    );
    let id = synth.next_request_id();
    let speaker = {
        let synth = Arc::clone(&synth);
        thread::spawn(move || synth.speak_with_id(id, "slow line", "a", Some(1.0), None))
    };
    wait_for(&started, &id.to_string());
    synth.cancel(id).unwrap();
    let outcome = speaker.join().unwrap();
    assert!(outcome.unwrap_err().contains("cancelled"));
    let (audio, _) = synth.speak("quick", "a", 1.0).unwrap();
    assert_eq!(audio.len(), 16);
}

#[test]
fn a_dead_engine_reports_instead_of_hanging() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("die");
    fs::create_dir_all(fixture.voices()).unwrap();
    let synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[("FAKE_MODE", "die".to_string())],
    )
    .unwrap();
    let started = Instant::now();
    let error = synth.speak("hello", "a", 1.0).unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(error.contains("exited before answering"), "{error}");
    assert!(synth.is_dead());
}

#[test]
fn malformed_answers_are_reported() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("garbage");
    fs::create_dir_all(fixture.voices()).unwrap();
    let synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[("FAKE_MODE", "garbage".to_string())],
    )
    .unwrap();
    let error = synth.speak("hello", "a", 1.0).unwrap_err();
    assert!(error.contains("invalid answer"), "{error}");
    assert!(synth.is_dead());
}

#[test]
fn bye_closes_the_process_and_leaves_no_orphan() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("bye");
    fs::create_dir_all(fixture.voices()).unwrap();
    let bye = fixture.file("bye");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &extra(&[("FAKE_BYE_FILE", &bye)]),
    )
    .unwrap();
    synth.speak("hello", "a", 1.0).unwrap();
    assert!(synth.shutdown().is_ok());
    assert!(!synth.running());
    assert_eq!(fs::read_to_string(&bye).unwrap().trim(), "bye");
}

#[test]
fn a_kokoro_preset_declares_its_speaker_and_its_language() {
    let engine = crate::registry::engine("kokoro").expect("the kokoro engine");
    let declared: Vec<Value> =
        serde_json::from_str(&models_with(engine, None)).expect("a list of voices");
    let dora = declared
        .iter()
        .find(|row| row["id"] == "voice-kokoro-pf-dora")
        .expect("the Portuguese speaker is declared");
    assert_eq!(dora["speaker"], "pf_dora");
    assert_eq!(dora["languages"], json!(["pt"]));
    assert_eq!(dora["file"], "kokoro-v1.0.onnx");
    let heart = declared
        .iter()
        .find(|row| row["id"] == "voice-kokoro-af-heart")
        .expect("the English speaker is declared");
    assert_eq!(heart["speaker"], "af_heart");
    assert_eq!(heart["languages"], json!(["en"]));
}

#[test]
fn the_kokoro_presets_weigh_nothing_on_top_of_their_file() {
    let engine = crate::registry::engine("kokoro").expect("the kokoro engine");
    let weight: u64 = engine
        .voices
        .iter()
        .filter_map(|id| crate::registry::model(id))
        .map(|spec| spec.bytes)
        .sum();
    assert_eq!(weight, 353_746_785);
}

#[test]
fn a_voice_set_that_changed_asks_for_a_new_process() {
    assert!(!needs_restart(None, "voice-pt"));
    assert!(!needs_restart(Some("voice-pt"), "voice-pt"));
    assert!(needs_restart(Some("voice-pt"), "clone-ana"));
    assert!(needs_restart(
        Some("voice-pt,clone-ana"),
        "voice-pt,clone-ana,clone-bruno"
    ));
}

fn resident(id: &'static str, bytes: u64, seconds: u64, now: Instant) -> Resident {
    Resident {
        id,
        bytes,
        used: now - Duration::from_secs(seconds),
    }
}

#[test]
fn an_engine_over_the_budget_releases_the_one_used_longest_ago() {
    let now = Instant::now();
    let residents = [
        resident("piper", 300, 120, now),
        resident("sherpa", 400, 30, now),
    ];
    assert_eq!(reclaim_plan(&residents, 500, 1000, now), vec!["piper"]);
    assert_eq!(reclaim_plan(&residents, 200, 1000, now), Vec::<&str>::new());
}

#[test]
fn the_budget_releases_as_many_engines_as_it_needs() {
    let now = Instant::now();
    let residents = [
        resident("piper", 400, 90, now),
        resident("sherpa", 400, 60, now),
        resident("kokoro", 400, 30, now),
    ];
    assert_eq!(
        reclaim_plan(&residents, 400, 1000, now),
        vec!["piper", "sherpa"]
    );
}

#[test]
fn an_engine_idle_for_half_an_hour_is_released_even_with_room() {
    let now = Instant::now();
    let residents = [
        resident("piper", 100, 31 * 60, now),
        resident("sherpa", 100, 60, now),
    ];
    assert_eq!(reclaim_plan(&residents, 100, 1_000_000, now), vec!["piper"]);
}

#[test]
fn a_machine_that_reports_no_memory_keeps_engines_resident() {
    let now = Instant::now();
    let residents = [
        resident("piper", 100, 60, now),
        resident("sherpa", 100, 30, now),
    ];
    assert_eq!(reclaim_plan(&residents, 100, 0, now), Vec::<&str>::new());
}

#[test]
fn an_incoming_engine_that_fits_releases_nothing() {
    let now = Instant::now();
    let residents = [resident("piper", 100, 60, now)];
    assert_eq!(reclaim_plan(&residents, 100, 200, now), Vec::<&str>::new());
    assert_eq!(reclaim_plan(&residents, 150, 200, now), vec!["piper"]);
}
