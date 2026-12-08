// SPDX-License-Identifier: AGPL-3.0-only

use super::{scale_volume, spoken_text};

#[test]
fn the_speech_path_reads_numbers_and_dates_in_the_voice_language() {
    assert_eq!(
        spoken_text("Custa 12,50 € em 12/03/2026", "pt-PT"),
        "Custa doze euros e cinquenta cêntimos em doze de março de dois mil e vinte e seis"
    );
    assert_eq!(
        spoken_text("12.03.2026", "de-DE"),
        "zwölf März zweitausendsechsundzwanzig"
    );
}

#[test]
fn a_language_without_a_table_keeps_the_sentence_and_a_bad_tag_is_not_fatal() {
    assert_eq!(spoken_text("1.234,56 km/h", "it-IT"), "1.234,56 km/h");
    assert_eq!(spoken_text("12/03/2026", "xx-YY"), "12/03/2026");
}

fn samples(wave: &[i16]) -> Vec<u8> {
    wave.iter()
        .flat_map(|sample| sample.to_le_bytes())
        .collect()
}

fn back(bytes: &[u8]) -> Vec<i16> {
    bytes
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
        .collect()
}

#[test]
fn volume_scaling_lifts_quieter_samples_and_lowers_louder_ones() {
    let mut quiet = samples(&[1000, -1000]);
    scale_volume(&mut quiet, 6.0);
    let lifted = back(&quiet);
    assert!(lifted[0] > 1000, "{lifted:?}");
    assert_eq!(lifted[1], -lifted[0]);
    let mut loud = samples(&[10000]);
    scale_volume(&mut loud, -6.0);
    let lowered = back(&loud);
    assert!(lowered[0] < 10000, "{lowered:?}");
}

#[test]
fn volume_scaling_never_clips() {
    let mut pcm = samples(&[30000, -30000]);
    scale_volume(&mut pcm, 12.0);
    let out = back(&pcm);
    assert_eq!(out, [32767, -32768]);
}
