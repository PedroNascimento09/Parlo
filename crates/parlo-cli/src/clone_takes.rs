// SPDX-License-Identifier: AGPL-3.0-only
//! The clips a cloning engine made, kept on this computer so the Cloning tab can
//! list them again after a reload.
//!
//! A take is a small wav beside a json that names the voice, the sentence and the
//! engine that read it; both live in one folder, so a take that is deleted cannot
//! leave an entry behind. Nothing here leaves the machine.

use std::fs;
use std::path::{Path, PathBuf};

/// How many takes are kept: enough to compare a few reads, few enough that the
/// folder does not grow with every sentence.
pub const LIMIT: usize = 20;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Take {
    pub id: String,
    pub profile: String,
    pub label: String,
    pub language: String,
    pub engine: String,
    pub text: String,
    pub seconds: f64,
    pub bytes: u64,
    pub created_at: u64,
    /// How fast the clip reads, so a take can be made again the same way.
    #[serde(default = "normal_speed")]
    pub speed: f32,
    /// What the clip's own numbers say, when they could be measured.
    #[serde(default)]
    pub quality: Option<Quality>,
    /// How much of the reference speaker the take kept, from 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_match: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Quality {
    pub peak_db: f64,
    pub clipped: f64,
    pub silent: f64,
}

fn normal_speed() -> f32 {
    1.0
}

pub fn root() -> PathBuf {
    crate::config::data_root().join("clone-takes")
}

pub fn list() -> Vec<Take> {
    list_at(&root())
}

/// A take id only ever comes from here or from a listing, and it is checked
/// again when read, so a request cannot walk out of the folder.
pub fn id_for(created_at: u64, count: usize) -> String {
    format!("take-{created_at}-{count}")
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-')
}

pub fn save(take: &Take, audio: &[u8]) -> Result<(), String> {
    save_at(&root(), take, audio)
}

pub fn audio(id: &str) -> Result<Vec<u8>, String> {
    audio_at(&root(), id)
}

pub fn delete(id: &str) -> Result<(), String> {
    delete_at(&root(), id)
}

fn list_at(dir: &Path) -> Vec<Take> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut takes: Vec<Take> = entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != "json" {
                return None;
            }
            let text = fs::read_to_string(&path).ok()?;
            serde_json::from_str(&text).ok()
        })
        .collect();
    takes.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.id.cmp(&left.id))
    });
    takes
}

fn save_at(dir: &Path, take: &Take, audio: &[u8]) -> Result<(), String> {
    if !valid_id(&take.id) {
        return Err(format!("{} is not a take id", take.id));
    }
    fs::create_dir_all(dir)
        .map_err(|error| format!("{} could not be created: {error}", dir.display()))?;
    fs::write(dir.join(format!("{}.wav", take.id)), audio)
        .map_err(|error| format!("the clip could not be kept: {error}"))?;
    let mut text = serde_json::to_string_pretty(take).map_err(|error| error.to_string())?;
    text.push('\n');
    fs::write(dir.join(format!("{}.json", take.id)), text)
        .map_err(|error| format!("the clip could not be named: {error}"))?;
    prune_at(dir);
    Ok(())
}

fn audio_at(dir: &Path, id: &str) -> Result<Vec<u8>, String> {
    if !valid_id(id) {
        return Err(format!("{id} is not a take id"));
    }
    fs::read(dir.join(format!("{id}.wav")))
        .map_err(|_| format!("there is no take {id} on this computer"))
}

fn delete_at(dir: &Path, id: &str) -> Result<(), String> {
    if !valid_id(id) {
        return Err(format!("{id} is not a take id"));
    }
    let audio = dir.join(format!("{id}.wav"));
    if !audio.is_file() {
        return Err(format!("there is no take {id} on this computer"));
    }
    fs::remove_file(&audio).map_err(|error| format!("the clip stayed: {error}"))?;
    let _ = fs::remove_file(dir.join(format!("{id}.json")));
    Ok(())
}

/// The oldest takes go first once the folder is over its limit, and their audio
/// goes with them.
fn prune_at(dir: &Path) {
    let keeps = list_at(dir);
    for stale in keeps.iter().skip(LIMIT) {
        let _ = fs::remove_file(dir.join(format!("{}.wav", stale.id)));
        let _ = fs::remove_file(dir.join(format!("{}.json", stale.id)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take(id: &str, created_at: u64) -> Take {
        Take {
            id: id.to_string(),
            profile: "ana".to_string(),
            label: "Ana".to_string(),
            language: "pt-PT".to_string(),
            engine: "XTTS-v2".to_string(),
            text: "Bom dia.".to_string(),
            seconds: 1.5,
            bytes: 12,
            created_at,
            speed: 1.0,
            quality: None,
            voice_match: None,
            steps: None,
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("parlo-takes-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_take_comes_back_with_its_audio_and_the_newest_first() {
        let dir = scratch("order");
        save_at(&dir, &take("take-1-0", 1), b"first").unwrap();
        save_at(&dir, &take("take-2-1", 2), b"second").unwrap();
        let takes = list_at(&dir);
        assert_eq!(
            takes
                .iter()
                .map(|take| take.id.as_str())
                .collect::<Vec<_>>(),
            vec!["take-2-1", "take-1-0"]
        );
        assert_eq!(audio_at(&dir, "take-1-0").unwrap(), b"first");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn deleting_a_take_removes_its_audio_and_its_name() {
        let dir = scratch("delete");
        save_at(&dir, &take("take-1-0", 1), b"first").unwrap();
        delete_at(&dir, "take-1-0").unwrap();
        assert!(list_at(&dir).is_empty());
        assert!(!dir.join("take-1-0.wav").exists());
        assert!(!dir.join("take-1-0.json").exists());
        assert!(delete_at(&dir, "take-1-0").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_id_that_could_walk_out_of_the_folder_is_refused() {
        let dir = scratch("walk");
        assert!(save_at(&dir, &take("../escape", 1), b"x").is_err());
        assert!(audio_at(&dir, "../escape").is_err());
        assert!(delete_at(&dir, "../escape").is_err());
        assert!(!dir.exists());
    }

    #[test]
    fn the_folder_keeps_the_newest_takes_only() {
        let dir = scratch("prune");
        for index in 0..(LIMIT + 3) {
            save_at(&dir, &take(&format!("take-{index}-0"), index as u64), b"x").unwrap();
        }
        let takes = list_at(&dir);
        assert_eq!(takes.len(), LIMIT);
        assert_eq!(takes[0].id, format!("take-{}-0", LIMIT + 2));
        assert!(!dir.join("take-0-0.wav").exists());
        assert!(!dir.join("take-1-0.json").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_take_id_carries_the_moment_it_was_made() {
        assert_eq!(id_for(1_700_000_000, 2), "take-1700000000-2");
        assert!(valid_id(&id_for(1, 0)));
    }

    #[test]
    fn a_take_without_a_match_reads_back_from_before_it_existed() {
        let older = r#"{"id":"take-1-0","profile":"ana","label":"Ana","language":"pt-PT","engine":"XTTS-v2","text":"Bom dia.","seconds":1.5,"bytes":12,"created_at":1,"speed":1.0,"quality":null}"#;
        let read: Take = serde_json::from_str(older).unwrap();
        assert_eq!(read.voice_match, None);
        let saved = serde_json::to_string(&read).unwrap();
        assert!(!saved.contains("voice_match"));
    }

    #[test]
    fn a_match_comes_back_with_the_take() {
        let mut measured = take("take-1-0", 1);
        measured.voice_match = Some(0.71);
        let read: Take = serde_json::from_str(&serde_json::to_string(&measured).unwrap()).unwrap();
        assert_eq!(read.voice_match, Some(0.71));
    }

    #[test]
    fn a_step_count_comes_back_with_the_take() {
        let older = r#"{"id":"take-1-0","profile":"ana","label":"Ana","language":"pt-PT","engine":"OmniVoice","text":"Bom dia.","seconds":1.5,"bytes":12,"created_at":1,"speed":1.0,"quality":null,"voice_match":0.58}"#;
        let read: Take = serde_json::from_str(older).unwrap();
        assert_eq!(read.steps, None);
        let mut measured = take("take-1-0", 1);
        measured.steps = Some(16);
        let read: Take = serde_json::from_str(&serde_json::to_string(&measured).unwrap()).unwrap();
        assert_eq!(read.steps, Some(16));
    }
}
