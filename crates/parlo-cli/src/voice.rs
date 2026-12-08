// SPDX-License-Identifier: AGPL-3.0-only
use std::path::{Path, PathBuf};

use crate::registry::{self, ModelSpec, Source, SynthSpec};

pub struct Choice<'a> {
    pub engine: &'a SynthSpec,
    pub model: &'static ModelSpec,
    pub file: &'static str,
}

impl std::fmt::Debug for Choice<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Choice")
            .field("engine", &self.engine.id)
            .field("model", &self.model.id)
            .field("file", &self.file)
            .finish()
    }
}

pub fn default_engine() -> Option<&'static SynthSpec> {
    registry::SYNTHESIS.iter().find(|engine| engine.default)
}

pub struct Kept {
    pub start: usize,
    pub length: usize,
}

/// The cloning engine that would read a language, and which part of a
/// reference it learns from. The engine is named even while it is switched off
/// or its weights are not installed yet, because the window is decided before
/// the first install and should not move afterwards.
pub fn window_for(language: &str) -> (&'static str, registry::RefWindow) {
    let code = language.trim().split('-').next().unwrap_or("");
    for engine in registry::SYNTHESIS.iter().filter(|engine| engine.cloning()) {
        for id in engine.voices {
            let Some(spec) = registry::model(id) else {
                continue;
            };
            if spec.capabilities.contains(&"clone") && spec.languages.contains(&code) {
                return (engine.id, engine.window);
            }
        }
    }
    ("", registry::RefWindow::Best)
}

/// What of a longer recording an engine is handed: where the kept stretch starts
/// and how many samples it holds. Nothing is cut when the recording already fits.
pub fn keep(samples: &[f32], rate: u32, window: registry::RefWindow) -> Kept {
    let wanted = (window.seconds() * f64::from(rate)) as usize;
    if rate == 0 || samples.len() <= wanted {
        return Kept {
            start: 0,
            length: samples.len(),
        };
    }
    let start = match window {
        registry::RefWindow::Best => crate::sample::best_window(samples, rate, window.seconds()),
        registry::RefWindow::Head => 0,
    };
    Kept {
        start,
        length: wanted.min(samples.len() - start),
    }
}

pub struct Cloner<'a> {
    pub engine: &'a SynthSpec,
    pub model: &'static ModelSpec,
}

impl std::fmt::Debug for Cloner<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Cloner")
            .field("engine", &self.engine.id)
            .field("model", &self.model.id)
            .finish()
    }
}

pub fn cloner(language: &str) -> Result<Cloner<'static>, String> {
    cloner_in(registry::SYNTHESIS, language)
}

pub fn cloner_in<'a>(engines: &'a [SynthSpec], language: &str) -> Result<Cloner<'a>, String> {
    let code = language.trim().split('-').next().unwrap_or("");
    let mut ready: Vec<(&SynthSpec, &'static ModelSpec)> = Vec::new();
    let mut switched_off: Vec<String> = Vec::new();
    let mut read: Vec<&'static str> = Vec::new();
    for engine in engines {
        if !engine.cloning() {
            continue;
        }
        let mut matched: Option<&'static ModelSpec> = None;
        for id in engine.voices {
            let Some(spec) = registry::model(id) else {
                continue;
            };
            if !spec.capabilities.contains(&"clone") {
                continue;
            }
            for language in spec.languages {
                if !read.contains(language) {
                    read.push(language);
                }
            }
            if matched.is_none() && spec.languages.contains(&code) {
                matched = Some(spec);
            }
        }
        let Some(model) = matched else {
            continue;
        };
        if let Some(flag) = registry::flag_for(engine.id) {
            if !registry::enabled(engine) {
                switched_off.push(format!(
                    "{} reads {code} but stays off until the switch is on ({flag}=1, or `parlo voice switch on {}`), because its weights are {}",
                    engine.name,
                    engine.id,
                    if engine.commercial {
                        "commercial"
                    } else {
                        "non commercial"
                    }
                ));
                continue;
            }
            if !engine.commercial && !crate::licence::accepted(engine) {
                switched_off.push(format!(
                    "{} reads {code} but its non commercial licence was not accepted on this machine: run `parlo voice setup {} --accept-non-commercial`, or accept it in Parlo",
                    engine.name, engine.id
                ));
                continue;
            }
        }
        ready.push((engine, model));
    }
    ready.sort_by_key(|(engine, _)| !engine.commercial);
    if let Some((engine, model)) = ready.first().copied() {
        return Ok(Cloner { engine, model });
    }
    if !switched_off.is_empty() {
        return Err(switched_off.join("; "));
    }
    read.sort_unstable();
    Err(format!(
        "no cloning engine in this build reads {language}; cloning reads {}",
        read.join(", ")
    ))
}

/// The saved profile a spoken voice name asks for: `clone-ana`, `ana` or the
/// name the profile was given, in any case. `None` means the name belongs to no
/// profile, so it keeps the meaning the registry gives it.
pub fn profile_named_in(
    base: &Path,
    voice: &str,
) -> Result<Option<parlo_core::voice::Profile>, String> {
    let asked = voice.trim().to_lowercase();
    if asked.is_empty() {
        return Ok(None);
    }
    let asked = asked
        .strip_prefix("clone-")
        .unwrap_or(asked.as_str())
        .to_string();
    let store = parlo_core::voice::Store::new(base.join("voices"));
    let profiles = store
        .list()
        .map_err(|error| format!("cannot read the voice profiles: {error}"))?;
    let found = profiles.into_iter().find(|profile| {
        profile.id.to_lowercase() == asked || profile.label.to_lowercase() == asked
    });
    match found {
        Some(profile) if !profile.usable() => Err(format!(
            "the profile {} was revoked, so it cannot read aloud; record its consent again",
            profile.label
        )),
        other => Ok(other),
    }
}

pub fn profile_named(voice: &str) -> Result<Option<parlo_core::voice::Profile>, String> {
    profile_named_in(&crate::config::data_root(), voice)
}

/// Whether a spoken voice name means anything here: a voice the registry offers,
/// under its id, the stem of its file or the name it is shown with, or a saved
/// profile.
pub fn known(voice: &str) -> bool {
    registry::SYNTHESIS
        .iter()
        .any(|engine| matching(engine, voice.trim()).is_some())
        || profile_named(voice).ok().flatten().is_some()
}

pub fn resolve(engine: &str, voice: &str) -> Result<Choice<'static>, String> {
    switched_on(engine)?;
    resolve_in(registry::SYNTHESIS, engine, voice)
}

fn switched_on(engine: &str) -> Result<(), String> {
    let Some(flag) = registry::flag_for(engine) else {
        return Ok(());
    };
    let Some(spec) = registry::engine(engine) else {
        return Ok(());
    };
    if !registry::enabled(spec) {
        return Err(format!(
            "the {engine} speech engine stays off until the switch is on: {flag}=1, or `parlo voice switch on {engine}`"
        ));
    }
    if !spec.commercial && !crate::licence::accepted(spec) {
        return Err(format!(
            "the {engine} speech engine is non commercial, so its licence has to be accepted first: run `parlo voice setup {engine} --accept-non-commercial`, or accept it in Parlo"
        ));
    }
    Ok(())
}

pub fn resolve_in<'a>(
    engines: &'a [SynthSpec],
    engine: &str,
    voice: &str,
) -> Result<Choice<'a>, String> {
    let Some(chosen) = engines.iter().find(|spec| spec.id == engine) else {
        return Err(format!(
            "there is no {engine} speech engine in this build; it offers {}",
            list(engines)
        ));
    };
    let offered = offered(chosen);
    let Some(model) = matching(chosen, voice) else {
        let elsewhere = engines
            .iter()
            .filter(|spec| spec.id != chosen.id)
            .find(|spec| matching(spec, voice).is_some());
        return Err(match elsewhere {
            Some(other) => format!(
                "{voice} is a {} voice, not a {engine} one; {engine} offers {offered}",
                other.id
            ),
            None => format!(
                "the {engine} speech engine has no voice named {voice}; it offers {offered}"
            ),
        });
    };
    let file = match model.source {
        Source::Voice(file) | Source::Preset(file, _) => file,
        Source::Builtin => model.id,
        _ => return Err(format!("{} is not a voice model", model.id)),
    };
    Ok(Choice {
        engine: chosen,
        model,
        file,
    })
}

/// The first engine in this build that builds a voice from words, and that the
/// environment has switched on. Two are shipped, both Apache-2.0.
pub fn design_engine() -> Option<&'static crate::registry::SynthSpec> {
    crate::registry::SYNTHESIS
        .iter()
        .find(|engine| engine.design && crate::registry::enabled(engine))
}

const PREFERENCE: &[&str] = &["kokoro", "pocket", "sherpa", "piper"];

pub fn best_for_language(language: &str) -> Option<Choice<'static>> {
    let code = language.trim().split('-').next().unwrap_or("");
    if code.is_empty() {
        return None;
    }
    let status = crate::models::status();
    for engine in preference(code) {
        let Some(spec) = registry::engine(engine) else {
            continue;
        };
        if !registry::enabled(spec) {
            continue;
        }
        let Ok(choice) = for_language_in(registry::SYNTHESIS, spec.id, code) else {
            continue;
        };
        let installed = status
            .iter()
            .any(|model| model.id == choice.model.id && model.installed);
        // A built in voice is the build itself: there is no file on disk to
        // find. It still needs the package that runs it, and the adapter says
        // so when that package is missing rather than speaking silently.
        let resident = matches!(choice.model.source, Source::Builtin) || path(&choice).is_file();
        if installed && resident {
            return Some(choice);
        }
    }
    None
}

const EUROPEAN_PORTUGUESE_FIRST: &[&str] = &["piper", "pocket", "sherpa", "kokoro"];

fn preference(language: &str) -> &'static [&'static str] {
    if language == "pt" {
        return EUROPEAN_PORTUGUESE_FIRST;
    }
    PREFERENCE
}

pub fn for_language(engine: &str, language: &str) -> Result<Choice<'static>, String> {
    switched_on(engine)?;
    for_language_in(registry::SYNTHESIS, engine, language)
}

pub fn for_language_in<'a>(
    engines: &'a [SynthSpec],
    engine: &str,
    language: &str,
) -> Result<Choice<'a>, String> {
    let Some(chosen) = engines.iter().find(|spec| spec.id == engine) else {
        return Err(format!(
            "there is no {engine} speech engine in this build; it offers {}",
            list(engines)
        ));
    };
    let Some(model) = chosen
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .find(|spec| spec.languages.contains(&language))
    else {
        return Err(format!(
            "the {engine} speech engine has no voice that reads {language}; it reads {}",
            chosen.languages().join(", ")
        ));
    };
    let file = match model.source {
        Source::Voice(file) | Source::Preset(file, _) => file,
        Source::Builtin => model.id,
        _ => return Err(format!("{} is not a voice model", model.id)),
    };
    Ok(Choice {
        engine: chosen,
        model,
        file,
    })
}

pub fn stem(spec: &ModelSpec) -> &'static str {
    match spec.source {
        Source::Voice(file) => file.trim_end_matches(".onnx"),
        Source::Preset(_, speaker) => speaker,
        _ => spec.id,
    }
}

pub fn path(choice: &Choice<'_>) -> PathBuf {
    crate::models::models_root().join(choice.file)
}

/// The engine that offers a voice under its id, the stem of its file or the name
/// it is shown with, so a speaker reaches its engine without the caller naming
/// one.
pub fn engine_for(voice: &str) -> Option<&'static SynthSpec> {
    registry::SYNTHESIS
        .iter()
        .find(|engine| matching(engine, voice.trim()).is_some())
}

pub fn model_path(spec: &ModelSpec) -> PathBuf {
    crate::models::models_root().join(match spec.source {
        Source::Voice(file) | Source::Preset(file, _) => file,
        _ => spec.id,
    })
}

fn matching(engine: &SynthSpec, voice: &str) -> Option<&'static ModelSpec> {
    engine
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .find(|spec| spec.id == voice || stem(spec) == voice || spec.name == voice)
}

fn list(engines: &[SynthSpec]) -> String {
    engines
        .iter()
        .map(|engine| engine.id)
        .collect::<Vec<_>>()
        .join(", ")
}

fn offered(engine: &SynthSpec) -> String {
    engine
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .map(stem)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::{best_for_language, preference};

    #[test]
    fn the_voice_preference_puts_kokoro_first_and_the_european_voice_for_portuguese() {
        assert_eq!(preference("en").first(), Some(&"kokoro"));
        assert_eq!(preference("es").first(), Some(&"kokoro"));
        assert_eq!(preference("pt").first(), Some(&"piper"));
        assert_eq!(preference("pt")[1], "pocket");
        assert_eq!(preference("de").first(), Some(&"kokoro"));
        assert_eq!(preference("de")[1], "pocket");
        assert_eq!(preference("nl")[1], "pocket");
    }

    #[test]
    fn a_language_no_engine_speaks_has_no_best_voice() {
        assert!(best_for_language("").is_none());
        assert!(best_for_language("xx").is_none());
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
        let refused = resolve("chatterbox", "voice-chatterbox-en").unwrap_err();
        assert!(refused.contains("chatterbox"), "{refused}");
        assert!(refused.contains("PARLO_TTS_EXPRESSIVE"), "{refused}");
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
        let chosen = cloner_in(&engines, "pt-BR").expect("Portuguese can be cloned");
        assert_eq!(chosen.engine.id, "paid");
        let chosen = cloner_in(&engines, "en-US").expect("English can be cloned");
        assert_eq!(chosen.engine.id, "free");
        assert!(chosen.engine.commercial);
        assert_eq!(chosen.model.id, "voice-chatterbox-en");
    }

    #[test]
    fn portuguese_reaches_the_non_commercial_cloning_engine() {
        let refused = cloner_in(registry::SYNTHESIS, "pt-BR").unwrap_err();
        assert!(refused.contains("XTTS-v2"), "{refused}");
        assert!(refused.contains("PARLO_TTS_MULTILINGUAL"), "{refused}");
        assert!(refused.contains("non commercial"), "{refused}");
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
        assert_eq!(window_for("en"), ("chatterbox", registry::RefWindow::Head));
        assert_eq!(window_for("pt-BR"), ("xtts", registry::RefWindow::Best));
        assert_eq!(window_for("cy"), ("", registry::RefWindow::Best));
    }
}
