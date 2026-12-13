use super::*;

pub(crate) fn base() -> PathBuf {
    #[cfg(test)]
    if let Ok(dir) = std::env::var("PARLO_VOICES_TEST_DIR") {
        return PathBuf::from(dir);
    }
    crate::config::data_root()
}

pub fn root() -> PathBuf {
    base().join("voices")
}

pub(crate) fn audio_root() -> PathBuf {
    root().join("audio")
}

pub(crate) fn previews_root() -> PathBuf {
    let legacy = root().join("previews");
    if legacy.is_dir() {
        let _ = fs::remove_dir_all(&legacy);
    }
    base().join("previews")
}

pub(crate) fn preview_path(id: &str, language: &str) -> PathBuf {
    let safe: String = id
        .chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() || letter == '-' || letter == '_' {
                letter
            } else {
                '-'
            }
        })
        .collect();
    let language: String = language
        .chars()
        .filter(|letter| letter.is_ascii_alphanumeric())
        .collect();
    previews_root().join(format!("{safe}-{language}-v2.wav"))
}

/// A preview is the same sentence in the same voice every time, so the first
/// render is kept on disk and every later click answers from the file.
pub fn read_preview(id: &str, language: &str) -> Option<Vec<u8>> {
    fs::read(preview_path(id, language)).ok()
}

pub fn write_preview(id: &str, language: &str, bytes: &[u8]) -> std::io::Result<()> {
    let path = preview_path(id, language);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes)
}

/// How many previews sit on disk and how many bytes they take, so the person
/// can see what the instant plays cost.
pub fn preview_stats() -> (u64, u64) {
    let mut files = 0u64;
    let mut bytes = 0u64;
    if let Ok(entries) = fs::read_dir(previews_root()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("wav") {
                if let Ok(meta) = fs::metadata(&path) {
                    files += 1;
                    bytes += meta.len();
                }
            }
        }
    }
    (files, bytes)
}

/// Reclaims the disk the previews took. Returns the files and bytes removed.
pub fn clear_previews() -> (u64, u64) {
    let (files, bytes) = preview_stats();
    if let Ok(entries) = fs::read_dir(previews_root()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("wav") {
                let _ = fs::remove_file(&path);
            }
        }
    }
    (files, bytes)
}

/// A short recording of a voice that has no file of its own, kept so an engine
/// that acts an emotion reads the same speaker instead of a new one.
pub fn read_reference(id: &str) -> Option<Vec<u8>> {
    fs::read(reference_path(id)).ok()
}

pub fn write_reference(id: &str, bytes: &[u8]) -> std::io::Result<()> {
    keep_reference(id, bytes).map(|_| ())
}

pub fn keep_reference(id: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    let path = reference_path(id);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::read(&path).ok().as_deref() != Some(bytes) {
        fs::write(&path, bytes)?;
    }
    Ok(path)
}

fn reference_path(id: &str) -> PathBuf {
    let safe: String = id
        .chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() || letter == '-' || letter == '_' {
                letter
            } else {
                '-'
            }
        })
        .collect();
    base().join("references").join(format!("{safe}.wav"))
}

pub(crate) fn selection_path() -> PathBuf {
    root().join("engine.txt")
}

pub(crate) fn presets_path() -> PathBuf {
    root().join("presets.json")
}

pub(crate) fn history_path() -> PathBuf {
    root().join("history.jsonl")
}

pub(crate) fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub(crate) fn reading(path: &PathBuf) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// The engine chosen in the app, which survives a restart because it is a file
/// next to the presets.
pub fn selected() -> Option<&'static SynthSpec> {
    let id = reading(&selection_path());
    let id = id.trim();
    if id.is_empty() {
        return None;
    }
    crate::registry::engine(id)
}

pub fn active() -> Option<&'static SynthSpec> {
    selected().or_else(crate::voice::default_engine)
}

pub fn select(id: &str) -> Result<&'static SynthSpec, String> {
    let Some(spec) = crate::registry::engine(id.trim()) else {
        return Err(format!(
            "this build has no {id} speech engine; it offers {}",
            ids()
        ));
    };
    if let Err(error) = fs::create_dir_all(root()) {
        return Err(format!("could not write {}: {error}", root().display()));
    }
    fs::write(selection_path(), format!("{}\n", spec.id))
        .map_err(|error| format!("could not keep the choice: {error}"))?;
    Ok(spec)
}

pub(crate) fn ids() -> String {
    crate::registry::SYNTHESIS
        .iter()
        .map(|spec| spec.id)
        .collect::<Vec<_>>()
        .join(", ")
}
