// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::*;

pub fn install(units: &[&str]) -> Result<(), String> {
    let owned: Vec<&str> = units
        .iter()
        .map(|unit| crate::registry::carrier(unit).unwrap_or(unit))
        .collect();
    let child = spawn(&owned, accepted(&owned), true)?;
    let mut slot = running()
        .lock()
        .map_err(|_| "the download state is locked".to_string())?;
    *slot = Some(child);
    Ok(())
}

/// The same download, watched: the installer prints its own progress and the
/// caller waits for it. Only the setup of a cloning engine uses this, because a
/// multi gigabyte download with no output looks like a hang.
///
/// The child is kept in the same slot the background download uses, so the stop
/// button in Parlo reaches it, and the partial file it leaves is what the next
/// attempt resumes from.
pub fn install_visible(units: &[&str], accepted: bool) -> Result<(), String> {
    let child = spawn(units, accepted, false)?;
    watch(child, "download")
}

/// A step the setup runs in the foreground -- the packages, before the weights --
/// watched the same way, so the stop button reaches whichever step is running.
pub fn run_visible(program: &std::path::Path, args: &[String]) -> Result<(), String> {
    let child = crate::quiet::command(program)
        .args(args)
        .spawn()
        .map_err(|error| format!("{} could not start: {error}", program.display()))?;
    watch(child, "install")
}

fn watch(child: Child, what: &str) -> Result<(), String> {
    let mut slot = running()
        .lock()
        .map_err(|_| "the download state is locked".to_string())?;
    if slot.is_some() {
        return Err("another download is already running".to_string());
    }
    *slot = Some(child);
    drop(slot);
    loop {
        let outcome = {
            let mut slot = running()
                .lock()
                .map_err(|_| "the download state is locked".to_string())?;
            match slot.as_mut() {
                None => Some(Err(format!("the {what} was stopped"))),
                Some(child) => match child.try_wait() {
                    Ok(Some(status)) => {
                        *slot = None;
                        Some(if status.success() {
                            Ok(())
                        } else {
                            Err(format!("the {what} stopped with {status}"))
                        })
                    }
                    Ok(None) => None,
                    Err(error) => {
                        *slot = None;
                        Some(Err(format!("the {what} could not be watched: {error}")))
                    }
                },
            }
        };
        if let Some(result) = outcome {
            return result;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

/// Whether a download, background or setup, is running right now: the page asks
/// so a stop that happened elsewhere does not leave the button on screen.
pub fn download_running() -> bool {
    running().lock().map(|slot| slot.is_some()).unwrap_or(false)
}

/// The bytes a stopped download left belong to the next attempt, so they come
/// back out of the folder that was set aside: without this every retry starts
/// from zero, which for the weights is gigabytes thrown away.
pub(super) fn carry_partials(previous: &Path, path: &Path) {
    let Ok(entries) = fs::read_dir(previous) else {
        return;
    };
    for entry in entries.flatten() {
        let source = entry.path();
        if source.is_dir() {
            carry_partials(&source, &path.join(entry.file_name()));
            continue;
        }
        if source.extension().and_then(|kind| kind.to_str()) != Some("part") {
            continue;
        }
        let target = path.join(entry.file_name());
        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::rename(&source, &target);
    }
}

fn spawn(units: &[&str], accepted: bool, quiet: bool) -> Result<Child, String> {
    accept(units, accepted)?;
    for unit in units {
        for path in paths_for(unit).unwrap_or_default() {
            if !path.exists() {
                continue;
            }
            let previous = previous_of(&path);
            if previous.is_dir() {
                let _ = fs::remove_dir_all(&previous);
            } else {
                let _ = fs::remove_file(&previous);
            }
            fs::rename(&path, &previous)
                .map_err(|error| format!("{} could not be set aside: {error}", path.display()))?;
            carry_partials(&previous, &path);
        }
    }
    let mut command = match crate::sidecar::bundled_engine() {
        Some(engine) => {
            let mut command = crate::quiet::command(&engine);
            command.arg("--download-models");
            if !units.is_empty() {
                command.arg("--only").args(units);
            }
            command
        }
        None => {
            let script = cascade_dir().join("scripts").join("setup_models.py");
            if !script.is_file() {
                return Err(format!(
                    "cannot find {}; download the models from a source checkout",
                    script.display()
                ));
            }
            let mut command = crate::quiet::command(python());
            command.arg(&script);
            let normalised: Vec<&str> = units
                .iter()
                .map(|unit| {
                    if whisper_size(unit).is_some() {
                        "whisper"
                    } else {
                        *unit
                    }
                })
                .collect();
            if units.is_empty() {
                command.args(["--stt", "parakeet"]);
            } else {
                command.arg("--only").args(&normalised);
            }
            if let Some(size) = units.iter().find_map(|unit| whisper_size(unit)) {
                command.args(["--whisper", size]);
            }
            if units
                .iter()
                .any(|unit| crate::registry::non_commercial(unit))
            {
                command.arg("--accept-non-commercial");
            }
            command
        }
    };
    crate::config::apply_huggingface(&mut command);
    command
        .env("PARLO_MODELS_DIR", models_root())
        .stdout(if quiet {
            Stdio::null()
        } else {
            Stdio::inherit()
        })
        .stderr(if quiet {
            Stdio::null()
        } else {
            Stdio::inherit()
        })
        .spawn()
        .map_err(|error| format!("cannot start the model download: {error}"))
}

pub fn install_blocking(units: &[&str]) -> Result<(), String> {
    if units.is_empty() {
        return Ok(());
    }
    let deadline = Instant::now() + Duration::from_secs(3_600);
    install(units)?;
    loop {
        let current = status();
        let done = crate::registry::MODELS
            .iter()
            .filter(|spec| spec.unit.map(|unit| units.contains(&unit)).unwrap_or(false))
            .all(|spec| {
                current
                    .iter()
                    .any(|model| model.id == spec.id && model.installed)
            });
        if done {
            return Ok(());
        }
        if Instant::now() > deadline {
            return Err("the models did not finish downloading within an hour".to_string());
        }
        if !downloading(&current) {
            return Err("the download stopped before it finished".to_string());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// The size a Whisper recogniser names, or nothing for any other unit: the
/// installer takes one `whisper` unit and a size beside it.
fn whisper_size(id: &str) -> Option<&'static str> {
    match crate::registry::model(id)?.source {
        crate::registry::Source::Whisper(size) => Some(size),
        _ => None,
    }
}

fn accepted(units: &[&str]) -> bool {
    // Every non commercial unit needs its own receipt: a model owned by an
    // engine is gated by that engine's receipt, and a model with no engine
    // of its own (NLLB-200) is gated by its own. Nothing else counts, not
    // even an environment variable.
    units.iter().all(|unit| {
        if let Some(engine) = crate::registry::engine_of(unit) {
            engine.commercial || crate::licence::accepted(engine)
        } else {
            crate::licence::accepted_model(unit)
        }
    })
}

pub(super) fn accept(units: &[&str], accepted: bool) -> Result<(), String> {
    if accepted {
        return Ok(());
    }
    let Some(unit) = units
        .iter()
        .find(|unit| crate::registry::non_commercial(unit))
    else {
        return Ok(());
    };
    if let Some(engine) = crate::registry::engine_of(unit) {
        if crate::licence::accepted(engine) {
            return Ok(());
        }
        return Err(format!(
            "the {} weights are non commercial, and their output carries the same limit.\n\n{}\n\nRead {}, then accept the licence in Parlo first and install again",
            engine.name,
            crate::licence::notice(engine).unwrap_or(""),
            crate::licence::licence_text(engine)
        ));
    }
    let Some(spec) = crate::registry::model(unit) else {
        return Ok(());
    };
    if crate::licence::accepted_model(unit) {
        return Ok(());
    }
    Err(format!(
        "the {} weights are non commercial, and their output carries the same limit.\n\nRead {}, then accept the licence in Parlo first and install again",
        spec.name, spec.licence
    ))
}

pub fn quick_order() -> [&'static str; 2] {
    ["whisper", "parakeet"]
}

fn recogniser_ready(id: &str) -> bool {
    status()
        .iter()
        .any(|model| model.id == id && model.installed)
}

fn choose_available() -> Result<(), String> {
    let models = status();
    let available = quick_order().into_iter().rev().find(|id| {
        models
            .iter()
            .any(|model| model.id == *id && model.installed)
    });
    let Some(id) = available else {
        return Ok(());
    };
    let mut config = crate::config::load();
    if config.stt == id {
        return Ok(());
    }
    config.stt = id.to_string();
    crate::config::save(&config)
        .map(|_| ())
        .map_err(|error| format!("the recogniser was not saved: {error}"))
}

fn wait_for(
    id: &str,
    progress: &mut impl FnMut(&str, f32),
    cancelled: &impl Fn() -> bool,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(3_600);
    progress(id, 0.0);
    loop {
        if cancelled() {
            return Ok(());
        }
        let current = status();
        if current
            .iter()
            .any(|model| model.id == id && model.installed)
        {
            progress(id, 1.0);
            return Ok(());
        }
        if Instant::now() > deadline {
            return Err(format!("{id} did not finish downloading within an hour"));
        }
        if !downloading(&current) {
            return Err(format!("the {id} download stopped before it finished"));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

pub fn quick_start(
    mut progress: impl FnMut(&str, f32),
    cancelled: impl Fn() -> bool,
) -> Result<(), String> {
    let mut failure = None;
    for id in quick_order() {
        if recogniser_ready(id) {
            continue;
        }
        if cancelled() {
            break;
        }
        let outcome = install(&[id]).and_then(|()| wait_for(id, &mut progress, &cancelled));
        match outcome {
            Ok(()) => {
                if cancelled() {
                    break;
                }
                choose_available()?;
            }
            Err(error) => failure = Some(error),
        }
    }
    choose_available()?;
    match failure {
        Some(error) if !dictation_ready(&status()) => Err(error),
        _ => Ok(()),
    }
}

pub fn download_units(
    units: &[&str],
    mut progress: impl FnMut(&str, f32),
    cancelled: impl Fn() -> bool,
) -> Result<(), String> {
    let chosen: Vec<&str> = units.to_vec();
    let current = status();
    let missing: Vec<&str> = current
        .iter()
        .filter(|model| {
            !model.installed
                && crate::models::unit_of(model.id).is_some_and(|unit| chosen.contains(&unit))
        })
        .map(|model| model.id)
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    install(&chosen)?;
    let deadline = Instant::now() + Duration::from_secs(3_600);
    loop {
        if cancelled() {
            let _ = cancel();
            return Ok(());
        }
        let current = status();
        let installed = missing
            .iter()
            .filter(|id| {
                current
                    .iter()
                    .any(|model| model.id == **id && model.installed)
            })
            .count();
        progress("download", installed as f32 / missing.len() as f32);
        if installed == missing.len() {
            return Ok(());
        }
        if Instant::now() > deadline {
            return Err("the download did not finish within an hour".to_string());
        }
        if !downloading(&current) {
            return Err("the download stopped before it finished".to_string());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

pub fn download_remaining(
    mut progress: impl FnMut(&str, f32),
    cancelled: impl Fn() -> bool,
) -> Result<(), String> {
    let current = status();
    let missing: Vec<&str> = remaining_units()
        .into_iter()
        .filter(|id| {
            !current
                .iter()
                .any(|model| model.id == *id && model.installed)
        })
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    install(&missing)?;
    let deadline = Instant::now() + Duration::from_secs(3_600);
    loop {
        if cancelled() {
            let _ = cancel();
            return Ok(());
        }
        let current = status();
        let installed = missing
            .iter()
            .filter(|id| {
                current
                    .iter()
                    .any(|model| model.id == **id && model.installed)
            })
            .count();
        progress("download", installed as f32 / missing.len() as f32);
        if installed == missing.len() {
            return Ok(());
        }
        if Instant::now() > deadline {
            return Err("the download did not finish within an hour".to_string());
        }
        if !downloading(&current) {
            return Err("the download stopped before it finished".to_string());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

pub fn cancel() -> Result<(), String> {
    let mut slot = running()
        .lock()
        .map_err(|_| "the download state is locked".to_string())?;
    let Some(child) = slot.as_mut() else {
        return Err("no download is running".to_string());
    };
    child
        .kill()
        .map_err(|error| format!("the download could not be stopped: {error}"))?;
    let _ = child.wait();
    *slot = None;
    Ok(())
}

pub(super) fn feature_of(id: &str) -> Option<&'static str> {
    match crate::registry::model(id)?.kind {
        "voice" => Some("voice"),
        "translation" => Some("translation"),
        _ => None,
    }
}

pub(super) fn switch_off(feature: &str) -> Result<&'static str, String> {
    let mut config = crate::config::load();
    let sentence = match feature {
        "voice" => {
            config.features.voice = false;
            " Read aloud is off in Settings until a voice is downloaded again."
        }
        _ => {
            config.features.translation = false;
            " Translation is off in Settings until a pair is downloaded again."
        }
    };
    crate::config::save(&config)
        .map_err(|error| format!("the model was removed but the switch was not saved: {error}"))?;
    Ok(sentence)
}

pub fn remove(id: &str) -> Result<String, String> {
    let paths = paths_for(id).ok_or_else(|| format!("{id} is not a model this app manages"))?;
    if downloading(&status()) {
        return Err("a download is running; wait for it to finish".to_string());
    }
    let name = status()
        .into_iter()
        .find(|model| model.id == id)
        .map(|model| model.name)
        .unwrap_or_else(|| id.to_string());
    for path in paths {
        let removed = if path.is_dir() {
            fs::remove_dir_all(&path)
        } else if path.exists() {
            fs::remove_file(&path)
        } else {
            Ok(())
        };
        if let Err(error) = removed {
            return Err(format!(
                "{} could not be removed: {error}. Close Parlo and try again.",
                path.display()
            ));
        }
    }
    let mut message = format!("{name} removed.");
    if let Some(feature) = feature_of(id) {
        message.push_str(switch_off(feature)?);
    }
    Ok(message)
}

pub(super) fn running() -> &'static Mutex<Option<Child>> {
    static RUNNING: OnceLock<Mutex<Option<Child>>> = OnceLock::new();
    RUNNING.get_or_init(|| Mutex::new(None))
}

pub fn downloading(models: &[Model]) -> bool {
    if ready(models) {
        return false;
    }
    let Ok(mut slot) = running().lock() else {
        return false;
    };
    let Some(child) = slot.as_mut() else {
        return false;
    };
    match child.try_wait() {
        Ok(Some(_)) => {
            *slot = None;
            false
        }
        Ok(None) => true,
        Err(_) => {
            *slot = None;
            false
        }
    }
}

pub(super) fn directory_bytes(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            total += directory_bytes(&entry.path());
        } else {
            total += metadata.len();
        }
    }
    total
}

pub(super) fn copy_tree(from: &Path, to: &Path) -> Result<u64, String> {
    fs::create_dir_all(to)
        .map_err(|error| format!("{} could not be created: {error}", to.display()))?;
    let entries = fs::read_dir(from)
        .map_err(|error| format!("{} could not be read: {error}", from.display()))?;
    let mut copied = 0;
    for entry in entries.flatten() {
        let source = entry.path();
        let destination = to.join(entry.file_name());
        if source.is_dir() {
            copied += copy_tree(&source, &destination)?;
        } else {
            fs::copy(&source, &destination)
                .map_err(|error| format!("{} could not be copied: {error}", source.display()))?;
            copied += fs::metadata(&destination)
                .map(|meta| meta.len())
                .unwrap_or(0);
        }
    }
    Ok(copied)
}

pub(super) fn same_tree(left: &Path, right: &Path) -> bool {
    let Ok(entries) = fs::read_dir(left) else {
        return false;
    };
    for entry in entries.flatten() {
        let source = entry.path();
        let target = right.join(entry.file_name());
        if source.is_dir() {
            if !target.is_dir() || !same_tree(&source, &target) {
                return false;
            }
        } else if !same_file(&source, &target) {
            return false;
        }
    }
    true
}

pub(super) fn same_file(left: &Path, right: &Path) -> bool {
    use std::io::Read;

    let (Ok(here), Ok(there)) = (fs::metadata(left), fs::metadata(right)) else {
        return false;
    };
    if !there.is_file() || here.len() == 0 || here.len() != there.len() {
        return false;
    }
    let (Ok(mut one), Ok(mut other)) = (fs::File::open(left), fs::File::open(right)) else {
        return false;
    };
    let mut first = [0u8; 64 * 1024];
    let mut second = [0u8; 64 * 1024];
    loop {
        let read_one = match one.read(&mut first) {
            Ok(count) => count,
            Err(_) => return false,
        };
        let read_two = match other.read(&mut second) {
            Ok(count) => count,
            Err(_) => return false,
        };
        if read_one != read_two {
            return false;
        }
        if read_one == 0 {
            return true;
        }
        if first[..read_one] != second[..read_two] {
            return false;
        }
    }
}
