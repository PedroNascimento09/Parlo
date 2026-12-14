use super::*;
use std::path::Path;

pub fn status() -> Vec<Model> {
    let root = models_root();
    crate::registry::MODELS
        .iter()
        .map(|spec| {
            let private =
                crate::registry::engine_of(spec.id).is_some_and(|engine| engine.tune.is_some());
            let (installed, bytes) = if private {
                (false, 0)
            } else {
                match spec.source {
                    crate::registry::Source::Parakeet => {
                        size(&root.join("parakeet"), PARAKEET_FILES)
                    }
                    crate::registry::Source::ParakeetV2 => {
                        size(&root.join("parakeet-v2"), PARAKEET_FILES)
                    }
                    crate::registry::Source::Moonshine(name) => {
                        size(&root.join("moonshine").join(name), MOONSHINE_FILES)
                    }
                    crate::registry::Source::SenseVoice => {
                        size(&root.join("sensevoice"), SENSEVOICE_FILES)
                    }
                    crate::registry::Source::Torch(name) => {
                        size(&root.join("torch-whisper").join(name), TORCH_WHISPER_FILES)
                    }
                    crate::registry::Source::WhisperCpp => {
                        size(&root.join("whispercpp"), WHISPERCPP_FILES)
                    }
                    crate::registry::Source::WhisperX(name) => {
                        let weights = whisper_cache()
                            .and_then(|cache| whisper_installed(&cache, name))
                            .unwrap_or(0);
                        let (aligned, aligned_bytes) = size(
                            &root.join("whisperx-align").join("en"),
                            WHISPERX_ALIGN_FILES,
                        );
                        (weights > 0 && aligned, weights + aligned_bytes)
                    }
                    crate::registry::Source::Whisper(size) => {
                        match whisper_cache().and_then(|cache| whisper_installed(&cache, size)) {
                            Some(bytes) => (true, bytes),
                            None => (false, 0),
                        }
                    }
                    crate::registry::Source::Gated(_) => (false, 0),
                    crate::registry::Source::Pyannote => {
                        size(&root.join("pyannote"), PYANNOTE_FILES)
                    }
                    crate::registry::Source::Stream(name) => {
                        if name == "whisper-tiny" {
                            size(&root.join("stream").join(name), SHERPA_WHISPER_FILES)
                        } else {
                            stream_size(&root.join("stream").join(name))
                        }
                    }
                    crate::registry::Source::Voice(file) => voice_size(&root, file),
                    crate::registry::Source::Preset(file, _) => {
                        let (installed, _) = voice_size(&root, file);
                        (installed, 0)
                    }
                    crate::registry::Source::Multilingual(folder) => {
                        folder_size(&root.join(folder))
                    }
                    crate::registry::Source::Speaker(file) => size(&root, &[file]),
                    crate::registry::Source::Writer => crate::generate::installed(spec.id),
                    // A built in voice is code in this binary: it needs no file, so
                    // it is installed on every machine that has the build.
                    crate::registry::Source::Builtin => (true, 0),
                }
            };
            Model {
                id: spec.id,
                name: spec.name.to_string(),
                kind: spec.kind,
                feature: spec.feature,
                installed,
                bytes,
            }
        })
        .collect()
}

pub fn ready(models: &[Model]) -> bool {
    models
        .iter()
        .filter(|model| {
            !model.id.starts_with("whisper")
                && model.id != "speakers"
                && model.id != "writer"
                && model.id != "gemma-writer"
                && model.id != "parakeet-v2"
                && model.id != "moonshine-base"
                && model.id != "moonshine-tiny"
                && model.id != "sensevoice"
                && model.id != "sherpa-whisper-tiny"
                && model.id != "pyannote-3.1"
                && model.id != "sortformer-v1"
        })
        .all(|model| model.installed)
}

pub fn dictation_ready(models: &[Model]) -> bool {
    dictation_ready_for(models, &crate::config::load().stt)
}

pub fn dictation_ready_for(models: &[Model], recogniser: &str) -> bool {
    models
        .iter()
        .any(|model| model.installed && model.id == recogniser)
}

pub fn whisper_cache() -> Option<PathBuf> {
    if let Ok(cache) = env::var("HF_HUB_CACHE") {
        return Some(PathBuf::from(cache));
    }
    if let Ok(home) = env::var("HF_HOME") {
        return Some(PathBuf::from(home).join("hub"));
    }
    env::var("USERPROFILE")
        .or_else(|_| env::var("HOME"))
        .ok()
        .map(|home| {
            PathBuf::from(home)
                .join(".cache")
                .join("huggingface")
                .join("hub")
        })
}

pub fn whisper_installed(cache: &Path, size: &str) -> Option<u64> {
    let folder = cache.join(format!("models--Systran--faster-whisper-{size}"));
    let snapshots = fs::read_dir(folder.join("snapshots")).ok()?;
    for entry in snapshots.flatten() {
        let model = entry.path().join("model.bin");
        if let Ok(metadata) = fs::metadata(&model) {
            return Some(metadata.len());
        }
    }
    None
}

pub(crate) fn paths_for(id: &str) -> Option<Vec<PathBuf>> {
    let root = models_root();
    let spec = crate::registry::model(id)?;
    Some(match spec.source {
        crate::registry::Source::Parakeet => vec![root.join("parakeet")],
        crate::registry::Source::ParakeetV2 => vec![root.join("parakeet-v2")],
        crate::registry::Source::Moonshine(name) => vec![root.join("moonshine").join(name)],
        crate::registry::Source::SenseVoice => vec![root.join("sensevoice")],
        crate::registry::Source::Torch(name) => vec![root.join("torch-whisper").join(name)],
        crate::registry::Source::WhisperCpp => vec![root.join("whispercpp")],
        crate::registry::Source::WhisperX(name) => {
            let mut paths = vec![root.join("whisperx-align").join("en")];
            if let Some(cache) = whisper_cache() {
                paths.push(cache.join(format!("models--Systran--faster-whisper-{name}")));
            }
            paths
        }
        crate::registry::Source::Voice(file) | crate::registry::Source::Preset(file, _) => {
            match file.split_once('/') {
                Some((folder, _)) => vec![root.join(folder)],
                None => vec![root.join(file), root.join(format!("{file}.json"))],
            }
        }
        crate::registry::Source::Multilingual(folder) => vec![root.join(folder)],
        crate::registry::Source::Stream(name) => vec![root.join("stream").join(name)],
        crate::registry::Source::Gated(_) => Vec::new(),
        crate::registry::Source::Pyannote => vec![root.join("pyannote")],
        crate::registry::Source::Speaker(file) => vec![root.join(file)],
        crate::registry::Source::Writer => vec![crate::generate::model_file(id)],
        crate::registry::Source::Builtin => Vec::new(),
        crate::registry::Source::Whisper(size) => whisper_cache()
            .map(|cache| vec![cache.join(format!("models--Systran--faster-whisper-{size}"))])?,
    })
}

pub(crate) fn python_path() -> PathBuf {
    python()
}

pub(crate) fn python() -> PathBuf {
    if let Ok(configured) = env::var("PARLO_PYTHON") {
        return PathBuf::from(configured);
    }
    for candidate in [".venv/Scripts/python.exe", ".venv/bin/python"] {
        let path = PathBuf::from(candidate);
        if path.is_file() {
            return path;
        }
    }
    PathBuf::from("python")
}
