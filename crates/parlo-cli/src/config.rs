// SPDX-License-Identifier: AGPL-3.0-only
pub use parlo_core::settings::{data_root, load, path, save};

/// Hands the Hugging Face token from the settings to an engine that may have to
/// fetch gated weights, and leaves a run without a token untouched.
pub fn apply_huggingface(command: &mut std::process::Command) {
    let config = load();
    let token = config.hf_token.trim();
    if token.is_empty() {
        return;
    }
    command
        .env("HF_TOKEN", token)
        .env("HUGGING_FACE_HUB_TOKEN", token);
}

#[cfg(test)]
pub use parlo_core::settings::Config;

pub const RECOGNISERS: [&str; 23] = [
    "parakeet",
    "parakeet-v2",
    "moonshine-base",
    "moonshine-tiny",
    "sensevoice",
    "whisper-torch-large-v3-turbo",
    "whisper-torch-large-v3",
    "whisperx",
    "whispercpp",
    "sherpa-whisper-tiny",
    "whisper",
    "whisper-tiny",
    "whisper-small",
    "whisper-medium",
    "whisper-large-v2",
    "whisper-large-v3",
    "whisper-large-v3-turbo",
    "whisper-distil-large-v3",
    "sherpa-stream-en",
    "sherpa-stream-paraformer",
    "sherpa-stream-zh",
    "sherpa-stream-zh-en",
    "remote",
];

/// What the engine is started with for a recogniser named in the settings:
/// the backend and, for Whisper, the size faster-whisper loads.
pub fn recogniser(id: &str) -> (&'static str, Option<&'static str>) {
    match id {
        "parakeet" => ("parakeet", None),
        "parakeet-v2" => ("parakeet-v2", None),
        "moonshine-base" => ("moonshine", Some("base")),
        "moonshine-tiny" => ("moonshine", Some("tiny")),
        "sensevoice" => ("sensevoice", None),
        "whisper-torch-large-v3-turbo" => ("torch-whisper", Some("large-v3-turbo")),
        "whisper-torch-large-v3" => ("torch-whisper", Some("large-v3")),
        "whisperx" => ("whisperx", Some("base")),
        "whispercpp" => ("whispercpp", None),
        "sherpa-whisper-tiny" => ("sherpa-whisper", None),
        "remote" => ("remote", None),
        "sherpa-stream-en"
        | "sherpa-stream-paraformer"
        | "sherpa-stream-zh"
        | "sherpa-stream-zh-en" => ("stream", None),
        "whisper-tiny" => ("whisper", Some("tiny")),
        "whisper-small" => ("whisper", Some("small")),
        "whisper-medium" => ("whisper", Some("medium")),
        "whisper-large-v2" => ("whisper", Some("large-v2")),
        "whisper-large-v3" => ("whisper", Some("large-v3")),
        "whisper-large-v3-turbo" => ("whisper", Some("large-v3-turbo")),
        "whisper-distil-large-v3" => ("whisper", Some("distil-large-v3")),
        _ => ("whisper", Some("base")),
    }
}

/// The variables a sidecar is started with so the chosen recogniser is the one
/// that runs, whichever family it belongs to.
pub fn engine_variables(chosen: &str) -> Vec<(&'static str, String)> {
    let (backend, size) = recogniser(chosen);
    let mut pairs = vec![("PARLO_CASCADE_STT", backend.to_string())];
    if let Some(size) = size {
        pairs.push(("PARLO_CASCADE_MODEL", size.to_string()));
    }
    if let Some(folder) = stream_model(chosen) {
        pairs.push(("PARLO_CASCADE_STREAM_MODEL", folder.to_string()));
    }
    pairs
}

/// The address, model and key an OpenAI compatible server is reached with,
/// leaving out every empty field so the engine can tell what was set.
pub fn remote_variables(config: &parlo_core::settings::Config) -> Vec<(&'static str, String)> {
    let mut pairs = Vec::new();
    for (name, value) in [
        ("PARLO_CASCADE_REMOTE_URL", &config.stt_url),
        ("PARLO_CASCADE_REMOTE_MODEL", &config.stt_model),
        ("PARLO_CASCADE_REMOTE_KEY", &config.stt_key),
    ] {
        let value = value.trim();
        if !value.is_empty() {
            pairs.push((name, value.to_string()));
        }
    }
    pairs
}

/// The folder a streaming recogniser reads its weights from, or nothing for a
/// recogniser that is loaded by another runtime.
pub fn stream_model(id: &str) -> Option<&'static str> {
    match id {
        "sherpa-stream-en" => Some("en"),
        "sherpa-stream-paraformer" => Some("paraformer"),
        "sherpa-stream-zh" => Some("zh"),
        "sherpa-stream-zh-en" => Some("zh-en"),
        _ => None,
    }
}

pub fn check_stt(value: &str) -> Result<(), String> {
    if RECOGNISERS.contains(&value) {
        Ok(())
    } else {
        Err(format!(
            "unknown recogniser {value}, expected one of {}",
            RECOGNISERS.join(", ")
        ))
    }
}

pub fn check_language(value: &str) -> bool {
    value.len() == 2
        && value
            .chars()
            .all(|character| character.is_ascii_alphabetic())
}

pub fn check_microphone(value: &str) -> Result<String, String> {
    let wanted = value.trim();
    if wanted.is_empty() || matches!(wanted.to_ascii_lowercase().as_str(), "default" | "auto") {
        return Ok(String::new());
    }
    if wanted.chars().count() > 120 {
        return Err("that microphone name is longer than Parlo can store".to_string());
    }
    if wanted.chars().any(char::is_control) {
        return Err("that microphone name has characters Parlo cannot use".to_string());
    }
    Ok(wanted.to_string())
}

pub fn check_pair(from: &str, to: &str) -> Result<(), String> {
    for (value, label) in [(from, "--from"), (to, "--to")] {
        if value.len() != 2
            || !value
                .chars()
                .all(|character| character.is_ascii_alphabetic())
        {
            return Err(format!(
                "{label} needs a two letter language code, got {value}"
            ));
        }
    }
    if from.eq_ignore_ascii_case(to) {
        return Err("the source and target language must differ".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_recogniser_the_settings_accept_has_a_model() {
        for id in RECOGNISERS.iter().filter(|id| **id != "remote") {
            assert!(
                crate::registry::model(id).is_some(),
                "{id} is accepted and not declared in MODELS"
            );
        }
    }

    #[test]
    fn a_recogniser_reaches_the_engine_as_a_backend_and_a_size() {
        assert_eq!(recogniser("parakeet"), ("parakeet", None));
        assert_eq!(recogniser("whisper"), ("whisper", Some("base")));
        assert_eq!(recogniser("whisper-tiny"), ("whisper", Some("tiny")));
        assert_eq!(
            recogniser("whisper-large-v3"),
            ("whisper", Some("large-v3"))
        );
        assert_eq!(recogniser("moonshine-base"), ("moonshine", Some("base")));
        assert_eq!(
            recogniser("whisper-torch-large-v3"),
            ("torch-whisper", Some("large-v3"))
        );
        assert_eq!(recogniser("sherpa-stream-en"), ("stream", None));
        assert_eq!(recogniser("sherpa-whisper-tiny"), ("sherpa-whisper", None));
        assert_eq!(recogniser("remote"), ("remote", None));
    }

    #[test]
    fn a_remote_server_hands_over_only_the_fields_that_are_set() {
        let config = Config {
            stt_url: " http://127.0.0.1:8000/v1 ".to_string(),
            stt_model: "whisper-1".to_string(),
            ..Config::default()
        };
        assert_eq!(
            remote_variables(&config),
            vec![
                (
                    "PARLO_CASCADE_REMOTE_URL",
                    "http://127.0.0.1:8000/v1".to_string()
                ),
                ("PARLO_CASCADE_REMOTE_MODEL", "whisper-1".to_string()),
            ]
        );
    }

    #[test]
    fn the_chosen_recogniser_is_what_the_engine_is_told_to_load() {
        assert_eq!(
            engine_variables("sherpa-stream-zh-en"),
            vec![
                ("PARLO_CASCADE_STT", "stream".to_string()),
                ("PARLO_CASCADE_STREAM_MODEL", "zh-en".to_string()),
            ]
        );
        assert_eq!(
            engine_variables("whisper-distil-large-v3"),
            vec![
                ("PARLO_CASCADE_STT", "whisper".to_string()),
                ("PARLO_CASCADE_MODEL", "distil-large-v3".to_string()),
            ]
        );
        assert_eq!(
            engine_variables("parakeet"),
            vec![("PARLO_CASCADE_STT", "parakeet".to_string())]
        );
    }

    #[test]
    fn a_streaming_recogniser_names_the_folder_it_reads() {
        assert_eq!(stream_model("sherpa-stream-en"), Some("en"));
        assert_eq!(stream_model("sherpa-stream-zh-en"), Some("zh-en"));
        assert_eq!(stream_model("sherpa-stream-zh"), Some("zh"));
        assert_eq!(stream_model("sherpa-stream-paraformer"), Some("paraformer"));
        assert_eq!(stream_model("parakeet"), None);
    }

    #[test]
    fn defaults_match_the_documented_pair() {
        let config = Config::default();
        assert_eq!(config.engine, "cascade");
        assert_eq!(config.from, "en");
        assert_eq!(config.to, "pt");
        assert_eq!(config.port, 8787);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let config: Config = serde_json::from_str("{\"port\": 9000}").unwrap();
        assert_eq!(config.port, 9000);
        assert_eq!(config.engine, "cascade");
    }

    #[test]
    fn round_trips_through_json() {
        let config = Config {
            engine: "sidecar".to_string(),
            stt: "whisper".to_string(),
            from: "en".to_string(),
            to: "pt".to_string(),
            translation: String::new(),
            mode: "maximo".to_string(),
            translation_provider: String::new(),
            translation_key: String::new(),
            translation_keys: Default::default(),
            translation_regions: Default::default(),
            translation_url: String::new(),
            translation_model: String::new(),
            translation_online: false,
            write: "pt".to_string(),
            style: String::new(),
            profiles: Default::default(),
            snippets: Default::default(),
            shortcut: "Ctrl+Shift+D".to_string(),
            hands_free: "Ctrl+Alt+Shift+D".to_string(),
            captions: "Ctrl+Alt+C".to_string(),
            command: "Ctrl+Alt+M".to_string(),
            meeting: "Ctrl+Alt+Shift+M".to_string(),
            copy_shortcut: "Ctrl+Alt+F10".to_string(),
            translate_shortcut: "Ctrl+Alt+T".to_string(),
            undo: "Ctrl+Alt+Z".to_string(),
            name: "Ana".to_string(),
            auto_language: true,
            languages: vec!["pt".to_string(), "en".to_string()],
            history_days: 30,
            history_keep: 0,
            sounds: true,
            sound_volume: 0.6,
            port: 9100,
            update_channel: "stable".to_string(),
            share: false,
            share_pin: String::new(),
            share_port: 8788,
            remote_url: String::new(),
            remote_token: String::new(),
            remote_ca: String::new(),
            hf_token: String::new(),
            stt_url: String::new(),
            stt_model: String::new(),
            stt_key: String::new(),
            locale: "en".to_string(),
            device: Some(2),
            compute: "auto".to_string(),
            inference: "auto".to_string(),
            microphone: "Microphone Array".to_string(),
            always_on: true,
            trailing_space: true,
            submit: true,
            mute_playing: true,
            hold_threshold_ms: 300,
            tap_records: true,
            insert_mode: "paste".to_string(),
            live_type: true,
            start_hidden: true,
            fillers: vec!["basically".to_string()],
            dictation_enabled: false,
            remove_fillers: false,
            apply_corrections: false,
            preserve_technical: false,
            echo_cancel: false,
            compact_island: false,
            voice_previews: true,
            whats_new_seen: "0.8.0".to_string(),

            vad: "silero".to_string(),
            engine_devices: Default::default(),
            unload: 5,
            chunk: 10,
            silence_db: -45.0,
            writer_device: String::new(),
            writer_actions: true,
            writer: false,
            writer_review: false,
            voice_steps: 32,
            voice_guidance: 2.0,
            voice_class_temperature: 0.0,
            voice_chunk: 0.0,
            manage_memory: true,
            policies: Default::default(),
            switches: Default::default(),
            acceptances: Default::default(),
            models_dir: String::new(),
            intelligence: Default::default(),
            features: Default::default(),
        };
        let text = serde_json::to_string(&config).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&text).unwrap(), config);
    }

    #[test]
    fn accepts_only_two_letter_pairs_that_differ() {
        assert!(check_pair("pt", "en").is_ok());
        assert!(check_pair("pt", "pt").is_err());
        assert!(check_pair("pt", "eng").is_err());
        assert!(check_pair("p1", "en").is_err());
    }

    #[test]
    fn accepts_only_two_letter_languages() {
        assert!(check_language("en"));
        assert!(!check_language(""));
        assert!(!check_language("eng"));
        assert!(!check_language("e1"));
    }

    #[test]
    fn a_microphone_name_is_trimmed_and_defaults_are_empty() {
        assert_eq!(check_microphone("  ").unwrap(), "");
        assert_eq!(check_microphone("Default").unwrap(), "");
        assert_eq!(
            check_microphone("  Microphone Array ").unwrap(),
            "Microphone Array"
        );
    }

    #[test]
    fn a_microphone_name_is_bounded_and_printable() {
        assert!(check_microphone(&"m".repeat(121)).is_err());
        assert!(check_microphone("a\tb").is_err());
    }

    #[test]
    fn accepts_only_known_recognisers() {
        assert!(check_stt("parakeet").is_ok());
        assert!(check_stt("whisper").is_ok());
        assert!(check_stt("hibiki").is_err());
    }

    #[test]
    fn the_path_ends_in_config_json() {
        assert!(path().ends_with("config.json"));
    }
}
