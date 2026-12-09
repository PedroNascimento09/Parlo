use super::*;

pub fn add_file(id: &str, original: &str, bytes: &[u8]) -> Result<Batch, String> {
    if bytes.is_empty() {
        return Err("the file is empty".to_string());
    }
    let mut batch = read(id)?;
    if batch.state != DRAFT {
        return Err("this batch has already started".to_string());
    }
    if batch.items.len() + batch.targets.len() > MAX_ITEMS {
        return Err(format!("a batch takes at most {MAX_ITEMS} renders"));
    }
    let directory = directory(id)?;
    let number = batch.items.len() / batch.targets.len() + 1;
    let title = dub::safe_name(original);
    let source = format!("f{number}-{title}");
    let path = relative(&directory, &source)?;
    fs::write(&path, bytes).map_err(|error| format!("cannot store {}: {error}", path.display()))?;
    let mut added = Vec::new();
    for target in batch.targets.clone() {
        let item_id = format!("f{number}-{target}");
        let out = format!("{item_id}-{}", output_name(&title, &target));
        let srt = Path::new(&out)
            .with_extension("srt")
            .to_string_lossy()
            .to_string();
        added.push(Item {
            id: item_id,
            source: source.clone(),
            title: title.clone(),
            to: target,
            state: QUEUED.to_string(),
            stage: "waiting".to_string(),
            progress: 0.0,
            error: None,
            out: Some(out),
            srt: Some(srt),
            seconds: 0.0,
            lines: 0,
            started_at: None,
            ended_at: None,
        });
    }
    batch.items.extend(added);
    if let Err(error) = write(&mut batch) {
        fs::remove_file(&path).ok();
        return Err(error);
    }
    Ok(batch)
}

pub fn start(id: &str) -> Result<Batch, String> {
    let mut batch = read(id)?;
    if batch.items.is_empty() {
        return Err("the batch has no files yet".to_string());
    }
    if batch.state == RUNNING || batch.state == QUEUED {
        return Err("the batch is already running".to_string());
    }
    for item in &mut batch.items {
        if item.state == RUNNING {
            item.state = QUEUED.to_string();
            item.stage = "waiting".to_string();
            item.progress = 0.0;
        }
    }
    batch.state = QUEUED.to_string();
    write(&mut batch)?;
    spawn(id.to_string());
    Ok(batch)
}

pub fn retry(id: &str, item_id: &str) -> Result<Batch, String> {
    let mut batch = read(id)?;
    if batch.state == RUNNING || batch.state == QUEUED {
        return Err("wait for the batch to finish before retrying".to_string());
    }
    let directory = directory(id)?;
    let item = batch
        .items
        .iter_mut()
        .find(|item| item.id == item_id)
        .ok_or_else(|| format!("no item {item_id} in this batch"))?;
    if item.state != FAILED {
        return Err("only a failed render can be retried".to_string());
    }
    for name in [item.out.as_deref(), item.srt.as_deref()]
        .into_iter()
        .flatten()
    {
        if let Ok(path) = relative(&directory, name) {
            fs::remove_file(path).ok();
        }
    }
    item.state = QUEUED.to_string();
    item.stage = "waiting".to_string();
    item.progress = 0.0;
    item.error = None;
    item.seconds = 0.0;
    item.lines = 0;
    item.started_at = None;
    item.ended_at = None;
    batch.state = QUEUED.to_string();
    write(&mut batch)?;
    spawn(id.to_string());
    Ok(batch)
}

pub fn forget(id: &str) -> Result<(), String> {
    let directory = directory(id)?;
    fs::remove_dir_all(&directory)
        .map_err(|error| format!("cannot remove {}: {error}", directory.display()))
}

pub fn get(id: &str) -> Result<Batch, String> {
    recover();
    read(id)
}

pub fn list() -> Result<Vec<Batch>, String> {
    recover();
    let root = root()?;
    let mut batches = Vec::new();
    for entry in
        fs::read_dir(&root).map_err(|error| format!("cannot read {}: {error}", root.display()))?
    {
        let entry = entry.map_err(|error| error.to_string())?;
        if !entry.path().is_dir() {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        if let Ok(batch) = read(&id) {
            batches.push(batch);
        }
    }
    batches.sort_by_key(|batch| std::cmp::Reverse(batch.created_at));
    Ok(batches)
}

pub fn report(id: &str) -> Result<String, String> {
    let batch = read(id)?;
    let done = batch.items.iter().filter(|item| item.state == DONE).count();
    let failed = batch
        .items
        .iter()
        .filter(|item| item.state == FAILED)
        .count();
    let items: Vec<serde_json::Value> = batch
        .items
        .iter()
        .map(|item| {
            serde_json::json!({
                "id": item.id,
                "title": item.title,
                "to": item.to,
                "state": item.state,
                "error": item.error,
                "out": item.out,
                "srt": item.srt,
                "seconds": item.seconds,
                "lines": item.lines,
            })
        })
        .collect();
    serde_json::to_string_pretty(&serde_json::json!({
        "batch_id": batch.id,
        "state": batch.state,
        "from": batch.from,
        "targets": batch.targets,
        "created_at": batch.created_at,
        "finished": batch.state == DONE || batch.state == FAILED,
        "total": batch.items.len(),
        "done": done,
        "failed": failed,
        "items": items,
    }))
    .map_err(|error| format!("cannot encode the report: {error}"))
}

pub fn download(id: &str, item_id: &str) -> Result<(PathBuf, String), String> {
    let batch = read(id)?;
    let item = batch
        .items
        .iter()
        .find(|item| item.id == item_id)
        .ok_or_else(|| "this render is not in the batch".to_string())?;
    if item.state != DONE {
        return Err("this render is not finished".to_string());
    }
    let name = item
        .out
        .as_deref()
        .ok_or_else(|| "this render has no output".to_string())?;
    let path = relative(&directory(id)?, name)?;
    if !path.is_file() {
        return Err("the finished file is missing".to_string());
    }
    Ok((path, name.to_string()))
}

/// The subtitles the pipeline wrote for a finished render. They live beside
/// the dubbed file and carry the same name with an `.srt` extension.
pub fn subtitles(id: &str, item_id: &str) -> Result<(PathBuf, String), String> {
    let batch = read(id)?;
    let item = batch
        .items
        .iter()
        .find(|item| item.id == item_id)
        .ok_or_else(|| "this render is not in the batch".to_string())?;
    if item.state != DONE {
        return Err("this render is not finished".to_string());
    }
    let name = item
        .srt
        .as_deref()
        .ok_or_else(|| "this render has no subtitles".to_string())?;
    let path = relative(&directory(id)?, name)?;
    if !path.is_file() {
        return Err("the subtitles are missing".to_string());
    }
    Ok((path, name.to_string()))
}
