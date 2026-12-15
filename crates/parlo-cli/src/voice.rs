// SPDX-License-Identifier: AGPL-3.0-only
use std::path::{Path, PathBuf};

use crate::registry::{self, ModelSpec, Source, SynthSpec};

mod choice;
pub(crate) use choice::*;
mod reference;
pub(crate) use reference::*;
mod cloning;
pub(crate) use cloning::*;
mod choosing;
pub(crate) use choosing::*;
mod emotion;
pub(crate) use emotion::*;
mod paths;
pub(crate) use paths::*;

#[cfg(test)]
mod tests {
    use super::{best_for_language, preference};

    #[test]
    fn the_voice_preference_puts_the_expressive_engines_first() {
        assert_eq!(preference("en").first(), Some(&"zonos3"));
        assert_eq!(preference("en")[1], "qwen3");
        assert_eq!(preference("es").first(), Some(&"zonos3"));
        assert_eq!(preference("pt").first(), Some(&"zonos3"));
        assert_eq!(preference("pt")[1], "qwen3");
        assert_eq!(preference("pt")[2], "supertonic");
        assert_eq!(preference("de").first(), Some(&"zonos3"));
        assert_eq!(preference("de")[1], "qwen3");
        assert_eq!(preference("nl").first(), Some(&"zonos3"));
    }

    #[test]
    fn a_language_no_engine_speaks_has_no_best_voice() {
        assert!(best_for_language("").is_none());
        assert!(best_for_language("xx").is_none());
    }

    #[test]
    fn zonos3_and_qwen3_lead_every_language_in_the_registry() {
        for (language, first, second) in [
            ("en", "zonos3", "qwen3"),
            ("es", "zonos3", "qwen3"),
            ("pt", "zonos3", "qwen3"),
            ("de", "zonos3", "qwen3"),
            ("fr", "zonos3", "qwen3"),
            ("nl", "zonos3", "qwen3"),
        ] {
            assert_eq!(preference(language).first(), Some(&first), "{language}");
            assert_eq!(preference(language)[1], second, "{language}");
        }
        assert_eq!(preference("pt")[2], "supertonic");
        assert_eq!(preference("pt")[4], "piper");
    }

    use super::*;

    const FAKE: &[SynthSpec] = &[
        SynthSpec {
            id: "one",
            name: "One",
            licence: "MIT",
            terms: "",
            commercial: true,
            devices: &["cpu"],
            sidecar: "engines/tts-piper",
            protocol: 1,
            voices: &["voice-pt"],
            window: registry::RefWindow::Best,
            emotion: false,
            design: false,
            speed: registry::Speed::Native,
            tune: None,
            default: true,
        },
        SynthSpec {
            id: "two",
            name: "Two",
            licence: "MIT",
            terms: "",
            commercial: true,
            devices: &["cpu"],
            sidecar: "engines/tts-piper",
            protocol: 1,
            voices: &["voice-br"],
            window: registry::RefWindow::Best,
            emotion: false,
            design: false,
            speed: registry::Speed::Native,
            tune: None,
            default: false,
        },
    ];

    #[test]
    fn the_same_language_in_two_engines_picks_two_files() {
        let one = for_language_in(FAKE, "one", "pt").expect("the first engine reads Portuguese");
        let two = for_language_in(FAKE, "two", "pt").expect("the second engine reads Portuguese");
        assert_eq!(one.file, "pt_PT-tugão-medium.onnx");
        assert_eq!(two.file, "pt_BR-faber-medium.onnx");
        assert_ne!(one.file, two.file);
        assert_eq!(two.engine.id, "two");
    }

    #[test]
    fn a_voice_from_another_engine_names_both_engines() {
        let refused = resolve_in(FAKE, "two", "voice-pt").unwrap_err();
        assert!(refused.contains("voice-pt"), "{refused}");
        assert!(
            refused.contains("one") && refused.contains("two"),
            "{refused}"
        );
    }

    #[test]
    fn an_unknown_engine_names_the_ones_in_the_build() {
        let refused = resolve_in(FAKE, "three", "voice-pt").unwrap_err();
        assert!(refused.contains("three"), "{refused}");
        assert!(refused.contains("one, two"), "{refused}");
    }

    #[test]
    fn an_unknown_voice_names_the_engine_and_what_it_offers() {
        let refused = resolve_in(FAKE, "one", "voice-zz").unwrap_err();
        assert!(refused.contains("one"), "{refused}");
        assert!(refused.contains("voice-zz"), "{refused}");
        assert!(refused.contains("pt_PT-tugão-medium"), "{refused}");
    }

    #[test]
    fn a_installed_voice_is_resolved_through_its_engine() {
        let choice = resolve("piper", "pt_PT-tugão-medium").expect("the Portuguese voice");
        assert_eq!(choice.model.id, "voice-pt");
        assert_eq!(choice.engine.id, "piper");
        assert!(path(&choice).ends_with("pt_PT-tugão-medium.onnx"));
    }

    #[test]
    fn the_brazilian_voice_is_declared_under_the_runtime_it_needs() {
        let choice = resolve("piper", "voice-br").expect("the Brazilian voice");
        assert_eq!(stem(choice.model), "pt_BR-faber-medium");
        assert!(choice.model.licence.contains("MIT"));
    }

    #[test]
    fn a_language_no_voice_reads_names_the_engine() {
        let refused = for_language("piper", "ja").unwrap_err();
        assert!(refused.contains("piper"), "{refused}");
        assert!(refused.contains("ja"), "{refused}");
    }

    #[test]
    fn a_second_engine_refuses_a_language_with_the_ones_it_reads() {
        let refused = for_language("kokoro", "tr").unwrap_err();
        assert!(refused.contains("kokoro"), "{refused}");
        assert!(refused.contains("tr"), "{refused}");
        assert!(
            refused.contains("it reads en, es, fr, hi, it, ja, pt, zh"),
            "{refused}"
        );
    }

    #[test]
    fn an_engine_behind_a_switch_says_which_one() {
        let refused = off_sentence("chatterbox", "PARLO_TTS_EXPRESSIVE");
        assert!(refused.contains("chatterbox"), "{refused}");
        assert!(refused.contains("PARLO_TTS_EXPRESSIVE"), "{refused}");
        assert!(
            refused.contains("parlo voice switch on chatterbox"),
            "{refused}"
        );
    }

    #[test]
    fn a_kokoro_speaker_answers_to_its_id_its_stem_and_its_name() {
        let by_id = resolve("kokoro", "voice-kokoro-af-bella").expect("the id resolves");
        assert_eq!(by_id.model.id, "voice-kokoro-af-bella");
        assert_eq!(by_id.file, "kokoro-v1.0.onnx");
        let by_stem = resolve("kokoro", "af_bella").expect("the speaker name resolves");
        assert_eq!(by_stem.model.id, "voice-kokoro-af-bella");
        let name = registry::model("voice-kokoro-pf-dora")
            .expect("the Portuguese speaker")
            .name;
        let by_name = resolve("kokoro", name).expect("the shown name resolves");
        assert_eq!(by_name.model.id, "voice-kokoro-pf-dora");
    }

    #[test]
    fn a_voice_the_design_engine_builds_is_a_known_voice() {
        let designed = &crate::design::all()[0];
        assert!(known(&designed.id), "{} is refused", designed.id);
        assert!(!known("design-nobody-here"));
    }

    #[test]
    fn the_engine_of_a_speaker_is_found_by_its_stem() {
        let engine = engine_for("af_bella").expect("a Kokoro speaker names its engine");
        assert_eq!(engine.id, "kokoro");
        assert!(engine_for("nobody-here").is_none());
    }

    #[test]
    fn each_kokoro_language_is_read_by_the_voice_the_card_names_first() {
        for (language, voice) in [
            ("en", "voice-kokoro-af-heart"),
            ("es", "voice-kokoro-ef-dora"),
            ("fr", "voice-kokoro-ff-siwis"),
            ("hi", "voice-kokoro-hf-alpha"),
            ("it", "voice-kokoro-if-sara"),
            ("ja", "voice-kokoro-jf-alpha"),
            ("pt", "voice-kokoro-pf-dora"),
            ("zh", "voice-kokoro-zf-xiaobei"),
        ] {
            let choice = for_language("kokoro", language).expect("the language is read");
            assert_eq!(choice.model.id, voice, "{language}");
        }
        let engine = registry::engine("kokoro").expect("the kokoro engine");
        assert_eq!(
            engine.languages(),
            ["en", "es", "fr", "hi", "it", "ja", "pt", "zh"]
        );
    }

    #[test]
    fn english_prefers_the_commercial_cloning_engine() {
        let engine = |id: &'static str, commercial: bool, voice: &'static str| SynthSpec {
            id,
            name: id,
            licence: "MIT",
            terms: "",
            commercial,
            devices: &["cpu"],
            sidecar: "engines/tts-piper",
            protocol: 1,
            voices: Box::leak(vec![voice].into_boxed_slice()),
            window: registry::RefWindow::Best,
            emotion: false,
            design: false,
            speed: registry::Speed::Native,
            tune: None,
            default: false,
        };
        let engines = [
            engine("paid", false, "voice-xtts-multi"),
            engine("free", true, "voice-chatterbox-en"),
        ];
        // A non commercial engine is never chosen without its licence being
        // accepted, even when it is the only one that reads the language.
        let refused = cloner_in(&engines, "pt-BR").unwrap_err();
        assert!(
            refused.contains("non commercial licence was not accepted"),
            "{refused}"
        );
        let chosen = cloner_in(&engines, "en-US").expect("English can be cloned");
        assert_eq!(chosen.engine.id, "free");
        assert!(chosen.engine.commercial);
        assert_eq!(chosen.model.id, "voice-chatterbox-en");
    }

    #[test]
    fn portuguese_reaches_the_best_cloning_engine() {
        let chosen = cloner_in(registry::SYNTHESIS, "pt-BR").expect("Portuguese can be cloned");
        assert_eq!(chosen.engine.id, "fish");
    }

    #[test]
    fn a_language_no_cloning_engine_reads_lists_what_cloning_reads() {
        let refused = cloner_in(registry::SYNTHESIS, "cy").unwrap_err();
        assert!(refused.contains("no cloning engine"), "{refused}");
        assert!(refused.contains("cy"), "{refused}");
        assert!(
            refused.contains("pt") && refused.contains("en"),
            "{refused}"
        );
        assert!(cloner_in(FAKE, "pt").is_err());
    }

    #[test]
    fn the_english_kokoro_voice_is_its_own_engine() {
        let choice = resolve("kokoro", "voice-kokoro-en").expect("the Kokoro English voice");
        assert_eq!(choice.engine.id, "kokoro");
        assert_eq!(choice.file, "kokoro-v1.0.onnx");
        assert_eq!(choice.model.languages, ["en"]);
    }

    const RATE: u32 = 16_000;

    fn speech(seconds: usize, from: f64, to: f64) -> Vec<f32> {
        let mut samples = vec![0f32; seconds * RATE as usize];
        for sample in samples
            .iter_mut()
            .take((to * f64::from(RATE)) as usize)
            .skip((from * f64::from(RATE)) as usize)
        {
            *sample = 0.3;
        }
        samples
    }

    #[test]
    fn a_profile_answers_to_its_id_its_prefix_and_the_name_it_shows() {
        let base = std::env::temp_dir().join(format!("parlo-voice-names-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let folder = base.join("voices").join("ana");
        std::fs::create_dir_all(&folder).unwrap();
        let profile = serde_json::json!({
            "id": "ana",
            "label": "Ana Sofia",
            "language": "pt",
            "created_at": 1,
            "consent": {
                "origin": "own-voice",
                "purpose": "narration",
                "scope": "local",
                "notice_version": "1",
                "declared_authorisation": false,
                "accepted_at": 1
            }
        });
        std::fs::write(folder.join("profile.json"), profile.to_string()).unwrap();
        assert_eq!(
            profile_named_in(&base, "clone-ana").unwrap().unwrap().id,
            "ana"
        );
        assert_eq!(profile_named_in(&base, "ANA").unwrap().unwrap().id, "ana");
        assert_eq!(
            profile_named_in(&base, " ana sofia ").unwrap().unwrap().id,
            "ana"
        );
        assert!(profile_named_in(&base, "voice-pt").unwrap().is_none());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_revoked_profile_is_refused_by_its_name() {
        let base = std::env::temp_dir().join(format!("parlo-voice-revoked-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let folder = base.join("voices").join("ana");
        std::fs::create_dir_all(&folder).unwrap();
        let profile = serde_json::json!({
            "id": "ana",
            "label": "Ana Sofia",
            "language": "pt",
            "created_at": 1,
            "consent": {
                "origin": "own-voice",
                "purpose": "narration",
                "scope": "local",
                "notice_version": "1",
                "declared_authorisation": false,
                "accepted_at": 1,
                "revoked_at": 2
            }
        });
        std::fs::write(folder.join("profile.json"), profile.to_string()).unwrap();
        let refused = profile_named_in(&base, "clone-ana").unwrap_err();
        assert!(refused.contains("Ana Sofia"), "{refused}");
        assert!(refused.contains("revoked"), "{refused}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn an_engine_that_reads_the_best_window_gets_the_talking() {
        let samples = speech(90, 40.0, 75.0);
        let kept = keep(&samples, RATE, registry::RefWindow::Best);
        let start = kept.start as f64 / f64::from(RATE);
        let end = start + kept.length as f64 / f64::from(RATE);
        assert!(start >= 40.0, "the window starts at {start} s");
        assert!(end <= 75.0, "the window ends at {end} s");
        assert_eq!(kept.length, 30 * RATE as usize);
    }

    #[test]
    fn an_engine_that_reads_the_head_gets_the_start() {
        let samples = speech(90, 40.0, 75.0);
        let kept = keep(&samples, RATE, registry::RefWindow::Head);
        assert_eq!(kept.start, 0);
        assert_eq!(kept.length, 15 * RATE as usize);
    }

    #[test]
    fn a_recording_that_fits_is_kept_whole() {
        let samples = speech(12, 0.0, 12.0);
        let kept = keep(&samples, RATE, registry::RefWindow::Head);
        assert_eq!(kept.start, 0);
        assert_eq!(kept.length, samples.len());
    }

    #[test]
    fn the_window_follows_the_engine_that_clones_the_language() {
        assert_eq!(window_for("en"), ("fish", registry::RefWindow::Best));
        assert_eq!(window_for("pt-BR"), ("fish", registry::RefWindow::Best));
        assert_eq!(window_for("cy"), ("", registry::RefWindow::Best));
    }
}
