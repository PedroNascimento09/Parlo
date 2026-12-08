// SPDX-License-Identifier: AGPL-3.0-only
//! The first run: which features a person wants, and the only models those
//! features need. The state file is the answer to "did they finish", so the app
//! can resume at the step they left instead of guessing from installed files.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use parlo_core::settings::Config;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[cfg(test)]
pub static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

const ENV_VAR: &str = "PARLO_ONBOARDING_TEST_DIR";
const FILE: &str = "onboarding.json";

struct Feature {
    id: &'static str,
    name: &'static str,
    note: &'static str,
    units: &'static [&'static str],
    models: &'static [&'static str],
    licence: Option<&'static str>,
}

const FEATURES: &[Feature] = &[
    Feature {
        id: "dictate",
        name: "Dictation",
        note: "Speak and get your words in any program. One recognition model, about 75 MB.",
        units: &["recognition"],
        models: &["whisper-tiny"],
        licence: None,
    },
    Feature {
        id: "speak",
        name: "Read aloud",
        note: "Turn text into speech in Portuguese, in the voices that ship with Parlo.",
        units: &["voice"],
        models: &["voice-pt"],
        licence: None,
    },
    Feature {
        id: "translate",
        name: "Translate",
        note: "Portuguese to English and back, on this machine. Two small models.",
        units: &["translation"],
        models: &["mt-pt-en", "mt-en-pt"],
        licence: None,
    },
    Feature {
        id: "meetings",
        name: "Meetings",
        note: "A meeting recorded, split by speaker and turned into notes. Ships with the app.",
        units: &[],
        models: &["speakers"],
        licence: None,
    },
    Feature {
        id: "clone",
        name: "Clone your voice",
        note: "XTTS-v2 reads in your voice. Its weights are non commercial, so its licence comes first.",
        units: &[],
        models: &["voice-xtts-multi"],
        licence: Some("xtts"),
    },
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub features: Vec<String>,
    #[serde(default)]
    pub started_at: Option<u64>,
    #[serde(default)]
    pub skipped_at: Option<u64>,
    #[serde(default)]
    pub completed_at: Option<u64>,
    #[serde(default)]
    pub job: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Choice {
    Unknown(String),
    Licence(String, String),
    Failed(String),
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

fn root() -> PathBuf {
    if let Ok(dir) = std::env::var(ENV_VAR) {
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    #[cfg(test)]
    {
        std::env::temp_dir().join("parlo-onboarding-default")
    }
    #[cfg(not(test))]
    {
        crate::config::data_root()
    }
}

fn path() -> PathBuf {
    root().join(FILE)
}

pub fn state() -> Option<State> {
    let bytes = fs::read(path()).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn first_run() -> bool {
    state().is_none()
}

pub fn save(state: &State) -> Result<(), String> {
    let dir = root();
    fs::create_dir_all(&dir)
        .map_err(|error| format!("the setup folder could not be made: {error}"))?;
    let text = serde_json::to_vec_pretty(state)
        .map_err(|error| format!("the setup state could not be read: {error}"))?;
    fs::write(path(), text).map_err(|error| format!("the setup state was not saved: {error}"))
}

pub fn reset() -> Result<(), String> {
    match fs::remove_file(path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("the setup state was not cleared: {error}")),
    }
}

fn feature(id: &str) -> Option<&'static Feature> {
    FEATURES.iter().find(|feature| feature.id == id)
}

fn licence_of(id: &str) -> Option<(&'static str, String)> {
    let engine = crate::registry::engine(id)?;
    Some((engine.id, crate::licence::licence_text(engine)))
}

pub fn gated_with(config: &Config, features: &[String]) -> Option<(&'static str, String)> {
    for feature in features.iter().filter_map(|id| feature(id)) {
        if let Some(engine) = feature.licence {
            let spec = crate::registry::engine(engine)?;
            if !crate::licence::accepted_in(config, spec) {
                return Some((spec.id, crate::licence::licence_text(spec)));
            }
        }
    }
    None
}

pub fn choose(features: Vec<String>) -> Result<State, Choice> {
    let mut cleaned: Vec<String> = Vec::new();
    for id in features {
        let id = id.trim().to_string();
        if id.is_empty() || cleaned.contains(&id) {
            continue;
        }
        if feature(&id).is_none() {
            return Err(Choice::Unknown(id));
        }
        cleaned.push(id);
    }
    if cleaned.is_empty() {
        return Err(Choice::Unknown(String::new()));
    }
    if let Some((engine, text)) = gated_with(&crate::config::load(), &cleaned) {
        return Err(Choice::Licence(engine.to_string(), text));
    }
    let previous = state().unwrap_or_default();
    let next = State {
        features: cleaned,
        started_at: previous.started_at.or_else(|| Some(now())),
        skipped_at: None,
        completed_at: None,
        job: previous.job,
    };
    save(&next).map_err(Choice::Failed)?;
    Ok(next)
}

pub fn skip() -> Result<State, String> {
    let mut current = state().unwrap_or_default();
    current.skipped_at = Some(now());
    current.completed_at = None;
    save(&current)?;
    Ok(current)
}

pub fn finish() -> Result<State, String> {
    let mut current = state().unwrap_or_default();
    current.completed_at = Some(now());
    current.skipped_at = None;
    save(&current)?;
    Ok(current)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub units: Vec<&'static str>,
    pub models: Vec<&'static str>,
    pub missing: Vec<&'static str>,
    pub bytes: u64,
}

pub fn plan_for(features: &[String], installed: &[crate::models::Model]) -> Plan {
    let mut plan = Plan {
        units: Vec::new(),
        models: Vec::new(),
        missing: Vec::new(),
        bytes: 0,
    };
    for feature in features.iter().filter_map(|id| feature(id)) {
        for unit in feature.units {
            if !plan.units.contains(unit) {
                plan.units.push(unit);
            }
        }
        for id in feature.models {
            if plan.models.contains(id) {
                continue;
            }
            plan.models.push(id);
            let model = installed.iter().find(|model| model.id == *id);
            if !model.is_some_and(|model| model.installed) {
                plan.missing.push(id);
                plan.bytes += crate::registry::model(id)
                    .map(|spec| spec.bytes)
                    .unwrap_or(0);
            }
        }
    }
    plan
}

fn option_value(feature: &Feature, installed: &[crate::models::Model]) -> Value {
    let models: Vec<Value> = feature
        .models
        .iter()
        .filter_map(|id| crate::registry::model(id))
        .map(|spec| {
            json!({
                "id": spec.id,
                "name": spec.name,
                "bytes": spec.bytes,
                "licence": spec.licence,
                "installed": installed.iter().any(|model| model.id == spec.id && model.installed),
            })
        })
        .collect();
    let licence = feature.licence.and_then(licence_of).map(|(engine, text)| {
        let accepted = crate::registry::engine(engine).is_some_and(crate::licence::accepted);
        json!({
            "engine": engine,
            "text": text,
            "accepted": accepted,
        })
    });
    json!({
        "id": feature.id,
        "name": feature.name,
        "note": feature.note,
        "units": feature.units,
        "models": models,
        "requires_licence": licence,
    })
}

pub fn value() -> Value {
    let current = state();
    let features = current
        .as_ref()
        .map(|state| state.features.clone())
        .unwrap_or_default();
    let installed = crate::models::status();
    let options: Vec<Value> = FEATURES
        .iter()
        .map(|feature| option_value(feature, &installed))
        .collect();
    let plan = plan_for(&features, &installed);
    let job = current
        .as_ref()
        .and_then(|state| state.job.as_ref())
        .and_then(|id| crate::jobs::manager().get(id))
        .map(|job| job.value());
    json!({
        "first_run": first_run(),
        "done": current.as_ref().is_some_and(|state| state.completed_at.is_some() || state.skipped_at.is_some()),
        "completed": current.as_ref().is_some_and(|state| state.completed_at.is_some()),
        "skipped": current.as_ref().is_some_and(|state| state.skipped_at.is_some()),
        "features": features,
        "options": options,
        "plan": {
            "units": plan.units,
            "models": plan.models,
            "missing": plan.missing,
            "bytes": plan.bytes,
        },
        "missing": plan.missing,
        "job": job,
    })
}

pub fn start() -> Result<Value, String> {
    let current = state().ok_or_else(|| "the setup has not started yet".to_string())?;
    if current.features.is_empty() {
        return Err("choose at least one feature first".to_string());
    }
    let plan = plan_for(&current.features, &crate::models::status());
    if plan.missing.is_empty() {
        let mut current = current;
        current.completed_at = Some(now());
        save(&current)?;
        return Ok(json!({
            "queued": false,
            "reason": "everything the chosen features need is already installed",
            "missing": [],
        }));
    }
    let units: Vec<String> = plan.units.iter().map(|unit| unit.to_string()).collect();
    let id = crate::jobs::start_units(&units);
    let mut current = current;
    current.job = Some(id.clone());
    save(&current)?;
    Ok(json!({
        "queued": true,
        "job": id,
        "missing": plan.missing,
        "units": plan.units,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(ids: &[&str]) -> Vec<crate::models::Model> {
        ids.iter()
            .filter_map(|id| crate::registry::model(id))
            .map(|spec| crate::models::Model {
                id: spec.id,
                name: spec.name.to_string(),
                kind: spec.kind,
                feature: spec.feature,
                installed: true,
                bytes: spec.bytes,
            })
            .collect()
    }

    #[test]
    fn dictation_asks_for_one_recognition_model_and_nothing_else() {
        let plan = plan_for(&["dictate".to_string()], &installed(&[]));
        assert_eq!(plan.units, vec!["recognition"]);
        assert_eq!(plan.models, vec!["whisper-tiny"]);
        assert_eq!(plan.missing, vec!["whisper-tiny"]);
        assert!(plan.bytes > 0);
    }

    #[test]
    fn two_features_share_the_plan_without_duplicates() {
        let plan = plan_for(
            &[
                "dictate".to_string(),
                "dictate".to_string(),
                "speak".to_string(),
            ],
            &installed(&["whisper-tiny"]),
        );
        assert_eq!(plan.units, vec!["recognition", "voice"]);
        assert_eq!(plan.models, vec!["whisper-tiny", "voice-pt"]);
        assert_eq!(plan.missing, vec!["voice-pt"]);
        assert!(plan.bytes > 0);
    }

    #[test]
    fn the_gate_only_asks_about_a_non_commercial_choice() {
        let config = Config::default();
        assert!(gated_with(&config, &["dictate".to_string(), "speak".to_string()]).is_none());
        let gate = gated_with(&config, &["clone".to_string()]).expect("clone asks");
        assert_eq!(gate.0, "xtts");
        assert!(gate.1.contains("non commercial"));
    }

    #[test]
    fn an_unknown_feature_is_refused_by_name() {
        assert_eq!(
            choose(vec!["teleport".to_string()]),
            Err(Choice::Unknown("teleport".to_string()))
        );
        assert_eq!(choose(vec![]), Err(Choice::Unknown(String::new())));
    }
}
