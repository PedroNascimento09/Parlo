// SPDX-License-Identifier: AGPL-3.0-only
//! What a produced file is, written beside it so nobody has to trust the name.
//!
//! The record names the operation, the source, the bytes and the hash, and it is
//! made offline: nothing leaves this machine to prove anything. A file that was
//! produced by a voice engine says so, which is what a disclosure needs.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

pub const SUFFIX: &str = ".provenance.json";

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub fn digest(path: &Path) -> Result<String, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

pub fn path_of(file: &Path) -> PathBuf {
    let mut name = file
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    name.push_str(SUFFIX);
    file.with_file_name(name)
}

/// Writes `<file>.provenance.json` beside the file and returns its path.
pub fn stamp(file: &Path, operation: &str, source: Option<&Path>) -> Result<PathBuf, String> {
    let bytes = fs::metadata(file)
        .map_err(|error| format!("cannot read {}: {error}", file.display()))?
        .len();
    let body = serde_json::json!({
        "file": file.file_name().map(|name| name.to_string_lossy().to_string()),
        "operation": operation,
        "source": source.and_then(|path| path.file_name()).map(|name| name.to_string_lossy().to_string()),
        "bytes": bytes,
        "sha256": digest(file)?,
        "created": now(),
        "tool": "parlo",
        "version": env!("CARGO_PKG_VERSION"),
        "generated": true,
        "note": "made on this machine by a speech engine; the record is local and offline",
    });
    let beside = path_of(file);
    fs::write(
        &beside,
        serde_json::to_vec_pretty(&body).unwrap_or_default(),
    )
    .map_err(|error| format!("cannot write {}: {error}", beside.display()))?;
    Ok(beside)
}
