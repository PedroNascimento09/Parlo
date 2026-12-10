use super::*;

pub fn run(request: &Request) -> Result<Dub, String> {
    let source = request
        .source
        .canonicalize()
        .map_err(|error| format!("{}: {error}", request.source.display()))?;
    if !source.is_file() {
        return Err(format!("{} is not a file", request.source.display()));
    }
    let here = env::current_dir().map_err(|error| error.to_string())?;
    let absolute = |path: &Option<PathBuf>| -> Option<PathBuf> {
        path.as_ref().map(|path| {
            if path.is_absolute() {
                path.clone()
            } else {
                here.join(path)
            }
        })
    };
    let out = absolute(&request.out);
    let srt = absolute(&request.srt);
    let cues = absolute(&request.cues);
    let track = absolute(&request.track);
    let lines_dir = absolute(&request.lines_dir);
    let work = absolute(&request.work);
    let previous = absolute(&request.previous);
    let report = match absolute(&request.report) {
        Some(path) => path,
        None => env::temp_dir().join(format!("parlo-dub-{}-{}.json", std::process::id(), stamp())),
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

    let engine = crate::voice::default_engine()
        .ok_or_else(|| "no speech engine is in this build".to_string())?;
    crate::voice::for_language(engine.id, request.to)?;

    let python = crate::sidecar::python_for(&engine_dir);
    let fastest = request.fastest.to_string();
    let slowest = request.slowest.to_string();
    let mut command = crate::quiet::command(&python);
    crate::config::apply_huggingface(&mut command);
    if crate::config::load().intelligence.dubbed_llm {
        crate::models::translate::apply(&mut command);
    }
    command
        .arg(&script)
        .arg(&source)
        .args(["--from", request.from, "--to", request.to])
        .args(["--timing", request.timing])
        .args(["--fastest", &fastest, "--slowest", &slowest])
        .arg("--json")
        .arg(&report)
        .current_dir(&engine_dir)
        .env("PYTHONPATH", &engine_dir)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    if let Some(out) = &out {
        command.arg("--out").arg(out);
    }
    if let Some(srt) = &srt {
        command.arg("--srt").arg(srt);
    }
    if let Some(cues) = &cues {
        command.arg("--cues").arg(cues);
    }
    if let Some(track) = &track {
        command.arg("--track").arg(track);
    }
    let lines = match (&lines_dir, &out) {
        (Some(path), _) => Some(path.clone()),
        (None, Some(path)) => Some(path.parent().unwrap_or(Path::new(".")).join(format!(
            "{}-lines",
            path.file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_else(|| "dub".to_string())
        ))),
        (None, None) => None,
    };
    if let Some(lines) = &lines {
        command.arg("--lines-dir").arg(lines);
    }
    if let Some(work) = &work {
        command.arg("--work").arg(work);
    }
    if let Some(previous) = &previous {
        command.arg("--previous").arg(previous);
    }
    if let Some(retry) = &request.retry {
        command.arg("--retry").arg(retry);
    }
    if let Some(skip) = &request.skip {
        command.arg("--skip").arg(skip);
    }
    let models = crate::models::cascade_dir().join("models");
    let weights = models.join("chatterbox").join("conds.pt").is_file();
    let embedder = models
        .join("3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx")
        .is_file();
    let switched = crate::registry::engine("chatterbox").is_some_and(crate::registry::enabled);
    if clones_speakers(request.to, switched, weights, embedder) {
        command.arg("--clone-speakers");
    }
    if request.keep_background {
        command.arg("--keep-background");
    }
    if request.clean_voice {
        command.arg("--clean-voice");
    }
    if let Some(floor) = request.duck_floor {
        command.arg("--duck-floor").arg(floor_argument(floor)?);
    }

    let status = command.status().map_err(|error| {
        format!("cannot start {python}: {error}; install the cascade requirements first")
    })?;
    if !status.success() {
        fs::remove_file(&report).ok();
        return Err(format!(
            "dubbing stopped with {}; the reason is printed above",
            status
                .code()
                .map(|code| format!("status {code}"))
                .unwrap_or_else(|| "a signal".to_string())
        ));
    }

    let text = fs::read_to_string(&report)
        .map_err(|error| format!("cannot read the dub report {}: {error}", report.display()))?;
    if request.report.is_none() {
        fs::remove_file(&report).ok();
    }
    let mut dub: Dub =
        serde_json::from_str(&text).map_err(|error| format!("invalid dub report: {error}"))?;
    dub.engine = engine.id.to_string();
    dub.voices = record_voices(&mut dub.lines, engine.id)?;
    let (Some(target), Some(directory)) = (out.as_ref(), lines.as_ref()) else {
        return Ok(dub);
    };
    if !target.is_file() {
        return Ok(dub);
    }
    let placed: Vec<crate::retime::Placed> = dub
        .lines
        .iter()
        .filter(|line| !line.failed && !line.skipped)
        .filter_map(|line| {
            let name = line.file.clone()?;
            let slot = line.slot_end.unwrap_or(line.end) - line.start;
            let file = directory.join(name);
            if !file.is_file() || slot <= 0.0 {
                return None;
            }
            Some(crate::retime::Placed {
                id: line
                    .id
                    .clone()
                    .unwrap_or_else(|| format!("{:.2}s", line.start)),
                start: line.start,
                slot,
                file,
            })
        })
        .collect();
    if placed.is_empty() {
        return Ok(dub);
    }
    let scratch = env::temp_dir().join(format!(
        "parlo-retime-{}-{}.{}",
        std::process::id(),
        stamp(),
        "work"
    ));
    let retimed = crate::retime::apply(&placed, &source, target, &scratch)?;
    fs::remove_dir_all(&scratch).ok();
    dub.seconds = retimed.seconds;
    dub.retime = Some(retimed);
    Ok(dub)
}
