use super::*;

pub(crate) fn next_step(failed: usize, missing: &[String]) -> Option<String> {
    if failed == 0 {
        return None;
    }
    if !missing.is_empty() {
        return Some(format!(
            "open parlo app and press Download models: it needs {}",
            missing.join(", ")
        ));
    }
    Some("fix the lines marked fail, then run parlo doctor again".to_string())
}

pub(crate) fn missing_for_first_session() -> Vec<String> {
    let models = models::status();
    let settings = config::load();
    let required = first_session_models(&settings);
    models
        .iter()
        .filter(|model| required.iter().any(|id| id == model.id) && !model.installed)
        .map(|model| model.name.clone())
        .collect()
}

pub(crate) fn first_session_models(settings: &parlo_core::settings::Config) -> Vec<String> {
    vec![
        settings.stt.clone(),
        format!("mt-{}-{}", settings.from, settings.to),
    ]
}

pub(crate) fn first_session_checks() -> Vec<(bool, String)> {
    let models = models::status();
    let settings = config::load();
    let mut checks = Vec::new();
    let chosen = &settings.stt;
    let dictation = models::dictation_ready_for(&models, chosen);
    checks.push((
        dictation,
        format!(
            "dictation uses {chosen}, and that recogniser is {}",
            if dictation { "on disk" } else { "not on disk" }
        ),
    ));
    let pair = format!("mt-{}-{}", settings.from, settings.to);
    let translation = models
        .iter()
        .any(|model| model.installed && model.id == pair);
    checks.push((
        translation,
        format!(
            "translation {} to {} is {}",
            settings.from,
            settings.to,
            if translation {
                "on disk"
            } else {
                "not on disk"
            }
        ),
    ));
    let voice = format!("voice-{}", settings.to);
    let speaks = models
        .iter()
        .any(|model| model.installed && model.id == voice);
    checks.push((
        true,
        format!(
            "voice for {} is {}",
            settings.to,
            if speaks {
                "on disk"
            } else {
                "not on disk, the sentence is shown without being read aloud"
            }
        ),
    ));
    let microphone = match crate::record::capture(1.0, settings.device) {
        Ok(_) => (true, "the microphone records".to_string()),
        Err(error) => (
            false,
            format!(
                "the microphone did not record: {error}; check Sound settings and that a microphone is connected"
            ),
        ),
    };
    checks.push(microphone);
    let shortcut = settings.shortcut.clone();
    checks.push((
        !shortcut.trim().is_empty(),
        format!("dictation shortcut {shortcut}"),
    ));
    let settings = config::path();
    checks.push((
        settings.is_file(),
        format!("settings at {}", settings.display()),
    ));
    let data = config::data_root();
    let probe = data.join(".first-session-check");
    let writable = std::fs::create_dir_all(&data)
        .and_then(|()| std::fs::write(&probe, b"ok"))
        .is_ok();
    let _ = std::fs::remove_file(&probe);
    checks.push((
        writable,
        format!(
            "data folder {} is {}",
            data.display(),
            if writable { "writable" } else { "not writable" }
        ),
    ));
    checks.push(match sidecar::bundled_engine() {
        Some(path) => (true, format!("engine at {}", path.display())),
        None => (
            true,
            "no bundled engine; a source checkout starts python instead".to_string(),
        ),
    });
    checks
}
