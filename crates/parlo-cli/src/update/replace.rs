// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use super::*;

static STAGED: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

pub fn remember_stage(staging: &Path) {
    let mut slot = STAGED
        .get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    *slot = Some(staging.to_path_buf());
}

pub fn replacement_script(
    pid: u32,
    app_pid: Option<u32>,
    staging: &Path,
    install: &Path,
    restart: &Path,
) -> String {
    let mut script = String::from("@echo off\r\n:parlo_wait\r\n");
    script.push_str(&format!(
        "tasklist /FI \"PID eq {pid}\" 2>nul | find \"{pid}\" >nul\r\nif not errorlevel 1 (\r\n  timeout /t 1 /nobreak >nul\r\n  goto parlo_wait\r\n)\r\n"
    ));
    if let Some(app_pid) = app_pid {
        script.push_str(&format!(
            ":parlo_wait_app\r\ntasklist /FI \"PID eq {app_pid}\" 2>nul | find \"{app_pid}\" >nul\r\nif not errorlevel 1 (\r\n  timeout /t 1 /nobreak >nul\r\n  goto parlo_wait_app\r\n)\r\n"
        ));
    }
    for (from, to) in payloads(staging, install) {
        let from = from.display().to_string();
        let to = to.display().to_string();
        let backup = format!("{to}.old");
        script.push_str(&format!(
            "if exist \"{to}\" rmdir /s /q \"{backup}\" >nul 2>nul\r\nif exist \"{to}\" del /f /q \"{backup}\" >nul 2>nul\r\nif exist \"{to}\" move /y \"{to}\" \"{backup}\" >nul 2>nul\r\nmove /y \"{from}\" \"{to}\" >nul\r\n"
        ));
    }
    let args = restart_args(restart);
    if args.is_empty() {
        script.push_str(&format!("start \"\" \"{}\"\r\n", restart.display()));
    } else {
        script.push_str(&format!("start \"\" \"{}\" {args}\r\n", restart.display()));
    }
    script
}
pub fn unix_replacement_script(
    pid: u32,
    app_pid: Option<u32>,
    staging: &Path,
    install: &Path,
    restart: &Path,
) -> String {
    let mut script = String::from("#!/bin/sh\n");
    script.push_str(&format!(
        "while kill -0 {pid} 2>/dev/null; do sleep 1; done\n"
    ));
    if let Some(app_pid) = app_pid {
        script.push_str(&format!(
            "while kill -0 {app_pid} 2>/dev/null; do sleep 1; done\n"
        ));
    }
    for (from, to) in payloads(staging, install) {
        script.push_str(&format!(
            "rm -rf '{}'\nmv -f '{}' '{}'\n",
            to.display(),
            from.display(),
            to.display()
        ));
    }
    let args = restart_args(restart);
    if args.is_empty() {
        script.push_str(&format!(
            "nohup '{}' >/dev/null 2>&1 &\n",
            restart.display()
        ));
    } else {
        script.push_str(&format!(
            "nohup '{}' {args} >/dev/null 2>&1 &\n",
            restart.display()
        ));
    }
    script
}
fn install_folder() -> Result<(PathBuf, PathBuf), String> {
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let install = current
        .parent()
        .ok_or_else(|| format!("{} has no folder", current.display()))?
        .to_path_buf();
    Ok((current, install))
}

fn spawn_script(staging: &Path, restart: &Path) -> Result<PathBuf, String> {
    let install = restart
        .parent()
        .ok_or_else(|| format!("{} has no folder", restart.display()))?
        .to_path_buf();
    let extension = if cfg!(target_os = "windows") {
        "cmd"
    } else {
        "sh"
    };
    let script =
        std::env::temp_dir().join(format!("parlo-update-{}.{extension}", std::process::id()));
    let app_pid = std::env::var("PARLO_APP_PID")
        .ok()
        .and_then(|value| value.trim().parse::<u32>().ok());
    let body = if cfg!(target_os = "windows") {
        replacement_script(std::process::id(), app_pid, staging, &install, restart)
    } else {
        unix_replacement_script(std::process::id(), app_pid, staging, &install, restart)
    };
    fs::write(&script, body).map_err(|error| error.to_string())?;
    if cfg!(target_os = "windows") {
        crate::quiet::command("cmd")
            .args(["/c", "start", "", &script.display().to_string()])
            .spawn()
            .map_err(|error| format!("cannot start the replacement: {error}"))?;
    } else {
        crate::quiet::command("sh")
            .arg(&script)
            .spawn()
            .map_err(|error| format!("cannot start the replacement: {error}"))?;
    }
    Ok(script)
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    if from.is_dir() {
        fs::create_dir_all(to).map_err(|error| format!("{}: {error}", to.display()))?;
        let entries = fs::read_dir(from).map_err(|error| format!("{}: {error}", from.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| error.to_string())?;
            copy_tree(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        fs::copy(from, to).map_err(|error| format!("{}: {error}", from.display()))?;
    }
    Ok(())
}

fn remember_previous(staging: &Path, install: &Path) -> Result<(), String> {
    let backup = install.join("parlo.previous");
    if backup.exists() {
        if backup.is_dir() {
            fs::remove_dir_all(&backup)
                .map_err(|error| format!("{}: {error}", backup.display()))?;
        } else {
            fs::remove_file(&backup).map_err(|error| format!("{}: {error}", backup.display()))?;
        }
    }
    fs::create_dir_all(&backup).map_err(|error| format!("{}: {error}", backup.display()))?;
    for (_, to) in payloads(staging, install) {
        if to.is_dir() {
            let name = to
                .file_name()
                .ok_or_else(|| format!("{} has no name", to.display()))?;
            copy_tree(&to, &backup.join(name))?;
        } else if to.is_file() {
            let name = to
                .file_name()
                .ok_or_else(|| format!("{} has no name", to.display()))?;
            fs::copy(&to, backup.join(name))
                .map_err(|error| format!("{}: {error}", to.display()))?;
        }
    }
    Ok(())
}

pub fn schedule_replacement(staging: &Path) -> Result<PathBuf, String> {
    let (current, install) = install_folder()?;
    if let Err(error) = remember_previous(staging, &install) {
        eprintln!("update: could not keep the previous version: {error}");
    }
    spawn_script(staging, &current)
}

pub fn rollback() -> Result<(), String> {
    let (current, install) = install_folder()?;
    let backup = install.join("parlo.previous");
    if !backup.is_dir()
        || !payloads(&backup, &install)
            .iter()
            .any(|(from, _)| from.exists())
    {
        return Err("there is no previous version to restore".to_string());
    }
    spawn_script(&backup, &current)?;
    Ok(())
}

pub fn restart() -> Result<(), String> {
    let staging = STAGED
        .get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
        .ok_or_else(|| "no update has been prepared yet".to_string())?;
    schedule_replacement(&staging)?;
    Ok(())
}
