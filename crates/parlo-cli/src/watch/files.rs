use super::*;

pub(crate) fn ensure_batch(
    folder: &WatchFolder,
    claim: &Claim,
    bytes: &[u8],
) -> Result<(), String> {
    let existing = crate::batch::get(&claim.batch).ok();
    let mut batch = match existing {
        Some(batch) => batch,
        None => {
            crate::batch::create_with_id(
                NewBatch {
                    from: folder.from.clone(),
                    targets: folder.targets.clone(),
                    timing: folder.timing.clone(),
                    fastest: 1.25,
                    slowest: 0.9,
                    keep_background: folder.keep_background,
                },
                claim.batch.clone(),
            )?;
            crate::batch::get(&claim.batch)?
        }
    };
    if batch.items.is_empty() {
        let name = Path::new(&claim.path)
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("dropped-file");
        crate::batch::add_file(&claim.batch, name, bytes)?;
        batch = crate::batch::get(&claim.batch)?;
    }
    if batch.state == crate::batch::DRAFT {
        crate::batch::start(&claim.batch)?;
    }
    Ok(())
}

pub(crate) fn read_bytes(file: &mut File, expected: u64) -> Result<Vec<u8>, String> {
    file.seek(SeekFrom::Start(0))
        .map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 != expected {
        return Err("the file changed while it was being read".to_string());
    }
    Ok(bytes)
}

pub(crate) fn supported(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .map(|value| EXTENSIONS.contains(&value.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub(crate) fn clean_targets(from: &str, targets: Vec<String>) -> Result<Vec<String>, String> {
    if targets.is_empty() {
        return Err("choose at least one target language".to_string());
    }
    if targets.len() > 8 {
        return Err("a folder takes at most 8 target languages".to_string());
    }
    let mut seen = std::collections::HashSet::new();
    let mut cleaned = Vec::new();
    for target in targets {
        let target = target.trim().to_ascii_lowercase();
        if !seen.insert(target.clone()) {
            return Err(format!("the language {target} appears twice"));
        }
        crate::config::check_pair(from, &target)?;
        cleaned.push(target);
    }
    Ok(cleaned)
}

pub(crate) fn folder_id(path: &str) -> String {
    format!("w{:016x}", hash(path))
}

pub(crate) fn batch_id(folder: &str, key: &FileKey) -> String {
    format!(
        "w{}",
        hash(&format!(
            "{}:{}:{}:{}",
            folder, key.volume, key.index, key.size
        ))
    )
}

pub(crate) fn hash(value: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in value.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
