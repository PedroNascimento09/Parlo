// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::registry::SynthSpec;

/// The short sentence a voice reads when it is previewed in the library.
pub fn preview_sentence(language: &str) -> &'static str {
    match language {
        "pt" | "br" => "Olá, esta é a minha voz.",
        "es" => "Hola, esta es mi voz.",
        "fr" => "Bonjour, c'est ma voix.",
        "de" => "Hallo, das ist meine Stimme.",
        "it" => "Ciao, questa è la mia voce.",
        "nl" => "Hallo, dit is mijn stem.",
        "pl" => "Cześć, to mój głos.",
        "sv" => "Hej, det här är min röst.",
        "da" => "Hej, det her er min stemme.",
        "fi" => "Hei, tämä on ääneni.",
        "el" => "Γεια, αυτή είναι η φωνή μου.",
        "ro" => "Salut, aceasta este vocea mea.",
        "hu" => "Szia, ez az én hangom.",
        "tr" => "Merhaba, bu benim sesim.",
        "uk" => "Привіт, це мій голос.",
        "cs" => "Ahoj, toto je můj hlas.",
        "ca" => "Hola, aquesta és la meva veu.",
        "ru" => "Привет, это мой голос.",
        "ja" => "こんにちは、これは私の声です。",
        "zh" => "你好，这是我的声音。",
        "hi" => "नमस्ते, यह मेरी आवाज़ है।",
        _ => "Hello, this is my voice.",
    }
}

pub const HISTORY_LIMIT: usize = 100;
pub const PRESET_LIMIT: usize = 50;

static NEXT: AtomicU64 = AtomicU64::new(0);

mod paths;
pub(crate) use paths::*;
mod catalogue;
pub(crate) use catalogue::*;
mod presets;
pub(crate) use presets::*;
mod history;
pub(crate) use history::*;
mod audio;
pub(crate) use audio::*;

#[cfg(test)]
pub(crate) static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::MutexGuard;

    fn sandbox(name: &str) -> (MutexGuard<'static, ()>, PathBuf) {
        let guard = super::ENV.lock().unwrap_or_else(|error| error.into_inner());
        let dir = std::env::temp_dir().join(format!("parlo-voices-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        std::env::set_var("PARLO_VOICES_TEST_DIR", &dir);
        (guard, dir)
    }

    #[test]
    fn a_preview_is_kept_once_and_read_back() {
        let (_guard, dir) = sandbox("preview");
        assert!(read_preview("voice-kokoro-af-heart", "en").is_none());
        write_preview("voice-kokoro-af-heart", "en", b"RIFF").unwrap();
        assert_eq!(
            read_preview("voice-kokoro-af-heart", "en").unwrap(),
            b"RIFF"
        );
        assert!(read_preview("voice-kokoro-af-heart", "pt").is_none());
        assert!(preview_path("../escape", "en").starts_with(previews_root()));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_catalogue_carries_the_engines_the_build_has() {
        let (_guard, dir) = sandbox("catalogue");
        let list = engines();
        let rows = list["engines"].as_array().unwrap();
        assert_eq!(rows.len(), crate::registry::SYNTHESIS.len());
        assert!(rows.len() >= 23);
        assert!(rows.iter().any(|row| row["id"] == "espeak-ng"));
        assert!(rows.iter().any(|row| row["id"] == "sapi"));
        assert!(rows.iter().all(|row| row["licence"].as_str().is_some()));
        assert_eq!(
            list["selected"],
            json!(crate::voice::default_engine().unwrap().id)
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_engine_stays_chosen_after_it_is_written() {
        let (_guard, dir) = sandbox("select");
        let chosen = select("espeak-ng").unwrap();
        assert_eq!(chosen.id, "espeak-ng");
        assert_eq!(selected().unwrap().id, "espeak-ng");
        assert!(select("no-such-engine").is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_preset_is_kept_listed_and_removed() {
        let (_guard, dir) = sandbox("presets");
        select("espeak-ng").unwrap();
        let preset = create_preset(
            "Slow Portuguese",
            "voice-espeak-ng-pt",
            0.9,
            "A calm voice.",
            "pt",
        )
        .unwrap();
        assert_eq!(preset.id, "slow-portuguese");
        assert_eq!(preset.instruction, "A calm voice.");
        assert_eq!(preset.language, "pt");
        let kept = presets();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].instruction, "A calm voice.");
        assert_eq!(kept[0].language, "pt");
        assert_eq!(kept[0].value()["instruction"], "A calm voice.");
        assert!(create_preset(
            "Slow Portuguese",
            "voice-espeak-ng-pt",
            0.9,
            "A calm voice.",
            "pt"
        )
        .is_err());
        assert!(create_preset("Elsewhere", "voice-piper-pt", 1.0, "", "").is_err());
        assert!(remove_preset(&preset.id).unwrap());
        assert!(!remove_preset(&preset.id).unwrap());
        assert!(presets().is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_synthesis_is_written_as_wav_and_recorded() {
        let (_guard, dir) = sandbox("say");
        select("espeak-ng").unwrap();
        let rendered = say_with(
            None,
            None,
            "bom dia",
            Some(1.1),
            |engine, voice, text, speed| {
                assert_eq!(engine, "espeak-ng");
                assert_eq!(voice, "voice-espeak-ng-pt");
                assert_eq!(text, "bom dia");
                assert_eq!(speed, Some(1.1));
                Ok((vec![0u8; 4_800], 24_000))
            },
        )
        .unwrap();
        assert_eq!(&rendered.audio[..4], b"RIFF");
        assert_eq!(rendered.entry.engine, "espeak-ng");
        assert!((rendered.entry.seconds - 0.1).abs() < 0.001);
        assert!(rendered.entry.path().is_file());
        assert_eq!(history().len(), 1);
        assert!(audio_of(&rendered.entry.id).is_some());
        assert!(audio_of("say-nope").is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_engine_error_is_returned_and_records_nothing() {
        let (_guard, dir) = sandbox("error");
        let error = say_with(None, None, "ola", None, |_, _, _, _| {
            Err("the espeak-ng command is not installed here".to_string())
        })
        .unwrap_err();
        assert!(error.contains("espeak-ng"));
        assert!(history().is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn clearing_the_history_removes_the_lines_and_the_audio() {
        let (_guard, dir) = sandbox("clear");
        select("espeak-ng").unwrap();
        say_with(None, None, "one", None, |_, _, _, _| {
            Ok((vec![0u8; 320], 16_000))
        })
        .unwrap();
        assert_eq!(clear_history().unwrap(), 1);
        assert!(history().is_empty());
        let _ = fs::remove_dir_all(dir);
    }
}
