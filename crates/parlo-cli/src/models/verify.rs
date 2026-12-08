// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// Where the recorded fingerprints live: beside the weights, so the file moves
/// with them and a copy of the folder keeps its own receipt.
const RECEIPT: &str = "models.verify.json";

/// Partials and the installer's own progress file change on their own; a
/// fingerprint over them would only ever be noise.
fn skipped(name: &str) -> bool {
    name == RECEIPT
        || name.starts_with('.')
        || name.ends_with(".part")
        || name.ends_with(".tmp")
        || name.ends_with(".download")
}

fn digest(path: &Path) -> Result<(String, u64), String> {
    let mut file = fs::File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 1 << 20];
    let mut bytes = 0_u64;
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        bytes += read as u64;
    }
    Ok((format!("{:x}", hasher.finalize()), bytes))
}

fn walk(
    root: &Path,
    directory: &Path,
    seen: &mut std::collections::BTreeSet<PathBuf>,
    found: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let here = fs::canonicalize(directory).unwrap_or_else(|_| directory.to_path_buf());
    if !seen.insert(here) {
        return Ok(());
    }
    let entries =
        fs::read_dir(directory).map_err(|error| format!("{}: {error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if skipped(&name) {
            continue;
        }
        let path = entry.path();
        let metadata = fs::metadata(&path).map_err(|error| error.to_string())?;
        if metadata.is_dir() {
            walk(root, &path, seen, found)?;
        } else if metadata.is_file() {
            found.push(path);
        }
    }
    let _ = root;
    Ok(())
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn human(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn fingerprint(root: &Path) -> Result<Vec<(String, String, u64)>, String> {
    let mut files = Vec::new();
    walk(
        root,
        root,
        &mut std::collections::BTreeSet::new(),
        &mut files,
    )?;
    files.sort();
    let mut prints = Vec::with_capacity(files.len());
    for path in files {
        let (hash, bytes) = digest(&path)?;
        prints.push((relative(root, &path), hash, bytes));
    }
    Ok(prints)
}

fn receipt(prints: &[(String, String, u64)]) -> serde_json::Value {
    let mut files = serde_json::Map::new();
    for (path, hash, bytes) in prints {
        files.insert(
            path.clone(),
            serde_json::json!({ "sha256": hash, "bytes": bytes }),
        );
    }
    serde_json::json!({ "version": 1, "files": files })
}

fn recorded(text: &str) -> std::collections::BTreeMap<String, (String, u64)> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Default::default();
    };
    let mut map: std::collections::BTreeMap<String, (String, u64)> = Default::default();
    if let Some(files) = value.get("files").and_then(|files| files.as_object()) {
        for (path, entry) in files {
            let hash = entry
                .get("sha256")
                .and_then(|hash| hash.as_str())
                .unwrap_or_default();
            let bytes = entry
                .get("bytes")
                .and_then(|bytes| bytes.as_u64())
                .unwrap_or(0);
            map.insert(path.clone(), (hash.to_string(), bytes));
        }
    }
    map
}

/// `parlo models verify` hashes what is on disk and compares it with the
/// receipt written the first time a file was seen. It finds a download that was
/// truncated, a file a cleaner deleted and weights someone swapped, and it says
/// plainly that the first run only records: no upstream hashes ship with this
/// build yet, so the first answer is a receipt, not a verdict.
pub fn command(args: &[String]) -> Result<(), String> {
    let args = match args.split_first() {
        Some((verb, rest)) if verb == "verify" => rest,
        Some((verb, _)) => {
            return Err(format!("unknown models command: {verb}, try models verify"))
        }
        None => return Err("models takes a command: verify".to_string()),
    };
    let record = args.iter().any(|arg| arg == "--record");
    let quiet = args.iter().any(|arg| arg == "--quiet");
    if let Some(unknown) = args.iter().find(|arg| {
        !arg.starts_with("--") || (arg.as_str() != "--record" && arg.as_str() != "--quiet")
    }) {
        return Err(format!("unknown models verify option: {unknown}"));
    }
    let root = super::models_root();
    if !root.is_dir() {
        println!(
            "nothing installed yet: {} does not exist, so there is nothing to check",
            root.display()
        );
        return Ok(());
    }
    let prints = fingerprint(&root)?;
    if prints.is_empty() {
        println!(
            "nothing installed yet: {} has no model files to check",
            root.display()
        );
        return Ok(());
    }
    let total: u64 = prints.iter().map(|(_, _, bytes)| *bytes).sum();
    let pinned = super::catalog::pinned();
    let vouched = prints
        .iter()
        .filter(|(path, _, _)| {
            Path::new(path)
                .file_name()
                .is_some_and(|name| pinned.contains_key(name.to_string_lossy().as_ref()))
        })
        .count();
    let mut refused = Vec::new();
    for (path, hash, bytes) in &prints {
        let name = Path::new(path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if let Some(Err(reason)) = super::catalog::verdict(&name, hash, *bytes) {
            refused.push(super::catalog::reject(&root.join(path), &reason));
        }
    }
    if !refused.is_empty() {
        for line in &refused {
            println!("refused  {line}");
        }
        return Err(String::from(
            "the weights on disk are not the ones the catalogue pins",
        ));
    }
    let path = root.join(RECEIPT);
    if record {
        let text =
            serde_json::to_string_pretty(&receipt(&prints)).map_err(|error| error.to_string())?;
        fs::write(&path, format!("{text}\n"))
            .map_err(|error| format!("{}: {error}", path.display()))?;
        println!(
            "recorded {} files, {} in {}",
            prints.len(),
            human(total),
            path.display()
        );
        return Ok(());
    }
    if !path.is_file() {
        let text =
            serde_json::to_string_pretty(&receipt(&prints)).map_err(|error| error.to_string())?;
        fs::write(&path, format!("{text}\n"))
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if !quiet {
            println!(
                "first run: recorded {} files, {}, in {}",
                prints.len(),
                human(total),
                path.display()
            );
            println!("run this again after the next download to compare against it");
        }
        return Ok(());
    }
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let before = recorded(&text);
    let mut changed = Vec::new();
    let mut missing = Vec::new();
    let mut fresh = Vec::new();
    for (path, hash, bytes) in &prints {
        match before.get(path) {
            Some((known, was)) if known == hash => {
                let _ = was;
            }
            Some((_, was)) => changed.push(format!(
                "{path}: {} recorded, {} now",
                human(*was),
                human(*bytes)
            )),
            None => fresh.push(path.clone()),
        }
    }
    for path in before.keys() {
        if !prints.iter().any(|(seen, _, _)| seen == path) {
            missing.push(path.clone());
        }
    }
    if changed.is_empty() && missing.is_empty() && fresh.is_empty() {
        println!(
            "{} files, {}, exactly as recorded, {} against the catalogue",
            prints.len(),
            human(total),
            vouched
        );
        return Ok(());
    }
    println!("checked {} files, {}", prints.len(), human(total));
    for line in &changed {
        println!("changed  {line}");
    }
    for line in &missing {
        println!("missing  {line}");
    }
    for line in &fresh {
        println!("new      {line}");
    }
    let mut story = String::from("the weights on disk no longer match the receipt");
    if !fresh.is_empty() {
        story.push_str(
            "; install again, or run models verify --record once you trust what is there",
        );
    }
    Err(story)
}
