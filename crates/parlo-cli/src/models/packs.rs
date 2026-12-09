// SPDX-License-Identifier: AGPL-3.0-only
//! Curated sets of models: one choice installs a working combination, so a
//! person does not have to know which eleven files make dubbing run. Every model
//! here is one the registry already carries, so a pack adds no new licence.

use crate::models::{status, Model};

pub struct Pack {
    pub id: &'static str,
    pub name: &'static str,
    pub purpose: &'static str,
    pub models: &'static [&'static str],
    /// The voice engine this level recommends for the voices it adds. Only the
    /// fastest level, Quick in the app, keeps the small reader it always had.
    pub voice: Option<&'static str>,
}

pub const PACKS: &[Pack] = &[
    Pack {
        id: "rapido",
        name: "Light",
        purpose: "Two files: the fastest dictation and one voice for every language.",
        models: &["whisper-tiny", "voice-kokoro-en"],
        voice: None,
    },
    Pack {
        id: "equilibrado",
        name: "Balanced",
        purpose: "The best dictation, a spare reader and one voice for every language.",
        models: &[
            "parakeet",
            "whisper-tiny",
            "voice-kokoro-en",
            "voice-omnivoice",
        ],
        voice: Some("omnivoice"),
    },
    Pack {
        id: "qualidade",
        name: "Rich",
        purpose: "Every language with one translator, a larger reader and one voice.",
        models: &[
            "parakeet",
            "whisper-large-v3-turbo",
            "voice-kokoro-en",
            "voice-omnivoice",
            "mt-m2m100-418m",
        ],
        voice: Some("omnivoice"),
    },
    Pack {
        id: "maximo",
        name: "Complete",
        purpose: "The best of each job and who spoke, still six files.",
        models: &[
            "parakeet",
            "whisper-large-v3",
            "voice-kokoro-en",
            "mt-m2m100-418m",
            "speakers",
            "voice-omnivoice",
        ],
        voice: Some("omnivoice"),
    },
    Pack {
        id: "narracao",
        name: "Reading out loud",
        purpose: "One voice model for a book, a story or a long read.",
        models: &["voice-kokoro-en", "voice-omnivoice"],
        voice: Some("omnivoice"),
    },
    Pack {
        id: "ditado",
        name: "Dictation",
        purpose: "Speech to text on this machine, with a second reader for hard audio.",
        models: &["parakeet", "whisper", "voice-omnivoice"],
        voice: Some("omnivoice"),
    },
    Pack {
        id: "dobragem",
        name: "Dubbing",
        purpose: "Transcribe, translate and speak over a picture.",
        models: &[
            "whisper",
            "mt-m2m100-418m",
            "voice-kokoro-en",
            "voice-omnivoice",
        ],
        voice: Some("omnivoice"),
    },
];

pub fn find(id: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|pack| pack.id == id)
}

/// The models of the pack that are not installed yet, in the order the pack
/// lists them. An id the registry does not know is treated as missing, so a
/// stale pack cannot claim to be complete.
pub fn missing(pack: &Pack, status: &[Model]) -> Vec<&'static str> {
    pack.models
        .iter()
        .copied()
        .filter(|id| {
            !status
                .iter()
                .any(|model| model.id == *id && model.installed)
        })
        .collect()
}

pub fn as_json(pack: &Pack, status: &[Model]) -> serde_json::Value {
    let models: Vec<serde_json::Value> = pack
        .models
        .iter()
        .map(|id| {
            let found = status.iter().find(|model| model.id == *id);
            serde_json::json!({
                "id": id,
                "name": found.map(|model| model.name.clone()).unwrap_or_default(),
                "installed": found.map(|model| model.installed).unwrap_or(false),
                "bytes": found.map(|model| model.bytes).unwrap_or(0),
                "known": found.is_some(),
            })
        })
        .collect();
    let missing = missing(pack, status);
    let bytes: u64 = pack
        .models
        .iter()
        .filter_map(|id| status.iter().find(|model| model.id == *id))
        .map(|model| model.bytes)
        .sum();
    serde_json::json!({
        "id": pack.id,
        "name": pack.name,
        "purpose": pack.purpose,
        "models": models,
        "voice": voice_json(pack.voice),
        "missing": missing,
        "bytes": bytes,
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
    }

    #[test]
    fn every_level_but_quick_recommends_the_designing_voice() {
        assert!(find("rapido").unwrap().voice.is_none());
        for id in [
            "equilibrado",
            "qualidade",
            "maximo",
            "narracao",
            "ditado",
            "dobragem",
        ] {
            let pack = find(id).expect("a level");
            assert_eq!(pack.voice, Some("omnivoice"), "{id} recommends OmniVoice");
        }
        let voice = as_json(find("equilibrado").unwrap(), &[])["voice"].clone();
        assert_eq!(voice["id"], "omnivoice");
        assert_eq!(voice["commercial"], false);
    }

    #[test]
    fn a_pack_says_what_is_missing_in_the_order_it_lists() {
        let status = carried(&[("voice-kokoro-en", false), ("voice-omnivoice", false)]);
        let pack = find("narracao").expect("the reading pack");
        assert_eq!(
            missing(pack, &status),
            ["voice-kokoro-en", "voice-omnivoice"]
        );
        let json = as_json(pack, &status);
        assert_eq!(json["complete"], false);
        assert_eq!(json["bytes"], 20);
        assert_eq!(json["models"][0]["installed"], false);
        assert_eq!(json["missing"][0], "voice-kokoro-en");
    }

    #[test]
    fn a_complete_pack_has_nothing_to_install_and_an_unknown_model_is_missing() {
        let pack = find("ditado").expect("the dictation pack");
        let status = carried(&[
            ("parakeet", true),
            ("whisper", true),
            ("voice-omnivoice", true),
        ]);
        assert!(missing(pack, &status).is_empty());
        assert_eq!(as_json(pack, &status)["complete"], true);
        let half_known = carried(&[("parakeet", true)]);
        assert_eq!(missing(pack, &half_known), ["whisper", "voice-omnivoice"]);
        assert!(find("nada").is_none());
    }

    #[test]
    fn every_translating_level_uses_one_model_for_every_pair() {
        for id in ["qualidade", "maximo", "dobragem"] {
            let pack = find(id).expect("a level");
            assert!(
                pack.models.contains(&"mt-m2m100-418m"),
                "{id} has no translator"
            );
            assert!(
                !pack.models.iter().any(|model| model.starts_with("mt-p")
                    || model.starts_with("mt-e")
                    || model.starts_with("mt-f")),
                "{id} carries a single pair"
            );
        }
        for id in ["rapido", "equilibrado", "narracao", "ditado"] {
            let pack = find(id).expect("a level");
            assert!(
                !pack.models.iter().any(|model| model.starts_with("mt-")),
                "{id} installs a translator it does not need"
            );
        }
    }
}
