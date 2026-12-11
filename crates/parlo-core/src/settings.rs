// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::shortcut::HANDS_FREE as DEFAULT_HANDS_FREE;
use crate::shortcut::{
    CAPTIONS as DEFAULT_CAPTIONS, COMMAND as DEFAULT_COMMAND, DEFAULT as DEFAULT_SHORTCUT,
    MEETING as DEFAULT_MEETING, UNDO as DEFAULT_UNDO,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub engine: String,
    pub stt: String,
    pub from: String,
    pub to: String,
    pub write: String,
    pub style: String,
    pub profiles: BTreeMap<String, Profile>,
    pub snippets: BTreeMap<String, String>,
    pub shortcut: String,
    pub hands_free: String,
    pub captions: String,
    pub command: String,
    pub meeting: String,
    pub copy_shortcut: String,
    pub undo: String,
    pub name: String,
    /// Works out the language of every dictation instead of trusting `from`.
    #[serde(default)]
    pub auto_language: bool,
    /// The languages the guess may pick, first is the fallback; empty means
    /// `from` and then `to`.
    #[serde(default)]
    pub languages: Vec<String>,
    /// The translator the person picked, empty to let Parlo choose.
    #[serde(default)]
    pub translation: String,
    #[serde(default)]
    pub mode: String,
    /// The online translator the person picked, empty for a local one.
    #[serde(default)]
    pub translation_provider: String,
    /// The key that online translator needs, empty for one that needs none.
    /// Superseded by `translation_keys`, one entry per engine id; read as a
    /// fallback until the map has an entry for a picked engine.
    #[serde(default)]
    pub translation_key: String,
    /// One saved key per online translator engine, by engine id
    /// (`google-cloud`, `deepl`, `microsoft`, `amazon`). Stored only on this
    /// computer, shipped to the engine and to nobody else.
    #[serde(default)]
    pub translation_keys: BTreeMap<String, String>,
    /// One extra setting per online translator engine that needs one, by
    /// engine id. Only `amazon` uses it, for its region.
    #[serde(default)]
    pub translation_regions: BTreeMap<String, String>,
    /// The address an OpenAI compatible translator asks, empty for none; the
    /// language model row is the only engine that uses it.
    #[serde(default)]
    pub translation_url: String,
    /// The model an OpenAI compatible translator names, empty for none.
    #[serde(default)]
    pub translation_model: String,
    /// Whether the person agreed that translated text may leave this machine.
    #[serde(default)]
    pub translation_online: bool,
    pub history_days: u32,
    /// How many dictations to keep at most; 0 keeps every one still in
    /// `history_days`.
    #[serde(default)]
    pub history_keep: u32,
    /// A short tone when dictation starts, lands or fails.
    #[serde(default = "default_sounds")]
    pub sounds: bool,
    /// 0 to 1, only used when `sounds` is on.
    #[serde(default = "default_sound_volume")]
    pub sound_volume: f32,
    pub port: u16,
    pub update_channel: String,
    pub share: bool,
    pub share_pin: String,
    pub share_port: u16,
    pub remote_url: String,
    pub remote_token: String,
    pub remote_ca: String,
    /// A Hugging Face read token, handed to the engines so gated weights can
    /// download; empty means the engines run without a token.
    #[serde(default)]
    pub hf_token: String,
    /// The address of an OpenAI compatible speech server, used only when the
    /// chosen recogniser is `remote`.
    #[serde(default)]
    pub stt_url: String,
    /// The model name that server expects, empty to let it pick.
    #[serde(default)]
    pub stt_model: String,
    /// The bearer key that server expects, empty for a server that needs none.
    #[serde(default)]
    pub stt_key: String,
    pub locale: String,
    pub device: Option<usize>,
    pub compute: String,
    /// Which backend reads the speech: `auto`, `cuda`, `directml`, `vulkan`
    /// or `cpu`.
    #[serde(default = "default_inference")]
    pub inference: String,
    /// What decides where speech starts and ends: `silero`, `energy` or `off`.
    #[serde(default = "default_vad")]
    pub vad: String,
    /// Which microphone a dictation reads: a device name, empty for the
    /// system default.
    #[serde(default)]
    pub microphone: String,
    /// Keeps the microphone open and writes each utterance when it ends.
    #[serde(default)]
    pub always_on: bool,
    /// Leaves a space after the inserted sentence, so the next one does not
    /// stick to it.
    #[serde(default)]
    pub trailing_space: bool,
    /// Presses Enter after the sentence lands, to send a chat message or run a
    /// command.
    #[serde(default)]
    pub submit: bool,
    /// Silences what is playing while a dictation records, then restores it.
    #[serde(default)]
    pub mute_playing: bool,
    /// Milliseconds a press must last before it counts as a hold; 0 uses the
    /// built in 250 ms.
    #[serde(default)]
    pub hold_threshold_ms: u32,
    /// A press shorter than the threshold starts recording instead of only
    /// opening the panel, which the next press stops.
    #[serde(default)]
    pub tap_records: bool,
    /// How the text lands: `type` writes it key by key, `paste` sets the
    /// clipboard and presses the paste chord.
    #[serde(default = "default_insert")]
    pub insert_mode: String,
    /// Writes the words into the field while the person speaks, then replaces
    /// them with the final sentence.
    #[serde(default)]
    pub live_type: bool,
    /// Opens the window without showing it when Parlo starts.
    #[serde(default)]
    pub start_hidden: bool,
    /// Words dropped from a dictation beside the built in hesitations.
    #[serde(default)]
    pub fillers: Vec<String>,
    #[serde(default = "default_enabled")]
    pub dictation_enabled: bool,
    #[serde(default = "default_enabled")]
    pub remove_fillers: bool,
    #[serde(default = "default_enabled")]
    pub apply_corrections: bool,
    #[serde(default)]
    pub preserve_technical: bool,
    /// The browser cancels the computer's own audio out of the microphone
    /// signal while dictating, only the web capture hears it.
    #[serde(default)]
    pub echo_cancel: bool,
    /// The island shows only the sound level and the elapsed seconds, no live
    /// text, while the key is held.
    #[serde(default)]
    pub compact_island: bool,
    /// The version whose release notes were already shown once, empty before
    /// the first update this install saw.
    #[serde(default)]
    pub whats_new_seen: String,
    pub engine_devices: BTreeMap<String, String>,
    pub unload: u32,
    /// Seconds of one block in a long recording; 0 keeps it in one piece.
    #[serde(default = "default_chunk")]
    pub chunk: u32,
    pub manage_memory: bool,
    pub policies: BTreeMap<String, u32>,
    #[serde(default)]
    pub switches: BTreeMap<String, bool>,
    #[serde(default)]
    pub acceptances: BTreeMap<String, Acceptance>,
    pub models_dir: String,
    pub intelligence: Intelligence,
    pub features: Features,
}

/// What the user agreed to, and when: the exact licence text of the version
/// they saw. A later release that changes the terms asks again.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Acceptance {
    pub licence: String,
    pub accepted_at: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Profile {
    pub style: String,
    pub write: String,
    pub punctuation: String,
    pub input: String,
}

impl Profile {
    pub const PUNCTUATION: &[&str] = &["auto", "off"];

    pub fn punctuation_or_auto(&self) -> &str {
        if self.punctuation == "off" {
            "off"
        } else {
            "auto"
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ProfileForm {
    Style(String),
    Fields {
        #[serde(default)]
        style: String,
        #[serde(default)]
        write: String,
        #[serde(default)]
        punctuation: String,
        #[serde(default)]
        input: String,
    },
}

impl<'de> Deserialize<'de> for Profile {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(match ProfileForm::deserialize(deserializer)? {
            ProfileForm::Style(style) => Profile {
                style,
                write: String::new(),
                punctuation: String::new(),
                input: String::new(),
            },
            ProfileForm::Fields {
                style,
                write,
                punctuation,
                input,
            } => Profile {
                style,
                write,
                punctuation,
                input,
            },
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Features {
    pub translation: bool,
    pub voice: bool,
    pub captions: bool,
}

impl Default for Features {
    fn default() -> Self {
        Self {
            translation: true,
            voice: true,
            captions: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Intelligence {
    pub mode: String,
    pub clean: String,
    pub allow_cloud: bool,
    pub provider: String,
    pub model: String,
    pub base_url: String,
    pub local_url: String,
    pub local_model: String,
    pub prompt: String,
    /// Dictation cleanup may use the provider above; when off, cleanup falls
    /// back to local rules.
    #[serde(default = "default_enabled")]
    pub cleanup_llm: bool,
    /// Dubbed translation may use the provider picked on the Translation
    /// page, online ones included; when off, dubbed lines use the local
    /// translator.
    #[serde(default = "default_enabled")]
    pub dubbed_llm: bool,
}

impl Default for Intelligence {
    fn default() -> Self {
        Self {
            mode: "auto".to_string(),
            clean: "light".to_string(),
            allow_cloud: false,
            provider: String::new(),
            model: String::new(),
            base_url: String::new(),
            local_url: String::new(),
            local_model: String::new(),
            prompt: String::new(),
            cleanup_llm: true,
            dubbed_llm: true,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            engine: "cascade".to_string(),
            stt: "parakeet".to_string(),
            from: "en".to_string(),
            to: "pt".to_string(),
            translation: String::new(),
            mode: String::new(),
            translation_provider: String::new(),
            translation_key: String::new(),
            translation_keys: BTreeMap::new(),
            translation_regions: BTreeMap::new(),
            translation_url: String::new(),
            translation_model: String::new(),
            translation_online: false,
            write: String::new(),
            style: String::new(),
            profiles: BTreeMap::new(),
            snippets: BTreeMap::new(),
            shortcut: DEFAULT_SHORTCUT.to_string(),
            hands_free: DEFAULT_HANDS_FREE.to_string(),
            captions: DEFAULT_CAPTIONS.to_string(),
            meeting: DEFAULT_MEETING.to_string(),
            command: DEFAULT_COMMAND.to_string(),
            copy_shortcut: String::new(),
            undo: DEFAULT_UNDO.to_string(),
            name: String::new(),
            auto_language: false,
            languages: Vec::new(),
            history_days: 0,
            history_keep: 0,
            sounds: true,
            sound_volume: 0.6,
            port: 8787,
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
            device: None,
            compute: "auto".to_string(),
            inference: default_inference(),
            vad: default_vad(),
            microphone: String::new(),
            always_on: false,
            trailing_space: false,
            submit: false,
            mute_playing: false,
            hold_threshold_ms: 0,
            tap_records: false,
            insert_mode: default_insert(),
            live_type: false,
            start_hidden: false,
            fillers: Vec::new(),
            dictation_enabled: true,
            remove_fillers: true,
            apply_corrections: true,
            preserve_technical: false,
            echo_cancel: false,
            compact_island: false,
            whats_new_seen: String::new(),
            engine_devices: BTreeMap::new(),
            unload: 30,
            chunk: default_chunk(),
            manage_memory: true,
            policies: BTreeMap::new(),
            switches: BTreeMap::new(),
            acceptances: BTreeMap::new(),
            models_dir: String::new(),
            intelligence: Intelligence::default(),
            features: Features::default(),
        }
    }
}

fn default_chunk() -> u32 {
    10
}

fn default_insert() -> String {
    "type".to_string()
}

fn default_inference() -> String {
    "auto".to_string()
}

fn default_vad() -> String {
    "silero".to_string()
}

impl Config {
    /// The languages a guess may pick, in the order that breaks a tie. An
    /// empty list follows the pair in use, so an old config keeps working.
    pub fn preferred_languages(&self) -> Vec<String> {
        let mut kept: Vec<String> = Vec::new();
        for code in &self.languages {
            let code = code.trim().to_ascii_lowercase();
            let right = code.len() == 2 && code.chars().all(|letter| letter.is_ascii_alphabetic());
            if right && !kept.contains(&code) {
                kept.push(code);
            }
        }
        if kept.is_empty() {
            kept.push(self.from.to_ascii_lowercase());
            if self.to.to_ascii_lowercase() != kept[0] {
                kept.push(self.to.to_ascii_lowercase());
            }
        }
        kept
    }
}

pub fn check_pin(value: &str) -> Result<String, String> {
    let pin = value.trim();
    if (4..=8).contains(&pin.len()) && pin.chars().all(|digit| digit.is_ascii_digit()) {
        Ok(pin.to_string())
    } else {
        Err("the PIN must be four to eight digits".to_string())
    }
}

pub fn check_compute(value: &str) -> Result<String, String> {
    let wanted = value.trim().to_ascii_lowercase();
    match wanted.as_str() {
        "auto" | "cpu" => Ok(wanted),
        _ => Err("the processor setting is either auto or cpu".to_string()),
    }
}

pub fn check_device(value: &str) -> Result<String, String> {
    let wanted = value.trim().to_ascii_lowercase();
    match wanted.as_str() {
        "auto" | "cpu" | "cuda" | "rocm" | "vulkan" | "metal" => Ok(wanted),
        _ => Err(format!(
            "{wanted} is not a device; pick auto, cpu, cuda, rocm, vulkan or metal"
        )),
    }
}

pub fn partner_language(language: &str) -> String {
    if language.eq_ignore_ascii_case("en") {
        "pt".to_string()
    } else {
        "en".to_string()
    }
}

pub fn system_language() -> String {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        let language = unsafe { GetUserDefaultUILanguage() } as u32;
        if let Some(code) = language_code(language & 0x3ff) {
            return code.to_string();
        }
    }
    for name in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = env::var(name) {
            let code = value
                .split(['_', '.', '-', '@'])
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if code.len() == 2 && code.chars().all(|letter| letter.is_ascii_alphabetic()) {
                return code;
            }
        }
    }
    "en".to_string()
}

#[cfg(windows)]
fn language_code(primary: u32) -> Option<&'static str> {
    Some(match primary {
        0x09 => "en",
        0x07 => "de",
        0x0a => "es",
        0x0c => "fr",
        0x10 => "it",
        0x13 => "nl",
        0x15 => "pl",
        0x16 => "pt",
        0x19 => "ru",
        0x1d => "sv",
        _ => return None,
    })
}

fn default_enabled() -> bool {
    true
}

fn default_sounds() -> bool {
    true
}

fn default_sound_volume() -> f32 {
    0.6
}

/// A copy of Parlo carried on a stick: a file named `parlo.portable` beside the
/// executable keeps everything the app writes in a folder beside it, so
/// nothing lands in the home folder and the stick can be unplugged whole.
pub fn portable_root(exe: &std::path::Path) -> Option<PathBuf> {
    let folder = exe.parent()?;
    if folder.join("parlo.portable").is_file() {
        Some(folder.join("parlo-data"))
    } else {
        None
    }
}

pub fn data_root() -> PathBuf {
    if let Ok(configured) = env::var("PARLO_DATA_DIR") {
        return PathBuf::from(configured);
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(root) = portable_root(&exe) {
            return root;
        }
    }
    if cfg!(target_os = "windows") {
        if let Ok(appdata) = env::var("APPDATA") {
            return PathBuf::from(appdata).join("parlo");
        }
    }
    if cfg!(target_os = "macos") {
        let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("parlo");
    }
    if let Ok(xdg) = env::var("XDG_DATA_HOME") {
        return PathBuf::from(xdg).join("parlo");
    }
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".local")
        .join("share")
        .join("parlo")
}

pub fn path() -> PathBuf {
    if let Ok(configured) = env::var("PARLO_CONFIG") {
        return PathBuf::from(configured);
    }
    data_root().join("config.json")
}

pub fn load() -> Config {
    fs::read_to_string(path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(config: &Config) -> Result<PathBuf, String> {
    let path = path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|error| error.to_string())?;
    fs::write(&path, text + "\n").map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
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
            serde_json::from_str("{\"always_on\": true, \"microphone\": \"Cable Output\"}")
                .unwrap();
        assert!(stored.always_on);
        assert_eq!(stored.microphone, "Cable Output");
    }

    #[test]
    fn a_short_profile_form_keeps_the_punctuation() {
        let config: Config =
            serde_json::from_str("{\"profiles\": {\"chat\": \"formal\"}}").unwrap();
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
}
