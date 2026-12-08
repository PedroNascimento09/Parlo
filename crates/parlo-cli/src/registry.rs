// SPDX-License-Identifier: AGPL-3.0-only
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Parakeet,
    /// A Whisper size, named by the suffix of its faster-whisper cache folder.
    Whisper(&'static str),
    /// A streaming recogniser, named by its folder under the models folder.
    Stream(&'static str),
    Voice(&'static str),
    Preset(&'static str, &'static str),
    Translation(&'static str, &'static str),
    Speaker(&'static str),
    /// A voice that ships inside the build itself: there is nothing to download
    /// and nothing to licence, because the code is the voice.
    Builtin,
}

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
}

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

const CPU: &[&str] = &["cpu"];

const KOKORO_EN: &[&str] = &["en"];
const KOKORO_ES: &[&str] = &["es"];
const KOKORO_FR: &[&str] = &["fr"];
const KOKORO_HI: &[&str] = &["hi"];
const KOKORO_IT: &[&str] = &["it"];
const KOKORO_JA: &[&str] = &["ja"];
const KOKORO_PT: &[&str] = &["pt"];
const KOKORO_ZH: &[&str] = &["zh"];

const fn kokoro_voice(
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
    }
}

const QWEN: &[&str] = &["zh", "en", "ja", "ko", "de", "fr", "ru", "pt", "es", "it"];

const fn qwen_voice(id: &'static str, name: &'static str, speaker: &'static str) -> ModelSpec {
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
    }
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

const WHISPER_LANGUAGES: &[&str] = &[
    "af", "am", "ar", "as", "az", "be", "bg", "bn", "bs", "ca", "cs", "cy", "da", "de", "el", "en",
    "es", "et", "eu", "fa", "fi", "fo", "fr", "gl", "gu", "ha", "haw", "he", "hi", "hr", "ht",
    "hu", "hy", "id", "is", "it", "ja", "jv", "ka", "kk", "km", "kn", "ko", "lb", "lg", "ln", "lo",
    "lt", "lv", "mg", "mi", "mk", "ml", "mn", "mr", "ms", "mt", "my", "ne", "nl", "nn", "no", "oc",
    "pa", "pl", "ps", "pt", "qu", "ro", "ru", "rw", "sa", "sd", "si", "sk", "sl", "sm", "sn", "so",
    "sq", "sr", "st", "su", "sv", "sw", "ta", "te", "tg", "th", "tk", "tl", "tr", "tt", "uk", "ur",
    "uz", "vi", "yi", "yo", "zh", "yue",
];

pub const MODELS: &[ModelSpec] = &[
    ModelSpec {
        id: "parakeet",
        name: "Parakeet 0.6B v3",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("recognition"),
        licence: "CC-BY-4.0",
        languages: &[
            "bg", "hr", "cs", "da", "nl", "en", "et", "fi", "fr", "de", "el", "hu", "it", "lv",
            "lt", "mt", "pl", "pt", "ro", "sk", "sl", "es", "sv", "ru", "uk",
        ],
        devices: CPU,
        bytes: 671_000_000,
        capabilities: &["stream", "timestamps"],
        source: Source::Parakeet,
        default: true,
    },
    ModelSpec {
        id: "whisper",
        name: "Whisper base",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("recognition"),
        licence: "MIT",
        languages: WHISPER_LANGUAGES,
        devices: CPU,
        bytes: 145_000_000,
        capabilities: &["timestamps"],
        source: Source::Whisper("base"),
        default: false,
    },
    ModelSpec {
        id: "whisper-tiny",
        name: "Whisper tiny",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("recognition"),
        licence: "MIT",
        languages: WHISPER_LANGUAGES,
        devices: CPU,
        bytes: 75_000_000,
        capabilities: &["timestamps"],
        source: Source::Whisper("tiny"),
        default: false,
    },
    ModelSpec {
        id: "whisper-small",
        name: "Whisper small",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("recognition"),
        licence: "MIT",
        languages: WHISPER_LANGUAGES,
        devices: CPU,
        bytes: 484_000_000,
        capabilities: &["timestamps"],
        source: Source::Whisper("small"),
        default: false,
    },
    ModelSpec {
        id: "whisper-medium",
        name: "Whisper medium",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("recognition"),
        licence: "MIT",
        languages: WHISPER_LANGUAGES,
        devices: CPU,
        bytes: 1_530_000_000,
        capabilities: &["timestamps"],
        source: Source::Whisper("medium"),
        default: false,
    },
    ModelSpec {
        id: "whisper-large-v3",
        name: "Whisper large v3",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("recognition"),
        licence: "MIT",
        languages: WHISPER_LANGUAGES,
        devices: CPU,
        bytes: 3_090_000_000,
        capabilities: &["timestamps"],
        source: Source::Whisper("large-v3"),
        default: false,
    },
    ModelSpec {
        id: "whisper-large-v2",
        name: "Whisper large v2",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("recognition"),
        licence: "MIT",
        languages: WHISPER_LANGUAGES,
        devices: CPU,
        bytes: 3_090_000_000,
        capabilities: &["timestamps"],
        source: Source::Whisper("large-v2"),
        default: false,
    },
    ModelSpec {
        id: "whisper-large-v3-turbo",
        name: "Whisper large v3 turbo",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("recognition"),
        licence: "MIT",
        languages: WHISPER_LANGUAGES,
        devices: CPU,
        bytes: 1_620_000_000,
        capabilities: &["timestamps"],
        source: Source::Whisper("large-v3-turbo"),
        default: false,
    },
    ModelSpec {
        id: "whisper-distil-large-v3",
        name: "Whisper distil large v3",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("recognition"),
        licence: "MIT",
        languages: &["en", "de", "es", "fr", "it", "nl", "pt", "ru", "uk"],
        devices: CPU,
        bytes: 1_510_000_000,
        capabilities: &["timestamps"],
        source: Source::Whisper("distil-large-v3"),
        default: false,
    },
    ModelSpec {
        id: "sherpa-stream-en",
        name: "Streaming English",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("stream-en"),
        licence: "Apache-2.0",
        languages: &["en"],
        devices: CPU,
        bytes: 72_600_000,
        capabilities: &["stream", "partials", "timestamps"],
        source: Source::Stream("en"),
        default: false,
    },
    ModelSpec {
        id: "sherpa-stream-zh-en",
        name: "Streaming Chinese and English",
        kind: "recogniser",
        feature: "Dictation",
        unit: Some("stream-zh-en"),
        licence: "Apache-2.0",
        languages: &["zh", "en"],
        devices: CPU,
        bytes: 198_000_000,
        capabilities: &["stream", "partials", "timestamps"],
        source: Source::Stream("zh-en"),
        default: false,
    },
    ModelSpec {
        id: "voice-pt",
        name: "Parlo Portugal",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["pt"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("pt_PT-tugão-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-br",
        name: "Parlo Brasil",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["pt"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("pt_BR-faber-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-en",
        name: "Parlo English",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["en"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("en_US-lessac-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-de",
        name: "Parlo Deutsch",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["de"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("de_DE-thorsten-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-fr",
        name: "Parlo Français",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["fr"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("fr_FR-siwis-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-es",
        name: "Parlo Español",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["es"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("es_ES-davefx-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-it",
        name: "Parlo Italiano",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["it"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("it_IT-paola-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-nl",
        name: "Parlo Nederlands",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["nl"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("nl_NL-mls-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-ru",
        name: "Parlo Русский",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["ru"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("ru_RU-irina-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-pl",
        name: "Parlo Polski",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["pl"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("pl_PL-gosia-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-sv",
        name: "Parlo Svenska",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["sv"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("sv_SE-lisa-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-cs",
        name: "Parlo Čeština",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["cs"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("cs_CZ-jirka-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-da",
        name: "Parlo Dansk",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["da"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("da_DK-talesyntese-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-fi",
        name: "Parlo Suomi",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["fi"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("fi_FI-harri-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-el",
        name: "Parlo Ελληνικά",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["el"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("el_GR-joy-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-ro",
        name: "Parlo Română",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["ro"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("ro_RO-mihai-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-hu",
        name: "Parlo Magyar",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["hu"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("hu_HU-anna-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-tr",
        name: "Parlo Türkçe",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["tr"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("tr_TR-dfki-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-uk",
        name: "Parlo Українська",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["uk"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("uk_UA-tetiana-high.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-ca",
        name: "Parlo Català",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["ca"],
        devices: CPU,
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: Source::Voice("ca_ES-upc_ona-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-sherpa-pt",
        name: "Portuguese voice (sherpa)",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["pt"],
        devices: CPU,
        bytes: 36_679_687,
        capabilities: &["speak"],
        source: Source::Voice("sherpa/vits-piper-pt_PT-tugao-medium-int8/pt_PT-tugao-medium.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-sherpa-en",
        name: "English voice (sherpa)",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["en"],
        devices: CPU,
        bytes: 36_654_416,
        capabilities: &["speak"],
        source: Source::Voice("sherpa/vits-piper-en_US-amy-low-int8/en_US-amy-low.onnx"),
        default: false,
    },
    ModelSpec {
        id: "voice-kokoro-en",
        name: "Parlo Voice Pack (Kokoro 82M)",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "Apache-2.0",
        languages: &["en"],
        devices: CPU,
        bytes: 353_746_785,
        capabilities: &["speak"],
        source: Source::Voice("kokoro-v1.0.onnx"),
        default: false,
    },
    // The 54 speakers the Kokoro 82M voice pack carries, grouped by the language
    // its model card gives them. They share the file above, so the weight of the
    // engine is still counted once, on `voice-kokoro-en`.
    kokoro_voice("voice-kokoro-af-heart", "Parlo Ava", "af_heart", KOKORO_EN),
    kokoro_voice("voice-kokoro-af-alloy", "Parlo Nora", "af_alloy", KOKORO_EN),
    kokoro_voice(
        "voice-kokoro-af-aoede",
        "Parlo Chloe",
        "af_aoede",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-af-bella",
        "Parlo Bella",
        "af_bella",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-af-jessica",
        "Parlo Jessica",
        "af_jessica",
        KOKORO_EN,
    ),
    kokoro_voice("voice-kokoro-af-kore", "Parlo Cora", "af_kore", KOKORO_EN),
    kokoro_voice(
        "voice-kokoro-af-nicole",
        "Parlo Nicole",
        "af_nicole",
        KOKORO_EN,
    ),
    kokoro_voice("voice-kokoro-af-nova", "Parlo Nova", "af_nova", KOKORO_EN),
    kokoro_voice(
        "voice-kokoro-af-river",
        "Parlo River",
        "af_river",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-af-sarah",
        "Parlo Sarah",
        "af_sarah",
        KOKORO_EN,
    ),
    kokoro_voice("voice-kokoro-af-sky", "Parlo Sky", "af_sky", KOKORO_EN),
    kokoro_voice("voice-kokoro-am-adam", "Parlo Adam", "am_adam", KOKORO_EN),
    kokoro_voice("voice-kokoro-am-echo", "Parlo Echo", "am_echo", KOKORO_EN),
    kokoro_voice("voice-kokoro-am-eric", "Parlo Eric", "am_eric", KOKORO_EN),
    kokoro_voice(
        "voice-kokoro-am-fenrir",
        "Parlo Finn",
        "am_fenrir",
        KOKORO_EN,
    ),
    kokoro_voice("voice-kokoro-am-liam", "Parlo Liam", "am_liam", KOKORO_EN),
    kokoro_voice(
        "voice-kokoro-am-michael",
        "Parlo Michael",
        "am_michael",
        KOKORO_EN,
    ),
    kokoro_voice("voice-kokoro-am-onyx", "Parlo Owen", "am_onyx", KOKORO_EN),
    kokoro_voice("voice-kokoro-am-puck", "Parlo Puck", "am_puck", KOKORO_EN),
    kokoro_voice("voice-kokoro-am-santa", "Parlo Nick", "am_santa", KOKORO_EN),
    kokoro_voice(
        "voice-kokoro-bf-alice",
        "Parlo Alice (British)",
        "bf_alice",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-bf-emma",
        "Parlo Emma (British)",
        "bf_emma",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-bf-isabella",
        "Parlo Isabella (British)",
        "bf_isabella",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-bf-lily",
        "Parlo Lily (British)",
        "bf_lily",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-bm-daniel",
        "Parlo Daniel (British)",
        "bm_daniel",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-bm-fable",
        "Parlo Felix (British)",
        "bm_fable",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-bm-george",
        "Parlo George (British)",
        "bm_george",
        KOKORO_EN,
    ),
    kokoro_voice(
        "voice-kokoro-bm-lewis",
        "Parlo Lewis (British)",
        "bm_lewis",
        KOKORO_EN,
    ),
    kokoro_voice("voice-kokoro-ef-dora", "Parlo Lucía", "ef_dora", KOKORO_ES),
    kokoro_voice("voice-kokoro-em-alex", "Parlo Mateo", "em_alex", KOKORO_ES),
    kokoro_voice("voice-kokoro-em-santa", "Parlo Hugo", "em_santa", KOKORO_ES),
    kokoro_voice(
        "voice-kokoro-ff-siwis",
        "Parlo Camille",
        "ff_siwis",
        KOKORO_FR,
    ),
    kokoro_voice(
        "voice-kokoro-hf-alpha",
        "Parlo Ananya",
        "hf_alpha",
        KOKORO_HI,
    ),
    kokoro_voice("voice-kokoro-hf-beta", "Parlo Priya", "hf_beta", KOKORO_HI),
    kokoro_voice(
        "voice-kokoro-hm-omega",
        "Parlo Arjun",
        "hm_omega",
        KOKORO_HI,
    ),
    kokoro_voice("voice-kokoro-hm-psi", "Parlo Rohan", "hm_psi", KOKORO_HI),
    kokoro_voice("voice-kokoro-if-sara", "Parlo Giulia", "if_sara", KOKORO_IT),
    kokoro_voice(
        "voice-kokoro-im-nicola",
        "Parlo Marco",
        "im_nicola",
        KOKORO_IT,
    ),
    kokoro_voice("voice-kokoro-jf-alpha", "Parlo Aoi", "jf_alpha", KOKORO_JA),
    kokoro_voice(
        "voice-kokoro-jf-gongitsune",
        "Parlo Hina",
        "jf_gongitsune",
        KOKORO_JA,
    ),
    kokoro_voice(
        "voice-kokoro-jf-nezumi",
        "Parlo Yui",
        "jf_nezumi",
        KOKORO_JA,
    ),
    kokoro_voice(
        "voice-kokoro-jf-tebukuro",
        "Parlo Sakura",
        "jf_tebukuro",
        KOKORO_JA,
    ),
    kokoro_voice("voice-kokoro-jm-kumo", "Parlo Haru", "jm_kumo", KOKORO_JA),
    kokoro_voice("voice-kokoro-pf-dora", "Parlo Inês", "pf_dora", KOKORO_PT),
    kokoro_voice("voice-kokoro-pm-alex", "Parlo Duarte", "pm_alex", KOKORO_PT),
    kokoro_voice(
        "voice-kokoro-pm-santa",
        "Parlo Tomás",
        "pm_santa",
        KOKORO_PT,
    ),
    kokoro_voice(
        "voice-kokoro-zf-xiaobei",
        "Parlo Mei",
        "zf_xiaobei",
        KOKORO_ZH,
    ),
    kokoro_voice(
        "voice-kokoro-zf-xiaoni",
        "Parlo Lin",
        "zf_xiaoni",
        KOKORO_ZH,
    ),
    kokoro_voice(
        "voice-kokoro-zf-xiaoxiao",
        "Parlo Xinyi",
        "zf_xiaoxiao",
        KOKORO_ZH,
    ),
    kokoro_voice(
        "voice-kokoro-zf-xiaoyi",
        "Parlo Yue",
        "zf_xiaoyi",
        KOKORO_ZH,
    ),
    kokoro_voice(
        "voice-kokoro-zm-yunjian",
        "Parlo Wei",
        "zm_yunjian",
        KOKORO_ZH,
    ),
    kokoro_voice("voice-kokoro-zm-yunxi", "Parlo Jun", "zm_yunxi", KOKORO_ZH),
    kokoro_voice(
        "voice-kokoro-zm-yunxia",
        "Parlo Hao",
        "zm_yunxia",
        KOKORO_ZH,
    ),
    kokoro_voice(
        "voice-kokoro-zm-yunyang",
        "Parlo Ming",
        "zm_yunyang",
        KOKORO_ZH,
    ),
    ModelSpec {
        id: "voice-chatterbox-en",
        name: "Chatterbox English",
        kind: "voice",
        feature: "Expressive read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["en"],
        devices: CPU,
        bytes: 3_191_966_992,
        capabilities: &["speak", "emotion", "clone"],
        source: Source::Voice("chatterbox/conds.pt"),
        default: false,
    },
    ModelSpec {
        id: "voice-xtts-multi",
        name: "XTTS-v2, seventeen languages",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CPML, non commercial weights and output; MPL-2.0 runtime",
        languages: &[
            "ar", "cs", "de", "en", "es", "fr", "hi", "hu", "it", "ja", "ko", "nl", "pl", "pt",
            "ru", "tr", "zh",
        ],
        devices: CPU,
        bytes: 2_085_769_000,
        capabilities: &["speak", "clone"],
        source: Source::Voice("xtts/model.pth"),
        default: false,
    },
    ModelSpec {
        id: "voice-qwen3-base",
        name: "Qwen3-TTS 0.6B Base",
        kind: "voice",
        feature: "Voice cloning",
        unit: Some("voice"),
        licence: "Apache-2.0",
        languages: QWEN,
        devices: CPU,
        bytes: 0,
        capabilities: &["clone"],
        source: Source::Voice("qwen3/base/config.json"),
        default: false,
    },
    qwen_voice("voice-qwen3-vivian", "Qwen3-TTS Vivian", "Vivian"),
    qwen_voice("voice-qwen3-serena", "Qwen3-TTS Serena", "Serena"),
    qwen_voice("voice-qwen3-dylan", "Qwen3-TTS Dylan", "Dylan"),
    qwen_voice("voice-qwen3-eric", "Qwen3-TTS Eric", "Eric"),
    qwen_voice("voice-qwen3-ryan", "Qwen3-TTS Ryan", "Ryan"),
    qwen_voice("voice-qwen3-aiden", "Qwen3-TTS Aiden", "Aiden"),
    qwen_voice("voice-qwen3-ono-anna", "Qwen3-TTS Ono Anna", "Ono_anna"),
    qwen_voice("voice-qwen3-sohee", "Qwen3-TTS Sohee", "Sohee"),
    qwen_voice("voice-qwen3-uncle-fu", "Qwen3-TTS Uncle Fu", "Uncle_fu"),
    ModelSpec {
        id: "voice-omnivoice",
        name: "OmniVoice, clones a reference",
        kind: "voice",
        feature: "Voice cloning",
        unit: Some("voice"),
        licence: "CC-BY-NC-4.0",
        languages: &[
            "zh", "en", "ja", "ko", "de", "fr", "es", "pt", "it", "ru", "ar", "hi", "nl", "pl",
            "tr", "vi", "th", "id", "cs", "sv", "fi", "hu", "ro", "el", "uk", "da",
        ],
        devices: CPU,
        bytes: 0,
        capabilities: &["clone"],
        source: Source::Voice("omnivoice/config.json"),
        default: false,
    },
    ModelSpec {
        id: "voice-parlo-v1",
        name: "Parlo v1",
        kind: "voice",
        feature: "Fine-tuned voice",
        unit: Some("voice"),
        licence: "CC-BY-NC-4.0, fine-tune of k2-fsa/OmniVoice",
        languages: &[
            "zh", "en", "ja", "ko", "de", "fr", "es", "pt", "it", "ru", "ar", "hi", "nl", "pl",
            "tr", "vi", "th", "id", "cs", "sv", "fi", "hu", "ro", "el", "uk", "da",
        ],
        devices: CPU,
        bytes: 0,
        capabilities: &["clone"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-fish",
        name: "Fish S2-Pro, clones a reference",
        kind: "voice",
        feature: "Voice cloning",
        unit: Some("voice"),
        licence: "Fish S2-Pro research licence",
        languages: &[
            "zh", "en", "ja", "ko", "de", "fr", "es", "pt", "it", "ru", "ar", "hi", "nl", "pl",
            "tr", "vi", "th", "id", "cs", "sv", "fi", "hu", "ro", "el", "uk", "da",
        ],
        devices: CPU,
        bytes: 0,
        capabilities: &["clone"],
        source: Source::Voice("fish/config.json"),
        default: false,
    },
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
        id: "mt-pt-en",
        name: "Portuguese to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "CC-BY-4.0",
        languages: &["pt", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("pt", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-pt",
        name: "English to Portuguese",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "CC-BY-4.0",
        languages: &["en", "pt"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "pt"),
        default: false,
    },
    ModelSpec {
        id: "mt-pt-es",
        name: "Portuguese to Spanish",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["pt", "es"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("pt", "es"),
        default: false,
    },
    ModelSpec {
        id: "mt-es-pt",
        name: "Spanish to Portuguese",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["es", "pt"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("es", "pt"),
        default: false,
    },
    ModelSpec {
        id: "mt-pt-fr",
        name: "Portuguese to French",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["pt", "fr"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("pt", "fr"),
        default: false,
    },
    ModelSpec {
        id: "mt-fr-pt",
        name: "French to Portuguese",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["fr", "pt"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("fr", "pt"),
        default: false,
    },
    ModelSpec {
        id: "mt-pt-it",
        name: "Portuguese to Italian",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["pt", "it"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("pt", "it"),
        default: false,
    },
    ModelSpec {
        id: "mt-pt-nl",
        name: "Portuguese to Dutch",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["pt", "nl"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("pt", "nl"),
        default: false,
    },
    ModelSpec {
        id: "mt-pt-ru",
        name: "Portuguese to Russian",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["pt", "ru"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("pt", "ru"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-es",
        name: "English to Spanish",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "es"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "es"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-fr",
        name: "English to French",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "fr"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "fr"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-it",
        name: "English to Italian",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "it"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "it"),
        default: false,
    },
    ModelSpec {
        id: "mt-de-en",
        name: "German to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["de", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("de", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-fr-de",
        name: "French to German",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["fr", "de"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("fr", "de"),
        default: false,
    },
    ModelSpec {
        id: "mt-es-en",
        name: "Spanish to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["es", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("es", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-pl",
        name: "English to Polish",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "pl"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "pl"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-sv",
        name: "English to Swedish",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "sv"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "sv"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-cs",
        name: "English to Czech",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "cs"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "cs"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-da",
        name: "English to Danish",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "da"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "da"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-fi",
        name: "English to Finnish",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "fi"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "fi"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-el",
        name: "English to Greek",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "el"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "el"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-ro",
        name: "English to Romanian",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "ro"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "ro"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-hu",
        name: "English to Hungarian",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "hu"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "hu"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-tr",
        name: "English to Turkish",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "tr"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "tr"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-uk",
        name: "English to Ukrainian",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "uk"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "uk"),
        default: false,
    },
    ModelSpec {
        id: "mt-en-ca",
        name: "English to Catalan",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["en", "ca"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("en", "ca"),
        default: false,
    },
    ModelSpec {
        id: "mt-pl-en",
        name: "Polish to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["pl", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("pl", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-sv-en",
        name: "Swedish to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["sv", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("sv", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-cs-en",
        name: "Czech to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["cs", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("cs", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-da-en",
        name: "Danish to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["da", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("da", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-fi-en",
        name: "Finnish to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["fi", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("fi", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-el-en",
        name: "Greek to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["el", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("el", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-ro-en",
        name: "Romanian to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["ro", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("ro", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-hu-en",
        name: "Hungarian to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["hu", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("hu", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-tr-en",
        name: "Turkish to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["tr", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("tr", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-uk-en",
        name: "Ukrainian to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["uk", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("uk", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-ca-en",
        name: "Catalan to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["ca", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("ca", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-it-en",
        name: "Italian to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["it", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("it", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-nl-en",
        name: "Dutch to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["nl", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("nl", "en"),
        default: false,
    },
    ModelSpec {
        id: "mt-ru-en",
        name: "Russian to English",
        kind: "translation",
        feature: "Translation",
        unit: Some("translation"),
        licence: "Apache-2.0",
        languages: &["ru", "en"],
        devices: CPU,
        bytes: 83_000_000,
        capabilities: &["translate"],
        source: Source::Translation("ru", "en"),
        default: false,
    },
    ModelSpec {
        id: "voice-native-pt",
        name: "Parlo's own Portuguese voice",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "AGPL-3.0-only, Parlo's own code, no model weights",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-native-en",
        name: "Parlo's own English voice",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "AGPL-3.0-only, Parlo's own code, no model weights",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-rafael",
        name: "Parlo Rafael",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-alba",
        name: "Parlo Alba",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-estelle",
        name: "Parlo Estelle",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["fr"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-giovanni",
        name: "Parlo Giovanni",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["it"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-lola",
        name: "Parlo Lola",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["es"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-juergen",
        name: "Parlo Juergen",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["de"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-daan",
        name: "Parlo Daan",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["nl"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-anna",
        name: "Parlo Anna",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-azelma",
        name: "Parlo Azelma",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-bill-boerst",
        name: "Parlo Bill",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-caro-davy",
        name: "Parlo Caro",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-charles",
        name: "Parlo Charles",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-cosette",
        name: "Parlo Cosette",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-eponine",
        name: "Parlo Eponine",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-eve",
        name: "Parlo Eve",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-fantine",
        name: "Parlo Fantine",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-george",
        name: "Parlo George",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-javert",
        name: "Parlo Javert",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-jean",
        name: "Parlo Jean",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-marius",
        name: "Parlo Marius",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-mary",
        name: "Parlo Mary",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-michael",
        name: "Parlo Michael",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-paul",
        name: "Parlo Paul",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-peter-yearsley",
        name: "Parlo Peter",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-stuart-bell",
        name: "Parlo Stuart",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pocket-vera",
        name: "Parlo Vera",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "CC-BY-4.0",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-espeak-ng-pt",
        name: "eSpeak NG Portuguese",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "GPL-3.0-or-later",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-espeak-en",
        name: "eSpeak English",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "GPL-3.0-or-later",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-flite-en",
        name: "Flite English",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "MIT-like (CMU)",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-festival-en",
        name: "Festival English",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "MIT-like (CMU)",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-pico-es",
        name: "Pico Spanish",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "Apache-2.0",
        languages: &["es"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-mimic3-en",
        name: "Mimic 3 English",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "MPL-2.0",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-mimic-en",
        name: "Mimic English",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "GPL-3.0-or-later",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-rhvoice-ru",
        name: "RHVoice Russian",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "LGPL-2.1-or-later",
        languages: &["ru"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-ekho-zh",
        name: "Ekho Mandarin",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "GPL-2.0-or-later",
        languages: &["zh"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-balcon-en",
        name: "Balcon English",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "Proprietary, free to use",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-sapi-pt",
        name: "Windows SAPI Portuguese",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "Proprietary system voice",
        languages: &["pt"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-say-en",
        name: "macOS Samantha",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "Proprietary system voice",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
    ModelSpec {
        id: "voice-coqui-en",
        name: "Coqui English",
        kind: "voice",
        feature: "Read aloud",
        unit: None,
        licence: "MPL-2.0 runtime, weights by model",
        languages: &["en"],
        devices: CPU,
        bytes: 0,
        capabilities: &["speak"],
        source: Source::Builtin,
        default: false,
    },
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
    },
];

#[cfg(test)]
pub const ENGINE_VOICES: [&str; 19] = [
    "pt", "en", "es", "fr", "de", "it", "nl", "ru", "pl", "sv", "cs", "da", "fi", "el", "ro", "hu",
    "tr", "uk", "ca",
];

/// Which part of a reference recording a cloning engine is given: the busiest
/// stretch, or the start of what was recorded. Engines differ, and so does what
/// they are handed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefWindow {
    Best,
    Head,
}

impl RefWindow {
    pub fn id(self) -> &'static str {
        match self {
            RefWindow::Best => "best-window",
            RefWindow::Head => "head",
        }
    }

    pub fn seconds(self) -> f64 {
        match self {
            RefWindow::Best => 30.0,
            RefWindow::Head => 15.0,
        }
    }
}

pub struct SynthSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub licence: &'static str,
    /// Where the full terms live. A gated engine pins this address in the
    /// acceptance receipt; a commercial engine has nothing to ask.
    pub terms: &'static str,
    pub commercial: bool,
    pub devices: &'static [&'static str],
    pub sidecar: &'static str,
    pub protocol: u8,
    pub voices: &'static [&'static str],
    pub window: RefWindow,
    pub emotion: bool,
    /// The engine builds a voice from words instead of reading with one it
    /// was given, so it declares no voice of its own.
    pub design: bool,
    pub speed: Speed,
    pub tune: Option<Tune>,
    pub default: bool,
}

#[derive(Clone, Copy)]
pub struct Tune {
    pub base: &'static str,
    pub version: &'static str,
    pub licence: &'static str,
}

/// Where the pace of a reading comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Speed {
    /// The model takes the factor itself.
    Native,
    /// The model has no pace of its own, so the client changes the rate and
    /// says so in the sample rate it returns.
    Stretched,
    /// The engine reads at one pace only, so a factor is refused by name. No
    /// engine in this build is in this state, and the refusal is written and
    /// tested against it so the next engine that cannot read at a pace has an
    /// answer ready instead of an ignored field.
    #[allow(dead_code)]
    Unsupported,
}

impl Speed {
    pub fn accepts(self) -> bool {
        !matches!(self, Speed::Unsupported)
    }
}

pub const SYNTHESIS: &[SynthSpec] = &[
    SynthSpec {
        id: "piper",
        name: "Piper",
        licence: "GPL-3.0-or-later runtime, MIT voices",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-piper",
        protocol: 1,
        voices: &[
            "voice-pt", "voice-br", "voice-en", "voice-es", "voice-fr", "voice-de", "voice-it",
            "voice-nl", "voice-ru", "voice-pl", "voice-sv", "voice-cs", "voice-da", "voice-fi",
            "voice-el", "voice-ro", "voice-hu", "voice-tr", "voice-uk", "voice-ca",
        ],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: true,
    },
    SynthSpec {
        id: "sherpa",
        name: "sherpa-onnx",
        licence: "Apache-2.0 runtime, MIT voices, GPL espeak-ng phonemes",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-sherpa",
        protocol: 1,
        voices: &["voice-sherpa-pt", "voice-sherpa-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "kokoro",
        name: "Kokoro 82M",
        licence: "Apache-2.0 weights, MIT runtime, GPL espeak-ng phonemes",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-kokoro",
        protocol: 1,
        voices: &[
            "voice-kokoro-af-heart",
            "voice-kokoro-af-alloy",
            "voice-kokoro-af-aoede",
            "voice-kokoro-af-bella",
            "voice-kokoro-af-jessica",
            "voice-kokoro-af-kore",
            "voice-kokoro-af-nicole",
            "voice-kokoro-af-nova",
            "voice-kokoro-af-river",
            "voice-kokoro-af-sarah",
            "voice-kokoro-af-sky",
            "voice-kokoro-am-adam",
            "voice-kokoro-am-echo",
            "voice-kokoro-am-eric",
            "voice-kokoro-am-fenrir",
            "voice-kokoro-am-liam",
            "voice-kokoro-am-michael",
            "voice-kokoro-am-onyx",
            "voice-kokoro-am-puck",
            "voice-kokoro-am-santa",
            "voice-kokoro-bf-alice",
            "voice-kokoro-bf-emma",
            "voice-kokoro-bf-isabella",
            "voice-kokoro-bf-lily",
            "voice-kokoro-bm-daniel",
            "voice-kokoro-bm-fable",
            "voice-kokoro-bm-george",
            "voice-kokoro-bm-lewis",
            "voice-kokoro-ef-dora",
            "voice-kokoro-em-alex",
            "voice-kokoro-em-santa",
            "voice-kokoro-ff-siwis",
            "voice-kokoro-hf-alpha",
            "voice-kokoro-hf-beta",
            "voice-kokoro-hm-omega",
            "voice-kokoro-hm-psi",
            "voice-kokoro-if-sara",
            "voice-kokoro-im-nicola",
            "voice-kokoro-jf-alpha",
            "voice-kokoro-jf-gongitsune",
            "voice-kokoro-jf-nezumi",
            "voice-kokoro-jf-tebukuro",
            "voice-kokoro-jm-kumo",
            "voice-kokoro-pf-dora",
            "voice-kokoro-pm-alex",
            "voice-kokoro-pm-santa",
            "voice-kokoro-zf-xiaobei",
            "voice-kokoro-zf-xiaoni",
            "voice-kokoro-zf-xiaoxiao",
            "voice-kokoro-zf-xiaoyi",
            "voice-kokoro-zm-yunjian",
            "voice-kokoro-zm-yunxi",
            "voice-kokoro-zm-yunxia",
            "voice-kokoro-zm-yunyang",
            "voice-kokoro-en",
        ],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "pocket",
        name: "Pocket TTS",
        licence: "MIT package, Apache-2.0 backend, CC-BY-4.0 weights",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-pocket",
        protocol: 1,
        voices: &[
            "voice-pocket-rafael",
            "voice-pocket-alba",
            "voice-pocket-estelle",
            "voice-pocket-giovanni",
            "voice-pocket-lola",
            "voice-pocket-juergen",
            "voice-pocket-daan",
            "voice-pocket-anna",
            "voice-pocket-azelma",
            "voice-pocket-bill-boerst",
            "voice-pocket-caro-davy",
            "voice-pocket-charles",
            "voice-pocket-cosette",
            "voice-pocket-eponine",
            "voice-pocket-eve",
            "voice-pocket-fantine",
            "voice-pocket-george",
            "voice-pocket-javert",
            "voice-pocket-jean",
            "voice-pocket-marius",
            "voice-pocket-mary",
            "voice-pocket-michael",
            "voice-pocket-paul",
            "voice-pocket-peter-yearsley",
            "voice-pocket-stuart-bell",
            "voice-pocket-vera",
        ],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Stretched,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "chatterbox",
        name: "Chatterbox",
        licence: "MIT weights and runtime, BSD-3 torch and librosa beside them",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-chatterbox",
        protocol: 1,
        voices: &["voice-chatterbox-en"],
        window: RefWindow::Head,
        emotion: true,
        design: false,
        speed: Speed::Stretched,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "xtts",
        name: "XTTS-v2",
        licence: "CPML weights and output, non commercial, MPL-2.0 runtime",
        terms: "https://coqui.ai/cpml",
        commercial: false,
        devices: CPU,
        sidecar: "engines/tts-xtts",
        protocol: 1,
        voices: &["voice-xtts-multi"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Stretched,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "voxcpm",
        name: "VoxCPM2",
        licence: "Apache-2.0 weights and runtime",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-voxcpm",
        protocol: 1,
        voices: &[],
        window: RefWindow::Best,
        emotion: false,
        design: true,
        speed: Speed::Stretched,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "cosyvoice",
        name: "CosyVoice 2 Instruct",
        licence: "Apache-2.0 weights and runtime",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-cosyvoice",
        protocol: 1,
        voices: &[],
        window: RefWindow::Best,
        emotion: false,
        design: true,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "native",
        name: "Parlo Native",
        licence: "AGPL-3.0-only, Parlo's own code, no model weights",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-native",
        protocol: 1,
        voices: &["voice-native-pt", "voice-native-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "espeak-ng",
        name: "eSpeak NG",
        licence: "GPL-3.0-or-later",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-espeak-ng-pt"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "espeak",
        name: "eSpeak",
        licence: "GPL-3.0-or-later",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-espeak-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "flite",
        name: "CMU Flite",
        licence: "MIT-like (CMU)",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-flite-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "festival",
        name: "Festival",
        licence: "MIT-like (CMU)",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-festival-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "pico2wave",
        name: "SVOX Pico",
        licence: "Apache-2.0",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-pico-es"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "mimic3",
        name: "Mycroft Mimic 3",
        licence: "MPL-2.0",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-mimic3-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "mimic",
        name: "Mycroft Mimic",
        licence: "GPL-3.0-or-later",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-mimic-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "rhvoice",
        name: "RHVoice",
        licence: "LGPL-2.1-or-later",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-rhvoice-ru"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "ekho",
        name: "Ekho",
        licence: "GPL-2.0-or-later",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-ekho-zh"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "balcon",
        name: "Balabolka CLI",
        licence: "Proprietary, free to use",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-balcon-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "sapi",
        name: "Windows SAPI 5",
        licence: "Proprietary system voice",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-sapi-pt"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "say",
        name: "macOS say",
        licence: "Proprietary system voice",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-say-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "coqui",
        name: "Coqui TTS",
        licence: "MPL-2.0 runtime, weights by model",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-coqui-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "kokoro-cli",
        name: "Kokoro CLI",
        licence: "Apache-2.0",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-kokoro-cli-en"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "mbrola",
        name: "MBROLA",
        licence: "Non commercial MBROLA voices",
        terms: "",
        commercial: false,
        devices: CPU,
        sidecar: "engines/tts-command",
        protocol: 1,
        voices: &["voice-mbrola-pt"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Native,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "qwen3",
        name: "Qwen3-TTS 0.6B",
        licence: "Apache-2.0 weights and runtime",
        terms: "",
        commercial: true,
        devices: CPU,
        sidecar: "engines/tts-qwen",
        protocol: 1,
        voices: &[
            "voice-qwen3-base",
            "voice-qwen3-vivian",
            "voice-qwen3-serena",
            "voice-qwen3-dylan",
            "voice-qwen3-eric",
            "voice-qwen3-ryan",
            "voice-qwen3-aiden",
            "voice-qwen3-ono-anna",
            "voice-qwen3-sohee",
            "voice-qwen3-uncle-fu",
        ],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Stretched,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "omnivoice",
        name: "OmniVoice",
        licence: "CC-BY-NC-4.0 weights, non commercial",
        terms: "https://huggingface.co/k2-fsa/OmniVoice",
        commercial: false,
        devices: CPU,
        sidecar: "engines/tts-omnivoice",
        protocol: 1,
        voices: &["voice-omnivoice"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Stretched,
        tune: None,
        default: false,
    },
    SynthSpec {
        id: "parlo-v1",
        name: "Parlo v1",
        licence: "CC-BY-NC-4.0 tune of k2-fsa/OmniVoice, non commercial",
        terms: "https://huggingface.co/k2-fsa/OmniVoice",
        commercial: false,
        devices: CPU,
        sidecar: "engines/tts-parlo-v1",
        protocol: 1,
        voices: &["voice-parlo-v1"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Stretched,
        tune: Some(Tune {
            base: "k2-fsa/OmniVoice",
            version: "v1",
            licence: "CC-BY-NC-4.0",
        }),
        default: false,
    },
    SynthSpec {
        id: "fish",
        name: "Fish S2-Pro",
        licence: "Fish S2-Pro research licence, non commercial",
        terms: "https://huggingface.co/fishaudio/s2-pro",
        commercial: false,
        devices: CPU,
        sidecar: "engines/tts-fish",
        protocol: 1,
        voices: &["voice-fish"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: Speed::Stretched,
        tune: None,
        default: false,
    },
];

const FLAGS: &[(&str, &str)] = &[
    ("chatterbox", "PARLO_TTS_EXPRESSIVE"),
    ("xtts", "PARLO_TTS_MULTILINGUAL"),
    ("voxcpm", "PARLO_TTS_DESIGN"),
    ("cosyvoice", "PARLO_TTS_DESIGN"),
    ("qwen3", "PARLO_TTS_QWEN"),
    ("omnivoice", "PARLO_TTS_OMNIVOICE"),
    ("parlo-v1", "PARLO_TTS_PARLO_V1"),
    ("fish", "PARLO_TTS_FISH"),
];

pub fn flag_for(engine: &str) -> Option<&'static str> {
    FLAGS
        .iter()
        .find(|(id, _)| *id == engine)
        .map(|(_, flag)| *flag)
}

pub fn switched_on(value: Option<&str>) -> bool {
    match value {
        Some(setting) => !setting.is_empty() && setting != "0",
        None => false,
    }
}

pub fn tier(engine: &SynthSpec) -> &'static str {
    if engine.emotion {
        "expressive"
    } else if engine.cloning() {
        "clone"
    } else {
        "read"
    }
}

pub fn enabled(engine: &SynthSpec) -> bool {
    match flag_for(engine.id) {
        Some(flag) => {
            switched_on(std::env::var(flag).ok().as_deref()) || crate::licence::switch_on(engine.id)
        }
        None => true,
    }
}

impl SynthSpec {
    pub fn cloning(&self) -> bool {
        self.voices
            .iter()
            .filter_map(|id| model(id))
            .any(|spec| spec.capabilities.contains(&"clone"))
    }
}

pub fn model(id: &str) -> Option<&'static ModelSpec> {
    MODELS.iter().find(|spec| spec.id == id)
}

pub fn carrier(unit: &str) -> Option<&'static str> {
    match model(unit).map(|spec| spec.source) {
        Some(Source::Preset(file, _)) => MODELS
            .iter()
            .find(|spec| matches!(spec.source, Source::Voice(other) if other == file))
            .map(|spec| spec.id),
        _ => None,
    }
}

pub fn engine_of(voice: &str) -> Option<&'static SynthSpec> {
    SYNTHESIS
        .iter()
        .find(|engine| engine.voices.contains(&voice))
}

pub fn engine(id: &str) -> Option<&'static SynthSpec> {
    SYNTHESIS.iter().find(|engine| engine.id == id)
}

impl SynthSpec {
    pub fn languages(&self) -> Vec<&'static str> {
        let mut languages: Vec<&'static str> = self
            .voices
            .iter()
            .filter_map(|id| model(id))
            .flat_map(|spec| spec.languages.iter().copied())
            .collect();
        languages.sort_unstable();
        languages.dedup();
        languages
    }
}

pub fn remaining_units() -> Vec<&'static str> {
    MODELS
        .iter()
        .filter(|spec| {
            matches!(
                spec.source,
                Source::Voice(_) | Source::Translation(_, _) | Source::Speaker(_)
            )
        })
        .filter(|spec| !non_commercial(spec.id))
        .map(|spec| spec.id)
        .collect()
}

pub fn non_commercial(id: &str) -> bool {
    engine_of(id).is_some_and(|engine| !engine.commercial)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_has_a_unique_id_and_a_licence() {
        let mut ids: Vec<&str> = MODELS.iter().map(|spec| spec.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), MODELS.len());
        assert!(MODELS.iter().all(|spec| !spec.licence.trim().is_empty()));
        assert!(MODELS.iter().all(|spec| !spec.languages.is_empty()));
    }

    #[test]
    fn every_language_parlo_translates_to_has_a_voice() {
        for spec in MODELS.iter().filter(|spec| spec.kind == "translation") {
            if let Source::Translation(_, target) = spec.source {
                assert!(
                    MODELS
                        .iter()
                        .any(|voice| voice.kind == "voice" && voice.languages == [target]),
                    "{target} has no voice to read it aloud"
                );
            }
        }
    }

    #[test]
    fn every_voice_can_be_downloaded() {
        let catalogue = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../engines/cascade/scripts/setup_models.py"),
        )
        .expect("the model setup script");
        for spec in MODELS.iter().filter(|spec| spec.kind == "voice") {
            if let Source::Voice(file) = spec.source {
                let name = file
                    .rsplit('/')
                    .next()
                    .unwrap_or(file)
                    .trim_end_matches(".onnx");
                assert!(catalogue.contains(name), "{name} is not in the catalogue");
            }
        }
    }

    #[test]
    fn the_shared_voices_are_the_ones_the_engine_picks_itself() {
        let engine = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../engines/cascade/parlo_cascade/engine.py"),
        )
        .expect("the cascade engine");
        let table = engine
            .split("VOICES = {")
            .nth(1)
            .expect("the voice table")
            .split('}')
            .next()
            .expect("a closed voice table");
        let mut languages: Vec<&str> = table
            .lines()
            .filter_map(|line| line.split('"').nth(1))
            .collect();
        let mut expected = ENGINE_VOICES.to_vec();
        languages.sort_unstable();
        expected.sort_unstable();
        assert_eq!(languages, expected, "{table}");
    }

    #[test]
    fn exactly_one_model_is_the_dictation_default() {
        assert_eq!(MODELS.iter().filter(|spec| spec.default).count(), 1);
        assert_eq!(
            MODELS.iter().find(|spec| spec.default).map(|spec| spec.id),
            Some("parakeet")
        );
    }

    #[test]
    fn every_synthesis_voice_is_a_declared_voice_model() {
        for engine in SYNTHESIS {
            assert!(
                engine.design || !engine.voices.is_empty(),
                "{} has no voices and designs none",
                engine.id
            );
            for voice in engine.voices {
                let spec = model(voice).unwrap_or_else(|| panic!("{voice} is not a model"));
                assert_eq!(spec.kind, "voice", "{voice} is not a voice");
            }
        }
    }

    #[test]
    fn every_voice_model_belongs_to_one_synthesis_engine() {
        for spec in MODELS.iter().filter(|spec| spec.kind == "voice") {
            let owners = SYNTHESIS
                .iter()
                .filter(|engine| engine.voices.contains(&spec.id))
                .count();
            assert_eq!(owners, 1, "{} has {owners} synthesis engines", spec.id);
        }
    }

    #[test]
    fn the_engines_that_clone_wait_behind_a_switch() {
        let switched: Vec<&str> = SYNTHESIS
            .iter()
            .filter(|engine| flag_for(engine.id).is_some())
            .map(|engine| engine.id)
            .collect();
        assert_eq!(
            switched,
            [
                "chatterbox",
                "xtts",
                "voxcpm",
                "cosyvoice",
                "qwen3",
                "omnivoice",
                "parlo-v1",
                "fish"
            ]
        );
        assert_eq!(flag_for("chatterbox"), Some("PARLO_TTS_EXPRESSIVE"));
        assert_eq!(flag_for("xtts"), Some("PARLO_TTS_MULTILINGUAL"));
        assert_eq!(flag_for("voxcpm"), Some("PARLO_TTS_DESIGN"));
        assert_eq!(flag_for("cosyvoice"), Some("PARLO_TTS_DESIGN"));
        assert_eq!(flag_for("qwen3"), Some("PARLO_TTS_QWEN"));
        assert_eq!(flag_for("omnivoice"), Some("PARLO_TTS_OMNIVOICE"));
        assert_eq!(flag_for("fish"), Some("PARLO_TTS_FISH"));
        assert_eq!(flag_for("parlo-v1"), Some("PARLO_TTS_PARLO_V1"));
        assert!(!switched_on(None), "an unset switch keeps the engine off");
        assert!(!switched_on(Some("0")), "zero keeps the engine off");
        assert!(!switched_on(Some("")), "an empty value keeps it off");
        assert!(switched_on(Some("1")));
    }

    #[test]
    fn a_cloning_engine_declares_it_and_the_others_do_not() {
        let cloning: Vec<&str> = SYNTHESIS
            .iter()
            .filter(|engine| engine.cloning())
            .map(|engine| engine.id)
            .collect();
        assert_eq!(
            cloning,
            [
                "chatterbox",
                "xtts",
                "qwen3",
                "omnivoice",
                "parlo-v1",
                "fish"
            ]
        );
        for engine in SYNTHESIS.iter().filter(|engine| engine.cloning()) {
            assert!(!engine.default, "{} clones and is the default", engine.id);
        }
    }

    #[test]
    fn a_tuned_engine_names_its_base_version_and_licence() {
        let tune = engine("parlo-v1")
            .and_then(|engine| engine.tune)
            .expect("parlo v1 is a tune");
        assert_eq!(tune.base, "k2-fsa/OmniVoice");
        assert_eq!(tune.version, "v1");
        assert_eq!(tune.licence, "CC-BY-NC-4.0");
        assert!(SYNTHESIS
            .iter()
            .filter(|engine| engine.id != "parlo-v1")
            .all(|engine| engine.tune.is_none()));
    }

    #[test]
    fn exactly_one_synthesis_engine_is_the_default() {
        assert_eq!(SYNTHESIS.iter().filter(|engine| engine.default).count(), 1);
    }

    #[test]
    fn every_synthesis_engine_names_its_sidecar_and_protocol() {
        for engine in SYNTHESIS {
            assert!(engine.protocol >= 1, "{} has no protocol", engine.id);
            assert!(!engine.licence.trim().is_empty());
            let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(engine.sidecar);
            assert!(
                directory.is_dir(),
                "{} has no sidecar at {}",
                engine.id,
                directory.display()
            );
        }
    }

    #[test]
    fn exactly_one_pipeline_is_the_default() {
        assert_eq!(PIPELINES.iter().filter(|spec| spec.default).count(), 1);
        assert_eq!(
            PIPELINES
                .iter()
                .find(|spec| spec.default)
                .map(|spec| spec.id),
            Some("cascade")
        );
    }

    #[test]
    fn the_portuguese_voice_is_european() {
        let spec = model("voice-pt").expect("a Portuguese voice is offered");
        match spec.source {
            Source::Voice(file) => assert_eq!(file, "pt_PT-tugão-medium.onnx"),
            _ => panic!("the Portuguese voice must point at a file"),
        }
    }

    fn manifests() -> Vec<serde_json::Value> {
        let directory =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog/manifests");
        let entries = std::fs::read_dir(&directory)
            .unwrap_or_else(|error| panic!("{} could not be read: {error}", directory.display()));
        let mut manifests: Vec<serde_json::Value> = entries
            .flatten()
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
            .map(|entry| {
                let text = std::fs::read_to_string(entry.path()).expect("a manifest file");
                serde_json::from_str(&text).expect("a manifest in json")
            })
            .collect();
        manifests.sort_by_key(|entry| entry["id"].as_str().unwrap_or_default().to_string());
        manifests
    }

    #[test]
    fn the_kokoro_presets_are_the_fifty_four_the_model_ships() {
        let presets: Vec<&ModelSpec> = MODELS
            .iter()
            .filter(|spec| matches!(spec.source, Source::Preset("kokoro-v1.0.onnx", _)))
            .collect();
        assert_eq!(presets.len(), 54);
        let mut ids: Vec<&str> = presets.iter().map(|spec| spec.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 54);
        assert!(presets.iter().all(|spec| spec.bytes == 0));
        assert!(presets
            .iter()
            .all(|spec| matches!(spec.source, Source::Preset("kokoro-v1.0.onnx", _))));
        let languages: std::collections::BTreeSet<&str> = presets
            .iter()
            .flat_map(|spec| spec.languages.iter().copied())
            .collect();
        let expected: std::collections::BTreeSet<&str> =
            ["en", "es", "fr", "hi", "it", "ja", "pt", "zh"]
                .into_iter()
                .collect();
        assert_eq!(languages, expected);
    }

    #[test]
    fn every_kokoro_preset_reads_the_language_its_speaker_begins_with() {
        for spec in MODELS
            .iter()
            .filter(|spec| matches!(spec.source, Source::Preset("kokoro-v1.0.onnx", _)))
        {
            let Source::Preset(_, speaker) = spec.source else {
                continue;
            };
            let expected = match speaker.as_bytes()[0] {
                b'a' | b'b' => "en",
                b'e' => "es",
                b'f' => "fr",
                b'h' => "hi",
                b'i' => "it",
                b'j' => "ja",
                b'p' => "pt",
                b'z' => "zh",
                other => panic!("{} is not a Kokoro language letter", other as char),
            };
            assert_eq!(spec.languages, &[expected][..], "{}", spec.id);
        }
    }

    #[test]
    fn a_kokoro_preset_is_installed_through_the_row_that_owns_the_file() {
        assert_eq!(carrier("voice-kokoro-pf-dora"), Some("voice-kokoro-en"));
        assert_eq!(carrier("voice-kokoro-af-heart"), Some("voice-kokoro-en"));
        assert_eq!(carrier("voice-kokoro-en"), None);
        assert_eq!(carrier("voice-pt"), None);
    }

    #[test]
    fn every_declared_voice_has_a_manifest() {
        let named: Vec<String> = manifests()
            .iter()
            .filter(|entry| entry["task"] == "tts")
            .filter_map(|entry| entry["files"][0]["name"].as_str().map(str::to_string))
            .collect();
        let missing: Vec<&str> = MODELS
            .iter()
            .filter(|spec| spec.kind == "voice")
            .filter_map(|spec| match spec.source {
                Source::Voice(file) => Some((spec.id, file)),
                _ => None,
            })
            .filter(|(_, file)| !named.iter().any(|name| name == file))
            .map(|(id, _)| id)
            .collect();
        assert!(
            missing.is_empty(),
            "{} declared with no manifest to install",
            missing.join(", ")
        );
    }

    #[test]
    fn the_remaining_units_cover_voices_pairs_and_speakers() {
        let units = remaining_units();
        assert!(units.contains(&"voice-en"));
        assert!(units.contains(&"mt-pt-en"));
        assert!(units.contains(&"speakers"));
        assert!(!units.contains(&"parakeet"));
        assert!(!units.contains(&"whisper"));
        assert!(
            !units.contains(&"voice-xtts-multi"),
            "a non commercial voice is never downloaded unasked"
        );
        assert!(non_commercial("voice-xtts-multi"));
        assert!(!non_commercial("voice-pt"));
        assert!(!non_commercial("parakeet"));
    }

    #[test]
    fn two_engines_build_a_voice_from_words_under_a_permissive_licence() {
        let designing: Vec<&str> = SYNTHESIS
            .iter()
            .filter(|engine| engine.design)
            .map(|engine| engine.id)
            .collect();
        assert_eq!(designing, vec!["voxcpm", "cosyvoice"]);
        for engine in SYNTHESIS.iter().filter(|engine| engine.design) {
            assert!(
                engine.voices.is_empty(),
                "{} designs its voice, so it declares none",
                engine.id
            );
            assert!(
                engine.commercial,
                "{} may not be offered if its words cannot be sold",
                engine.id
            );
            assert!(!engine.default, "{} is never the default reader", engine.id);
        }
        assert!(SYNTHESIS
            .iter()
            .filter(|engine| !engine.design)
            .all(|engine| !engine.voices.is_empty()));
    }

    fn repo(path: &str) -> String {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path);
        std::fs::read_to_string(&file)
            .unwrap_or_else(|error| panic!("{} could not be read: {error}", file.display()))
    }

    fn repo_root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn every_engine_is_named_and_measured_in_the_docs() {
        let engines = repo("docs/ENGINES.md").to_lowercase();
        let benchmarks = repo("docs/BENCHMARKS.md").to_lowercase();
        let mut missing: Vec<String> = Vec::new();
        for engine in SYNTHESIS {
            if !engines.contains(engine.id) {
                missing.push(format!(
                    "{} is in the registry and not in docs/ENGINES.md",
                    engine.id
                ));
            }
            if !benchmarks.contains(engine.id) {
                missing.push(format!(
                    "{} has no row in docs/BENCHMARKS.md, and a new engine ships not measured until one exists",
                    engine.id
                ));
            }
        }
        assert!(missing.is_empty(), "{}", missing.join("\n"));
    }

    #[test]
    fn every_engine_says_what_it_does_with_a_voice() {
        let find = |id: &str| SYNTHESIS.iter().find(|engine| engine.id == id).unwrap();
        assert_eq!(tier(find("piper")), "read");
        assert_eq!(tier(find("kokoro")), "read");
        assert_eq!(tier(find("chatterbox")), "expressive");
        assert_eq!(tier(find("xtts")), "clone");
        for engine in SYNTHESIS {
            assert!(
                ["read", "expressive", "clone"].contains(&tier(engine)),
                "{} has no tier",
                engine.id
            );
        }
    }

    #[test]
    fn an_engine_and_its_adapter_folder_never_drift_apart() {
        let mut missing: Vec<String> = docs_adapters(&repo("docs/ENGINES.md"))
            .into_iter()
            .filter(|adapter| {
                !SYNTHESIS
                    .iter()
                    .any(|engine| engine.sidecar.ends_with(adapter.as_str()))
            })
            .map(|adapter| {
                format!("docs/ENGINES.md names engines/{adapter} and no engine declares it")
            })
            .collect();
        for engine in SYNTHESIS {
            if !repo_root().join(engine.sidecar).is_dir() {
                missing.push(format!(
                    "{} names {} and that folder is not in the tree",
                    engine.id, engine.sidecar
                ));
            }
        }
        assert!(missing.is_empty(), "{}", missing.join("\n"));
    }

    fn docs_adapters(docs: &str) -> Vec<String> {
        let mut adapters: Vec<String> = Vec::new();
        for (at, _) in docs.match_indices("engines/tts-") {
            let name: String = docs[at + "engines/".len()..]
                .chars()
                .take_while(|character| character.is_ascii_alphanumeric() || *character == '-')
                .collect();
            if !adapters.contains(&name) {
                adapters.push(name);
            }
        }
        adapters
    }

    #[test]
    fn an_adapter_the_docs_name_is_found_even_when_no_engine_declares_it() {
        let found = docs_adapters("it runs in `engines/tts-piper` and `engines/tts-ghost`");
        assert_eq!(found, vec!["tts-piper", "tts-ghost"]);
        assert!(SYNTHESIS
            .iter()
            .any(|engine| engine.sidecar == "engines/tts-piper"));
        assert!(!SYNTHESIS
            .iter()
            .any(|engine| engine.sidecar == "engines/tts-ghost"));
    }
}
