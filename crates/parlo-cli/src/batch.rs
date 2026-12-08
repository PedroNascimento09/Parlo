// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::dub;

pub const DRAFT: &str = "draft";
pub const QUEUED: &str = "queued";
pub const RUNNING: &str = "running";
pub const DONE: &str = "done";
pub const FAILED: &str = "failed";

const MAX_TARGETS: usize = 8;
const MAX_ITEMS: usize = 100;

static NEXT: AtomicU64 = AtomicU64::new(0);
static RENDER: Mutex<()> = Mutex::new(());
static ACTIVE: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
static RECOVERED: OnceLock<()> = OnceLock::new();

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub source: String,
    pub title: String,
    pub to: String,
    pub state: String,
    pub stage: String,
    pub progress: f64,
    pub error: Option<String>,
    pub out: Option<String>,
    pub srt: Option<String>,
    pub seconds: f64,
    pub lines: usize,
    pub started_at: Option<u64>,
    pub ended_at: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Batch {
    pub id: String,
    pub from: String,
    pub targets: Vec<String>,
    pub timing: String,
    pub fastest: f64,
    pub slowest: f64,
    pub keep_background: bool,
    pub state: String,
    pub created_at: u64,
    pub updated_at: u64,
    pub items: Vec<Item>,
    #[serde(default)]
    pub story: Option<String>,
}

#[derive(Deserialize)]
pub struct NewBatch {
    pub from: String,
    pub targets: Vec<String>,
    #[serde(default = "default_timing")]
    pub timing: String,
    #[serde(default = "default_fastest")]
    pub fastest: f64,
    #[serde(default = "default_slowest")]
    pub slowest: f64,
    #[serde(default)]
    pub keep_background: bool,
}

pub(crate) struct Rendered {
    pub(crate) out: String,
    pub(crate) srt: String,
    pub(crate) seconds: f64,
    pub(crate) lines: usize,
}

struct ActiveGuard(String);

impl Drop for ActiveGuard {
    fn drop(&mut self) {
        if let Ok(mut active) = active().lock() {
            active.remove(&self.0);
        }
    }
}

mod creating;
pub(crate) use creating::*;
mod files;
pub(crate) use files::*;
mod running;
pub(crate) use running::*;
mod render;
pub(crate) use render::*;
mod storage;
pub(crate) use storage::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_names_keep_the_extension() {
        assert_eq!(output_name("clip.mp4", "en"), "clip.en.mp4");
        assert_eq!(output_name("clip", "en"), "clip.en");
    }

    #[test]
    fn batch_languages_are_unique_and_differ_from_the_source() {
        assert!(languages("pt", &["en".to_string(), "en".to_string()]).is_err());
        assert!(languages("pt", &["pt".to_string()]).is_err());
        assert_eq!(
            languages("pt", &["en".to_string(), "es".to_string()]).unwrap(),
            ("pt".to_string(), vec!["en".to_string(), "es".to_string()])
        );
    }

    #[test]
    fn batch_file_names_cannot_leave_the_batch_folder() {
        let directory = Path::new("C:/tmp/batch");
        assert!(relative(directory, "../secret").is_err());
        assert!(relative(directory, "a/b").is_err());
        assert!(relative(directory, "clip.mp4").is_ok());
    }
}
