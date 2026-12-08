// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::batch::NewBatch;

const STABLE_POLLS: u32 = 2;
const MIN_AGE: Duration = Duration::from_millis(500);
const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;
const DEFAULT_INTERVAL: u64 = 2;
const EXTENSIONS: [&str; 11] = [
    "mp4", "mkv", "mov", "webm", "avi", "m4v", "wav", "mp3", "m4a", "flac", "ogg",
];

#[derive(Clone, Debug, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileKey {
    pub volume: u64,
    pub index: u64,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Claim {
    pub key: FileKey,
    pub path: String,
    pub batch: String,
    pub at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WatchFolder {
    pub id: String,
    pub path: String,
    pub from: String,
    pub targets: Vec<String>,
    pub timing: String,
    pub interval_seconds: u64,
    pub keep_background: bool,
}

#[derive(Deserialize)]
pub struct NewWatch {
    pub path: String,
    pub from: String,
    pub targets: Vec<String>,
    #[serde(default = "default_timing")]
    pub timing: String,
    #[serde(default = "default_interval")]
    pub interval_seconds: u64,
    #[serde(default)]
    pub keep_background: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(crate) struct WatchConfig {
    #[serde(default)]
    pub(crate) folders: Vec<WatchFolder>,
}

#[derive(Clone, Debug, Serialize, Default)]
pub(crate) struct FolderStatus {
    pub(crate) last_scan: Option<u64>,
    pub(crate) last_error: Option<String>,
    pub(crate) pending: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScanResult {
    pub folder: String,
    pub ingested: usize,
    pub skipped: usize,
    pub deferred: usize,
}

#[derive(Clone, Copy)]
struct Pending {
    modified: Option<SystemTime>,
    seen: u32,
    first: Instant,
}

static STATUS: OnceLock<Mutex<HashMap<String, FolderStatus>>> = OnceLock::new();
static PENDING: OnceLock<Mutex<HashMap<(String, FileKey), Pending>>> = OnceLock::new();
static STARTED: OnceLock<()> = OnceLock::new();

#[cfg(windows)]
#[allow(dead_code)]
#[repr(C)]
struct FileTime {
    low: u32,
    high: u32,
}

#[cfg(windows)]
#[allow(dead_code)]
#[repr(C)]
struct ByHandleFileInformation {
    attributes: u32,
    creation: FileTime,
    access: FileTime,
    write: FileTime,
    volume: u32,
    size_high: u32,
    size_low: u32,
    links: u32,
    index_high: u32,
    index_low: u32,
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetFileInformationByHandle(
        handle: *mut core::ffi::c_void,
        information: *mut ByHandleFileInformation,
    ) -> i32;
}

mod adding;
pub(crate) use adding::*;
mod scanning;
pub(crate) use scanning::*;
mod files;
pub(crate) use files::*;
mod config;
pub(crate) use config::*;
mod journal;
pub(crate) use journal::*;
mod status;
pub(crate) use status::*;

#[cfg(test)]
mod tests;
