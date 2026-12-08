use super::*;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub at: u64,
    pub engine: String,
    pub voice: String,
    pub text: String,
    pub chars: usize,
    pub seconds: f64,
    pub rate: u32,
    pub ms: u64,
    pub bytes: usize,
    pub file: String,
}

impl Entry {
    pub fn value(&self) -> Value {
        json!({
            "id": self.id,
            "at": self.at,
            "engine": self.engine,
            "voice": self.voice,
            "text": self.text,
            "chars": self.chars,
            "seconds": self.seconds,
            "rate": self.rate,
            "ms": self.ms,
            "bytes": self.bytes,
            "file": self.file,
            "path": self.path().display().to_string(),
        })
    }

    pub fn path(&self) -> PathBuf {
        audio_root().join(&self.file)
    }
}

pub fn history() -> Vec<Entry> {
    reading(&history_path())
        .lines()
        .filter_map(|line| serde_json::from_str::<Entry>(line).ok())
        .collect()
}

pub fn clear_history() -> Result<usize, String> {
    let entries = history();
    let _ = fs::remove_dir_all(audio_root());
    match fs::remove_file(history_path()) {
        Ok(()) => Ok(entries.len()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(format!("could not clear the history: {error}")),
    }
}
