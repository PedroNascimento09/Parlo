// SPDX-License-Identifier: AGPL-3.0-only
use serde_json::{json, Value};

use crate::history::Entry;
use crate::jobs::Job;
use crate::models::Model;
use parlo_core::sessions::Sighting;

pub const DOWNLOAD_KIND: &str = "models";
pub const LIMIT: usize = 200;

pub fn downloads(models: &[Model], jobs: &[Job]) -> Value {
    let job = jobs
        .iter()
        .filter(|job| job.kind == DOWNLOAD_KIND)
        .max_by_key(|job| job.updated_at);
    let busy = job.map(|job| !job.state.terminal()).unwrap_or(false);
    let items: Vec<Value> = models
        .iter()
        .map(|model| {
            let unit = crate::models::unit_of(model.id).unwrap_or("");
            let progress = match job {
                Some(job) if !model.installed && busy => job.progress,
                _ => 0.0,
            };
            json!({
                "id": model.id,
                "name": model.name,
                "kind": model.kind,
                "feature": model.feature,
                "unit": unit,
                "installed": model.installed,
                "bytes": model.bytes,
                "state": if model.installed {
                    "installed"
                } else if busy {
                    "downloading"
                } else {
                    "missing"
                },
                "progress": progress,
            })
        })
        .collect();
    let installed = models.iter().filter(|model| model.installed).count();
    json!({
        "items": items,
        "installed": installed,
        "missing": models.len() - installed,
        "job": job.map(Job::value),
    })
}

pub fn jobs(list: &[Job]) -> Value {
    let mut counts = std::collections::BTreeMap::new();
    for state in [
        "queued",
        "running",
        "done",
        "failed",
        "cancelled",
        "stalled",
    ] {
        counts.insert(state, 0_usize);
    }
    for job in list {
        *counts.entry(job.state.as_str()).or_insert(0) += 1;
    }
    let items: Vec<Value> = list.iter().rev().take(LIMIT).map(Job::value).collect();
    json!({ "counts": counts, "items": items })
}

pub fn sessions(entries: &[Entry]) -> Value {
    let items: Vec<Value> = entries
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "at": entry.at,
                "app": entry.app,
                "mode": entry.mode,
                "from": entry.from,
                "to": entry.to,
                "seconds": entry.seconds,
                "text": entry.text,
                "translation": entry.translation,
                "favourite": entry.favourite,
            })
        })
        .collect();
    json!({ "items": items, "count": items.len() })
}

pub fn errors(sightings: &[Sighting]) -> Value {
    let items: Vec<Value> = sightings
        .iter()
        .filter(|sighting| sighting.event != "start" && sighting.event != "end")
        .map(|sighting| {
            json!({
                "event": sighting.event,
                "at": sighting.at,
                "message": sighting.message,
                "location": sighting.location,
            })
        })
        .collect();
    json!({ "items": items, "count": items.len() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(id: &'static str, installed: bool) -> Model {
        Model {
            id,
            name: id.to_string(),
            kind: "stt",
            feature: "dictation",
            installed,
            bytes: 300,
        }
    }

    fn job(kind: &str, state: crate::jobs::State, progress: f32, stage: &str) -> Job {
        Job {
            id: format!("{kind}-{stage}"),
            kind: kind.to_string(),
            state,
            stage: stage.to_string(),
            progress,
            title: kind.to_string(),
            error: None,
            input_hash: String::new(),
            created_at: 1,
            updated_at: 2,
        }
    }

    #[test]
    fn a_download_in_flight_reports_the_progress_it_has_reached() {
        let models = [model("whisper-tiny", false), model("parakeet", true)];
        let mut running = job(DOWNLOAD_KIND, crate::jobs::State::Running, 0.4, "download");
        running.title = "Models".to_string();
        let value = downloads(&models, &[running]);
        let items = value["items"].as_array().expect("items");
        assert_eq!(items[0]["state"], "downloading");
        let progress = items[0]["progress"].as_f64().unwrap();
        assert!((progress - 0.4).abs() < 0.001, "{progress}");
        assert_eq!(items[1]["state"], "installed");
        assert_eq!(value["job"]["state"], "running");
        assert_eq!(value["missing"], 1);
    }

    #[test]
    fn a_failed_download_keeps_its_message_and_the_items_stay_missing() {
        let models = [model("parakeet", false)];
        let mut failed = job(DOWNLOAD_KIND, crate::jobs::State::Failed, 0.7, "download");
        failed.error = Some("the network dropped at 70%".to_string());
        let value = downloads(&models, &[failed]);
        assert_eq!(value["items"][0]["state"], "missing");
        assert_eq!(value["job"]["state"], "failed");
        assert_eq!(value["job"]["error"], "the network dropped at 70%");
    }

    #[test]
    fn the_newest_download_job_is_the_one_reported() {
        let models = [model("parakeet", false)];
        let mut old = job(DOWNLOAD_KIND, crate::jobs::State::Failed, 0.2, "download");
        old.updated_at = 5;
        let mut fresh = job(DOWNLOAD_KIND, crate::jobs::State::Running, 0.9, "download");
        fresh.updated_at = 9;
        let value = downloads(&models, &[old, fresh]);
        assert_eq!(value["job"]["state"], "running");
        let progress = value["items"][0]["progress"].as_f64().unwrap();
        assert!((progress - 0.9).abs() < 0.001, "{progress}");
    }

    #[test]
    fn the_queue_counts_every_state_and_lists_newest_first() {
        let list = [
            job("fixture", crate::jobs::State::Queued, 0.0, "starting"),
            job("fixture", crate::jobs::State::Running, 0.5, "work"),
            job("fixture", crate::jobs::State::Done, 1.0, "done"),
            job("fixture", crate::jobs::State::Failed, 0.3, "work"),
        ];
        let value = jobs(&list);
        assert_eq!(value["counts"]["queued"], 1);
        assert_eq!(value["counts"]["running"], 1);
        assert_eq!(value["counts"]["done"], 1);
        assert_eq!(value["counts"]["failed"], 1);
        assert_eq!(value["items"].as_array().expect("items").len(), 4);
    }

    #[test]
    fn sessions_carry_where_they_came_from_and_how_long_they_took() {
        let mut entry = Entry::now("bom dia", "good morning", "pt", "en", "meetings", "live");
        entry.id = "one".to_string();
        entry.seconds = 7.5;
        let value = sessions(&[entry]);
        assert_eq!(value["count"], 1);
        assert_eq!(value["items"][0]["id"], "one");
        assert_eq!(value["items"][0]["app"], "meetings");
        assert_eq!(value["items"][0]["seconds"].as_f64(), Some(7.5));
        assert_eq!(value["items"][0]["translation"], "good morning");
    }

    #[test]
    fn errors_leave_out_the_clean_session_marks() {
        let sightings = [
            Sighting {
                event: "start".to_string(),
                at: 1,
                message: String::new(),
                location: String::new(),
            },
            Sighting {
                event: "crash".to_string(),
                at: 2,
                message: "the engine stopped".to_string(),
                location: "engine.rs:12".to_string(),
            },
            Sighting {
                event: "end".to_string(),
                at: 3,
                message: String::new(),
                location: String::new(),
            },
        ];
        let value = errors(&sightings);
        assert_eq!(value["count"], 1);
        assert_eq!(value["items"][0]["message"], "the engine stopped");
        assert_eq!(value["items"][0]["location"], "engine.rs:12");
    }
}
