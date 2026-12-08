// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::{Path, PathBuf};

pub const EXTENSION: &str = "pcm";

#[derive(Debug)]
pub struct Comparison {
    pub before: String,
    pub after: String,
    pub changed: bool,
}

impl Comparison {
    pub fn json(&self) -> String {
        serde_json::json!({
            "before": self.before,
            "after": self.after,
            "changed": self.changed,
        })
        .to_string()
    }
}

pub fn compare(before: &str, after: &str) -> Comparison {
    Comparison {
        before: before.to_string(),
        after: after.to_string(),
        changed: before != after,
    }
}

pub fn folder() -> PathBuf {
    crate::config::data_root().join("captures")
}

fn named(id: &str) -> Result<String, String> {
    let name = id.trim();
    if name.is_empty() {
        return Err("a capture needs an id".to_string());
    }
    if !name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
    {
        return Err(format!(
            "{name} is not a capture id; it may hold letters, digits, - and _"
        ));
    }
    Ok(name.to_string())
}

fn path_in(folder: &Path, id: &str) -> Result<PathBuf, String> {
    Ok(folder.join(format!("{}.{EXTENSION}", named(id)?)))
}

pub fn store(id: &str, pcm16: &[u8]) -> Result<PathBuf, String> {
    store_in(&folder(), id, pcm16)
}

fn store_in(folder: &Path, id: &str, pcm16: &[u8]) -> Result<PathBuf, String> {
    if pcm16.is_empty() || pcm16.len() % 2 != 0 {
        return Err("a capture needs whole 16 bit samples".to_string());
    }
    let sealed = parlo_core::crypto::seal(pcm16)
        .map_err(|error| format!("this capture was not stored: {error}"))?;
    let path = path_in(folder, id)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    let part = path.with_extension("part");
    fs::write(&part, &sealed).map_err(|error| format!("{}: {error}", part.display()))?;
    fs::rename(&part, &path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(path)
}

fn audio_in(folder: &Path, id: &str) -> Result<Vec<u8>, String> {
    let name = named(id)?;
    let path = folder.join(format!("{name}.{EXTENSION}"));
    let stored = fs::read(&path)
        .map_err(|_| format!("capture {name} has no audio, so it cannot be transcribed again"))?;
    if !parlo_core::crypto::sealed(&stored) {
        return Err(format!(
            "the audio of capture {name} is not sealed, so it is not opened"
        ));
    }
    parlo_core::crypto::open(&stored)
        .map_err(|error| format!("the audio of capture {name} could not be opened: {error}"))
}

pub fn stored(id: &str) -> bool {
    stored_in(&folder(), id)
}

fn stored_in(folder: &Path, id: &str) -> bool {
    match named(id) {
        Ok(name) => folder.join(format!("{name}.{EXTENSION}")).is_file(),
        Err(_) => false,
    }
}

pub fn forget(id: &str) -> Result<bool, String> {
    forget_in(&folder(), id)
}

fn forget_in(folder: &Path, id: &str) -> Result<bool, String> {
    let path = path_in(folder, id)?;
    if !path.is_file() {
        return Ok(false);
    }
    fs::remove_file(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(true)
}

pub fn clear() -> Result<usize, String> {
    clear_in(&folder())
}

fn clear_in(folder: &Path) -> Result<usize, String> {
    let Ok(listing) = fs::read_dir(folder) else {
        return Ok(0);
    };
    let mut removed = 0;
    for entry in listing.flatten() {
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some(EXTENSION) {
            continue;
        }
        fs::remove_file(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        removed += 1;
    }
    Ok(removed)
}

#[cfg(test)]
fn ids_in(folder: &Path) -> Vec<String> {
    let Ok(listing) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = listing
        .flatten()
        .filter(|entry| {
            entry
                .path()
                .extension()
                .and_then(|extension| extension.to_str())
                == Some(EXTENSION)
        })
        .filter_map(|entry| {
            entry
                .path()
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
        })
        .collect();
    names.sort();
    names
}

pub fn retranscribe<F>(id: &str, before: &str, from: &str, run: F) -> Result<Comparison, String>
where
    F: FnOnce(&[u8], &str) -> Result<String, String>,
{
    retranscribe_in(&folder(), id, before, from, run)
}

fn retranscribe_in<F>(
    folder: &Path,
    id: &str,
    before: &str,
    from: &str,
    run: F,
) -> Result<Comparison, String>
where
    F: FnOnce(&[u8], &str) -> Result<String, String>,
{
    let pcm16 = audio_in(folder, id)?;
    let after = run(&pcm16, from)?;
    Ok(compare(before, &after))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PCM: [u8; 8] = [0, 0, 16, 0, 32, 0, 48, 0];

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("parlo-captures-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[cfg(windows)]
    #[test]
    fn a_capture_is_stored_sealed_and_forgotten() {
        let folder = scratch("store");
        let path = store_in(&folder, "h1-2", &PCM).unwrap();
        assert_eq!(path, folder.join("h1-2.pcm"));
        let on_disk = fs::read(&path).unwrap();
        assert!(parlo_core::crypto::sealed(&on_disk));
        assert!(
            !on_disk.windows(PCM.len()).any(|window| window == PCM),
            "the plain samples are on disk"
        );
        assert_eq!(audio_in(&folder, "h1-2").unwrap(), PCM.to_vec());
        assert_eq!(ids_in(&folder), vec!["h1-2".to_string()]);
        assert!(stored_in(&folder, "h1-2"));
        assert!(forget_in(&folder, "h1-2").unwrap());
        assert!(!stored_in(&folder, "h1-2"));
        assert!(!forget_in(&folder, "h1-2").unwrap());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_capture_is_transcribed_again_and_compared() {
        let folder = scratch("again");
        store_in(&folder, "h2-3", &PCM).unwrap();
        let same = retranscribe_in(&folder, "h2-3", "uma frase", "pt", |pcm, from| {
            assert_eq!(from, "pt");
            assert_eq!(pcm, PCM);
            Ok("uma frase".to_string())
        })
        .unwrap();
        assert!(!same.changed);
        assert_eq!(same.before, same.after);
        let moved = retranscribe_in(&folder, "h2-3", "uma frase", "pt", |_, _| {
            Ok("outra frase".into())
        })
        .unwrap();
        assert!(moved.changed);
        assert_eq!(moved.before, "uma frase");
        assert_eq!(moved.after, "outra frase");
        assert!(moved.json().contains("\"changed\":true"));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_capture_without_audio_refuses_clearly() {
        let folder = scratch("missing");
        let refused = audio_in(&folder, "h9-9").unwrap_err();
        assert!(refused.contains("has no audio"), "{refused}");
        let again =
            retranscribe_in(&folder, "h9-9", "a", "pt", |_, _| Ok("b".to_string())).unwrap_err();
        assert!(again.contains("has no audio"), "{again}");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[cfg(not(windows))]
    #[test]
    fn a_capture_needs_the_seal_and_says_so() {
        let folder = scratch("unsealed");
        let refused = store_in(&folder, "h3-4", &PCM).unwrap_err();
        assert!(
            refused.contains("sealing a sample needs Windows"),
            "{refused}"
        );
        assert!(ids_in(&folder).is_empty());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn an_unsealed_file_is_never_opened() {
        let folder = scratch("plain");
        fs::write(folder.join("h4-5.pcm"), PCM).unwrap();
        let refused = audio_in(&folder, "h4-5").unwrap_err();
        assert!(refused.contains("is not sealed"), "{refused}");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_capture_id_cannot_leave_the_folder() {
        let folder = scratch("escape");
        let refused = path_in(&folder, "../escape").unwrap_err();
        assert!(refused.contains("is not a capture id"), "{refused}");
        assert!(path_in(&folder, "").is_err());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn comparing_reports_both_texts() {
        let same = compare("hello", "hello");
        assert!(!same.changed);
        assert_eq!(same.before, "hello");
        assert_eq!(same.after, "hello");
        let moved = compare("hello", "goodbye");
        assert!(moved.changed);
        assert_eq!(moved.before, "hello");
        assert_eq!(moved.after, "goodbye");
        assert!(moved.json().contains("\"before\":\"hello\""));
        assert!(moved.json().contains("\"after\":\"goodbye\""));
    }

    #[cfg(windows)]
    #[test]
    fn clearing_removes_every_capture() {
        let folder = scratch("clear");
        store_in(&folder, "h5-6", &PCM).unwrap();
        store_in(&folder, "h6-7", &PCM).unwrap();
        assert_eq!(clear_in(&folder).unwrap(), 2);
        assert!(ids_in(&folder).is_empty());
        fs::remove_dir_all(&folder).unwrap();
    }
}
