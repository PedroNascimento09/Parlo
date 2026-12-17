// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;

use super::super::*;
use super::fakes::*;

#[test]
fn only_the_expressive_engine_declares_an_emotion() {
    let expressive: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .filter(|engine| engine.emotion)
        .map(|engine| engine.id)
        .collect();
    assert_eq!(expressive, vec!["zonos3", "chatterbox"]);
    let both = crate::registry::engine("zonos3").expect("zonos3");
    assert!(both.commercial, "the engaged engine is commercial");
}

#[test]
fn an_emotion_outside_the_range_is_refused() {
    let refused = speak_paced("piper", "Ola.", "voice-pt", Some(1.0), Some(2.5))
        .expect_err("the range is checked first");
    assert!(refused.contains("0.0 and 2.0"), "{refused}");
}

#[test]
fn an_emotion_reaches_the_engine_as_a_field_of_the_request() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("emotion");
    let notes = fixture.file("emotion");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[
            ("FAKE_MODE", "ok".to_string()),
            ("FAKE_EMOTION_FILE", notes.display().to_string()),
        ],
    )
    .expect("the fake engine starts");
    let (_, rate) = synth
        .speak_all("Ola.", "a", Some(1.0), Expression::Level(1.2), true, None)
        .expect("the level is sent");
    assert_eq!(rate, 16_000);
    let seen = fs::read_to_string(&notes).expect("the notes");
    assert_eq!(seen.trim(), "1.2", "{seen}");
    synth
        .speak_all(
            "Ola outra vez.",
            "a",
            Some(1.0),
            Expression::None,
            true,
            None,
        )
        .expect("a plain request");
    let seen = fs::read_to_string(&notes).expect("the notes");
    assert_eq!(seen.lines().last(), Some("null"), "{seen}");
    assert!(synth.shutdown().is_ok());
}

#[test]
fn every_engine_says_where_its_pace_comes_from() {
    let native: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .filter(|engine| engine.speed == crate::registry::Speed::Native)
        .map(|engine| engine.id)
        .collect();
    assert_eq!(
        native,
        vec![
            "piper",
            "sherpa",
            "kokoro",
            "zonos3",
            "moss",
            "dots",
            "indextts",
            "ming",
            "confucius",
            "moss-v15",
            "dia",
            "melotts",
            "cosyvoice",
            "espeak-ng",
            "espeak",
            "flite",
            "festival",
            "pico2wave",
            "mimic3",
            "mimic",
            "rhvoice",
            "ekho",
            "balcon",
            "sapi",
            "say",
            "coqui",
            "kokoro-cli",
            "mbrola",
            "omnivoice",
        ]
    );
    let stretched: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .filter(|engine| engine.speed == crate::registry::Speed::Stretched)
        .map(|engine| engine.id)
        .collect();
    assert_eq!(
        stretched,
        vec![
            "pocket",
            "chatterbox",
            "xtts",
            "supertonic",
            "phonon",
            "kitten",
            "gpt-sovits",
            "csm",
            "outetts",
            "voxcpm",
            "qwen3",
            "parlo-v1",
            "fish"
        ]
    );
    assert!(crate::registry::SYNTHESIS
        .iter()
        .all(|engine| engine.speed.accepts()));
}

#[test]
fn a_pace_an_engine_cannot_read_is_refused_by_name() {
    let engine = SynthSpec {
        id: "silent",
        name: "Silent",
        licence: "MIT",
        terms: "",
        commercial: true,
        devices: &["cpu"],
        sidecar: "engines/tts-piper",
        protocol: 1,
        voices: &["voice-pt"],
        window: crate::registry::RefWindow::Best,
        emotion: false,
        design: false,
        speed: crate::registry::Speed::Unsupported,
        tune: None,
        default: false,
    };
    let refused = speed_policy(&engine, 1.4).expect_err("no pace");
    assert!(refused.contains("silent"), "{refused}");
    assert!(refused.contains("kokoro"), "{refused}");
    assert!(refused.contains("chatterbox"), "{refused}");
    assert!(
        speed_policy(&engine, 1.0).is_ok(),
        "the pace of a plain request is always allowed"
    );
    let out_of_range = speed_policy(piper(), 2.5).expect_err("out of range");
    assert!(out_of_range.contains("0.5 and 2.0"), "{out_of_range}");
}

#[test]
fn a_pace_reaches_the_engine_to_two_decimals() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("speed");
    let notes = fixture.file("speed");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[
            ("FAKE_MODE", "ok".to_string()),
            ("FAKE_SPEED_FILE", notes.display().to_string()),
        ],
    )
    .expect("the fake engine starts");
    synth
        .speak_all("Ola.", "a", Some(1.4), Expression::None, true, None)
        .expect("the pace is sent");
    let seen = fs::read_to_string(&notes).expect("the notes");
    let asked: f64 = seen.trim().parse().expect("a number");
    assert!(
        (1.4 * 0.96..=1.4 * 1.04).contains(&asked),
        "the asked pace is kept to two decimals within the rhythm: {seen}"
    );
    synth
        .speak_all(
            "Ola outra vez.",
            "a",
            Some(1.0),
            Expression::None,
            true,
            None,
        )
        .expect("a plain request");
    let seen = fs::read_to_string(&notes).expect("the notes");
    let asked: f64 = seen
        .lines()
        .last()
        .expect("a line")
        .parse()
        .expect("a number");
    assert!((0.96..=1.04).contains(&asked), "{seen}");
    assert!(synth.shutdown().is_ok());
}

#[test]
fn a_stretched_part_gets_shorter_and_says_its_new_rate() {
    let pcm: Vec<u8> = (0..8i16)
        .flat_map(|sample| (sample * 1000).to_le_bytes())
        .collect();
    let (audio, rate) = stretch_pcm(&pcm, 16_000, 1.4);
    assert_eq!(audio.len(), 6 * 2, "eight samples at 1.4 are six");
    assert_eq!(rate, 22_400);
    let (same, rate) = stretch_pcm(&pcm, 16_000, 1.0);
    assert_eq!(same, pcm);
    assert_eq!(rate, 16_000);
    let (longer, rate) = stretch_pcm(&pcm, 16_000, 0.5);
    assert_eq!(longer.len(), 16 * 2, "eight samples at 0.5 are sixteen");
    assert_eq!(rate, 8_000);
}

#[test]
fn a_long_text_at_a_pace_with_a_level_keeps_one_pace_and_one_pause() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("full");
    let speeds = fixture.file("speed");
    let levels = fixture.file("emotion");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[
            ("FAKE_MODE", "ok".to_string()),
            ("FAKE_SPEED_FILE", speeds.display().to_string()),
            ("FAKE_EMOTION_FILE", levels.display().to_string()),
        ],
    )
    .expect("the fake engine starts");
    let text = format!("{}fim.\n", text_of(1_400)).repeat(4);
    let (audio, rate) = synth
        .speak_all(
            &text,
            "a",
            Some(1.0),
            Expression::Level(1.2),
            true,
            Some(1.4),
        )
        .expect("the whole request is spoken");
    assert_eq!(rate, 22_400);
    let expected = parts_of_within(&text, MAX_TEXT);
    assert_eq!(expected.len(), 2);
    let (_, millis) = manner(&expected[1], 1);
    let pause = pause_bytes(22_400, millis);
    assert_eq!(
        audio.len(),
        6 * 2 * 2 + pause,
        "two stretched parts and one pause"
    );
    let speeds = fs::read_to_string(&speeds).expect("the speeds");
    assert_eq!(
        speeds.lines().collect::<Vec<_>>(),
        vec!["1.0", "1.0"],
        "a stretched engine is read at its own pace"
    );
    let levels = fs::read_to_string(&levels).expect("the levels");
    assert_eq!(
        levels.lines().collect::<Vec<_>>(),
        vec!["1.2", "1.2"],
        "every part keeps the level"
    );
    assert!(synth.shutdown().is_ok());
}

#[test]
fn a_request_without_a_pace_sends_none_and_a_rhythm_walks_the_asked_one() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("base");
    let notes = fixture.file("speed");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[
            ("FAKE_MODE", "ok".to_string()),
            ("FAKE_SPEED_FILE", notes.display().to_string()),
        ],
    )
    .expect("the fake engine starts");
    synth
        .speak_all("Ola.", "a", None, Expression::None, true, None)
        .expect("the pace is left to the engine");
    let seen = fs::read_to_string(&notes).expect("the notes");
    assert_eq!(
        seen.trim(),
        "null",
        "a request that names no pace sends none: {seen}"
    );
    synth
        .speak_all(
            "Ola outra vez.",
            "a",
            Some(1.3),
            Expression::None,
            true,
            None,
        )
        .expect("the pace is sent");
    let seen = fs::read_to_string(&notes).expect("the notes");
    let asked: f64 = seen
        .lines()
        .last()
        .expect("a line")
        .parse()
        .expect("a number");
    assert!((1.3 * 0.96..=1.3 * 1.04).contains(&asked), "{seen}");
    synth
        .speak_all(
            "Ola outra vez.",
            "a",
            Some(1.0),
            Expression::None,
            false,
            None,
        )
        .expect("an engine that refuses a non one pace gets it exactly");
    let seen = fs::read_to_string(&notes).expect("the notes");
    assert_eq!(
        seen.lines().last(),
        Some("1.0"),
        "the engine that refuses a non one pace is never asked for one: {seen}"
    );
    assert!(synth.shutdown().is_ok());
}
