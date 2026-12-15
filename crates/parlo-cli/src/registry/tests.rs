// SPDX-License-Identifier: AGPL-3.0-only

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
fn every_model_this_build_does_not_install_names_where_to_go() {
    let gated: Vec<&ModelSpec> = MODELS
        .iter()
        .filter(|spec| matches!(spec.source, Source::Gated(_)))
        .collect();
    assert_eq!(gated.len(), 1);
    for spec in gated {
        let Source::Gated(link) = spec.source else {
            continue;
        };
        assert!(
            link.starts_with("https://"),
            "{} has no address to reach",
            spec.id
        );
        assert_eq!(spec.bytes, 0, "{} says it has bytes to fetch", spec.id);
    }
}

#[test]
fn every_translator_covers_more_than_one_language() {
    for spec in MODELS.iter().filter(|spec| spec.kind == "translation") {
        assert!(spec.languages.len() > 1, "{} translates nothing", spec.id);
    }
}

#[test]
fn every_voice_can_be_downloaded() {
    let catalogue = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../engines/cascade/scripts/setup_data.py"),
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
            "moss",
            "gpt-sovits",
            "dots",
            "indextts",
            "ming",
            "confucius",
            "outetts",
            "voxcpm",
            "cosyvoice",
            "mbrola",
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
    assert_eq!(flag_for("indextts"), Some("PARLO_TTS_INDEXTTS"));
    assert_eq!(flag_for("outetts"), Some("PARLO_TTS_OUTETTS"));
    assert_eq!(flag_for("mbrola"), Some("PARLO_TTS_MBROLA"));
    assert_eq!(flag_for("moss"), Some("PARLO_TTS_MOSS"));
    assert_eq!(flag_for("gpt-sovits"), Some("PARLO_TTS_GPT_SOVITS"));
    assert_eq!(flag_for("dots"), Some("PARLO_TTS_DOTS"));
    assert_eq!(flag_for("ming"), Some("PARLO_TTS_MING"));
    assert_eq!(flag_for("confucius"), Some("PARLO_TTS_CONFUCIUS"));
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
            "moss",
            "gpt-sovits",
            "dots",
            "indextts",
            "ming",
            "confucius",
            "outetts",
            "voxcpm",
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
fn the_remaining_units_cover_voices_and_speakers_but_no_translator() {
    let units = remaining_units();
    assert!(units.contains(&"voice-en"));
    assert!(
        !units.contains(&"mt-m2m100-418m"),
        "a translator is installed by a mode, never unasked"
    );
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
fn three_engines_build_a_voice_from_words_under_a_permissive_licence() {
    let designing: Vec<&str> = SYNTHESIS
        .iter()
        .filter(|engine| engine.design)
        .map(|engine| engine.id)
        .collect();
    assert_eq!(designing, vec!["voxcpm", "cosyvoice", "omnivoice"]);
    for engine in SYNTHESIS
        .iter()
        .filter(|engine| engine.design && engine.commercial)
    {
        for voice in engine.voices {
            let spec = model(voice).unwrap_or_else(|| panic!("{voice} is not a model"));
            assert_eq!(
                spec.capabilities,
                &["clone"],
                "{} designs its own voice, so {voice} is only a reference to clone",
                engine.id
            );
        }
        assert!(
            engine.design && !engine.default,
            "{} designs and is never the default reader",
            engine.id
        );
    }
    let omnivoice = engine("omnivoice").expect("omnivoice is in the registry");
    assert!(
        omnivoice.design && !omnivoice.commercial,
        "omnivoice designs a voice from tags and its weights are non commercial"
    );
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
fn engines_that_need_a_reference_never_claim_to_speak_on_their_own() {
    // These adapters drop a voice whose reference wave is not on disk, so a
    // catalogue voice with no reference can never be spoken by them. If the
    // registry said "speak" for one, automatic reading would pick it, pass
    // its installed check, and then fail at runtime with no reference.
    const REFERENCE_ONLY: &[&str] = &[
        "voice-xtts-multi",
        "voice-moss-nano",
        "voice-gpt-sovits-clone",
        "voice-dots-clone",
        "voice-indextts-clone",
        "voice-ming-clone",
        "voice-confucius-clone",
    ];
    for id in REFERENCE_ONLY {
        let spec = model(id).unwrap_or_else(|| panic!("{id} is not a model"));
        assert_eq!(
            spec.capabilities,
            &["clone"],
            "{id} needs a reference recording, so it must not claim to speak on its own"
        );
    }
    // OuteTTS is the opposite case: its adapter loads a built in speaker when
    // no reference is given, so it may read on its own and clone.
    let outetts = model("voice-outetts-clone").expect("outetts is a model");
    assert_eq!(outetts.capabilities, &["speak", "clone"]);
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
        .map(|adapter| format!("docs/ENGINES.md names engines/{adapter} and no engine declares it"))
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
