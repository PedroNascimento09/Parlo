use super::*;

pub(crate) fn report(stdout: &str) -> Result<serde_json::Value, String> {
    let normalized = stdout.replace('\r', "\n");
    for line in normalized.lines().rev() {
        let trimmed = line.trim();
        if !trimmed.starts_with('{') {
            continue;
        }
        let mut stream =
            serde_json::Deserializer::from_str(trimmed).into_iter::<serde_json::Value>();
        if let Some(Ok(value)) = stream.next() {
            if value.get("rtf").is_some() {
                return Ok(value);
            }
        }
    }
    let starts: Vec<usize> = normalized
        .match_indices('{')
        .map(|(index, _)| index)
        .collect();
    for start in starts.into_iter().rev() {
        let slice = normalized[start..].trim();
        let mut stream = serde_json::Deserializer::from_str(slice).into_iter::<serde_json::Value>();
        let Ok(value) = stream
            .next()
            .unwrap_or(Err(serde_json::Error::io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "empty",
            ))))
        else {
            continue;
        };
        if value.get("rtf").is_some() {
            return Ok(value);
        }
    }
    let last = stdout.lines().rev().take(8).collect::<Vec<_>>().join("\n");
    Err(format!(
        "the benchmark printed a report this app cannot read:\n{last}"
    ))
}

pub(crate) fn benchmark_arguments(engine_dir: &Path) -> Result<Vec<String>, String> {
    let script = engine_dir.join("scripts").join("benchmark.py");
    if !script.is_file() {
        return Err(format!("cannot find {}", script.display()));
    }
    let audio = engine_dir.join(CASCADE_AUDIO);
    if !audio.is_file() {
        return Err(format!("cannot find {}", audio.display()));
    }
    Ok(vec![
        script.to_string_lossy().into_owned(),
        audio.to_string_lossy().into_owned(),
        "--model".to_string(),
        "small".to_string(),
        "--source".to_string(),
        "pt".to_string(),
        "--target".to_string(),
        "en".to_string(),
    ])
}

pub(crate) fn run_benchmark(
    engine_dir: &Path,
    args: &[String],
    models_root: &Path,
) -> Result<String, String> {
    let python = crate::sidecar::python_for(engine_dir);
    let mut command = Command::new(&python);
    command
        .args(args)
        .current_dir(engine_dir)
        .env("PYTHONPATH", engine_dir)
        .env("PARLO_MODELS_DIR", models_root);
    crate::quiet::hide(&mut command);
    let output = command
        .output()
        .map_err(|error| format!("cannot start {python}: {error}"))?;
    let printed = String::from_utf8_lossy(&output.stdout);
    let logged = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        let reason = logged
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("the benchmark printed no reason");
        return Err(reason.trim().to_string());
    }
    Ok(format!("{printed}\n{logged}"))
}
