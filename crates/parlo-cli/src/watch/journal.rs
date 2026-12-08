use super::*;

pub(crate) fn journal_dir(id: &str) -> Result<PathBuf, String> {
    let root = crate::config::data_root().join("watch").join(id);
    fs::create_dir_all(&root)
        .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
    Ok(root)
}

pub(crate) fn journal_path(id: &str) -> Result<PathBuf, String> {
    Ok(journal_dir(id)?.join("journal.jsonl"))
}

pub(crate) fn read_claims(id: &str) -> Result<HashMap<FileKey, Claim>, String> {
    read_claims_at(&journal_path(id)?)
}

pub(crate) fn read_claims_at(path: &Path) -> Result<HashMap<FileKey, Claim>, String> {
    if !path.is_file() {
        return Ok(HashMap::new());
    }
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut claims = HashMap::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<Claim>(line) {
            Ok(claim) => {
                claims.insert(claim.key.clone(), claim);
            }
            Err(_) => continue,
        }
    }
    Ok(claims)
}

pub(crate) fn append_claim(id: &str, claim: &Claim) -> Result<(), String> {
    append_claim_at(&journal_path(id)?, claim)
}

pub(crate) fn append_claim_at(path: &Path, claim: &Claim) -> Result<(), String> {
    let needs_newline = if path.is_file() {
        let length = fs::metadata(path).map_err(|error| error.to_string())?.len();
        if length == 0 {
            false
        } else {
            let mut file = File::open(path).map_err(|error| error.to_string())?;
            file.seek(SeekFrom::End(-1))
                .map_err(|error| error.to_string())?;
            let mut last = [0u8; 1];
            file.read_exact(&mut last)
                .map_err(|error| error.to_string())?;
            last[0] != b'\n'
        }
    } else {
        false
    };
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| format!("cannot open {}: {error}", path.display()))?;
    if needs_newline {
        file.write_all(b"\n").map_err(|error| error.to_string())?;
    }
    let line = serde_json::to_string(claim).map_err(|error| error.to_string())?;
    file.write_all(line.as_bytes())
        .and_then(|()| file.write_all(b"\n"))
        .and_then(|()| file.sync_all())
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}
