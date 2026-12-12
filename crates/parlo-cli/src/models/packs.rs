// SPDX-License-Identifier: AGPL-3.0-only

use crate::models::{status, Model};

pub struct Pack {
    pub id: &'static str,
    pub name: &'static str,
    pub purpose: &'static str,
    pub models: &'static [&'static str],
    pub voice: Option<&'static str>,
}

pub const PACKS: &[Pack] = &[
    Pack {
        id: "rapido",
        name: "Light",
        purpose: "OmniVoice, Whisper tiny dictation, and Whisper base.",
        models: &["voice-omnivoice", "sherpa-whisper-tiny", "whisper"],
        voice: Some("omnivoice"),
    },
    Pack {
        id: "equilibrado",
        name: "Balanced",
        purpose: "OmniVoice, Whisper tiny dictation, Whisper large v3 turbo, and Parakeet.",
        models: &[
            "voice-omnivoice",
            "sherpa-whisper-tiny",
            "whisper-large-v3-turbo",
            "parakeet",
        ],
        voice: Some("omnivoice"),
    },
    Pack {
        id: "qualidade",
        name: "Rich",
        purpose:
            "OmniVoice, Whisper tiny dictation, Whisper large v3, Parakeet, and NLLB translation.",
        models: &[
            "voice-omnivoice",
            "sherpa-whisper-tiny",
            "whisper-large-v3",
            "parakeet",
            "mt-nllb-200",
        ],
        voice: Some("omnivoice"),
    },
    Pack {
        id: "maximo",
        name: "Complete",
        purpose:
            "OmniVoice, Whisper tiny dictation, Whisper large v3, Parakeet, and NLLB translation.",
        models: &[
            "voice-omnivoice",
            "sherpa-whisper-tiny",
            "whisper-large-v3",
            "parakeet",
            "mt-nllb-200",
        ],
        voice: Some("omnivoice"),
    },
    Pack {
        id: "estudio",
        name: "Studio",
        purpose: "Whisper large v3 turbo and NLLB translation beside the same voice.",
        models: &[
            "voice-omnivoice",
            "whisper-large-v3-turbo",
            "mt-nllb-200",
            "speakers",
        ],
        voice: Some("omnivoice"),
    },
];

pub fn find(id: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|pack| pack.id == id)
}

pub fn models(pack: &Pack) -> Vec<&'static str> {
    pack.models.to_vec()
}

pub fn missing(pack: &Pack, status: &[Model]) -> Vec<&'static str> {
    absent(pack, status, &[])
}

pub fn absent(pack: &Pack, status: &[Model], skip: &[String]) -> Vec<&'static str> {
    models(pack)
        .into_iter()
        .filter(|id| !skip.iter().any(|left| left == id))
        .filter(|id| {
            !status
                .iter()
                .any(|model| model.id == *id && model.installed)
        })
        .collect()
}

pub fn as_json(pack: &Pack, status: &[Model]) -> serde_json::Value {
    let entries: Vec<serde_json::Value> = models(pack)
        .into_iter()
        .map(|id| {
            let found = status.iter().find(|model| model.id == id);
            let spec = crate::registry::model(id);
            let bytes = found
                .map(|model| model.bytes)
                .filter(|bytes| *bytes > 0)
                .or_else(|| spec.map(|spec| spec.bytes))
                .unwrap_or(0);
            let installed = found.map(|model| model.installed).unwrap_or(false);
            serde_json::json!({
                "id": id,
                "name": found.map(|model| model.name.clone()).unwrap_or_default(),
                "kind": found.map(|model| model.kind).unwrap_or_default(),
                "licence": spec.map(|spec| spec.licence).unwrap_or_default(),
                "languages": spec.map(|spec| spec.languages.len()).unwrap_or(0),
                "installed": installed,
                "bytes": bytes,
                "known": found.is_some(),
            })
        })
        .collect();
    let missing = missing(pack, status);
    let bytes: u64 = entries
        .iter()
        .map(|entry| entry["bytes"].as_u64().unwrap_or(0))
        .sum();
    let missing_bytes: u64 = entries
        .iter()
        .filter(|entry| !entry["installed"].as_bool().unwrap_or(false))
        .map(|entry| entry["bytes"].as_u64().unwrap_or(0))
        .sum();
    serde_json::json!({
        "id": pack.id,
        "name": pack.name,
        "purpose": pack.purpose,
        "models": entries,
        "voice": voice_json(pack.voice),
        "missing": missing,
        "bytes": bytes,
        "missing_bytes": missing_bytes,
        "complete": missing.is_empty(),
    })
}

fn voice_json(id: Option<&str>) -> serde_json::Value {
    let Some(engine) = id.and_then(crate::registry::engine) else {
        return serde_json::Value::Null;
    };
    let installed = engine
        .voices
        .iter()
        .copied()
        .filter_map(crate::registry::model)
        .any(|model| crate::voice::model_path(model).is_file());
    serde_json::json!({
        "id": engine.id,
        "name": engine.name,
        "licence": engine.licence,
        "commercial": engine.commercial,
        "installed": installed,
        "switched_on": crate::licence::switch_on(engine.id),
    })
}

pub fn list() -> Vec<serde_json::Value> {
    let status = status();
    PACKS.iter().map(|pack| as_json(pack, &status)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn carried(pairs: &[(&'static str, bool)]) -> Vec<Model> {
        pairs
            .iter()
            .map(|(id, installed)| Model {
                id,
                name: id.to_string(),
                kind: "voice",
                feature: "speech",
                installed: *installed,
                bytes: 10,
            })
            .collect()
    }

    #[test]
    fn the_modes_run_from_the_lightest_to_the_fullest() {
        let names: Vec<&str> = PACKS.iter().map(|pack| pack.name).collect();
        assert_eq!(names, ["Light", "Balanced", "Rich", "Complete", "Studio"]);
    }

    #[test]
    fn every_pack_names_models_the_registry_carries() {
        for pack in PACKS {
            for id in pack.models {
                assert!(
                    crate::registry::model(id).is_some(),
                    "the pack {} names {id}, which is not a model",
                    pack.id
                );
            }
        }
        assert!(find("nada").is_none());
    }

    #[test]
    fn every_mode_carries_one_voice_and_one_translator() {
        for pack in PACKS {
            let mut voices = 0;
            let mut translators = 0;
            let mut recognisers = 0;
            for id in pack.models {
                let Some(spec) = crate::registry::model(id) else {
                    continue;
                };
                match spec.kind {
                    "voice" => voices += 1,
                    "translation" => translators += 1,
                    "recogniser" => recognisers += 1,
                    _ => {}
                }
            }
            assert_eq!(voices, 1, "{} has {} voices", pack.id, voices);
            assert!(translators <= 1, "{} carries two translators", pack.id);
            assert!(recognisers >= 1, "{} has no recogniser", pack.id);
        }
    }

    #[test]
    fn every_mode_reads_with_omnivoice() {
        for pack in PACKS {
            let voice = pack
                .models
                .iter()
                .filter_map(|id| crate::registry::model(id))
                .find(|spec| spec.kind == "voice")
                .expect("a voice");
            assert_eq!(
                voice.id, "voice-omnivoice",
                "{} names another voice",
                pack.id
            );
            assert_eq!(
                pack.voice,
                Some("omnivoice"),
                "{} names another engine",
                pack.id
            );
        }
    }

    #[test]
    fn every_mode_reads_in_many_languages() {
        for pack in PACKS {
            let voice = pack
                .models
                .iter()
                .filter_map(|id| crate::registry::model(id))
                .find(|spec| spec.kind == "voice")
                .expect("a voice");
            assert!(
                voice.languages.len() > 10,
                "{} reads in {} languages",
                pack.id,
                voice.languages.len()
            );
            let engine = crate::registry::engine_of(voice.id).map(|engine| engine.id);
            assert_eq!(engine, pack.voice, "{} names another engine", pack.id);
        }
    }

    #[test]
    fn a_pack_says_what_is_missing_in_the_order_it_lists() {
        let status = carried(&[("voice-omnivoice", false), ("parakeet", false)]);
        let pack = find("qualidade").expect("the rich mode");
        assert_eq!(
            missing(pack, &status),
            [
                "voice-omnivoice",
                "sherpa-whisper-tiny",
                "whisper-large-v3",
                "parakeet",
                "mt-nllb-200"
            ]
        );
        assert_eq!(missing(find("maximo").unwrap(), &status).len(), 5);
        let json = as_json(pack, &status);
        assert_eq!(json["complete"], false);
        assert_eq!(json["models"][0]["installed"], false);
        assert_eq!(json["models"][0]["kind"], "voice");
        assert_eq!(json["missing"][0], "voice-omnivoice");
    }

    #[test]
    fn a_left_out_model_is_not_installed() {
        let pack = find("qualidade").expect("the rich mode");
        let skip = vec!["mt-nllb-200".to_string()];
        let left = absent(pack, &[], &skip);
        assert!(!left.contains(&"mt-nllb-200"), "{left:?}");
        assert!(left.contains(&"parakeet"));
    }

    #[test]
    fn a_complete_pack_has_nothing_to_install_and_an_unknown_model_is_missing() {
        let pack = find("qualidade").expect("the rich mode");
        let status = carried(&[
            ("voice-omnivoice", true),
            ("sherpa-whisper-tiny", true),
            ("whisper-large-v3", true),
            ("parakeet", true),
            ("mt-nllb-200", true),
        ]);
        assert!(missing(pack, &status).is_empty());
        assert_eq!(as_json(pack, &status)["complete"], true);
        let half_known = carried(&[("parakeet", true)]);
        assert_eq!(
            missing(pack, &half_known),
            [
                "voice-omnivoice",
                "sherpa-whisper-tiny",
                "whisper-large-v3",
                "mt-nllb-200"
            ]
        );
    }
}
