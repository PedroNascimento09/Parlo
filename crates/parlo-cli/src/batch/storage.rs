use super::*;

pub(crate) fn recover() {
    if RECOVERED.set(()).is_err() {
        return;
    }
    let Ok(root) = root() else {
        return;
    };
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        let Ok(mut batch) = read(&id) else {
            continue;
        };
        if batch.state != RUNNING && batch.state != QUEUED {
            continue;
        }
        for item in &mut batch.items {
            if item.state == RUNNING {
                item.state = QUEUED.to_string();
                item.stage = "waiting".to_string();
                item.progress = 0.0;
                item.error = None;
                item.started_at = None;
            }
        }
        batch.state = QUEUED.to_string();
        if write(&mut batch).is_ok() {
            spawn(id);
        }
    }
}

pub(crate) fn spawn(id: String) {
    let mut active = active().lock().unwrap_or_else(|error| error.into_inner());
    if !active.insert(id.clone()) {
        return;
    }
    drop(active);
    std::thread::spawn(move || {
        let _guard = ActiveGuard(id.clone());
        run(&id);
    });
}

pub(crate) fn active() -> &'static Mutex<HashSet<String>> {
    ACTIVE.get_or_init(|| Mutex::new(HashSet::new()))
}

pub(crate) fn root() -> Result<PathBuf, String> {
    let root = crate::config::data_root().join("batches");
    fs::create_dir_all(&root)
        .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
    Ok(root)
}

pub(crate) fn directory(id: &str) -> Result<PathBuf, String> {
    if id.is_empty()
        || !id.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
    {
        return Err("the batch id is not valid".to_string());
    }
    let directory = root()?.join(id);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    Ok(directory)
}

pub(crate) fn read(id: &str) -> Result<Batch, String> {
    let path = directory(id)?.join("manifest.json");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

pub(crate) fn write(batch: &mut Batch) -> Result<(), String> {
    let directory = directory(&batch.id)?;
    batch.updated_at = now();
    let text = serde_json::to_string_pretty(batch)
        .map_err(|error| format!("cannot encode the batch: {error}"))?;
    let path = directory.join("manifest.json");
    fs::write(&path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub(crate) fn relative(directory: &Path, value: &str) -> Result<PathBuf, String> {
    if value.is_empty()
        || value == "."
        || value == ".."
        || value.contains('/')
        || value.contains('\\')
    {
        return Err("the batch contains an unsafe file name".to_string());
    }
    Ok(directory.join(value))
}

pub(crate) fn languages(from: &str, targets: &[String]) -> Result<(String, Vec<String>), String> {
    let from = from.trim().to_ascii_lowercase();
    if targets.is_empty() {
        return Err("choose at least one language".to_string());
    }
    if targets.len() > MAX_TARGETS {
        return Err(format!("a batch takes at most {MAX_TARGETS} languages"));
    }
    let mut seen = HashSet::new();
    let mut cleaned = Vec::new();
    for target in targets {
        let target = target.trim().to_ascii_lowercase();
        if !seen.insert(target.clone()) {
            return Err(format!("the language {target} appears twice"));
        }
        crate::config::check_pair(&from, &target)?;
        cleaned.push(target);
    }
    Ok((from, cleaned))
}

pub(crate) fn output_name(name: &str, target: &str) -> String {
    let path = Path::new(name);
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("audio");
    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if !extension.is_empty() => format!("{stem}.{target}.{extension}"),
        _ => format!("{stem}.{target}"),
    }
}

pub(crate) fn new_id() -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default();
    format!("b{stamp}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub(crate) fn default_timing() -> String {
    "natural".to_string()
}

pub(crate) fn default_fastest() -> f64 {
    1.25
}

pub(crate) fn default_slowest() -> f64 {
    0.9
}
