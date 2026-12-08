use super::*;

pub(crate) fn outcome(
    spec: &crate::registry::PipelineSpec,
    device: &str,
    gpu: Option<u32>,
    models: &[crate::models::Model],
    run: &Runner<'_>,
    engine_dir: &Path,
) -> (String, Option<f64>, Option<f64>, u64) {
    if spec.id == "echo" && device == "cpu" {
        let (frames, seconds, rtf) = throughput();
        return (
            "measured on this machine".to_string(),
            Some(rtf),
            Some(seconds),
            frames,
        );
    }
    if device == "gpu" && gpu.is_none() {
        return ("no gpu on this machine".to_string(), None, None, 0);
    }
    if !spec.available {
        return ("not in this build".to_string(), None, None, 0);
    }
    if spec.id == "cascade" && device == "cpu" {
        if !absent_models(models).is_empty() {
            return (missing(spec, models), None, None, 0);
        }
        return match cascade(engine_dir, run) {
            Ok((rtf, seconds, frames)) => (
                "measured on this machine".to_string(),
                Some(rtf),
                Some(seconds),
                frames,
            ),
            Err(reason) => (
                format!("no number: the cascade benchmark did not run: {reason}"),
                None,
                None,
                0,
            ),
        };
    }
    (missing(spec, models), None, None, 0)
}

pub(crate) fn absent_models(models: &[crate::models::Model]) -> Vec<&str> {
    models
        .iter()
        .filter(|model| (model.id == "parakeet" || model.id == "whisper") && !model.installed)
        .map(|model| model.name.as_str())
        .collect()
}

pub(crate) fn cascade(engine_dir: &Path, run: &Runner<'_>) -> Result<(f64, f64, u64), String> {
    let engine = engine_dir
        .canonicalize()
        .map_err(|error| format!("{}: {error}", engine_dir.display()))?;
    let args = benchmark_arguments(&engine)?;
    let stdout = run(&args, &crate::models::models_root())?;
    let report = report(&stdout)?;
    let rtf = report["rtf"]
        .as_f64()
        .ok_or_else(|| "the benchmark reported no real time factor".to_string())?;
    let seconds = report["wall_seconds"]
        .as_f64()
        .ok_or_else(|| "the benchmark reported no wall time".to_string())?;
    if rtf <= 0.0 || seconds <= 0.0 {
        return Err("the benchmark reported an empty run".to_string());
    }
    Ok((
        rtf,
        seconds,
        report["segments"].as_u64().unwrap_or_default(),
    ))
}
