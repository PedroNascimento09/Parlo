use super::*;

pub(crate) fn engine_binary() -> String {
    match sidecar::bundled_engine() {
        Some(path) => path.display().to_string(),
        None => "none, this build uses python from a source checkout".to_string(),
    }
}

pub(crate) fn models_summary() -> String {
    let models = models::status();
    let installed = models.iter().filter(|model| model.installed).count();
    format!(
        "{} ({} of {} installed)",
        models::models_root().display(),
        installed,
        models.len()
    )
}

pub(crate) fn config_summary() -> String {
    let path = config::path();
    if path.is_file() {
        path.display().to_string()
    } else {
        format!("{} (not written yet, defaults in use)", path.display())
    }
}

pub(crate) fn ffmpeg_version() -> String {
    let output = crate::quiet::command("ffmpeg").arg("-version").output();
    match output {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()
            .unwrap_or("found, version unknown")
            .trim()
            .to_string(),
        _ => "not found, dubbing needs it".to_string(),
    }
}
