// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
#[test]
pub(crate) fn the_word_error_rate_counts_edits_over_reference_words() {
    assert_eq!(word_error_rate("Bom dia", "Bom dia").unwrap(), 0.0);
    assert_eq!(word_error_rate("a b c d", "a x c d").unwrap(), 0.25);
    assert_eq!(word_error_rate("a b c d", "a b c").unwrap(), 0.25);
    assert_eq!(word_error_rate("a b c d", "a b c d e").unwrap(), 0.25);
    assert_eq!(
        word_error_rate("", "a").unwrap_err(),
        "a reference line with no words has no word error rate"
    );
}
#[test]
pub(crate) fn the_cosine_compares_two_speaker_embeddings() {
    assert_eq!(cosine(&[1.0, 0.0], &[2.0, 0.0]).unwrap(), 1.0);
    assert_eq!(cosine(&[1.0, 0.0], &[0.0, 1.0]).unwrap(), 0.0);
    assert!(cosine(&[1.0, 0.0], &[-1.0, 0.0]).unwrap() < 0.0);
    assert!(cosine(&[1.0], &[1.0, 0.0]).is_err());
    assert!(cosine(&[0.0, 0.0], &[1.0, 0.0]).is_err());
}
#[test]
pub(crate) fn the_mos_proxy_needs_a_panel_and_reports_its_interval() {
    let value = mos(&[4, 4, 4, 4, 4]).unwrap();
    assert_eq!(value.mean, 4.0);
    assert_eq!(value.half_width, 0.0);
    assert!(mos(&[4, 4, 4, 4]).is_err());
    assert!(mos(&[0, 4, 4, 4, 4]).is_err());
}
#[test]
pub(crate) fn drift_is_the_distance_between_planned_and_played_offsets() {
    let value = drift(&[1000, 2000, 3000], &[1010, 1990, 3060]).unwrap();
    assert_eq!(value.lines, 3);
    assert_eq!(value.max_ms, 60);
    assert!((value.mean_ms - 26.666).abs() < 0.01);
    assert!(drift(&[1000], &[]).is_err());
}
#[test]
pub(crate) fn the_corpus_is_fixed_per_language_and_an_unknown_one_lists_what_it_has() {
    assert_eq!(corpus("pt-br").unwrap().len(), 6);
    assert_eq!(corpus("pt").unwrap().len(), 6);
    assert_eq!(corpus("en").unwrap().len(), 6);
    let refused = corpus("tlh").unwrap_err();
    assert!(refused.contains("pt, en, es, fr, de"), "{refused}");
}
#[test]
pub(crate) fn a_measured_run_keeps_every_number_the_report_prints() {
    let flat = Quality {
        peak: 0.5,
        clipped: 0.0,
        silence: 0.1,
        energy_std: 0.02,
    };
    let samples = vec![
        Sample {
            reference: "Bom dia, esta frase serve".to_string(),
            hypothesis: "bom dia esta frase serve".to_string(),
            synth_s: 0.42,
            stt_s: 0.21,
            audio_s: 3.0,
            quality: flat.clone(),
        },
        Sample {
            reference: "O comboio parte as sete".to_string(),
            hypothesis: "o comboio parte as sete e meia".to_string(),
            synth_s: 0.6,
            stt_s: 0.3,
            audio_s: 3.0,
            quality: Quality {
                peak: 0.9,
                clipped: 0.01,
                silence: 0.2,
                energy_std: 0.05,
            },
        },
    ];
    let run = run_json("piper", "voice-br", "pt-br", "parakeet", &samples);
    let printed = report(&run);
    assert!(printed.contains("mean WER 0.200"), "{printed}");
    assert!(
        printed.contains("0.20x to speak, 0.10x to hear"),
        "the times real audio of the slowest sentence: {printed}"
    );
    assert_eq!(run["measurements"].as_array().unwrap().len(), 2);
    assert!(
        printed.contains("voice quality worst peak 0.900"),
        "{printed}"
    );
    assert!(printed.contains("clipped 0.010"), "{printed}");
    assert!(
        printed.contains("flattest energy movement 0.0200"),
        "{printed}"
    );
    let mean = run["mean_wer"].as_f64().unwrap();
    assert!((mean - 0.2).abs() < 1e-9, "mean {mean}");
}
pub(crate) fn pcm_of(samples: &[f32]) -> Vec<u8> {
    samples
        .iter()
        .flat_map(|sample| {
            let value = (sample * 32_768.0).clamp(-32_768.0, 32_767.0) as i16;
            value.to_le_bytes()
        })
        .collect()
}
#[test]
pub(crate) fn quality_reads_peak_silence_clipping_and_energy() {
    assert_eq!(quality(&[]).silence, 1.0);
    let quiet = pcm_of(&[0.0; 1_024]);
    assert_eq!(quality(&quiet).silence, 1.0);
    assert_eq!(quality(&quiet).peak, 0.0);
    let loud = pcm_of(&[1.0; 1_024]);
    assert_eq!(quality(&loud).clipped, 1.0);
    assert!(quality(&loud).peak > 0.99);
    let wave: Vec<f32> = (0..4_096)
        .map(|index| {
            let loud = if index < 2_048 { 0.5 } else { 0.05 };
            (index as f32 * 0.05).sin() * loud
        })
        .collect();
    let measured = quality(&pcm_of(&wave));
    assert!(measured.energy_std > 0.01, "{measured:?}");
    assert!(measured.silence < 0.5, "{measured:?}");
}
#[test]
pub(crate) fn no_voice_in_the_registry_is_named_with_the_ones_there_are() {
    let refused = match engine_of("voice-xx") {
        Err(reason) => reason,
        Ok(_) => panic!("voice-xx is not a voice"),
    };
    assert!(
        refused.contains("voice-br") || refused.contains("voice-pt"),
        "{refused}"
    );
    assert_eq!(engine_of("voice-br").unwrap().id, "piper");
}
#[test]
pub(crate) fn a_run_without_measurements_publishes_not_measured() {
    let text = report(&serde_json::json!({"corpus": "v1"}));
    assert_eq!(text.matches("not measured").count(), 4);
    assert!(text.contains("conditions  not written down"));
}
#[test]
pub(crate) fn a_run_with_measurements_prints_them_beside_the_corpus() {
    let text = report(&serde_json::json!({
        "corpus": "v1",
        "conditions": "one speaker, 16 kHz, this machine",
        "recognisers": [{"id": "parakeet", "reference": "a b", "hypothesis": "a b"}],
        "clones": [{"id": "voice", "reference_embedding": [1.0, 0.0], "cloned_embedding": [1.0, 0.0]}],
        "synthesisers": [{"id": "piper", "ratings": [4, 5, 4, 5, 4]}],
        "dubs": [{"id": "ep", "planned_ms": [1000], "actual_ms": [1004]}],
    }));
    assert!(text.contains("corpus v1"));
    assert!(text.contains("conditions  one speaker, 16 kHz, this machine"));
    assert!(text.contains("WER 0.000"));
    assert!(text.contains("cosine 1.000"));
    assert!(text.contains("from 5 ratings"));
    assert!(text.contains("max 4 ms over 1 lines"));
}
