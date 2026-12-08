// SPDX-License-Identifier: AGPL-3.0-only

pub struct PipelineSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub licence: &'static str,
    pub hardware: &'static str,
    pub requires_gpu: bool,
    pub available: bool,
    pub default: bool,
    pub fidelity: &'static [&'static str],
}

pub const PIPELINES: &[PipelineSpec] = &[
    PipelineSpec {
        id: "cascade",
        name: "Universal cascade",
        licence: "Apache-2.0, optional GPL voice",
        hardware: "any recent CPU",
        requires_gpu: false,
        available: true,
        default: true,
        fidelity: &[
            "captions",
            "neutral voice",
            "approximate voice",
            "cloned voice",
        ],
    },
    PipelineSpec {
        id: "echo",
        name: "Echo for development",
        licence: "Apache-2.0",
        hardware: "any",
        requires_gpu: false,
        available: true,
        default: false,
        fidelity: &["neutral voice"],
    },
    PipelineSpec {
        id: "hibiki",
        name: "Hibiki-Zero premium",
        licence: "CC BY-NC-SA 4.0",
        hardware: "NVIDIA 8 to 12 GB VRAM",
        requires_gpu: true,
        available: false,
        default: false,
        fidelity: &["end to end transfer"],
    },
    PipelineSpec {
        id: "cloud",
        name: "Cloud with your key",
        licence: "vendor terms",
        hardware: "any",
        requires_gpu: false,
        available: false,
        default: false,
        fidelity: &["end to end transfer"],
    },
];
