// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;
pub fn replacement_script(pid: u32, staging: &Path, install: &Path, restart: &Path) -> String {
    let mut script = String::from("@echo off\r\n:parlo_wait\r\n");
    script.push_str(&format!(
        "tasklist /FI \"PID eq {pid}\" 2>nul | find \"{pid}\" >nul\r\nif not errorlevel 1 (\r\n  timeout /t 1 /nobreak >nul\r\n  goto parlo_wait\r\n)\r\n"
    ));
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
pub fn unix_replacement_script(pid: u32, staging: &Path, install: &Path, restart: &Path) -> String {
    let mut script = String::from("#!/bin/sh\n");
    script.push_str(&format!(
        "while kill -0 {pid} 2>/dev/null; do sleep 1; done\n"
    ));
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
pub fn schedule_replacement(staging: &Path) -> Result<PathBuf, String> {
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let install = current
        .parent()
        .ok_or_else(|| format!("{} has no folder", current.display()))?
        .to_path_buf();
    let extension = if cfg!(target_os = "windows") {
        "cmd"
    } else {
        "sh"
    };
    let script =
        std::env::temp_dir().join(format!("parlo-update-{}.{extension}", std::process::id()));
    let body = if cfg!(target_os = "windows") {
        replacement_script(std::process::id(), staging, &install, &current)
    } else {
        unix_replacement_script(std::process::id(), staging, &install, &current)
    };
    fs::write(&script, body).map_err(|error| error.to_string())?;
    if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/c", "start", "", &script.display().to_string()])
            .spawn()
            .map_err(|error| format!("cannot start the replacement: {error}"))?;
    } else {
        Command::new("sh")
            .arg(&script)
            .spawn()
            .map_err(|error| format!("cannot start the replacement: {error}"))?;
    }
    Ok(script)
}
pub fn restart() -> Result<(), String> {
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    Command::new(&current)
        .arg("app")
        .spawn()
        .map_err(|error| format!("Parlo could not start again: {error}"))?;
    Ok(())
}
