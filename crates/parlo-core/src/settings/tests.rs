use super::*;

#[test]
fn a_marker_beside_the_executable_keeps_the_data_there() {
    let folder = std::env::temp_dir().join(format!("parlo-portable-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let exe = folder.join("parlo.exe");
    assert_eq!(portable_root(&exe), None);
    fs::write(folder.join("parlo.portable"), b"").unwrap();
    assert_eq!(portable_root(&exe), Some(folder.join("parlo-data")));
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn features_start_on_and_round_trip() {
    let features = Features::default();
    assert!(features.translation && features.voice && features.captions);
    let text = serde_json::to_string(&features).unwrap();
    assert_eq!(serde_json::from_str::<Features>(&text).unwrap(), features);
}

#[test]
fn a_config_without_features_keeps_them_on() {
    let config: Config = serde_json::from_str("{\"port\": 9000}").unwrap();
    assert!(config.features.translation);
}

#[test]
fn defaults_carry_the_documented_shortcut() {
    assert_eq!(Config::default().shortcut, DEFAULT_SHORTCUT);
}

#[test]
fn the_defaults_carry_the_three_documented_shortcuts() {
    let config = Config::default();
    assert_eq!(config.hands_free, DEFAULT_HANDS_FREE);
    assert_eq!(config.captions, DEFAULT_CAPTIONS);
}

#[test]
fn a_profile_carries_its_punctuation_for_that_program() {
    let config: Config = serde_json::from_str(
        "{\"profiles\": {\"code\": {\"style\": \"casual\", \"punctuation\": \"off\"}}}",
    )
    .unwrap();
    let profile = config.profiles.get("code").unwrap();
    assert_eq!(profile.style, "casual");
    assert_eq!(profile.punctuation_or_auto(), "off");
}

#[test]
fn a_profile_keeps_the_microphone_it_names() {
    let config: Config = serde_json::from_str(
        "{\"profiles\": {\"chat\": {\"style\": \"formal\", \"input\": \"Headset Mic\"}}}",
    )
    .unwrap();
    assert_eq!(config.profiles.get("chat").unwrap().input, "Headset Mic");
}

#[test]
fn always_listening_is_off_and_the_microphone_is_free_until_chosen() {
    let config = Config::default();
    assert!(!config.always_on);
    assert!(config.microphone.is_empty());
    let stored: Config =
        serde_json::from_str("{\"always_on\": true, \"microphone\": \"Cable Output\"}").unwrap();
    assert!(stored.always_on);
    assert_eq!(stored.microphone, "Cable Output");
}

#[test]
fn a_short_profile_form_keeps_the_punctuation() {
    let config: Config = serde_json::from_str("{\"profiles\": {\"chat\": \"formal\"}}").unwrap();
    let profile = config.profiles.get("chat").unwrap();
    assert_eq!(profile.style, "formal");
    assert_eq!(profile.punctuation_or_auto(), "auto");
    let text = serde_json::to_string(profile).unwrap();
    assert_eq!(serde_json::from_str::<Profile>(&text).unwrap(), *profile);
}

#[test]
fn an_older_config_keeps_the_hands_free_and_captions_defaults() {
    let config: Config = serde_json::from_str("{\"shortcut\": \"Ctrl+Alt+K\"}").unwrap();
    assert_eq!(config.shortcut, "Ctrl+Alt+K");
    assert_eq!(config.hands_free, DEFAULT_HANDS_FREE);
    assert_eq!(config.captions, DEFAULT_CAPTIONS);
}

#[test]
fn a_missing_shortcut_falls_back_to_the_default() {
    let config: Config = serde_json::from_str("{\"port\": 9000}").unwrap();
    assert_eq!(config.port, 9000);
    assert_eq!(config.shortcut, DEFAULT_SHORTCUT);
}

#[test]
fn a_fresh_install_starts_on_the_two_main_languages() {
    let config = Config::default();
    assert_eq!(config.from, "en");
    assert_eq!(config.to, "pt");
    assert_ne!(config.from, config.to);
}

#[test]
fn the_path_ends_in_config_json() {
    assert!(path().ends_with("config.json"));
}

#[test]
fn an_older_config_keeps_the_cleanup_defaults() {
    let config: Config = serde_json::from_str("{\"from\": \"en\"}").unwrap();
    assert_eq!(config.intelligence.mode, "auto");
    assert_eq!(config.intelligence.clean, "light");
    assert!(!config.intelligence.allow_cloud);
}

#[test]
fn the_interface_language_round_trips() {
    let mut config = Config::default();
    assert_eq!(config.locale, "en");
    config.locale = "pt".to_string();
    let text = serde_json::to_string(&config).unwrap();
    assert_eq!(serde_json::from_str::<Config>(&text).unwrap().locale, "pt");
}

#[test]
fn an_older_config_speaks_english() {
    let config: Config = serde_json::from_str("{\"port\": 9000}").unwrap();
    assert_eq!(config.locale, "en");
}

#[test]
fn a_remote_backend_round_trips() {
    let mut config = Config::default();
    assert!(config.remote_url.is_empty());
    config.remote_url = "https://desk.example:8788".to_string();
    config.remote_token = "secret".to_string();
    config.remote_ca = "desk.pem".to_string();
    let text = serde_json::to_string(&config).unwrap();
    let loaded: Config = serde_json::from_str(&text).unwrap();
    assert_eq!(loaded.remote_url, "https://desk.example:8788");
    assert_eq!(loaded.remote_token, "secret");
    assert_eq!(loaded.remote_ca, "desk.pem");
}

#[test]
fn an_older_config_has_no_remote_backend() {
    let config: Config = serde_json::from_str("{\"port\": 9000}").unwrap();
    assert!(config.remote_url.is_empty());
    assert!(config.remote_token.is_empty());
    assert!(config.remote_ca.is_empty());
}

#[test]
fn sharing_starts_off_and_round_trips() {
    let mut config = Config::default();
    assert!(!config.share);
    assert_eq!(config.share_port, 8788);
    config.share = true;
    config.share_pin = "4821".to_string();
    config.share_port = 9100;
    let text = serde_json::to_string(&config).unwrap();
    let loaded: Config = serde_json::from_str(&text).unwrap();
    assert!(loaded.share);
    assert_eq!(loaded.share_pin, "4821");
    assert_eq!(loaded.share_port, 9100);
}

#[test]
fn an_older_config_shares_nothing() {
    let config: Config = serde_json::from_str("{\"port\": 9000}").unwrap();
    assert!(!config.share);
    assert!(config.share_pin.is_empty());
    assert_eq!(config.share_port, 8788);
}

#[test]
fn a_pin_is_four_to_eight_digits() {
    assert_eq!(check_pin(" 1234 ").unwrap(), "1234");
    assert_eq!(check_pin("12345678").unwrap(), "12345678");
    assert!(check_pin("123").is_err());
    assert!(check_pin("123456789").is_err());
    assert!(check_pin("12a4").is_err());
    assert!(check_pin("").is_err());
}

#[test]
fn the_update_channel_starts_stable_and_round_trips() {
    let mut config = Config::default();
    assert_eq!(config.update_channel, "stable");
    config.update_channel = "preview".to_string();
    let text = serde_json::to_string(&config).unwrap();
    let loaded: Config = serde_json::from_str(&text).unwrap();
    assert_eq!(loaded.update_channel, "preview");
}

#[test]
fn an_older_config_updates_on_the_stable_channel() {
    let config: Config = serde_json::from_str("{\"port\": 9000}").unwrap();
    assert_eq!(config.update_channel, "stable");
}

#[test]
fn the_cleanup_settings_survive_a_round_trip() {
    let mut config = Config::default();
    config.intelligence.provider = "openai".to_string();
    config.intelligence.allow_cloud = true;
    let text = serde_json::to_string(&config).unwrap();
    assert_eq!(serde_json::from_str::<Config>(&text).unwrap(), config);
}
