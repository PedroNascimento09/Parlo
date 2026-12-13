use super::*;

#[test]
fn text_without_tags_is_one_segment() {
    let segments = parse("Bom dia.", None, None);
    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0].text, "Bom dia.");
    assert_eq!(segments[0].speed, None);
    assert_eq!(segments[0].emotion, None);
    assert_eq!(segments[0].pause_ms, 0);
}

#[test]
fn a_tag_changes_the_following_words_and_is_not_spoken() {
    let segments = parse("[whispering] Bom dia. [calm] Boa tarde.", None, None);
    assert_eq!(segments.len(), 2);
    assert!(!segments[0].text.contains("whispering"));
    let speed = segments[0].speed.unwrap();
    assert!((0.79..=0.81).contains(&speed), "{speed}");
    assert_eq!(segments[0].emotion, Some(0.5));
    assert_eq!(segments[1].text, "Boa tarde.");
    assert_eq!(segments[1].emotion, Some(0.45));
}

#[test]
fn a_blank_line_becomes_a_paragraph_pause() {
    let segments = parse("Um.\n\nDois.\r\n\r\nTrês.", None, None);
    assert_eq!(segments.len(), 5);
    assert_eq!(segments[1].pause_ms, 600);
    assert_eq!(segments[2].text, "Dois.");
    assert_eq!(segments[3].pause_ms, 600);
    assert_eq!(segments[4].text, "Três.");
    let one = parse("Um. Dois.\nTrês.", None, None);
    assert_eq!(one.len(), 1, "a single line break is not a paragraph");
}

#[test]
fn the_paragraph_gap_is_what_the_request_asks_for() {
    let none = parse_with("Um.\n\nDois.", None, None, 0);
    assert_eq!(none.len(), 2, "no gap, no silence");
    let long = parse_with("Um.\n\nDois.", None, None, 1_200);
    assert_eq!(long.len(), 3);
    assert_eq!(long[1].pause_ms, 1_200);
    let capped = parse_with("Um.\n\nDois.", None, None, 60_000);
    assert_eq!(capped[1].pause_ms, MAX_PARAGRAPH_GAP_MS);
}

#[test]
fn a_paragraph_before_a_tag_keeps_its_own_silence() {
    let segments = parse("Um.\n\n[sad] Dois.", None, None);
    assert_eq!(segments[1].pause_ms, 600);
    assert_eq!(segments[2].tone, Some("sad"));
    assert_eq!(segments[2].text, "Dois.");
}

#[test]
fn a_pause_tag_becomes_silence() {
    let segments = parse("Olá [pause] Adeus.", None, None);
    assert_eq!(segments.len(), 3);
    assert_eq!(segments[0].text, "Olá");
    assert_eq!(segments[1].pause_ms, 400);
    assert_eq!(segments[2].text, "Adeus.");
}

#[test]
fn an_unknown_bracket_stays_as_text() {
    let segments = parse("Ver [1] a lista.", None, None);
    assert_eq!(segments.len(), 1);
    assert!(segments[0].text.contains("[1]"), "{}", segments[0].text);
}

#[test]
fn tags_in_other_languages_direct_the_words_they_precede() {
    let segments = parse(
        "[urlando] Ciao. [ralentando] [fısıltıyla] Merhaba.",
        None,
        None,
    );
    assert_eq!(segments.len(), 2);
    assert!((1.1..=1.2).contains(&segments[0].speed.unwrap()));
    assert_eq!(segments[1].text, "Merhaba.");
    assert!((0.73..=0.75).contains(&segments[1].speed.unwrap()));
    let segments = parse(
        "Normal. [louder] Alto. [quieter] Baixo. [normal] Outra vez.",
        None,
        None,
    );
    assert_eq!(segments.len(), 4);
    assert_eq!(segments[0].volume_db, None);
    assert_eq!(segments[1].volume_db, Some(6.0));
    assert_eq!(segments[2].volume_db, Some(-6.0));
    assert_eq!(segments[3].volume_db, None);
}

#[test]
fn whispering_and_shouting_carry_their_own_volume() {
    let segments = parse("[whispering] Baixo. [shouting] Alto.", None, None);
    assert_eq!(segments[0].volume_db, Some(-10.0));
    assert_eq!(segments[1].volume_db, Some(5.0));
}

#[test]
fn tone_tags_carry_a_colour_and_a_level() {
    let segments = parse("[warm] Bom dia. [playful] Olá.", None, None);
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].brightness, Some(-0.35));
    assert_eq!(segments[0].emotion, Some(0.9));
    assert_eq!(segments[1].brightness, Some(0.2));
    assert_eq!(segments[1].emotion, Some(1.4));
}

#[test]
fn a_pause_tag_takes_the_length_it_names() {
    let segments = parse(
        "Um. [pause 500ms] Dois. [pause 1.5s] Três. [pause 2s] Quatro. [pause 250] Cinco.",
        None,
        None,
    );
    let lengths: Vec<u32> = segments
        .iter()
        .map(|segment| segment.pause_ms)
        .filter(|pause| *pause > 0)
        .collect();
    assert_eq!(lengths, vec![500, 1500, 2000, 250]);
}

#[test]
fn a_pause_longer_than_ten_seconds_stays_as_text() {
    let segments = parse("Um. [pause 12s] Dois.", None, None);
    assert_eq!(segments.len(), 1);
    assert!(
        segments[0].text.contains("[pause 12s]"),
        "{}",
        segments[0].text
    );
}

#[test]
fn each_reaction_tag_carries_its_own_token() {
    let segments = parse(
        "[question-en] Really? [surprise-oh] Wow. [dissatisfaction-hnn] Hm.",
        None,
        None,
    );
    assert_eq!(segments.len(), 3);
    assert_eq!(segments[0].sound, Some("question-en"));
    assert_eq!(segments[0].text, "Really?");
    assert_eq!(segments[1].sound, Some("surprise-oh"));
    assert_eq!(segments[2].sound, Some("dissatisfaction-hnn"));
    assert_eq!(segments[2].pause_ms, 0, "a reaction is not a pause");
}

#[test]
fn pause_variants_have_their_own_length() {
    let segments = parse("[short pause] Um. [long pause] Dois.", None, None);
    assert_eq!(segments.len(), 4);
    assert_eq!(segments[0].pause_ms, 200);
    assert_eq!(segments[2].pause_ms, 900);
}

#[test]
fn a_scope_ends_where_it_closes() {
    let segments = parse("[slow]Devagar[/slow] Normal.", None, None);
    assert_eq!(segments.len(), 2);
    let slow = segments[0].speed.unwrap();
    assert!((0.79..=0.81).contains(&slow), "{slow}");
    assert_eq!(segments[1].speed, None, "the pace comes back");
    let segments = parse("[emphasis]Esta[/emphasis] e esta.", None, None);
    let soft = segments[0].speed.unwrap();
    assert!((0.91..=0.93).contains(&soft), "{soft}");
    assert_eq!(segments[1].speed, None);
}

#[test]
fn a_spelled_span_is_read_letter_by_letter() {
    let segments = parse("[spell]Parlo[/spell] e [spell]A B[/spell].", None, None);
    assert_eq!(segments.len(), 4, "the closing tag ends the words");
    assert_eq!(segments[0].text, "P a r l o");
    assert_eq!(segments[1].text, "e");
    assert_eq!(segments[2].text, "A B");
    assert_eq!(segments[3].text, ".");
}

#[test]
fn a_scoped_pace_stacks_and_unwinds() {
    let segments = parse("[slow]a[emphasis]b[/emphasis]c[/slow] d.", None, None);
    assert_eq!(segments.len(), 4);
    let slow = segments[0].speed.unwrap();
    let both = segments[1].speed.unwrap();
    let back = segments[2].speed.unwrap();
    assert!((slow - 0.8).abs() < 0.01, "{slow}");
    assert!((both - slow * 0.92).abs() < 0.02, "{both}");
    assert!((back - slow).abs() < 0.01, "{back}");
    assert_eq!(segments[3].speed, None);
}

#[test]
fn a_base_pace_survives_a_tag() {
    let segments = parse("[slow] Devagar.", Some(1.2), None);
    assert_eq!(segments.len(), 1);
    let speed = segments[0].speed.unwrap();
    assert!((0.95..=0.97).contains(&speed), "{speed}");
}

#[test]
fn laugh_and_sigh_carry_their_sound_key() {
    let segments = parse("[laughing] Ria. [sigh] Respira.", None, None);
    assert_eq!(segments.len(), 3);
    assert_eq!(segments[0].sound, Some("laughter"));
    assert_eq!(segments[1].pause_ms, 300);
    assert_eq!(segments[2].text, "Respira.");
    assert_eq!(segments[2].sound, Some("sigh"));
}

#[test]
fn whispering_carries_its_sound_key() {
    let segments = parse("[whispering] Segredo.", None, None);
    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0].sound, Some("whisper"));
    assert_eq!(segments[0].text, "Segredo.");
}

#[test]
fn named_emotions_carry_their_tone() {
    for (word, tone) in [
        ("[excited]", "excited"),
        ("[sad]", "sad"),
        ("[angry]", "angry"),
        ("[calm]", "calm"),
        ("[warm]", "warm"),
        ("[tired]", "tired"),
        ("[dramatic]", "dramatic"),
    ] {
        let text = format!("{word} Cotidiano.");
        let segments = parse(&text, None, None);
        assert_eq!(segments.len(), 1, "{word}");
        assert_eq!(segments[0].tone, Some(tone), "{word}");
    }
    for plain in ["[slow] Cotidiano.", "[laughing] Cotidiano."] {
        let segments = parse(plain, None, None);
        assert_eq!(segments[0].tone, None, "{plain}");
    }
}

#[test]
fn the_first_tone_carries_the_read_and_the_words_leave_their_tags() {
    let segments = parse("[excited] Bom dia. [sad] Adeus.", None, None);
    assert_eq!(tone_of(&segments), Some("excited"));
    assert_eq!(plain_text(&segments), "Bom dia. Adeus.");
    let segments = parse("Sem tags.", None, None);
    assert_eq!(tone_of(&segments), None);
    assert_eq!(plain_text(&segments), "Sem tags.");
}
