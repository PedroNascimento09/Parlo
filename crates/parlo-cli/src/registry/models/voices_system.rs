// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub(crate) const SYSTEM: &[ModelSpec] = &[
    ModelSpec {
        id: "voice-kokoro-cli-en",
        name: "Kokoro CLI English",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "Apache-2.0",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
        gender: None,
        accent: None,
    },
    ModelSpec {
        id: "voice-mbrola-pt",
        name: "MBROLA Portuguese",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "Non commercial MBROLA voices",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
        gender: None,
        accent: None,
    },
];
