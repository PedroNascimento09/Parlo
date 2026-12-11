// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;

use crate::registry;
use std::path::PathBuf;

use super::*;

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("parlo-design-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn words(pairs: &[(&str, &str)]) -> Words {
    let mut words = Words::default();
    for (axis, value) in pairs {
        words.set(axis, value).unwrap();
    }
    words
}

#[test]
fn the_gallery_lists_every_voice_the_tags_can_describe() {
    let all = gallery();
    assert_eq!(all.len(), 1098);
    let mut ids: Vec<&str> = all.iter().map(|voice| voice.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 1098, "every designed voice has its own id");
    assert!(all
        .iter()
        .any(|voice| voice.tags == "female, young adult, high pitch, 四川话"));
    assert!(all
        .iter()
        .filter(|voice| !voice.dialect.is_empty())
        .all(|voice| voice.language == "zh" && !voice.whisper));
    assert!(all
        .iter()
        .any(|voice| voice.tags == "female, middle-aged, low pitch, british accent"));
    assert!(!all
        .iter()
        .any(|voice| voice.age == "child" && voice.pitch == "low pitch"));
    assert!(!all
        .iter()
        .any(|voice| voice.whisper && voice.age == "child"));
    assert!(all
        .iter()
        .filter(|voice| voice.whisper)
        .all(|voice| voice.pitch == "low pitch" || voice.pitch == "moderate pitch"));
}

#[test]
fn the_pace_becomes_a_speed_every_engine_can_honour() {
    assert_eq!(words(&[("pace", "slow")]).speed(), 0.85);
    assert_eq!(words(&[("pace", "brisk")]).speed(), 1.15);
    assert_eq!(Words::default().speed(), 1.0);
}

#[test]
fn a_value_outside_the_words_names_the_ones_it_accepts() {
    let mut words = Words::default();
    let refused = words.set("age", "ancient").unwrap_err();
    assert!(refused.contains("young, adult, older"), "{refused}");
    let refused = words.set("volume", "loud").unwrap_err();
    assert!(
        refused.contains("age, gender, pace, timbre, pitch and whisper, and accent"),
        "{refused}"
    );
}

#[test]
fn a_language_nothing_reads_names_the_languages_that_are_read() {
    let refused = design("Mine", "tlh", &Words::default()).unwrap_err();
    assert!(
        refused.contains("It reads") || refused.contains("it reads"),
        "{refused}"
    );
    assert!(refused.contains("pt"), "{refused}");
}

#[test]
fn a_design_picks_a_real_voice_and_carries_the_words_it_would_send() {
    let preset = design(
        "Warm Ana",
        "pt_PT",
        &words(&[("age", "older"), ("timbre", "warm"), ("accent", "lisbon")]),
    )
    .unwrap();
    assert_eq!(preset.language, "pt-pt");
    assert_eq!(preset.engine, "piper");
    assert!(
        preset.voice == "voice-pt" || preset.voice == "voice-br",
        "{} reads Portuguese",
        preset.voice
    );
    assert_eq!(
        preset.instruction,
        "An older, warm, mid-pitched voice, speaking European Portuguese at a steady pace, with a lisbon accent."
    );
    let note = note_with(&preset, None);
    assert!(note.contains("PARLO_TTS_DESIGN=1"), "{note}");
    assert!(note.contains(&preset.instruction), "{note}");
}

#[test]
fn a_design_engine_is_named_where_it_will_render_the_words() {
    let preset = design("Mine", "pt", &words(&[("pace", "brisk")])).unwrap();
    let engine = registry::engine("voxcpm").expect("VoxCPM2 is in the registry");
    let note = note_with(&preset, Some(engine));
    assert!(note.contains("VoxCPM2"), "{note}");
    assert!(note.contains("commercial use ok"), "{note}");
    assert!(note.contains("fairly quickly"), "{note}");
}

#[test]
fn a_preset_can_carry_words_of_its_own() {
    let mut preset = design("Mine", "pt", &Words::default()).unwrap();
    set_instruction(
        &mut preset,
        "  a tired radio host, close to the microphone  ",
    )
    .unwrap();
    assert_eq!(
        preset.instruction,
        "a tired radio host, close to the microphone"
    );
    assert!(set_instruction(&mut preset, "   ").is_err());
    let too_long = "a".repeat(MAX_INSTRUCTION + 1);
    let refused = set_instruction(&mut preset, &too_long).unwrap_err();
    assert!(refused.contains("600"), "{refused}");
    assert_eq!(
        preset.instruction,
        "a tired radio host, close to the microphone"
    );
}

#[test]
fn a_preset_written_before_the_engines_gains_the_sentence_when_read() {
    let root = scratch("upgrade");
    fs::write(
        path(&root),
        r#"[{"name":"Old","language":"pt","engine":"piper","voice":"voice-pt","speed":0.85,"words":{"age":"young","gender":"low","pace":"brisk","timbre":"bright","accent":"porto"}}]"#,
    )
    .unwrap();
    let preset = load(&root).unwrap().remove(0);
    assert_eq!(
        preset.instruction,
        "A young, bright, low-pitched voice, speaking European Portuguese fairly quickly, with a porto accent."
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_render_without_a_design_engine_names_the_switch_and_writes_nothing() {
    let preset = design("Mine", "pt", &Words::default()).unwrap();
    let out = scratch("render").join("design.wav");
    let refused = render_with(&preset, "Bom dia.", &out, None).unwrap_err();
    assert!(refused.contains("PARLO_TTS_DESIGN=1"), "{refused}");
    assert!(
        refused.contains("voxcpm") && refused.contains("cosyvoice"),
        "{refused}"
    );
    assert!(!out.is_file(), "a refused render leaves no wave");
    fs::remove_dir_all(out.parent().unwrap()).unwrap();
}

#[test]
fn a_preset_is_saved_listed_and_removed() {
    let root = scratch("keep");
    let preset = design("Warm Ana", "pt", &Words::default()).unwrap();
    keep(&root, &preset).unwrap();
    assert_eq!(load(&root).unwrap(), vec![preset.clone()]);
    remove(&root, "warm ana").unwrap();
    assert!(load(&root).unwrap().is_empty());
    assert!(remove(&root, "warm ana").is_err());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_same_name_twice_is_refused_whatever_its_case() {
    let root = scratch("duplicate");
    let preset = design("Warm Ana", "pt", &Words::default()).unwrap();
    keep(&root, &preset).unwrap();
    let refused = keep(&root, &preset).unwrap_err();
    assert!(refused.contains("already a preset"), "{refused}");
    let mut other = preset.clone();
    other.name = "warm ana".to_string();
    assert!(keep(&root, &other).is_err());
    assert_eq!(load(&root).unwrap().len(), 1);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_corrupt_file_is_named_instead_of_overwritten() {
    let root = scratch("corrupt");
    fs::write(path(&root), b"not json").unwrap();
    let refused = load(&root).unwrap_err();
    assert!(refused.contains("not a readable preset file"), "{refused}");
    assert!(keep(&root, &design("Mine", "pt", &Words::default()).unwrap()).is_err());
    assert_eq!(fs::read_to_string(path(&root)).unwrap(), "not json");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn no_file_yet_is_no_preset_yet() {
    let root = scratch("empty");
    assert!(load(&root).unwrap().is_empty());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_listed_voice_reads_from_its_tags_and_falls_back_without_its_engine() {
    let listed = all().first().expect("a listed voice");
    match spoken(&listed.id, true) {
        Spoken::Designed(tags) => assert_eq!(tags, listed.tags),
        _ => panic!("a listed voice reads from the tags it was built from"),
    }
    assert!(
        matches!(spoken(&listed.id, false), Spoken::Retired),
        "a listed voice with no engine behind it falls back"
    );
    assert!(matches!(spoken("voice-pt", true), Spoken::Voice));
    assert!(matches!(
        spoken("voice-kokoro-af-heart", false),
        Spoken::Voice
    ));
}
