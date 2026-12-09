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
        purpose: "Both translation directions and a larger reader, with one voice.",
        models: &[
            "parakeet",
            "whisper-large-v3-turbo",
            "voice-kokoro-en",
            "voice-omnivoice",
            "mt-pt-en",
            "mt-en-pt",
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

const DEFAULT_PAIR: (&str, &str) = ("pt", "en");

/// The translation pairs a pack installs for the pair the person chose, in the
/// order they are listed: the direction they picked, then the way back. With
/// nothing chosen the Portuguese pair stays the default. A direction the
/// registry does not carry is left out, so a pack never claims a model it
/// cannot install.
pub fn directions(from: &str, to: &str) -> Vec<&'static str> {
    let (from, to) = match (language(from), language(to)) {
        (Some(from), Some(to)) => (from, to),
        _ => DEFAULT_PAIR,
    };
    let Some(forward) = crate::registry::model(&format!("mt-{from}-{to}")) else {
        return Vec::new();
    };
    let mut out = vec![forward.id];
    if let Some(back) = crate::registry::model(&format!("mt-{to}-{from}")) {
        out.push(back.id);
    }
    out
}

fn language(code: &str) -> Option<&str> {
    let code = code.trim();
    (!code.is_empty()).then_some(code)
}

pub fn find(id: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|pack| pack.id == id)
}

/// A pack entry that names one direction, `mt-pt-en`, and not a model that
/// answers every pair on its own, `mt-m2m100-418m`.
fn is_pair(id: &str) -> bool {
    let mut parts = id.split('-').skip(1);
    let (Some(from), Some(to), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    from.len() == 2 && to.len() == 2
}

/// The models a pack installs for a chosen pair, with each direction entry
/// replaced by the direction the person picked. A multilingual model stays as
/// it is listed, because it needs no pair.
pub fn units(pack: &Pack, from: &str, to: &str) -> Vec<&'static str> {
    let directions = directions(from, to);
    let mut at = 0;
    pack.models
        .iter()
        .filter_map(|id| {
            if !is_pair(id) {
                return Some(*id);
            }
            let replaced = directions.get(at).copied();
            at += 1;
            replaced
        })
        .collect()
}

/// The models of the pack that are not installed yet, in the order the pack
/// lists them. An id the registry does not know is treated as missing, so a
/// stale pack cannot claim to be complete.
pub fn missing(pack: &Pack, status: &[Model], from: &str, to: &str) -> Vec<&'static str> {
    units(pack, from, to)
        .into_iter()
        .filter(|id| {
            !status
                .iter()
                .any(|model| model.id == *id && model.installed)
        })
        .collect()
}

pub fn as_json(pack: &Pack, status: &[Model], from: &str, to: &str) -> serde_json::Value {
    let listed = units(pack, from, to);
    let models: Vec<serde_json::Value> = listed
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
    let missing = missing(pack, status, from, to);
    let bytes: u64 = listed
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
        "directions": directions(from, to),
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

pub fn list(from: &str, to: &str) -> Vec<serde_json::Value> {
    let status = status();
    PACKS
        .iter()
        .map(|pack| as_json(pack, &status, from, to))
        .collect()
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
        let voice = as_json(find("equilibrado").unwrap(), &[], "", "")["voice"].clone();
        assert_eq!(voice["id"], "omnivoice");
        assert_eq!(voice["commercial"], false);
    }

    #[test]
    fn a_pack_says_what_is_missing_in_the_order_it_lists() {
        let status = carried(&[("voice-kokoro-en", false), ("voice-omnivoice", false)]);
        let pack = find("narracao").expect("the reading pack");
        assert_eq!(
            missing(pack, &status, "", ""),
            ["voice-kokoro-en", "voice-omnivoice"]
        );
        let json = as_json(pack, &status, "", "");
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
        assert!(missing(pack, &status, "", "").is_empty());
        assert_eq!(as_json(pack, &status, "", "")["complete"], true);
        let half_known = carried(&[("parakeet", true)]);
        assert_eq!(
            missing(pack, &half_known, "", ""),
            ["whisper", "voice-omnivoice"]
        );
        assert!(find("nada").is_none());
    }

    #[test]
    fn a_pack_installs_the_translation_pair_the_person_chose() {
        assert_eq!(directions("", ""), ["mt-pt-en", "mt-en-pt"]);
        assert_eq!(directions("pt", "en"), ["mt-pt-en", "mt-en-pt"]);
        assert_eq!(directions("en", "fr"), ["mt-en-fr"]);
        assert!(
            directions("fr", "en").is_empty(),
            "a missing direction is not replaced by the way back"
        );
        assert!(
            directions("pt", "pt").is_empty(),
            "a language is not translated into itself"
        );
        assert!(
            directions("pt", "xx").is_empty(),
            "a pair with no model installs no translation"
        );
        let pack = find("qualidade").expect("the rich level");
        let chosen = units(pack, "es", "pt");
        assert!(chosen.contains(&"mt-es-pt"), "{chosen:?}");
        assert!(chosen.contains(&"mt-pt-es"), "{chosen:?}");
        assert!(!chosen.contains(&"mt-pt-en"), "{chosen:?}");
        assert!(!chosen.contains(&"mt-en-pt"), "{chosen:?}");
        let unfilled = units(pack, "", "");
        assert!(unfilled.contains(&"mt-pt-en") && unfilled.contains(&"mt-en-pt"));
    }

    #[test]
    fn the_complete_level_keeps_one_model_for_every_pair() {
        let pack = find("maximo").expect("the complete level");
        let chosen = units(pack, "es", "pt");
        assert!(chosen.contains(&"mt-m2m100-418m"), "{chosen:?}");
        assert!(
            !chosen
                .iter()
                .any(|id| id.starts_with("mt-e") || id.starts_with("mt-p")),
            "a pair is not added beside the one model: {chosen:?}"
        );
        let dubbing = find("dobragem").expect("the dubbing level");
        assert!(units(dubbing, "pt", "fr").contains(&"mt-m2m100-418m"));
    }

    #[test]
    fn a_level_leaves_out_a_direction_the_registry_does_not_carry() {
        let pack = find("qualidade").expect("the rich level");
        let chosen = units(pack, "pt", "de");
        assert!(!chosen.iter().any(|id| id.starts_with("mt-")), "{chosen:?}");
        let json = as_json(pack, &[], "pt", "de");
        assert_eq!(json["directions"], serde_json::json!([]));
    }
}
