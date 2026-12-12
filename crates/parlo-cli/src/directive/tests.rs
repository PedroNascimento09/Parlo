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
fn pause_variants_have_their_own_length() {
    let segments = parse("[short pause] Um. [long pause] Dois.", None, None);
    assert_eq!(segments.len(), 4);
    assert_eq!(segments[0].pause_ms, 200);
    assert_eq!(segments[2].pause_ms, 900);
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
