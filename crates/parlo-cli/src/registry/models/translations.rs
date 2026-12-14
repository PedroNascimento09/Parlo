// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

const NLLB_LANGUAGES: &[&str] = &[
    "ar", "ca", "cs", "da", "de", "el", "en", "es", "fi", "fr", "hi", "hu", "it", "ja", "ko", "nl",
    "pl", "pt", "ro", "ru", "sv", "tr", "uk", "zh",
];

pub(crate) const TRANSLATIONS: &[ModelSpec] = &[
    ModelSpec {
        id: "mt-nllb-200",
        name: "NLLB-200 distilled 600M",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence:
            "CC-BY-NC-4.0, non commercial; https://huggingface.co/facebook/nllb-200-distilled-600M",
        languages: NLLB_LANGUAGES,
        devices: CPU,
        bytes: 2_482_655_255,
        capabilities: &["translate"],
        source: Source::Multilingual("nllb-200"),
        default: false,
        gender: None,
        accent: None,
    },
    ModelSpec {
        id: "mt-m2m100-418m",
        name: "M2M100 418M",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "MIT; https://huggingface.co/facebook/m2m100_418M",
        languages: NLLB_LANGUAGES,
        devices: CPU,
        bytes: 1_943_000_000,
        capabilities: &["translate"],
        source: Source::Multilingual("m2m100-418m"),
        default: false,
        gender: None,
        accent: None,
    },
    ModelSpec {
        id: "mt-opus-mul-en",
        name: "Opus-MT many to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "CC-BY-4.0; https://huggingface.co/Helsinki-NLP/opus-mt-mul-en",
        languages: NLLB_LANGUAGES,
        devices: CPU,
        bytes: 310_000_000,
        capabilities: &["translate"],
        source: Source::Multilingual("opus-mul-en"),
        default: false,
        gender: None,
        accent: None,
    },
];
