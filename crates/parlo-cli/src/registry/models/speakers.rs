// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub(crate) const SPEAKERS: &[ModelSpec] = &[
    ModelSpec {
        id: "speakers",
        name: "Speaker separation",
        kind: "speaker",
        feature: "Meetings",
        unit: None,
        licence: "Apache-2.0",
        languages: &["en"],
        devices: CPU,
        bytes: 28_000_000,
        capabilities: &["diarize"],
        source: Source::Speaker("3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx"),
        default: false,
    },
    ModelSpec {
        id: "pyannote-3.1",
        name: "pyannote 3.1",
        kind: "diariser",
        feature: "Diarisation",
        unit: None,
        licence: "MIT",
        languages: &["mul"],
        devices: CPU,
        bytes: 0,
        capabilities: &["diarize"],
        source: Source::Gated("https://huggingface.co/settings/tokens"),
        default: false,
    },
    ModelSpec {
        id: "sortformer-v1",
        name: "Sortformer v1",
        kind: "diariser",
        feature: "Diarisation",
        unit: None,
        licence: "CC-BY-NC-4.0",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["diarize"],
        source: Source::Gated("https://github.com/ggml-org/audio.cpp"),
        default: false,
    },
];
