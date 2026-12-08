// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub(crate) const SPEAKERS: &[ModelSpec] = &[ModelSpec {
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
}];
