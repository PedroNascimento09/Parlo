// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

use std::fs;
use std::path::{Path, PathBuf};

pub fn path(root: &Path) -> PathBuf {
    root.join("voice-presets.json")
}

pub fn load(root: &Path) -> Result<Vec<Preset>, String> {
    let file = path(root);
    if !file.is_file() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(&file)
        .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
    let mut presets: Vec<Preset> = serde_json::from_str(&text).map_err(|_| {
        format!(
            "{} is not a readable preset file; move it away and design again",
            file.display()
        )
    })?;
    for preset in &mut presets {
        if preset.instruction.trim().is_empty() {
            preset.instruction = preset.words.instruction(&preset.language);
        }
    }
    presets.sort_by_key(|preset| preset.name.to_lowercase());
    Ok(presets)
}

pub fn keep(root: &Path, preset: &Preset) -> Result<(), String> {
    let mut presets = load(root)?;
    if presets
        .iter()
        .any(|item| item.name.to_lowercase() == preset.name.to_lowercase())
    {
        return Err(format!(
            "\"{}\" is already a preset; remove it first or pick another name",
            preset.name
        ));
    }
    presets.push(preset.clone());
    write(root, &presets)
}

pub fn remove(root: &Path, name: &str) -> Result<(), String> {
    let name = name.trim();
    let mut presets = load(root)?;
    let before = presets.len();
    presets.retain(|item| item.name.to_lowercase() != name.to_lowercase());
    if presets.len() == before {
        return Err(format!("there is no preset called \"{name}\""));
    }
    write(root, &presets)
}

pub(crate) fn write(root: &Path, presets: &[Preset]) -> Result<(), String> {
    fs::create_dir_all(root)
        .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
    let file = path(root);
    let temporary = file.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(presets)
        .map_err(|error| format!("cannot write the presets: {error}"))?;
    fs::write(&temporary, text)
        .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
    fs::rename(&temporary, &file)
        .map_err(|error| format!("cannot keep {}: {error}", file.display()))
}
