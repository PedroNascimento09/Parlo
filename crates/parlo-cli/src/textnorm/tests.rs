// SPDX-License-Identifier: AGPL-3.0-only

use super::{normalise, Coverage};

fn text(value: &str, locale: &str) -> String {
    normalise(value, locale).expect("a known locale").text
}

#[test]
fn numbers_follow_the_locale_separators() {
    assert_eq!(
        text("1.234,56", "pt-PT"),
        "mil duzentos e trinta e quatro vírgula cinco seis"
    );
    assert_eq!(
        text("1,234.56", "en-US"),
        "one thousand two hundred and thirty-four point five six"
    );
    assert_eq!(text("2026", "pt-PT"), "dois mil e vinte e seis");
    assert_eq!(text("2026", "en-GB"), "two thousand and twenty-six");
}

#[test]
fn dates_are_read_in_the_order_the_locale_writes_them() {
    assert_eq!(
        text("12/03/2026", "pt-PT"),
        "doze de março de dois mil e vinte e seis"
    );
    assert_eq!(
        text("12/03/2026", "en-US"),
        "December third, two thousand and twenty-six"
    );
    assert_eq!(
        text("12/03/2026", "en-GB"),
        "twelfth March, two thousand and twenty-six"
    );
}

#[test]
fn currencies_units_and_abbreviations_are_words() {
    assert_eq!(text("12 €", "pt-PT"), "doze euros");
    assert_eq!(text("€1", "pt-PT"), "um euro");
    assert_eq!(text("R$ 25", "pt-BR"), "vinte e cinco reais");
    assert_eq!(text("80 km/h", "en-US"), "eighty kilometers per hour");
    assert_eq!(text("80 km/h", "pt-BR"), "oitenta quilômetros por hora");
    assert_eq!(text("Use e.g. this", "en-US"), "Use for example this");
    assert_eq!(text("usar e.g. isto", "pt-PT"), "usar por exemplo isto");
}

#[test]
fn a_language_without_a_table_is_neutral_and_says_so() {
    let answer = normalise("1.234,56 km/h", "it-IT").unwrap();
    assert_eq!(answer.text, "1.234,56 km/h");
    assert_eq!(answer.coverage, Coverage::Neutral);
}

#[test]
fn spanish_french_and_german_read_their_own_numbers() {
    assert_eq!(
        text("1.234 €", "es-ES"),
        "mil doscientos treinta y cuatro euros"
    );
    assert_eq!(
        text("1.234,56", "es-ES"),
        "mil doscientos treinta y cuatro coma cinco seis"
    );
    assert_eq!(text("21", "fr-FR"), "vingt et un");
    assert_eq!(text("71", "fr-FR"), "soixante et onze");
    assert_eq!(text("80", "fr-FR"), "quatre-vingts");
    assert_eq!(text("91", "fr-FR"), "quatre-vingt-onze");
    assert_eq!(text("1234", "de-DE"), "eintausendzweihundertvierunddreißig");
    assert_eq!(text("3 kg", "de-DE"), "drei Kilogramm");
}

#[test]
fn each_locale_writes_its_own_date() {
    assert_eq!(
        text("12/03/2026", "es-ES"),
        "doce de marzo de dos mil veintiséis"
    );
    assert_eq!(
        text("12/03/2026", "fr-FR"),
        "douze mars deux mille vingt-six"
    );
    assert_eq!(
        text("12.03.2026", "de-DE"),
        "zwölf März zweitausendsechsundzwanzig"
    );
    assert_eq!(
        text("2026-03-12", "pt-PT"),
        "doze de março de dois mil e vinte e seis"
    );
}

#[test]
fn a_range_keeps_its_word_and_a_url_is_left_alone() {
    assert_eq!(text("10-20", "pt-PT"), "dez a vinte");
    assert_eq!(text("10-20", "en-US"), "ten to twenty");
    assert_eq!(
        text("https://parlo.example/1.234,56 €", "pt-PT"),
        "https://parlo.example/1.234,56 €"
    );
}

#[test]
fn a_locale_that_does_not_exist_is_refused_not_guessed() {
    let wrong = normalise("1", "xx-YY").unwrap_err();
    assert!(wrong.contains("xx-YY"), "{wrong}");
    let region = normalise("1", "pt-AO").unwrap_err();
    assert!(
        region.contains("pt-AO") && region.contains("pt-PT"),
        "{region}"
    );
    let malformed = normalise("1", "12").unwrap_err();
    assert!(malformed.contains("language tag"), "{malformed}");
}

#[test]
fn a_foreign_separator_is_left_alone() {
    assert_eq!(text("1.234,56", "en-US"), "1.234,56");
}

#[test]
fn space_inside_a_number_is_not_a_group() {
    assert_eq!(text("12 34", "pt-PT"), "doze trinta e quatro");
}
