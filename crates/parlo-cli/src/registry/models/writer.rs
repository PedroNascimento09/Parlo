// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

pub const WRITER: &[ModelSpec] = &[
    ModelSpec {
        id: "writer",
        name: "Qwen3 4B (AI writer)",
        kind: "writer",
        feature: "AI writer",
        unit: Some("writer"),
        licence: "Apache-2.0",
        languages: QWEN,
        devices: CPU,
        bytes: 2_497_281_312,
        capabilities: &["write"],
        source: Source::Writer,
        default: false,
        gender: None,
        accent: None,
    },
    ModelSpec {
        id: "gemma-writer",
        name: "Gemma 4 E4B (AI writer)",
        kind: "writer",
        feature: "AI writer",
        unit: Some("writer"),
        licence: "Apache-2.0",
        languages: QWEN,
        devices: CPU,
        bytes: 4_977_171_584,
        capabilities: &["write"],
        source: Source::Writer,
        default: false,
        gender: None,
        accent: None,
    },
];
