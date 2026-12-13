// SPDX-License-Identifier: AGPL-3.0-only

use super::super::*;
use super::fakes::*;

#[test]
fn a_text_that_fits_is_one_part() {
    let parts = parts_of_within("Uma frase. Outra frase!", MAX_TEXT);
    assert_eq!(parts, vec!["Uma frase. Outra frase!".to_string()]);
    assert!(parts_of_within("   ", MAX_TEXT).is_empty());
}

#[test]
fn a_stream_asks_for_the_first_sentence_before_the_rest() {
    let text = format!(
        "{}fim. {}fim. {}fim.",
        text_of(90),
        text_of(90),
        text_of(90)
    );
    let parts = parts_for_stream_within(&text, MAX_TEXT);
    assert_eq!(parts.len(), 2, "{parts:?}");
    assert!(parts[0].ends_with("fim."));
    assert!(parts[0].chars().count() <= STREAM_TEXT);
    assert_eq!(
        parts[0].matches("fim.").count() + parts[1].matches("fim.").count(),
        3
    );
}

#[test]
fn a_stream_keeps_a_short_text_in_one_part() {
    let parts = parts_for_stream_within("Uma frase. Outra.", MAX_TEXT);
    assert_eq!(parts, vec!["Uma frase. Outra.".to_string()]);
    assert!(parts_for_stream_within("   ", MAX_TEXT).is_empty());
}

#[test]
fn a_stream_joins_a_short_sentence_with_its_neighbour() {
    let parts = sentences_for_stream("Bom dia. Está tudo bem? Até logo.");
    assert_eq!(parts, ["Bom dia. Está tudo bem? Até logo."]);
}

#[test]
fn a_stream_speaks_long_sentences_one_at_a_time() {
    let parts =
        sentences_for_stream("Esta é uma prova da voz do Parlo. O áudio começa antes do fim.");
    assert_eq!(
        parts,
        [
            "Esta é uma prova da voz do Parlo.",
            "O áudio começa antes do fim."
        ]
    );
}

#[test]
fn a_stream_keeps_an_abbreviation_inside_its_sentence() {
    let parts =
        sentences_for_stream("O Dr. Silva chegou de manhã cedo. Ficou pouco tempo por aqui mesmo.");
    assert_eq!(
        parts,
        [
            "O Dr. Silva chegou de manhã cedo.",
            "Ficou pouco tempo por aqui mesmo."
        ]
    );
}

#[test]
fn a_stream_without_a_sentence_end_cuts_on_a_word() {
    let parts = parts_for_stream_within(&text_of(600), MAX_TEXT);
    assert_eq!(parts.len(), 2, "{parts:?}");
    assert!(parts[0].chars().count() <= STREAM_TEXT);
    assert!(!parts[0].ends_with(' '));
}

#[test]
fn a_long_text_is_cut_after_the_sentences_that_fit() {
    let sentence = format!("{}fim.\n", text_of(1_400));
    let text = sentence.repeat(4);
    let parts = parts_of_within(&text, MAX_TEXT);
    assert_eq!(
        parts.len(),
        2,
        "{:?}",
        parts.iter().map(String::len).collect::<Vec<_>>()
    );
    assert!(parts[0].chars().count() <= MAX_TEXT);
    assert!(parts[1].chars().count() <= MAX_TEXT);
    assert!(
        parts[0].ends_with("fim."),
        "{}",
        &parts[0][parts[0].len() - 20..]
    );
    assert!(parts
        .iter()
        .all(|part| !part.starts_with(' ') && !part.ends_with(' ')));
}

#[test]
fn a_run_without_a_sentence_end_is_cut_at_a_space() {
    let text = text_of(9_000);
    let parts = parts_of_within(&text, MAX_TEXT);
    assert!(parts.len() >= 3);
    assert!(parts.iter().all(|part| part.chars().count() <= MAX_TEXT));
    assert_eq!(
        parts.join(" ").split_whitespace().collect::<Vec<_>>(),
        text.split_whitespace().collect::<Vec<_>>()
    );
}
