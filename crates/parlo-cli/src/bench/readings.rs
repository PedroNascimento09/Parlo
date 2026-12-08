use super::*;

pub fn readings() -> Vec<Reading> {
    let cores = crate::engines::detect_cores();
    let gpu = crate::engines::detect_gpu_memory_mb();
    let profile = crate::engines::profile_for(cores, gpu).label();
    let hardware = hardware(cores, gpu);
    let commit = commit();
    let measured_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    let models = crate::models::status();
    let engine_dir = engine_dir();
    let run = |args: &[String], root: &Path| run_benchmark(&engine_dir, args, root);
    let mut readings = Vec::new();
    for spec in crate::registry::PIPELINES {
        for device in DEVICES {
            let (state, rtf, seconds, frames) =
                outcome(spec, device, gpu, &models, &run, &engine_dir);
            readings.push(Reading {
                engine: spec.id,
                device,
                state,
                rtf,
                seconds,
                frames,
                hardware: hardware.clone(),
                profile,
                commit: commit.clone(),
                measured_at,
            });
        }
    }
    readings
}

pub(crate) fn engine_dir() -> std::path::PathBuf {
    let configured = crate::models::cascade_dir();
    let script = |dir: &std::path::Path| dir.join("scripts").join("benchmark.py").is_file();
    if script(&configured) {
        return configured;
    }
    let relative = std::path::PathBuf::from("engines").join("cascade");
    let mut roots: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(current) = std::env::current_dir() {
        roots.push(current);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            roots.push(parent.to_path_buf());
        }
    }
    for root in roots {
        for ancestor in root.ancestors() {
            let candidate = ancestor.join(&relative);
            if script(&candidate) {
                return candidate;
            }
        }
    }
    configured
}
