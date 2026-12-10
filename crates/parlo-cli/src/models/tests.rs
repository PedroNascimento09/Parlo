// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

#[test]
fn a_diariser_is_either_installed_or_says_where_to_go() {
    let rows = status();
    assert!(
        crate::registry::model("pyannote-3.1").is_some_and(|spec| spec.bytes > 0),
        "pyannote has a download"
    );
    assert_eq!(gate_of("pyannote-3.1"), None, "pyannote is installable");
    let sortformer = rows
        .iter()
        .find(|model| model.id == "sortformer-v1")
        .expect("the sortformer row");
    assert!(!sortformer.installed);
    assert_eq!(sortformer.bytes, 0);
    assert!(
        gate_of("sortformer-v1").is_some_and(|link| link.starts_with("https://")),
        "sortformer gives no address"
    );
}

#[test]
fn every_voice_model_is_listed_under_the_engine_that_offers_it() {
    let models = vec![
        Model {
            id: "voice-pt",
            name: "Portuguese voice".into(),
            kind: "voice",
            feature: "Read aloud",
            installed: true,
            bytes: 63,
        },
        Model {
            id: "voice-de",
            name: "German voice".into(),
            kind: "voice",
            feature: "Read aloud",
            installed: false,
            bytes: 0,
        },
    ];
    let rows = engine_rows(&models);
    let listed: usize = rows
        .iter()
        .map(|row| row["voices"].as_array().map(Vec::len).unwrap_or(0))
        .sum();
    let declared = crate::registry::MODELS
        .iter()
        .filter(|spec| spec.kind == "voice")
        .count();
    assert_eq!(listed, declared);
    let piper = rows
        .iter()
        .find(|row| row["id"] == "piper")
        .expect("the piper engine");
    assert_eq!(piper["state"], "partial");
    assert_eq!(piper["installed"], 1);
    assert_eq!(
        piper["total"],
        crate::registry::engine("piper")
            .expect("the piper engine")
            .voices
            .len()
    );
    assert!(piper["bytes"].as_u64().unwrap_or(0) > 0);
    assert!(piper["languages"].as_array().map(Vec::len).unwrap_or(0) > 1);
    assert!(!piper["licence"].as_str().unwrap_or("").is_empty());
}

fn held(units: &[&str]) -> Vec<UnitState> {
    units
        .iter()
        .map(|unit| UnitState {
            unit: (*unit).to_string(),
            loaded: true,
            idle_seconds: Some(45),
            policy: 30,
            policy_origin: "global".to_string(),
        })
        .collect()
}

#[test]
fn dictation_needs_the_recogniser_the_engine_will_use() {
    let models = vec![
        Model {
            id: "whisper",
            name: "Whisper base".into(),
            kind: "recogniser",
            feature: "Dictation",
            installed: true,
            bytes: 145,
        },
        Model {
            id: "parakeet",
            name: "Parakeet".into(),
            kind: "recogniser",
            feature: "Dictation",
            installed: false,
            bytes: 0,
        },
    ];
    assert!(!dictation_ready_for(&models, "parakeet"));
    assert!(dictation_ready_for(&models, "whisper"));
    assert!(!ready(&models));
}

#[test]
fn the_quick_recogniser_is_the_small_one_and_comes_first() {
    assert_eq!(quick_order(), ["whisper", "parakeet"]);
    let whisper = crate::registry::model("whisper").unwrap().bytes;
    let parakeet = crate::registry::model("parakeet").unwrap().bytes;
    assert!(
        whisper < parakeet,
        "the first download must be the smaller of the two"
    );
}

#[test]
fn whisper_is_installed_only_when_the_weights_are_there() {
    let root = std::env::temp_dir().join(format!("parlo-whisper-{}", std::process::id()));
    let cache = root.join("hub");
    let folder = cache
        .join("models--Systran--faster-whisper-base")
        .join("snapshots")
        .join("abc");
    fs::create_dir_all(&folder).unwrap();
    assert_eq!(whisper_installed(&cache, "base"), None);
    fs::write(folder.join("model.bin"), vec![0u8; 2048]).unwrap();
    assert_eq!(whisper_installed(&cache, "base"), Some(2048));
    assert_eq!(whisper_installed(&cache, "small"), None);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn every_model_maps_to_the_unit_the_engine_reports() {
    assert_eq!(unit_of("parakeet"), Some("recognition"));
    assert_eq!(unit_of("voice-en"), Some("voice"));
    assert_eq!(unit_of("voice-de"), Some("voice"));
    assert_eq!(unit_of("voice-fr"), Some("voice"));
    assert_eq!(unit_of("mt-m2m100-418m"), Some("translation"));
    assert_eq!(unit_of("nonsense"), None);
}

#[test]
fn a_previous_copy_lives_beside_the_model() {
    let path = std::path::Path::new("C:/models/parakeet");
    assert_eq!(
        previous_of(path),
        std::path::Path::new("C:/models/parakeet.previous")
    );
}

#[test]
fn a_folder_is_adoptable_only_when_every_file_matches() {
    let root = std::env::temp_dir().join(format!("parlo-adopt-{}", std::process::id()));
    let left = root.join("left");
    let right = root.join("right");
    fs::create_dir_all(left.join("inner")).unwrap();
    fs::create_dir_all(right.join("inner")).unwrap();
    fs::write(left.join("inner/model.bin"), vec![1u8; 64]).unwrap();
    assert!(!same_tree(&left, &right));
    fs::write(right.join("inner/model.bin"), vec![1u8; 64]).unwrap();
    assert!(same_tree(&left, &right));
    fs::write(right.join("inner/model.bin"), vec![2u8; 64]).unwrap();
    assert!(!same_tree(&left, &right));
    fs::write(right.join("inner/model.bin"), vec![1u8; 32]).unwrap();
    assert!(!same_tree(&left, &right));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_relative_folder_is_refused_before_anything_moves() {
    let error = relocate("models-here").unwrap_err();
    assert!(error.contains("full path"), "{error}");
}

#[test]
fn every_translator_is_listed_and_removable() {
    let ids: Vec<&str> = status().iter().map(|model| model.id).collect();
    for id in ["mt-m2m100-418m", "mt-nllb-200", "mt-opus-mul-en"] {
        assert!(ids.contains(&id), "{id} is not listed");
        assert!(paths_for(id).is_some(), "{id} has no folder");
    }
}

#[test]
fn the_bytes_of_a_stopped_download_come_back_out_of_the_folder_set_aside() {
    let root = std::env::temp_dir().join(format!("parlo-partials-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let previous = root.join("xtts.previous");
    let path = root.join("xtts");
    std::fs::create_dir_all(previous.join("nested")).unwrap();
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(previous.join("model.pth.part"), b"kept").unwrap();
    std::fs::write(previous.join("nested").join("config.json.part"), b"also").unwrap();
    std::fs::write(previous.join("model.pth"), b"the old install").unwrap();
    super::carry_partials(&previous, &path);
    assert_eq!(std::fs::read(path.join("model.pth.part")).unwrap(), b"kept");
    assert_eq!(
        std::fs::read(path.join("nested").join("config.json.part")).unwrap(),
        b"also"
    );
    assert!(!path.join("model.pth").exists());
    assert!(!previous.join("model.pth.part").exists());
    let _ = std::fs::remove_dir_all(&root);
}

/// The slot is one per process, so the two tests that touch it take turns.
fn slot_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

#[test]
fn cancelling_without_a_download_says_so() {
    let _turn = slot_lock();
    assert!(cancel().unwrap_err().contains("no download"));
}

#[test]
fn a_package_install_can_be_stopped_like_a_download() {
    let _turn = slot_lock();
    let args = vec!["-c".to_string(), "import time; time.sleep(30)".to_string()];
    let thread = std::thread::spawn(move || super::run_visible(&super::python_path(), &args));
    let mut waited = 0;
    while !download_running() && waited < 100 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        waited += 1;
    }
    assert!(download_running(), "the step was never watched");
    cancel().unwrap();
    let outcome = thread.join().unwrap();
    let error = outcome.unwrap_err();
    assert!(error.contains("stopped"), "{error}");
    assert!(!download_running());
}

#[test]
fn every_model_says_why_it_is_the_one_offered() {
    let models = status();
    let parsed: serde_json::Value =
        serde_json::from_str(&as_json(&models, &Lifecycle::default(), false, "")).unwrap();
    let rows = parsed["models"].as_array().unwrap();
    assert!(!rows.is_empty());
    for row in rows {
        let reason = row["reason"].as_str().unwrap();
        assert!(reason.contains("this machine has"), "{reason}");
    }
    assert!(parsed["machine"]["cores"].as_u64().unwrap() >= 1);
}

#[test]
fn a_gated_model_names_the_card_to_accept() {
    let models = status();
    for id in ["pyannote-3.1", "voice-csm-1b"] {
        let row = models
            .iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("{id} is listed"));
        let reason = reason_for(row, "8 GB");
        assert!(
            reason.contains("https://huggingface.co/") && reason.contains("read token"),
            "{reason}"
        );
    }
}

#[test]
fn installed_models_are_never_downloading() {
    let models = vec![Model {
        id: "voice-omnivoice",
        name: "voice".to_string(),
        kind: "voice",
        feature: "Read aloud",
        installed: true,
        bytes: 1024,
    }];
    assert!(!downloading(&models));
    let body = as_json(&models, &Lifecycle::default(), false, "");
    assert!(body.contains("\"downloading\":false"));
}

#[test]
fn an_unknown_model_is_refused_before_any_file_is_touched() {
    assert!(remove("nonsense").is_err());
}

#[test]
fn every_removable_model_names_the_switch_it_turns_off() {
    assert_eq!(feature_of("voice-pt"), Some("voice"));
    assert_eq!(feature_of("voice-en"), Some("voice"));
    assert_eq!(feature_of("mt-m2m100-418m"), Some("translation"));
    assert_eq!(feature_of("mt-nllb-200"), Some("translation"));
    assert_eq!(feature_of("parakeet"), None);
}

#[test]
fn every_row_carries_its_own_id_and_feature() {
    let models = status();
    assert!(models.iter().all(|model| !model.id.is_empty()));
    assert!(models.iter().any(|model| model.feature == "Dictation"));
    let body = as_json(&models, &Lifecycle::default(), false, "");
    assert!(body.contains("\"dictation\":"));
}

#[test]
fn the_models_root_is_absolute_after_resolution() {
    assert!(models_root().is_absolute() || models_root().starts_with("engines"));
}

#[test]
fn the_portuguese_voice_is_european() {
    let voice = crate::registry::model("voice-pt").expect("a Portuguese voice is offered");
    let file = match voice.source {
        crate::registry::Source::Voice(file) => file,
        _ => panic!("the Portuguese voice must point at a file"),
    };
    assert!(file.starts_with("pt_PT-"), "{file}");
    let paths = paths_for("voice-pt").unwrap();
    assert_eq!(paths[0].file_name().unwrap(), file);
}

#[test]
fn a_model_says_whether_it_sits_in_memory() {
    let models = vec![
        Model {
            id: "parakeet",
            name: "recogniser".to_string(),
            kind: "recogniser",
            feature: "Dictation",
            installed: true,
            bytes: 10,
        },
        Model {
            id: "mt-m2m100-418m",
            name: "translator".to_string(),
            kind: "translation",
            feature: "Translation",
            installed: true,
            bytes: 10,
        },
        Model {
            id: "voice-omnivoice",
            name: "voice".to_string(),
            kind: "voice",
            feature: "Read aloud",
            installed: false,
            bytes: 0,
        },
    ];
    let lifecycle = Lifecycle {
        manage: true,
        units: held(&["recognition", "dictation translation"]),
    };
    let parsed: serde_json::Value =
        serde_json::from_str(&as_json(&models, &lifecycle, false, "")).unwrap();
    let rows = parsed["models"].as_array().unwrap();
    assert_eq!(rows[0]["state"], "loaded");
    assert_eq!(rows[1]["state"], "loaded");
    assert_eq!(rows[2]["state"], "not installed");
    assert_eq!(rows[0]["idle_seconds"], 45);
    assert_eq!(rows[0]["policy"], 30);
    assert_eq!(rows[0]["policy_origin"], "global");
    assert!(rows[2]["idle_seconds"].is_null());
    assert!(rows[2]["policy"].is_null());
}

#[test]
fn a_model_that_was_not_asked_for_reads_as_on_disk() {
    let models = vec![Model {
        id: "voice-omnivoice",
        name: "voice".to_string(),
        kind: "voice",
        feature: "Read aloud",
        installed: true,
        bytes: 10,
    }];
    let parsed: serde_json::Value =
        serde_json::from_str(&as_json(&models, &Lifecycle::default(), false, "")).unwrap();
    assert_eq!(parsed["models"][0]["state"], "installed");
}

#[test]
fn the_recogniser_reads_in_use_while_the_engine_works() {
    let models = vec![
        Model {
            id: "parakeet",
            name: "recogniser".to_string(),
            kind: "recogniser",
            feature: "Dictation",
            installed: true,
            bytes: 10,
        },
        Model {
            id: "voice-omnivoice",
            name: "voice".to_string(),
            kind: "voice",
            feature: "Read aloud",
            installed: true,
            bytes: 10,
        },
    ];
    let lifecycle = Lifecycle {
        manage: true,
        units: held(&["recognition"]),
    };
    let parsed: serde_json::Value =
        serde_json::from_str(&as_json(&models, &lifecycle, true, "")).unwrap();
    assert_eq!(parsed["models"][0]["state"], "in use");
    assert_eq!(parsed["models"][1]["state"], "installed");
    let idle: serde_json::Value =
        serde_json::from_str(&as_json(&models, &lifecycle, false, "")).unwrap();
    assert_eq!(idle["models"][0]["state"], "loaded");
}

#[test]
fn every_row_states_a_number_or_says_there_is_none() {
    let models = status();
    let parsed: serde_json::Value =
        serde_json::from_str(&as_json(&models, &Lifecycle::default(), false, "")).unwrap();
    for row in parsed["models"].as_array().unwrap() {
        let quality = row["quality"].as_str().unwrap();
        assert!(!quality.is_empty(), "{}", row["id"]);
    }
    let voice = models.iter().find(|model| model.id == "voice-en").unwrap();
    assert!(quality_for(voice).contains("no quality number measured"));
}

#[test]
fn a_non_commercial_voice_needs_an_explicit_acceptance_before_it_downloads() {
    let mut config = crate::config::load();
    config.acceptances.remove("xtts");
    crate::config::save(&config).expect("the config saves");
    let refused = install::accept(&["voice-xtts-multi"], false).unwrap_err();
    assert!(refused.contains("non commercial"), "{refused}");
    assert!(refused.contains("coqui.ai/cpml"), "{refused}");
    assert!(refused.contains("accept the licence in Parlo"), "{refused}");
    assert!(install::accept(&["voice-xtts-multi"], true).is_ok());
    assert!(install::accept(&["voice-pt"], false).is_ok());
    assert!(install::accept(&[], false).is_ok());
}

#[test]
fn an_engine_folder_is_found_beside_the_program_whatever_the_working_folder() {
    let root = std::env::temp_dir().join(format!("parlo-locate-{}", std::process::id()));
    let bundle = root.join("bundle");
    let engine = bundle.join("engines").join("cascade");
    std::fs::create_dir_all(engine.join("parlo_cascade")).unwrap();
    std::fs::create_dir_all(engine.join("scripts")).unwrap();
    std::fs::write(engine.join("scripts").join("setup_models.py"), b"").unwrap();
    let exe = bundle.join("bin").join("parlo.exe");
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    std::fs::write(&exe, b"").unwrap();
    let relative = std::path::Path::new("engines").join("cascade");
    assert_eq!(locate(&relative, Some(&exe)), Some(engine.clone()));
    let empty = root.join("empty").join("parlo.exe");
    std::fs::create_dir_all(empty.parent().unwrap()).unwrap();
    std::fs::write(&empty, b"").unwrap();
    assert_eq!(locate(&relative, Some(&empty)), None);
    let _ = std::fs::remove_dir_all(&root);
}
