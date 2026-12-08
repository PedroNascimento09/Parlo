use super::*;

pub fn add(request: NewWatch) -> Result<WatchFolder, String> {
    let path = fs::canonicalize(Path::new(request.path.trim()))
        .map_err(|error| format!("the folder cannot be read: {error}"))?;
    if !path.is_dir() {
        return Err("the watched path is not a folder".to_string());
    }
    let path = path
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .to_string();
    let from = request.from.trim().to_ascii_lowercase();
    let targets = clean_targets(&from, request.targets)?;
    crate::dub::check_timing(&request.timing, 1.25, 0.9)?;
    let interval_seconds = request.interval_seconds.clamp(1, 3_600);
    let id = folder_id(&path);
    let folder = WatchFolder {
        id: id.clone(),
        path,
        from,
        targets,
        timing: request.timing,
        interval_seconds,
        keep_background: request.keep_background,
    };
    let mut config = load()?;
    if let Some(existing) = config.folders.iter_mut().find(|item| item.id == id) {
        *existing = folder.clone();
    } else {
        config.folders.push(folder.clone());
    }
    save(&config)?;
    journal_dir(&id)?;
    Ok(folder)
}

pub fn remove(id: &str) -> Result<(), String> {
    let mut config = load()?;
    let before = config.folders.len();
    config.folders.retain(|folder| folder.id != id);
    if config.folders.len() == before {
        return Err("this folder is not watched".to_string());
    }
    save(&config)
}

pub fn list() -> Result<Vec<serde_json::Value>, String> {
    let config = load()?;
    let mut values = Vec::new();
    for folder in config.folders {
        let claims = read_claims(&folder.id).unwrap_or_default();
        let status = status(&folder.id);
        let state = if status.last_error.is_some() {
            "error"
        } else {
            "watching"
        };
        values.push(serde_json::json!({
            "id": folder.id,
            "path": folder.path,
            "from": folder.from,
            "targets": folder.targets,
            "timing": folder.timing,
            "interval_seconds": folder.interval_seconds,
            "keep_background": folder.keep_background,
            "state": state,
            "ingested": claims.len(),
            "pending": status.pending,
            "last_scan": status.last_scan,
            "last_error": status.last_error,
        }));
    }
    Ok(values)
}
