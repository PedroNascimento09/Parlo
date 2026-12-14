// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;

use super::super::*;
use super::fakes::*;

#[test]
fn a_designed_read_sends_the_words_and_names_no_voice() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("design");
    let designs = fixture.file("design");
    let names = fixture.file("voice");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[
            ("FAKE_MODE", "ok".to_string()),
            ("FAKE_DESIGN", "1".to_string()),
            ("FAKE_DESIGN_FILE", designs.display().to_string()),
            ("FAKE_VOICE_FILE", names.display().to_string()),
        ],
    )
    .expect("the fake engine starts");
    let (audio, rate) = synth
        .speak_designed_in("Bom dia.", "a warm storyteller", None, None, None, None)
        .expect("the words are spoken");
    assert_eq!(rate, 16_000);
    assert!(!audio.is_empty());
    assert_eq!(
        fs::read_to_string(&designs).expect("the notes").trim(),
        "\"a warm storyteller\""
    );
    assert_eq!(
        fs::read_to_string(&names).expect("the notes").trim(),
        "null",
        "a designed request carries no voice id"
    );
    assert!(synth.shutdown().is_ok());
}

#[test]
fn a_designed_read_carries_the_step_count_it_was_asked_for() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("design-steps");
    let steps = fixture.file("steps");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[
            ("FAKE_MODE", "ok".to_string()),
            ("FAKE_DESIGN", "1".to_string()),
            ("FAKE_STEPS_FILE", steps.display().to_string()),
        ],
    )
    .expect("the fake engine starts");
    synth
        .speak_designed_in(
            "Good morning.",
            "a warm storyteller",
            None,
            None,
            None,
            Some(8),
        )
        .expect("the words are spoken");
    assert_eq!(
        fs::read_to_string(&steps).expect("the notes").trim(),
        "8",
        "the step count reaches the engine"
    );
    assert!(synth.shutdown().is_ok());
}

#[test]
fn a_speak_refuses_an_engine_that_designs_nothing() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("undesigned");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[("FAKE_MODE", "ok".to_string())],
    )
    .expect("the fake engine starts");
    let refused = synth
        .speak_designed_with_id_in(1, "Bom dia.", "a warm storyteller", None, None, None)
        .expect_err("the engine has no design capability");
    assert!(refused.contains("builds no voice from words"), "{refused}");
    assert!(synth.shutdown().is_ok());
}
