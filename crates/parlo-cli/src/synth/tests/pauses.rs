// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;

use super::super::*;
use super::fakes::*;

#[test]
fn a_pause_is_bounded_deterministic_and_never_repeats() {
    let parts = [
        "Hoje foi um dia longo.",
        "O comboio das oito atrasou-se outra vez.",
        "Adeus.",
        "Ligamos depois de jantarmos, quando o miúdo estiver a dormir.",
    ];
    let mut spans = Vec::new();
    for (position, part) in parts.iter().enumerate() {
        let (pace, millis) = manner(part, position);
        assert_eq!((pace, millis), manner(part, position));
        assert!((0.96..=1.04).contains(&pace), "{pace}");
        assert!((160..=290).contains(&millis), "{millis}");
        let span = pause_bytes(24_000, millis);
        assert!(span > 0);
        spans.push(span);
    }
    assert_ne!(spans[0], spans[1]);
    assert_ne!(spans[1], spans[3]);
}

#[test]
fn the_punctuation_ends_the_pause_and_not_the_other_way_round() {
    assert!(pause_for("Vens?") > pause_for("Vens!"));
    assert!(pause_for("Vens!") > pause_for("Vens."));
    assert!(pause_for("Vens.") > pause_for("Vens:"));
    assert!(pause_for("Vens:") > pause_for("Vens,"));
    assert!(pause_for("Vens,") > pause_for("e depois vens"));
}

#[test]
fn a_part_cut_mid_sentence_is_not_read_as_the_end_of_one() {
    let continues = pause_for("e o comboio das oito atrasou-se outra vez");
    let ends = pause_for("e o comboio das oito atrasou-se outra vez.");
    assert!(continues < ends, "{continues} against {ends}");
}

#[test]
fn a_cut_never_falls_after_an_abbreviation() {
    let text = "O Sr. Silva chegou cedo de manhã. ".repeat(250);
    assert!(text.chars().count() > MAX_TEXT);
    let parts = parts_of_within(&text, MAX_TEXT);
    assert!(parts.len() > 1);
    assert!(parts.iter().all(|part| part != "O Sr."), "{parts:?}");
    assert!(!parts[0].ends_with("Sr."), "{parts:?}");
}

#[test]
fn a_cut_never_splits_a_letter() {
    let text = "ãéíóúç ".repeat(1_200);
    let parts = parts_of_within(&text, MAX_TEXT);
    assert!(parts.len() >= 3);
    for part in &parts {
        assert!(part.chars().count() <= MAX_TEXT);
        assert!(part.is_char_boundary(0) && part.is_char_boundary(part.len()));
        assert!(!part.contains('\u{fffd}'), "a letter was torn in half");
    }
}

#[test]
fn the_parts_of_one_request_are_joined_with_a_pause() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("parts");
    let notes = fixture.file("text");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[
            ("FAKE_MODE", "ok".to_string()),
            ("FAKE_TEXT_FILE", notes.display().to_string()),
        ],
    )
    .expect("the fake engine starts");
    let text = format!("{}fim.\n", text_of(1_400)).repeat(4);
    let (audio, rate) = synth
        .speak_all(&text, "a", Some(1.0), Expression::None, true, None)
        .expect("the text is spoken");
    assert_eq!(rate, 16_000);
    let expected = parts_of_within(&text, MAX_TEXT);
    assert_eq!(expected.len(), 2);
    let (_, pause) = manner(&expected[1], 1);
    assert_eq!(audio.len(), 16 * 2 + pause_bytes(16_000, pause));
    let asked = fs::read_to_string(&notes).expect("the notes");
    assert_eq!(asked.lines().count(), 2, "{asked}");
    assert!(asked
        .lines()
        .all(|line| line.chars().count() <= MAX_TEXT + 2));
    assert!(synth.shutdown().is_ok());
}

#[test]
fn a_rate_that_changes_between_parts_is_refused() {
    if !python_available() {
        return;
    }
    let fixture = Fixture::new("flip");
    let mut synth = Synth::start_with(
        &fixture.script(),
        &fixture.voices(),
        &[("FAKE_MODE", "flip".to_string())],
    )
    .expect("the fake engine starts");
    let text = format!("{}fim.\n", text_of(1_400)).repeat(4);
    let refused = synth
        .speak_all(&text, "a", Some(1.0), Expression::None, true, None)
        .expect_err("a rate that changes is refused");
    assert!(refused.contains("16000"), "{refused}");
    assert!(refused.contains("22050"), "{refused}");
    assert!(synth.shutdown().is_ok());
}
