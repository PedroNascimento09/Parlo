// SPDX-License-Identifier: AGPL-3.0-only
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use parlo_core::{device, UnitState};
pub mod catalog;
mod install;
pub mod packs;
mod rollback;
pub mod translate;
pub mod verify;

pub use install::*;
pub use rollback::*;

const PARAKEET_FILES: &[&str] = &[
    "encoder.int8.onnx",
    "decoder.int8.onnx",
    "joiner.int8.onnx",
    "tokens.txt",
];
const MOONSHINE_FILES: &[&str] = &[
    "preprocess.onnx",
    "encode.int8.onnx",
    "uncached_decode.int8.onnx",
    "cached_decode.int8.onnx",
    "tokens.txt",
];
const SENSEVOICE_FILES: &[&str] = &["model.int8.onnx", "tokens.txt"];
const TORCH_WHISPER_FILES: &[&str] = &[
    "config.json",
    "preprocessor_config.json",
    "tokenizer.json",
    "model.safetensors",
];
const WHISPERCPP_FILES: &[&str] = &["ggml-base.bin", "bin/Release/whisper-cli.exe"];
const PYANNOTE_FILES: &[&str] = &[
    "config.yaml",
    "segmentation/config.yaml",
    "segmentation/pytorch_model.bin",
    "embedding/config.yaml",
    "embedding/pytorch_model.bin",
];
const SHERPA_WHISPER_FILES: &[&str] = &[
    "tiny-encoder.int8.onnx",
    "tiny-decoder.int8.onnx",
    "tokens.txt",
];
const WHISPERX_ALIGN_FILES: &[&str] = &[
    "config.json",
    "preprocessor_config.json",
    "model.safetensors",
    "vocab.json",
    "special_tokens_map.json",
];
fn folder_size(folder: &std::path::Path) -> (bool, u64) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return (false, 0);
    };
    let bytes: u64 = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.metadata().ok())
        .filter(|meta| meta.is_file())
        .map(|meta| meta.len())
        .sum();
    (bytes > 0, bytes)
}
pub const DICTATION_UNITS: &[&str] = &["parakeet"];
pub fn remaining_units() -> Vec<&'static str> {
    crate::registry::remaining_units()
}

pub struct Model {
    pub id: &'static str,
    pub name: String,
    pub kind: &'static str,
    pub feature: &'static str,
    pub installed: bool,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lifecycle {
    pub manage: bool,
    pub units: Vec<UnitState>,
}

impl Default for Lifecycle {
    fn default() -> Self {
        Self {
            manage: true,
            units: Vec::new(),
        }
    }
}

pub fn unit_of(id: &str) -> Option<&'static str> {
    crate::registry::model(id).and_then(|spec| spec.unit)
}

pub fn cascade_dir() -> PathBuf {
    if let Ok(configured) = env::var("PARLO_CASCADE_DIR") {
        return PathBuf::from(configured);
    }
    let relative = Path::new("engines").join("cascade");
    locate(&relative, env::current_exe().ok().as_deref()).unwrap_or(relative)
}

/// The engine folder this program belongs to, found without trusting the
/// folder the program happens to be started from: a copy carried on a stick and
/// launched from anywhere still sees the engines shipped beside it.
fn locate(relative: &Path, exe: Option<&Path>) -> Option<PathBuf> {
    let usable = |dir: &Path| {
        dir.join("parlo_cascade").is_dir() && dir.join("scripts").join("setup_models.py").is_file()
    };
    if usable(relative) {
        return Some(std::path::absolute(relative).unwrap_or_else(|_| relative.to_path_buf()));
    }
    for ancestor in exe?.ancestors().skip(1) {
        let candidate = ancestor.join(relative);
        if usable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

/// The bytes the installer last reported, read from the file it keeps beside
/// the models so the window can show the same numbers the console prints.
pub fn setup_progress() -> Option<serde_json::Value> {
    let text = fs::read_to_string(models_root().join(".setup-progress.json")).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn models_root() -> PathBuf {
    if let Ok(configured) = env::var("PARLO_MODELS_DIR") {
        return PathBuf::from(configured);
    }
    let configured = crate::config::load().models_dir;
    if !configured.trim().is_empty() {
        let folder = PathBuf::from(configured);
        if holds_weights(&folder) || !crate::config::data_root().join("models").is_dir() {
            return folder;
        }
    }
    let fresh = crate::config::data_root().join("models");
    let exe = env::current_exe().ok();
    let portable = exe
        .as_deref()
        .and_then(parlo_core::settings::portable_root)
        .is_some();
    if portable {
        return fresh;
    }
    let mut candidates = vec![cascade_dir().join("models")];
    if let Some(folder) = exe.as_deref().and_then(std::path::Path::parent) {
        candidates.push(folder.join("models"));
    }
    match candidates.into_iter().find(|folder| holds_weights(folder)) {
        Some(folder) => std::path::absolute(&folder).unwrap_or(folder),
        None => fresh,
    }
}

fn holds_weights(folder: &Path) -> bool {
    fs::read_dir(folder)
        .map(|entries| {
            entries.flatten().any(|entry| {
                let path = entry.path();
                path.is_dir()
                    || path
                        .extension()
                        .and_then(|kind| kind.to_str())
                        .is_some_and(|kind| matches!(kind, "onnx" | "safetensors" | "bin"))
            })
        })
        .unwrap_or(false)
}

fn size(directory: &Path, files: &[&str]) -> (bool, u64) {
    let mut installed = true;
    let mut bytes = 0;
    for file in files {
        match fs::metadata(directory.join(file)) {
            Ok(metadata) if metadata.len() > 0 => bytes += metadata.len(),
            _ => installed = false,
        }
    }
    (installed, bytes)
}

fn voice_size(directory: &Path, file: &str) -> (bool, u64) {
    let (installed, bytes) = size(directory, &[file]);
    if !installed {
        return (false, bytes);
    }
    let settings = directory.join(format!("{file}.json"));
    (
        true,
        bytes + fs::metadata(settings).map(|data| data.len()).unwrap_or(0),
    )
}

fn stream_size(directory: &Path) -> (bool, u64) {
    let tokens = directory.join("tokens.txt");
    if !tokens.is_file() {
        return (false, 0);
    }
    let models: Vec<PathBuf> = fs::read_dir(directory)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.extension().and_then(|kind| kind.to_str()) == Some("onnx"))
                .collect()
        })
        .unwrap_or_default();
    if models.len() < 3 {
        return (false, 0);
    }
    let bytes = models
        .iter()
        .filter_map(|path| fs::metadata(path).ok().map(|data| data.len()))
        .sum::<u64>()
        + fs::metadata(&tokens).map(|data| data.len()).unwrap_or(0);
    (true, bytes)
}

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

fn paths_for(id: &str) -> Option<Vec<PathBuf>> {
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
        crate::registry::Source::Builtin => Vec::new(),
        crate::registry::Source::Whisper(size) => whisper_cache()
            .map(|cache| vec![cache.join(format!("models--Systran--faster-whisper-{size}"))])?,
    })
}

pub(crate) fn python_path() -> PathBuf {
    python()
}

fn python() -> PathBuf {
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

#[cfg(test)]
mod adopt_tests;

pub fn reason_for(model: &Model, machine: &str) -> String {
    let what = match model.id {
        "parakeet" => "the default dictation model in this build",
        "parakeet-v2" => "the English dictation model with punctuation",
        "moonshine-base" => "the small English dictation model for slower machines",
        "moonshine-tiny" => "the smallest English dictation model",
        "sensevoice" => "the fast recogniser for Chinese, English, Japanese, Korean and Cantonese",
        "whisper-torch-large-v3-turbo" => "the GPU path for AMD and ROCm cards",
        "whisper-torch-large-v3" => "the most accurate GPU path for AMD and ROCm cards",
        "whisperx" => "the dictation model with word level time alignment",
        "whispercpp" => "the small dictation model that runs without Python",
        "sherpa-whisper-tiny" => "the tiny Whisper that reads many languages through sherpa-onnx",
        "pyannote-3.1" => {
            "the diarisation pipeline that finds speaker turns in a recording, whose card at \
             https://huggingface.co/pyannote/speaker-diarization-3.1 has to be accepted before \
             a saved read token fetches it"
        }
        "sortformer-v1" => "the streaming diariser that needs the audio.cpp runtime",
        "voice-pt" => "the Portuguese voice for read aloud",
        "mt-pt-en" => "the Portuguese to English translation pack",
        "mt-en-pt" => "the English to Portuguese translation pack",
        "voice-en" => "the English voice for read aloud",
        "voice-de" => "the German voice for read aloud",
        "voice-fr" => "the French voice for read aloud",
        "voice-csm-1b" => {
            "the English read aloud model, whose card at \
             https://huggingface.co/sesame/csm-1b has to be accepted before a saved read \
             token fetches it"
        }
        "voice-chatterbox-en" => "the expressive English voice, off until its switch is on",
        "voice-parlo-v1" => "the Parlo v1 voice, whose checkpoint is private",
        "voice-xtts-multi" => "the many language voice for cloning, off until its switch is on",
        "voice-es" => "the Spanish voice for read aloud",
        "voice-it" => "the Italian voice for read aloud",
        "voice-nl" => "the Dutch voice for read aloud",
        "voice-ru" => "the Russian voice for read aloud",
        "speakers" => {
            "tells people apart in a meeting, and a meeting records as one voice without it"
        }
        _ => "a voice for read aloud",
    };
    format!("{what}, and this machine has {machine}")
}

pub fn source_of(id: &str) -> String {
    match crate::registry::model(id).map(|spec| spec.source) {
        Some(crate::registry::Source::Parakeet) => {
            "Parakeet TDT 0.6B v3 int8, through sherpa-onnx".to_string()
        }
        Some(crate::registry::Source::ParakeetV2) => {
            "Parakeet TDT 0.6B v2 int8, through sherpa-onnx".to_string()
        }
        Some(crate::registry::Source::Moonshine(name)) => {
            format!("Moonshine {name} int8, through sherpa-onnx")
        }
        Some(crate::registry::Source::SenseVoice) => {
            "SenseVoice int8, through sherpa-onnx".to_string()
        }
        Some(crate::registry::Source::Torch(name)) => {
            format!("openai/whisper-{name}, through transformers")
        }
        Some(crate::registry::Source::WhisperX(name)) => {
            format!("faster-whisper {name} plus wav2vec2 alignment")
        }
        Some(crate::registry::Source::WhisperCpp) => {
            "ggml-base.bin, through whisper.cpp".to_string()
        }
        Some(crate::registry::Source::Whisper(size)) => {
            format!("Systran/faster-whisper-{size}")
        }
        Some(crate::registry::Source::Pyannote) => "pyannote/speaker-diarization-3.1".to_string(),
        Some(crate::registry::Source::Gated(link)) => {
            format!("listed with the reference, not installed by this build; see {link}")
        }
        Some(crate::registry::Source::Stream(name)) => {
            if name == "whisper-tiny" {
                "Whisper tiny int8, through sherpa-onnx".to_string()
            } else {
                format!("streaming recogniser {name}")
            }
        }
        Some(crate::registry::Source::Voice(file)) => file.to_string(),
        Some(crate::registry::Source::Preset(file, speaker)) => format!("{file} · {speaker}"),
        Some(crate::registry::Source::Multilingual(folder)) => match folder {
            "m2m100-418m" => "facebook/m2m100_418M, through transformers".to_string(),
            "opus-mul-en" => "Helsinki-NLP/opus-mt-mul-en, through transformers".to_string(),
            _ => "facebook/nllb-200-distilled-600M, through transformers".to_string(),
        },
        Some(crate::registry::Source::Speaker(file)) => file.to_string(),
        Some(crate::registry::Source::Builtin) | None => "ships in this build".to_string(),
    }
}

fn gate_of(id: &str) -> Option<&'static str> {
    match crate::registry::model(id).map(|spec| spec.source) {
        Some(crate::registry::Source::Gated(link)) => Some(link),
        _ => None,
    }
}

fn quality_for(model: &Model) -> &'static str {
    match model.id {
        "parakeet" => "word error 0.24 on 20 European Portuguese sentences, Windows 11, 4 threads",
        "mt-pt-en" => {
            "numbers, clocks and negations 1.000, names 0.980 on this project's gate corpus"
        }
        "mt-en-pt" => {
            "numbers and negations 1.000, clocks and names 0.980 on this project's gate corpus"
        }
        "voice-kokoro-en" => {
            "word error 0.000 in English and 0.026 in Spanish, 1.3 times real time at the slowest sentence here, Windows 11, 12 cores, no GPU"
        }
        "voice-sherpa-pt" | "voice-sherpa-en" => {
            "0.29 real time in Portuguese and 0.22 in English here, Windows 11, two threads, no GPU"
        }
        "voice-chatterbox-en" => {
            "9.6 times real time for a 2.48 s English sentence here, Windows 11, 12 cores, no GPU"
        }
        _ => "no quality number measured",
    }
}

fn state_of(model: &Model, lifecycle: &Lifecycle, working: bool, chosen: &str) -> &'static str {
    if !model.installed {
        return "not installed";
    }
    if working && model.id == "parakeet" {
        return "in use";
    }
    if model.kind == "translation" && model.id == chosen {
        return "in use";
    }
    let unit = unit_of(model.id);
    let held = lifecycle.units.iter().any(|state| {
        if !state.loaded {
            return false;
        }
        Some(state.unit.as_str()) == unit
            || (unit == Some("translation") && state.unit == "dictation translation")
    });
    if held {
        "loaded"
    } else {
        "installed"
    }
}

fn engine_rows(models: &[Model]) -> Vec<serde_json::Value> {
    let stored = crate::config::load();
    crate::registry::SYNTHESIS
        .iter()
        .map(|engine| {
            let voices: Vec<serde_json::Value> = engine
                .voices
                .iter()
                .filter_map(|voice| crate::registry::model(voice))
                .map(|spec| {
                    let installed = models
                        .iter()
                        .any(|model| model.id == spec.id && model.installed);
                    serde_json::json!({
                        "id": spec.id,
                        "name": spec.name,
                        "languages": spec.languages,
                        "bytes": spec.bytes,
                        "installed": installed,
                    })
                })
                .collect();
            let installed = voices
                .iter()
                .filter(|voice| voice["installed"] == true)
                .count();
            let mut languages: Vec<&str> = voices
                .iter()
                .filter_map(|voice| voice["languages"].as_array())
                .flatten()
                .filter_map(|language| language.as_str())
                .collect();
            languages.sort_unstable();
            languages.dedup();
            serde_json::json!({
                "id": engine.id,
                "name": engine.name,
                "licence": engine.licence,
                "commercial": engine.commercial,
                "devices": engine.devices,
                "preference": stored
                    .engine_devices
                    .get(engine.id)
                    .cloned()
                    .unwrap_or_else(|| "auto".to_string()),
                "protocol": engine.protocol,
                "installed": installed,
                "total": voices.len(),
                "bytes": engine
                    .voices
                    .iter()
                    .filter_map(|voice| crate::registry::model(voice))
                    .map(|spec| spec.bytes)
                    .sum::<u64>(),
                "installed_bytes": models
                    .iter()
                    .filter(|model| model.installed && engine.voices.contains(&model.id))
                    .map(|model| model.bytes)
                    .sum::<u64>(),
                "languages": languages,
                "enabled": crate::registry::enabled(engine),
                "flag": crate::registry::flag_for(engine.id),
                "state": if !crate::registry::enabled(engine) {
                    "behind a switch"
                } else {
                    match installed {
                        0 => "missing",
                        count if count == voices.len() => "installed",
                        _ => "partial",
                    }
                },
                "voices": voices,
            })
        })
        .collect()
}

const LISTED_VOICES: &[&str] = &[
    "voice-omnivoice",
    "voice-xtts-multi",
    "voice-chatterbox-en",
    "voice-kokoro-en",
    "voice-qwen3-base",
    "voice-fish",
    "voice-moss-nano",
    "voice-supertonic-3",
    "voice-kitten-mini",
    "voice-gpt-sovits-clone",
    "voice-dots-clone",
    "voice-indextts-clone",
    "voice-ming-clone",
    "voice-confucius-clone",
    "voice-moss-v15",
    "voice-dia-en",
    "voice-csm-1b",
    "voice-melotts-multi",
    "voice-outetts-clone",
    "voice-voxcpm-clone",
];

fn listed(id: &str) -> bool {
    crate::registry::model(id)
        .map(|spec| spec.kind != "voice")
        .unwrap_or(true)
        || LISTED_VOICES.contains(&id)
}

pub fn as_json(models: &[Model], lifecycle: &Lifecycle, working: bool, chosen: &str) -> String {
    let machine = device::profile();
    let described = machine.describe();
    let rows: Vec<serde_json::Value> = models
        .iter()
        .filter(|model| listed(model.id))
        .map(|model| {
            let state = lifecycle
                .units
                .iter()
                .find(|state| Some(state.unit.as_str()) == unit_of(model.id));
            serde_json::json!({
                "id": model.id,
                "name": model.name,
                "kind": model.kind,
                "feature": model.feature,
                "installed": model.installed,
                "state": state_of(model, lifecycle, working, chosen),
                "idle_seconds": state.and_then(|state| state.idle_seconds),
                "policy": state.map(|state| state.policy),
                "policy_origin": state.map(|state| state.policy_origin.clone()),
                "bytes": if model.bytes > 0 {
                    model.bytes
                } else {
                    crate::registry::model(model.id).map(|spec| spec.bytes).unwrap_or(0)
                },
                "licence": crate::registry::model(model.id).map(|spec| spec.licence).unwrap_or_default(),
                "commercial": match crate::registry::engine_of(model.id) {
                    Some(engine) => engine.commercial,
                    None => !crate::registry::non_commercial(model.id),
                },
                "capabilities": crate::registry::model(model.id).map(|spec| spec.capabilities).unwrap_or(&[]),
                "source": source_of(model.id),
                "reason": reason_for(model, &described),
                "engine": crate::registry::engine_of(model.id).map(|engine| engine.id),
                "tune": crate::registry::engine_of(model.id)
                    .and_then(|engine| engine.tune)
                    .map(|tune| {
                        serde_json::json!({
                            "base": tune.base,
                            "version": tune.version,
                            "licence": tune.licence,
                        })
                    }),
                "gate": gate_of(model.id),
                "quality": quality_for(model),
                "previous": has_previous(model.id),
            })
        })
        .collect();
    serde_json::json!({
        "models": rows,
        "engines": engine_rows(models),
        "ready": ready(models),
        "dictation": dictation_ready(models),
        "downloading": downloading(models),
        "manage_memory": lifecycle.manage,
        "folder": models_root().display().to_string(),
        "free_bytes": free_space(),
        "recommendation": if machine.memory_gb as i64 * 1024 - 746 >= 700 {
            "Parakeet 0.6B v3 at 0.21 of real time here, because this machine leaves room for its 746 MB."
        } else {
            "Whisper base at 0.24 of real time here, because Parakeet would leave less than 700 MB free."
        },
        "machine": {
            "cores": machine.cores,
            "memory_gb": machine.memory_gb,
            "avx2": machine.avx2,
        },
    })
    .to_string()
}

pub fn set_policy(id: &str, minutes: Option<u32>) -> Result<String, String> {
    let unit = unit_of(id).ok_or_else(|| format!("{id} is not a model this app manages"))?;
    if minutes.is_some_and(|minutes| minutes > 1_440) {
        return Err("a model cannot be kept for longer than a day".to_string());
    }
    let name = status()
        .into_iter()
        .find(|model| model.id == id)
        .map(|model| model.name)
        .unwrap_or_else(|| id.to_string());
    let mut config = crate::config::load();
    match minutes {
        Some(minutes) => {
            config.policies.insert(unit.to_string(), minutes);
        }
        None => {
            config.policies.remove(unit);
        }
    }
    crate::config::save(&config).map_err(|error| format!("the setting was not saved: {error}"))?;
    Ok(match minutes {
        Some(0) => format!("{name} stays loaded until you unload it."),
        Some(minutes) => format!("{name} is freed after {minutes} minutes without use."),
        None => format!("{name} follows the global setting again."),
    })
}

#[cfg(test)]
#[cfg(test)]
mod tests;
