// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

fn draft() -> Draft {
    Draft {
        title: "A story".to_string(),
        author: None,
        year: None,
        series: None,
        comment: None,
        language: "pt".to_string(),
        rules: Vec::new(),
        characters: vec![
            Character {
                id: String::new(),
                name: "Ana".to_string(),
                engine: "piper".to_string(),
                voice: VOICES[0].to_string(),
            },
            Character {
                id: String::new(),
                name: "Beto".to_string(),
                engine: "piper".to_string(),
                voice: VOICES[1].to_string(),
            },
            Character {
                id: String::new(),
                name: "Carla".to_string(),
                engine: "piper".to_string(),
                voice: VOICES[2].to_string(),
            },
        ],
        chapters: vec![Chapter {
            id: String::new(),
            title: "One".to_string(),
            lines: vec![
                StoryLine {
                    id: String::new(),
                    speaker: "c1".to_string(),
                    voice: None,
                    text: "Olá.".to_string(),
                    pace: 1.0,
                    state: String::new(),
                    out: None,
                    seconds: 0.0,
                    start: 0.0,
                    end: 0.0,
                    error: None,
                    takes: Vec::new(),
                },
                StoryLine {
                    id: String::new(),
                    speaker: "c2".to_string(),
                    voice: None,
                    text: "Olá.".to_string(),
                    pace: 1.0,
                    state: String::new(),
                    out: None,
                    seconds: 0.0,
                    start: 0.0,
                    end: 0.0,
                    error: None,
                    takes: Vec::new(),
                },
            ],
        }],
    }
}

#[test]
fn chapters_move_without_losing_one() {
    let mut story = normalize(draft()).unwrap();
    let mut extra = story.chapters[0].clone();
    extra.title = "Two".to_string();
    story.chapters.push(extra);
    let first = story.chapters[0].title.clone();
    let second = story.chapters[1].title.clone();
    reorder_chapters_in(&mut story, &[1, 0]).unwrap();
    assert_eq!(story.chapters[0].title, second);
    assert_eq!(story.chapters[1].title, first);
    assert!(reorder_chapters_in(&mut story, &[0]).is_err());
    assert!(reorder_chapters_in(&mut story, &[0, 0]).is_err());
}

#[test]
fn choosing_a_take_keeps_the_one_it_replaces() {
    let mut story = normalize(draft()).unwrap();
    let line = &mut story.chapters[0].lines[0];
    line.out = Some("new.wav".to_string());
    line.seconds = 2.0;
    line.takes.push(Take {
        file: "old.wav".to_string(),
        seconds: 1.0,
        start: 0.0,
        end: 1.0,
    });
    pick_take_in(&mut story, "l1", 0).unwrap();
    let line = &story.chapters[0].lines[0];
    assert_eq!(line.out.as_deref(), Some("old.wav"));
    assert_eq!(line.seconds, 1.0);
    assert_eq!(line.takes.len(), 1);
    assert_eq!(line.takes[0].file, "new.wav");
    let dropped = drop_take_in(&mut story, "l1", 0).unwrap();
    assert_eq!(dropped.file, "new.wav");
    assert!(story.chapters[0].lines[0].takes.is_empty());
}

#[test]
fn cast_ids_and_speakers_are_resolved() {
    let story = normalize(draft()).unwrap();
    assert_eq!(story.characters[0].id, "c1");
    assert_eq!(story.chapters[0].lines[1].speaker, "c2");
    assert_eq!(story.chapters[0].lines[1].id, "l2");
}

#[test]
fn an_unknown_speaker_is_rejected() {
    let mut request = draft();
    request.chapters[0].lines[0].speaker = "c9".to_string();
    assert!(normalize(request).is_err());
}

#[test]
fn a_line_can_name_the_voice_that_reads_it() {
    let mut request = draft();
    request.chapters[0].lines[0].voice = Some(VOICES[1].to_string());
    let story = normalize(request).unwrap();
    let own = crate::voice::resolve("piper", VOICES[1]).unwrap();
    let speaker = crate::voice::resolve("piper", VOICES[0]).unwrap();
    assert_eq!(
        story.chapters[0].lines[0].voice.as_deref(),
        Some(crate::voice::stem(own.model))
    );
    assert_ne!(
        story.chapters[0].lines[0].voice.as_deref(),
        Some(crate::voice::stem(speaker.model))
    );
    assert_eq!(story.chapters[0].lines[1].voice, None);
}

#[test]
fn a_line_voice_its_engine_lacks_is_refused_naming_both() {
    let mut request = draft();
    request.chapters[0].lines[0].voice = Some("pt_BR-cadu-medium".to_string());
    let refused = normalize(request).unwrap_err();
    assert!(refused.contains("piper"), "{refused}");
    assert!(refused.contains("pt_BR-cadu-medium"), "{refused}");
    assert!(refused.contains("line"), "{refused}");
}

#[test]
fn a_repeated_line_id_is_rejected() {
    let mut request = draft();
    request.chapters[0].lines[1].id = "l1".to_string();
    assert!(normalize(request).is_err());
}

#[test]
fn a_voice_no_engine_declares_is_refused_with_the_engine_name() {
    let mut request = draft();
    request.characters[0].voice = "pt_BR-cadu-medium".to_string();
    let refused = normalize(request).unwrap_err();
    assert!(refused.contains("piper"), "{refused}");
    assert!(refused.contains("pt_BR-cadu-medium"), "{refused}");
}

#[test]
fn a_voice_outside_the_cast_list_is_rejected() {
    let mut request = draft();
    request.characters[0].voice = "missing".to_string();
    assert!(normalize(request).is_err());
}

#[test]
fn a_character_on_an_unknown_engine_is_refused_with_both_names() {
    let mut request = draft();
    request.characters[1].engine = "sherpa".to_string();
    request.characters[1].voice = "voice-pt".to_string();
    let refused = normalize(request).unwrap_err();
    assert!(refused.contains("sherpa"), "{refused}");
    assert!(refused.contains("Beto"), "{refused}");
}

#[test]
fn the_audiobook_packages_only_a_cast_the_engine_can_speak() {
    let characters = vec![Character {
        id: "c1".to_string(),
        name: "Ana".to_string(),
        engine: "piper".to_string(),
        voice: "pt_BR-cadu-medium".to_string(),
    }];
    let refused = cast(&characters).unwrap_err();
    assert!(refused.contains("piper"), "{refused}");
    assert!(refused.contains("pt_BR-cadu-medium"), "{refused}");
    assert!(refused.contains("Ana"), "{refused}");
}

#[test]
fn a_voice_is_stored_under_the_engine_that_speaks_it() {
    let mut request = draft();
    request.characters[0].engine.clear();
    request.characters[0].voice = "voice-pt".to_string();
    let story = normalize(request).unwrap();
    assert_eq!(story.characters[0].engine, "piper");
    assert_eq!(story.characters[0].voice, "pt_PT-tugão-medium");
}
#[test]
fn a_name_before_a_colon_becomes_the_speaker_of_that_paragraph() {
    let chapters = parse("ANA: Bom dia.\nAinda a mesma fala.\n\nEla saiu.\n");
    let lines = &chapters[0].lines;
    assert_eq!(lines[0].speaker, "Ana");
    assert_eq!(lines[0].text, "Bom dia. Ainda a mesma fala.");
    assert_eq!(lines[1].speaker, "narrator");
    assert_eq!(lines[1].text, "Ela saiu.");
}

#[test]
fn a_bold_name_is_a_speaker_and_a_sentence_is_not() {
    let chapters = parse("**Beto:** Já vou.\n\nNote: this is prose.\n\nela disse: nada\n");
    let lines = &chapters[0].lines;
    assert_eq!(lines[0].speaker, "Beto");
    assert_eq!(lines[0].text, "Já vou.");
    assert_eq!(lines[1].speaker, "narrator");
    assert_eq!(lines[1].text, "Note: this is prose.");
    assert_eq!(lines[2].speaker, "narrator");
    assert_eq!(lines[2].text, "ela disse: nada");
}

#[test]
fn an_imported_cast_gets_a_character_and_a_voice_each() {
    let mut chapters = parse("ANA: a\n\nBETO: b\n\nc\n");
    let characters = assign(&mut chapters, "pt").expect("a cast");
    let names: Vec<&str> = characters
        .iter()
        .map(|character| character.name.as_str())
        .collect();
    assert_eq!(names, ["Narrator", "Ana", "Beto"]);
    assert_eq!(characters[0].id, "narrator");
    assert_eq!(chapters[0].lines[0].speaker, "c1");
    assert_eq!(chapters[0].lines[1].speaker, "c2");
    assert_eq!(chapters[0].lines[2].speaker, "narrator");
    // Portuguese has two voices here, so the second speaker reuses one but
    // still keeps a character of its own.
    assert_ne!(characters[0].voice, characters[1].voice);
}

#[test]
fn a_manuscript_is_shown_before_it_becomes_a_book() {
    let story = preview(
        None,
        Some("1. Um\n\nTexto.\n\nANA: Olá.\n"),
        Some("Teste"),
        None,
        "pt",
    )
    .unwrap();
    assert_eq!(story.title, "Teste");
    assert_eq!(story.chapters.len(), 1);
    assert_eq!(story.chapters[0].title, "1. Um");
    assert_eq!(story.characters.len(), 2);
    assert_eq!(story.characters[1].name, "Ana");
    assert!(preview(None, None, None, None, "pt").is_err());
    assert!(preview(None, Some("   "), None, None, "pt").is_err());
}

#[test]
fn a_saved_book_keeps_the_audio_of_the_lines_it_did_not_touch() {
    let mut before = normalize(draft()).unwrap();
    before.state = DONE.to_string();
    before.batch = Some("b1".to_string());
    for line in &mut before.chapters[0].lines {
        line.out = Some(format!("{}.wav", line.id));
        line.state = DONE.to_string();
    }
    let mut after = normalize(draft()).unwrap();
    carry_over(&before, &mut after);
    assert_eq!(after.state, DONE);
    assert_eq!(after.batch.as_deref(), Some("b1"));
    assert_eq!(after.rendered, 2);
    assert_eq!(after.chapters[0].lines[1].out.as_deref(), Some("l2.wav"));
}

#[test]
fn a_line_edited_after_a_render_keeps_the_rest_of_the_book() {
    let mut before = normalize(draft()).unwrap();
    before.state = DONE.to_string();
    before.batch = Some("b1".to_string());
    for line in &mut before.chapters[0].lines {
        line.out = Some(format!("{}.wav", line.id));
        line.state = DONE.to_string();
    }
    let mut request = draft();
    request.chapters[0].lines[0].text = "Bom dia.".to_string();
    let mut after = normalize(request).unwrap();
    carry_over(&before, &mut after);
    assert_eq!(after.state, DRAFT);
    assert_eq!(after.batch, None);
    assert_eq!(after.chapters[0].lines[0].out, None);
    assert_eq!(after.chapters[0].lines[1].out.as_deref(), Some("l2.wav"));
    assert_eq!(after.rendered, 1);
}

#[test]
fn a_new_pronunciation_rule_reads_the_book_again() {
    let mut before = normalize(draft()).unwrap();
    before.chapters[0].lines[0].out = Some("l1.wav".to_string());
    let mut request = draft();
    request.rules = vec![Rule {
        written: "Olá".to_string(),
        spoken: "Ola".to_string(),
    }];
    let mut after = normalize(request).unwrap();
    carry_over(&before, &mut after);
    assert_eq!(after.chapters[0].lines[0].out, None);
}

#[test]
fn the_numbered_chapters_of_a_book_are_found() {
    let chapters = parse(
        "1. Introdução\n\nUm parágrafo.\n\n2.1 Modelo de Dados\n\nOutro.\n\n10) Conclusão\n\nFim.\n\n2026 Foi um ano inteiro.\n",
    );
    let titles: Vec<&str> = chapters
        .iter()
        .map(|chapter| chapter.title.as_str())
        .collect();
    assert_eq!(
        titles,
        ["1. Introdução", "2.1 Modelo de Dados", "10) Conclusão"]
    );
}

#[test]
fn a_paragraph_longer_than_a_line_is_read_in_parts() {
    let long = "Uma frase curta com palavras. ".repeat(80);
    let mut request = draft();
    request.chapters[0].lines.truncate(1);
    request.chapters[0].lines[0].text = long.trim().to_string();
    let story = normalize(request).unwrap();
    assert!(story.chapters[0].lines.len() > 1);
    assert!(story.chapters[0]
        .lines
        .iter()
        .all(|line| line.text.chars().count() <= MAX_TEXT));
    let joined: Vec<&str> = story.chapters[0]
        .lines
        .iter()
        .map(|line| line.text.as_str())
        .collect();
    assert_eq!(joined.join(" "), long.trim());
}

#[test]
fn a_pronunciation_rule_changes_only_what_the_engine_reads() {
    let mut request = draft();
    request.rules = vec![
        Rule {
            written: " SELECT ".to_string(),
            spoken: "select".to_string(),
        },
        Rule {
            written: "select".to_string(),
            spoken: "sequel".to_string(),
        },
        Rule {
            written: "idCivil".to_string(),
            spoken: " ".to_string(),
        },
    ];
    let mut story = normalize(request).unwrap();
    assert_eq!(story.rules.len(), 1);
    story.chapters[0].lines[0].text = "SELECT the row, selection.".to_string();
    assert_eq!(
        speakable(&story.rules, &story.chapters[0].lines[0].text),
        "select the row, selection."
    );
    assert_eq!(
        story.chapters[0].lines[0].text,
        "SELECT the row, selection."
    );
}
