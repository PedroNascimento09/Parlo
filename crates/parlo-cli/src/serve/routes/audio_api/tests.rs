// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

use parlo_core::engine::TranscriptWord;

#[test]
pub(crate) fn every_word_carries_its_own_span() {
    let words = words_json(&[
        TranscriptWord {
            word: "Bom".to_string(),
            start: 0.0,
            end: 0.24,
        },
        TranscriptWord {
            word: "dia".to_string(),
            start: 0.24,
            end: 0.56,
        },
    ]);
    assert_eq!(words.len(), 2);
    assert_eq!(words[0]["word"], "Bom");
    assert!((words[1]["end"].as_f64().unwrap() - 0.56).abs() < 1e-6);
}
