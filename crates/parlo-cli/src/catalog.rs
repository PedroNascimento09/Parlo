// SPDX-License-Identifier: AGPL-3.0-only
const CATALOG: &str = include_str!("../../../catalog/models.json");

pub fn artifacts() -> Vec<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(CATALOG)
        .ok()
        .and_then(|document| {
            document
                .get("artifacts")
                .and_then(|value| value.as_array())
                .cloned()
        })
        .unwrap_or_default()
}

pub fn as_json() -> String {
    let entries: Vec<serde_json::Value> = artifacts()
        .into_iter()
        .map(|artifact| {
            let text = |name: &str| {
                artifact
                    .get(name)
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            let optional = |name: &str| {
                artifact
                    .get(name)
                    .cloned()
                    .unwrap_or(serde_json::Value::Null)
            };
            serde_json::json!({
                "id": text("id"),
                "name": text("name"),
                "kind": text("kind"),
                "category": text("category"),
                "purpose": text("purpose"),
                "version": text("version"),
                "license": text("license"),
                "status": text("status"),
                "source": text("source"),
                "attribution": text("attribution"),
                "languages": optional("languages"),
                "size_mb": optional("size_mb"),
                "memory_mb": optional("memory_mb"),
                "speed": optional("speed"),
                "quality": optional("quality"),
                "rtf": optional("rtf"),
                "pair": optional("pair"),
                "bench": optional("bench"),
                "wer": optional("wer"),
                "latency_ms": optional("latency_ms"),
                "unit": optional("unit"),
                "note": optional("note"),
                "also": optional("also"),
            })
        })
        .collect();
    serde_json::json!(entries).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_artifact_belongs_to_a_known_category() {
        let known = [
            "dictation",
            "voice",
            "translation",
            "text",
            "speakers",
            "diarisation",
        ];
        for artifact in artifacts() {
            let category = artifact
                .get("category")
                .and_then(|value| value.as_str())
                .unwrap_or("");
            assert!(known.contains(&category), "{artifact:?}");
        }
    }

    #[test]
    fn every_extra_section_names_a_section_that_exists() {
        let known = [
            "dictation",
            "voice",
            "translation",
            "text",
            "speakers",
            "meetings",
            "diarisation",
        ];
        for artifact in artifacts() {
            let Some(also) = artifact.get("also").and_then(|value| value.as_array()) else {
                continue;
            };
            for section in also {
                let name = section.as_str().unwrap_or("");
                assert!(
                    known.contains(&name),
                    "{name} is not a section of the library"
                );
            }
        }
    }

    #[test]
    fn the_meetings_tab_lists_more_than_the_speaker_model() {
        let entries = as_json();
        let document: serde_json::Value = serde_json::from_str(&entries).expect("catalog json");
        let rows = document.as_array().cloned().unwrap_or_default();
        let listed = rows
            .iter()
            .filter(|row| {
                let category = row.get("category").and_then(|value| value.as_str());
                let also = row.get("also").and_then(|value| value.as_array());
                category == Some("speakers")
                    || also
                        .map(|list| list.iter().any(|one| one.as_str() == Some("meetings")))
                        .unwrap_or(false)
            })
            .count();
        assert!(
            listed > 1,
            "meetings should offer the summarisers too, found {listed}"
        );
    }

    #[test]
    fn the_embedded_catalog_is_readable() {
        let artifacts = artifacts();
        assert!(!artifacts.is_empty());
    }

    #[test]
    fn every_artifact_declares_an_id_a_licence_and_a_state() {
        for artifact in artifacts() {
            for name in ["id", "license", "status"] {
                let value = artifact.get(name).and_then(|field| field.as_str());
                assert!(
                    value.map(|text| !text.trim().is_empty()).unwrap_or(false),
                    "{name} is missing on {artifact:?}"
                );
            }
        }
    }

    #[test]
    fn every_artifact_says_what_it_does_and_which_languages_it_covers() {
        for artifact in artifacts() {
            for name in ["name", "purpose"] {
                let value = artifact.get(name).and_then(|field| field.as_str());
                assert!(
                    value.map(|text| !text.trim().is_empty()).unwrap_or(false),
                    "{name} is missing on {artifact:?}"
                );
            }
            let languages = artifact.get("languages").and_then(|value| value.as_array());
            assert!(
                languages.map(|list| !list.is_empty()).unwrap_or(false),
                "languages are missing on {artifact:?}"
            );
        }
    }

    #[test]
    fn every_model_the_app_offers_has_a_catalogue_row_with_its_licence() {
        let artifacts = artifacts();
        for model in crate::registry::MODELS {
            let rows: Vec<&serde_json::Value> = artifacts
                .iter()
                .filter(|artifact| artifact["unit"].as_str() == Some(model.id))
                .collect();
            assert!(!rows.is_empty(), "{} has no catalogue row", model.id);
            for row in rows {
                assert_eq!(
                    row["license"].as_str().unwrap_or(""),
                    model.licence,
                    "{} is offered under a different licence than its catalogue row",
                    model.id
                );
                assert!(
                    !row["source"].as_str().unwrap_or("").trim().is_empty(),
                    "{} has no source in the catalogue",
                    model.id
                );
            }
        }
    }

    #[test]
    fn every_catalogue_row_names_a_model_the_app_offers() {
        for artifact in artifacts() {
            let Some(unit) = artifact["unit"].as_str() else {
                continue;
            };
            assert!(
                crate::registry::MODELS.iter().any(|model| model.id == unit),
                "{unit} is in the catalogue but not in the registry"
            );
        }
    }

    #[test]
    fn every_translation_row_says_which_way_it_goes() {
        for artifact in artifacts()
            .into_iter()
            .filter(|artifact| artifact["category"].as_str() == Some("translation"))
        {
            let note = artifact["note"].as_str().unwrap_or("");
            assert!(
                note.contains(" into "),
                "{} does not say what it translates: {artifact:?}",
                artifact["id"].as_str().unwrap_or("a row")
            );
        }
    }

    #[test]
    fn the_page_receives_id_kind_and_licence_for_every_entry() {
        let entries: Vec<serde_json::Value> =
            serde_json::from_str(&as_json()).expect("the catalogue is valid json");
        assert!(!entries.is_empty());
        for entry in entries {
            for name in ["id", "kind", "license", "status", "purpose", "languages"] {
                assert!(entry.get(name).is_some(), "{name} is missing on {entry:?}");
            }
        }
    }
}

#[cfg(test)]
mod inventory {
    use std::path::Path;

    #[test]
    fn the_feature_list_names_a_real_file_and_the_readme_mentions_it() {
        let document: serde_json::Value =
            serde_json::from_str(include_str!("../../../catalog/features.json"))
                .expect("the feature list is valid json");
        let readme = include_str!("../../../README.md").to_lowercase();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let features = document["features"].as_array().expect("features");
        assert!(!features.is_empty(), "the feature list is empty");
        for feature in features {
            let name = feature["name"].as_str().expect("a feature name");
            let proof = feature["proof"].as_str().expect("a proof");
            assert!(
                readme.contains(&name.to_lowercase()),
                "the README does not mention {name}"
            );
            assert!(
                root.join(proof).exists(),
                "{name} points at {proof}, which is not in the tree"
            );
        }
    }

    #[test]
    fn every_catalogue_kind_has_a_feature() {
        let document: serde_json::Value =
            serde_json::from_str(include_str!("../../../catalog/features.json")).expect("features");
        let names: Vec<String> = document["features"]
            .as_array()
            .expect("features")
            .iter()
            .filter_map(|feature| feature["name"].as_str())
            .map(|name| name.to_lowercase())
            .collect();
        for kind in ["dictation", "dubbing", "translation", "voice"] {
            assert!(
                names.iter().any(|name| name == kind),
                "the catalogue has {kind} entries but the feature list does not"
            );
        }
    }
}
