use super::*;

pub(crate) fn clones_speakers(to: &str, switched: bool, weights: bool, embedder: bool) -> bool {
    to == "en" && switched && weights && embedder
}

pub(crate) fn record_voices(lines: &mut [Line], engine: &str) -> Result<Vec<String>, String> {
    let mut used: Vec<String> = Vec::new();
    for line in lines {
        let Some(voice) = line.voice.clone() else {
            continue;
        };
        let choice = crate::voice::resolve(engine, &voice)?;
        line.engine = Some(choice.engine.id.to_string());
        let id = choice.model.id.to_string();
        if !used.contains(&id) {
            used.push(id);
        }
    }
    Ok(used)
}

pub fn run_lines(request: &LinesRequest) -> Result<LinesReport, String> {
    let here = env::current_dir().map_err(|error| error.to_string())?;
    let absolute = |path: &Path| {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            here.join(path)
        }
    };
    let engine_dir = env::var("PARLO_CASCADE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_ENGINE_DIR))
        .canonicalize()
        .map_err(|error| format!("{DEFAULT_ENGINE_DIR}: {error}"))?;
    let script = engine_dir.join("scripts").join("dub.py");
    if !script.is_file() {
        return Err(format!(
            "cannot find {}; run dub from the source checkout",
            script.display()
        ));
    }
    let input = absolute(&request.input);
    let out = absolute(&request.out);
    let srt = absolute(&request.srt);
    let report = absolute(&request.report);
    let lines_dir = absolute(&request.lines_dir);
    let python = crate::sidecar::python_for(&engine_dir);
    let status = crate::quiet::command(&python)
        .arg(&script)
        .arg("--render-lines")
        .arg(&input)
        .arg("--out")
        .arg(&out)
        .arg("--srt")
        .arg(&srt)
        .arg("--lines-dir")
        .arg(&lines_dir)
        .arg("--json")
        .arg(&report)
        .current_dir(&engine_dir)
        .env("PYTHONPATH", &engine_dir)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|error| {
            format!("cannot start {python}: {error}; install the cascade requirements first")
        })?;
    if !status.success() {
        return Err(format!(
            "the story stopped with {}; the reason is printed above",
            status
                .code()
                .map(|code| format!("status {code}"))
                .unwrap_or_else(|| "a signal".to_string())
        ));
    }
    let text = fs::read_to_string(&report)
        .map_err(|error| format!("cannot read the story report {}: {error}", report.display()))?;
    let mut parsed: LinesReport =
        serde_json::from_str(&text).map_err(|error| format!("invalid story report: {error}"))?;
    parsed.annotate();
    // The report on disk carries the same verdicts as the answer, so a person
    // reading it later sees what the client saw, without recomputing anything.
    if let Ok(body) = serde_json::to_vec_pretty(&parsed) {
        let _ = fs::write(&report, body);
    }
    Ok(parsed)
}

pub(crate) fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default()
}

pub fn safe_name(value: &str) -> String {
    let stem = value
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default();
    let cleaned: String = stem
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || "-_. ".contains(character) {
                character
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').to_string();
    if trimmed.is_empty() {
        "file".to_string()
    } else {
        trimmed.chars().take(120).collect()
    }
}
