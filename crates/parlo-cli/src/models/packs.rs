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
}

pub const PACKS: &[Pack] = &[
    Pack {
        id: "rapido",
        name: "Suave",
        purpose: "The lightest set that still dictates and reads aloud.",
        models: &["parakeet", "voice-pt", "voice-en"],
    },
    Pack {
        id: "equilibrado",
        name: "Intermedio",
        purpose: "Dictation, a second reader and both translation directions.",
        models: &[
            "parakeet",
            "whisper",
            "voice-pt",
            "voice-en",
            "voice-kokoro-en",
            "mt-pt-en",
            "mt-en-pt",
        ],
    },
    Pack {
        id: "qualidade",
        name: "Rico",
        purpose: "A larger reader, more voices and who spoke in a meeting.",
        models: &[
            "parakeet",
            "whisper-large-v3-turbo",
            "voice-pt",
            "voice-br",
            "voice-en",
            "voice-sherpa-pt",
            "voice-sherpa-en",
            "voice-kokoro-en",
            "mt-pt-en",
            "mt-en-pt",
            "speakers",
        ],
    },
    Pack {
        id: "maximo",
        name: "Completo",
        purpose: "Every reader and translator this build carries, at its largest.",
        models: &[
            "parakeet",
            "whisper-large-v3",
            "whisper-distil-large-v3",
            "voice-pt",
            "voice-br",
            "voice-en",
            "voice-sherpa-pt",
            "voice-sherpa-en",
            "voice-kokoro-en",
            "mt-pt-en",
            "mt-en-pt",
            "mt-pt-es",
            "mt-es-pt",
            "mt-en-es",
            "mt-es-en",
            "speakers",
        ],
    },
    Pack {
        id: "narracao",
        name: "Reading out loud",
        purpose: "Voices for a book, a story or a long read.",
        models: &[
            "voice-pt",
            "voice-br",
            "voice-sherpa-pt",
            "voice-sherpa-en",
            "voice-kokoro-en",
        ],
    },
    Pack {
        id: "ditado",
        name: "Dictation",
        purpose: "Speech to text on this machine, with a second reader for hard audio.",
        models: &["parakeet", "whisper"],
    },
    Pack {
        id: "dobragem",
        name: "Dubbing",
        purpose: "Transcribe, translate and speak over a picture.",
        models: &[
            "whisper",
            "mt-pt-en",
            "mt-en-pt",
            "voice-pt",
            "voice-br",
            "voice-en",
            "voice-kokoro-en",
        ],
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
        "missing": missing,
        "bytes": bytes,
        "complete": missing.is_empty(),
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
    fn a_pack_says_what_is_missing_in_the_order_it_lists() {
        let status = carried(&[
            ("voice-pt", true),
            ("voice-br", false),
            ("voice-sherpa-pt", true),
            ("voice-sherpa-en", false),
            ("voice-kokoro-en", false),
        ]);
        let pack = find("narracao").expect("the reading pack");
        assert_eq!(
            missing(pack, &status),
            ["voice-br", "voice-sherpa-en", "voice-kokoro-en"]
        );
        let json = as_json(pack, &status);
        assert_eq!(json["complete"], false);
        assert_eq!(json["bytes"], 50);
        assert_eq!(json["models"][0]["installed"], true);
        assert_eq!(json["models"][1]["installed"], false);
        assert_eq!(json["missing"][0], "voice-br");
    }

    #[test]
    fn a_complete_pack_has_nothing_to_install_and_an_unknown_model_is_missing() {
        let pack = find("ditado").expect("the dictation pack");
        let status = carried(&[("parakeet", true), ("whisper", true)]);
        assert!(missing(pack, &status).is_empty());
        assert_eq!(as_json(pack, &status)["complete"], true);
        let half_known = carried(&[("parakeet", true)]);
        assert_eq!(missing(pack, &half_known), ["whisper"]);
        assert!(find("nada").is_none());
    }
}
