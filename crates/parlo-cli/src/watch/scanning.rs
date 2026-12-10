use super::*;

pub fn scan_all() -> Result<Vec<ScanResult>, String> {
    let config = load()?;
    let mut results = Vec::new();
    let mut errors = Vec::new();
    for folder in config.folders {
        match scan_folder(&folder) {
            Ok(result) => results.push(result),
            Err(error) => errors.push(format!("{}: {error}", folder.path)),
        }
    }
    if errors.is_empty() {
        Ok(results)
    } else {
        Err(errors.join("; "))
    }
}

pub fn scan(id: &str) -> Result<ScanResult, String> {
    let config = load()?;
    let folder = config
        .folders
        .into_iter()
        .find(|folder| folder.id == id)
        .ok_or_else(|| "this folder is not watched".to_string())?;
    scan_folder(&folder)
}

pub fn start() {
    if STARTED.set(()).is_err() {
        return;
    }
    std::thread::spawn(|| {
        let mut last: HashMap<String, Instant> = HashMap::new();
        loop {
            let config = match load() {
                Ok(config) => config,
                Err(_) => {
                    std::thread::sleep(Duration::from_secs(5));
                    continue;
                }
            };
            if config.folders.is_empty() {
                std::thread::sleep(Duration::from_secs(10));
                continue;
            }
            for folder in &config.folders {
                let due = last
                    .get(&folder.id)
                    .map(|at| at.elapsed() >= Duration::from_secs(folder.interval_seconds))
                    .unwrap_or(true);
                if due {
                    let _ = scan_folder(folder);
                    last.insert(folder.id.clone(), Instant::now());
                }
            }
            last.retain(|id, _| config.folders.iter().any(|folder| folder.id == *id));
            std::thread::sleep(Duration::from_millis(2000));
        }
    });
}

pub(crate) fn scan_folder(folder: &WatchFolder) -> Result<ScanResult, String> {
    clear_error(&folder.id);
    let path = Path::new(&folder.path);
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            set_error(
                &folder.id,
                format!("cannot read {}: {error}", path.display()),
            );
            return Err(format!("cannot read {}: {error}", path.display()));
        }
    };
    let mut claims = match read_claims(&folder.id) {
        Ok(claims) => claims,
        Err(error) => {
            set_error(&folder.id, error.clone());
            return Err(error);
        }
    };
    let mut pending = PENDING
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let mut result = ScanResult {
        folder: folder.id.clone(),
        ingested: 0,
        skipped: 0,
        deferred: 0,
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                set_error(&folder.id, format!("cannot read an entry: {error}"));
                continue;
            }
        };
        let candidate = entry.path();
        if !candidate.is_file() || !supported(&candidate) {
            continue;
        }
        let (mut file, key) = match open_identity(&candidate) {
            Ok(value) => value,
            Err(error) if is_busy(&error) => {
                result.deferred += 1;
                continue;
            }
            Err(error) => {
                set_error(
                    &folder.id,
                    format!("cannot inspect {}: {error}", candidate.display()),
                );
                continue;
            }
        };
        if key.size > MAX_FILE_BYTES {
            set_error(
                &folder.id,
                format!("{} is larger than the watch limit", candidate.display()),
            );
            continue;
        }
        if let Some(claim) = claims.get(&key) {
            if crate::batch::get(&claim.batch).is_err() {
                if let Ok(bytes) = read_bytes(&mut file, key.size) {
                    if let Err(error) = ensure_batch(folder, claim, &bytes) {
                        set_error(&folder.id, error);
                    }
                }
            }
            result.skipped += 1;
            continue;
        }
        let id = batch_id(&folder.id, &key);
        if crate::batch::get(&id).is_ok() {
            let claim = Claim {
                key: key.clone(),
                path: candidate
                    .to_string_lossy()
                    .trim_start_matches(r"\\?\")
                    .to_string(),
                batch: id,
                at: now(),
            };
            if let Err(error) = append_claim(&folder.id, &claim) {
                set_error(&folder.id, error);
            } else {
                claims.insert(key, claim);
            }
            result.skipped += 1;
            continue;
        }
        let modified = fs::metadata(&candidate)
            .ok()
            .and_then(|meta| meta.modified().ok());
        let key_for_pending = (folder.id.clone(), key.clone());
        let pending_entry = pending.entry(key_for_pending.clone()).or_insert(Pending {
            modified,
            seen: 0,
            first: Instant::now(),
        });
        if pending_entry.modified == modified {
            pending_entry.seen += 1;
        } else {
            *pending_entry = Pending {
                modified,
                seen: 1,
                first: Instant::now(),
            };
        }
        if pending_entry.seen < STABLE_POLLS || pending_entry.first.elapsed() < MIN_AGE {
            result.deferred += 1;
            continue;
        }
        let bytes = match read_bytes(&mut file, key.size) {
            Ok(bytes) => bytes,
            Err(error) => {
                set_error(
                    &folder.id,
                    format!("cannot read {}: {error}", candidate.display()),
                );
                result.deferred += 1;
                continue;
            }
        };
        let claim = Claim {
            key: key.clone(),
            path: candidate
                .to_string_lossy()
                .trim_start_matches(r"\\?\")
                .to_string(),
            batch: id,
            at: now(),
        };
        if let Err(error) = append_claim(&folder.id, &claim) {
            set_error(&folder.id, error);
            result.deferred += 1;
            continue;
        }
        claims.insert(key, claim.clone());
        pending.remove(&key_for_pending);
        match ensure_batch(folder, &claim, &bytes) {
            Ok(()) => result.ingested += 1,
            Err(error) => set_error(&folder.id, error),
        }
    }
    let pending_left = pending.keys().filter(|(id, _)| id == &folder.id).count();
    drop(pending);
    mark_scanned(&folder.id, pending_left);
    Ok(result)
}
