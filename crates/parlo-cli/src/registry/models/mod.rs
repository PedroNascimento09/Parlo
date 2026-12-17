// SPDX-License-Identifier: AGPL-3.0-only

mod hearing;
mod speakers;
mod translations;
mod voices_local;
mod voices_neural;
mod voices_pocket;
mod voices_system;
mod writer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Parakeet,
    ParakeetV2,
    Moonshine(&'static str),
    SenseVoice,
    Torch(&'static str),
    WhisperX(&'static str),
    WhisperCpp,
    /// A Whisper size, named by the suffix of its faster-whisper cache folder.
    Whisper(&'static str),
    /// A streaming recogniser, named by its folder under the models folder.
    Stream(&'static str),
    /// A model the reference lists and this build does not install: the string
    /// is the address a person has to reach before it can work here.
    Gated(&'static str),
    /// A pyannote diarisation pipeline, named by its folder under the models folder.
    Pyannote,
    Voice(&'static str),
    Preset(&'static str, &'static str),
    /// One multilingual translator, named by the folder its weights live in.
    Multilingual(&'static str),
    Speaker(&'static str),
    /// The island AI writer: a Qwen3 4B in GGUF, downloaded once with the
    /// llama.cpp runtime into the writer folder.
    Writer,
    /// A voice that ships inside the build itself: there is nothing to download
    /// and nothing to licence, because the code is the voice.
    Builtin,
}

#[derive(Clone, Copy)]
pub struct ModelSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub feature: &'static str,
    pub unit: Option<&'static str>,
    pub licence: &'static str,
    pub languages: &'static [&'static str],
    pub devices: &'static [&'static str],
    pub bytes: u64,
    pub capabilities: &'static [&'static str],
    pub source: Source,
    pub default: bool,
    pub gender: Option<&'static str>,
    pub accent: Option<&'static str>,
}

pub(crate) const CPU: &[&str] = &["cpu"];

pub(crate) const KOKORO_EN: &[&str] = &["en"];
pub(crate) const KOKORO_ES: &[&str] = &["es"];
pub(crate) const KOKORO_FR: &[&str] = &["fr"];
pub(crate) const KOKORO_HI: &[&str] = &["hi"];
pub(crate) const KOKORO_IT: &[&str] = &["it"];
pub(crate) const KOKORO_JA: &[&str] = &["ja"];
pub(crate) const KOKORO_PT: &[&str] = &["pt"];
pub(crate) const KOKORO_ZH: &[&str] = &["zh"];

pub(crate) const fn kokoro_voice(
    id: &'static str,
    name: &'static str,
    speaker: &'static str,
    languages: &'static [&'static str],
) -> ModelSpec {
    ModelSpec {
        id,
        name,
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "Apache-2.0",
        languages,
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Preset("kokoro-v1.0.onnx", speaker),
        default: false,
        gender: None,
        accent: None,
    }
}

pub(crate) const QWEN: &[&str] = &["zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it"];

pub(crate) const PHONON: &[&str] = &["en"];

pub(crate) const fn phonon_voice(
    id: &'static str,
    name: &'static str,
    speaker: &'static str,
    gender: &'static str,
    accent: &'static str,
) -> ModelSpec {
    ModelSpec {
        id,
        name,
        kind: "voice",
        feature: "Expressive read aloud",
        unit: Some("voice"),
        licence: "Apache-2.0",
        languages: PHONON,
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Preset("phonon/config.json", speaker),
        default: false,
        gender: Some(gender),
        accent: Some(accent),
    }
}

pub(crate) const fn qwen_voice(
    id: &'static str,
    name: &'static str,
    speaker: &'static str,
) -> ModelSpec {
    ModelSpec {
        id,
        name,
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "Apache-2.0",
        languages: QWEN,
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Preset("qwen3/custom/config.json", speaker),
        default: false,
        gender: None,
        accent: None,
    }
}

pub(crate) const WHISPER_LANGUAGES: &[&str] = &[
    "af", "am", "ar", "as", "az", "be", "bg", "bn", "bs", "ca", "cs", "cy", "da", "de", "el", "en",
    "es", "et", "eu", "fa", "fi", "fo", "fr", "gl", "gu", "ha", "haw", "he", "hi", "hr", "ht",
    "hu", "hy", "id", "is", "it", "ja", "jv", "ka", "kk", "km", "kn", "ko", "lb", "lg", "ln", "lo",
    "lt", "lv", "mg", "mi", "mk", "ml", "mn", "mr", "ms", "mt", "my", "ne", "nl", "nn", "no", "oc",
    "pa", "pl", "ps", "pt", "qu", "ro", "ru", "rw", "sa", "sd", "si", "sk", "sl", "sm", "sn", "so",
    "sq", "sr", "st", "su", "sv", "sw", "ta", "te", "tg", "th", "tk", "tl", "tr", "tt", "uk", "ur",
    "uz", "vi", "yi", "yo", "zh", "yue",
];

const EMPTY: ModelSpec = ModelSpec {
    id: "",
    name: "",
    kind: "",
    feature: "",
    unit: None,
    licence: "",
    languages: &[],
    devices: &[],
    bytes: 0,
    capabilities: &[],
    source: Source::Builtin,
    default: false,
    gender: None,
    accent: None,
};

const fn joined<const N: usize>(parts: &[&[ModelSpec]]) -> [ModelSpec; N] {
    let mut out = [EMPTY; N];
    let mut part = 0;
    let mut at = 0;
    while part < parts.len() {
        let mut i = 0;
        while i < parts[part].len() {
            out[at] = parts[part][i];
            at += 1;
            i += 1;
        }
        part += 1;
    }
    out
}

pub const MODELS: &[ModelSpec] = &joined::<
    {
        hearing::HEARING.len()
            + voices_local::LOCAL.len()
            + voices_neural::NEURAL.len()
            + speakers::SPEAKERS.len()
            + translations::TRANSLATIONS.len()
            + voices_pocket::POCKET.len()
            + voices_system::SYSTEM.len()
            + writer::WRITER.len()
    },
>(&[
    hearing::HEARING,
    voices_local::LOCAL,
    voices_neural::NEURAL,
    speakers::SPEAKERS,
    translations::TRANSLATIONS,
    voices_pocket::POCKET,
    voices_system::SYSTEM,
    writer::WRITER,
]);
