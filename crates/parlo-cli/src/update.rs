// SPDX-License-Identifier: AGPL-3.0-only
use std::cmp::Ordering;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

pub(crate) const LATEST: &str =
    "https://api.github.com/repos/PedroNascimento09/Parlo/releases/latest";
pub(crate) const RELEASES: &str =
    "https://api.github.com/repos/PedroNascimento09/Parlo/releases?per_page=30";
pub const CHANNELS: [&str; 2] = ["stable", "beta"];

pub struct Latest {
    pub version: String,
    pub notes: String,
    pub notes_url: String,
    pub archive_url: Option<String>,
    pub checksum_url: Option<String>,
}

pub fn archive_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "parlo-windows-x86_64.zip"
    } else if cfg!(target_os = "macos") {
        "parlo-macos-aarch64.tar.gz"
    } else {
        "parlo-linux-x86_64.tar.gz"
    }
}

pub fn binary_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "parlo.exe"
    } else {
        "parlo"
    }
}

pub fn app_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "parlo-app.exe"
    } else {
        "parlo-app"
    }
}

pub fn payload_names() -> Vec<&'static str> {
    let mut names = vec![binary_name(), app_name(), "parlo-engine", "parlo-engine-rs"];
    if cfg!(target_os = "windows") {
        names.push("WebView2Loader.dll");
    }
    names
}

pub fn payloads(staging: &Path, install: &Path) -> Vec<(PathBuf, PathBuf)> {
    payload_names()
        .into_iter()
        .map(|name| (staging.join(name), install.join(name)))
        .filter(|(from, _)| from.exists())
        .collect()
}

pub fn restart_args(executable: &Path) -> &'static str {
    let name = executable
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if name.starts_with("parlo-app") {
        ""
    } else {
        "app"
    }
}

#[derive(Clone)]
pub struct Progress {
    pub running: bool,
    pub phase: String,
    pub percent: u8,
    pub version: String,
}

fn slot() -> &'static Mutex<Progress> {
    static SLOT: OnceLock<Mutex<Progress>> = OnceLock::new();
    SLOT.get_or_init(|| {
        Mutex::new(Progress {
            running: false,
            phase: "idle".to_string(),
            percent: 0,
            version: String::new(),
        })
    })
}

fn report(running: bool, phase: &str, percent: u8, version: &str) {
    if let Ok(mut state) = slot().lock() {
        state.running = running;
        state.phase = phase.to_string();
        state.percent = percent;
        state.version = version.to_string();
    }
}

pub fn progress_json() -> String {
    let state = match slot().lock() {
        Ok(state) => state.clone(),
        Err(_) => Progress {
            running: false,
            phase: "idle".to_string(),
            percent: 0,
            version: String::new(),
        },
    };
    serde_json::json!({
        "running": state.running,
        "phase": state.phase,
        "percent": state.percent,
        "version": state.version,
    })
    .to_string()
}

pub fn percent_from_curl(line: &str) -> Option<u8> {
    let index = line.find('%')?;
    let digits: String = line[..index]
        .chars()
        .rev()
        .take_while(|character| character.is_ascii_digit() || *character == '.')
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    digits
        .parse::<f32>()
        .ok()
        .map(|value| value.clamp(0.0, 100.0) as u8)
}

fn download(url: &str, archive: &Path, version: &str) -> Result<(), String> {
    let mut child = Command::new("curl")
        .args([
            "--fail",
            "-L",
            "--progress-bar",
            "-o",
            &archive.display().to_string(),
            url,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot start the download: {error}"))?;
    if let Some(stderr) = child.stderr.take() {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if let Some(percent) = percent_from_curl(&line) {
                report(true, "downloading", percent.saturating_mul(3) / 4, version);
            }
        }
    }
    let status = child.wait().map_err(|error| error.to_string())?;
    if !status.success() {
        return Err("the download did not finish".to_string());
    }
    Ok(())
}

pub fn is_newer(current: &str, candidate: &str) -> bool {
    compare(current, candidate) == Ordering::Less
}

/// Whether this install still owes the person the notes of the release it is
/// running: the feed's newest release is the one on disk, it says something,
/// and this version was not already dismissed.
pub fn whats_new(running: &str, latest: &Latest, seen: &str) -> bool {
    latest.version == running && !latest.notes.trim().is_empty() && seen != running
}

struct Version<'a> {
    numbers: Vec<u32>,
    prerelease: Option<&'a str>,
}

impl<'a> Version<'a> {
    fn parse(text: &'a str) -> Self {
        let text = text.trim().trim_start_matches('v');
        let (numbers, prerelease) = match text.split_once('-') {
            Some((numbers, prerelease)) => (numbers, Some(prerelease)),
            None => (text, None),
        };
        let mut numbers: Vec<u32> = numbers
            .split(['.', '+'])
            .filter_map(|part| part.parse::<u32>().ok())
            .collect();
        while numbers.len() < 3 {
            numbers.push(0);
        }
        Self {
            numbers,
            prerelease,
        }
    }
}

fn compare(left: &str, right: &str) -> Ordering {
    let left = Version::parse(left);
    let right = Version::parse(right);
    for index in 0..left.numbers.len().max(right.numbers.len()) {
        let a = *left.numbers.get(index).unwrap_or(&0);
        let b = *right.numbers.get(index).unwrap_or(&0);
        if a != b {
            return a.cmp(&b);
        }
    }
    match (left.prerelease, right.prerelease) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => compare_prerelease(a, b),
    }
}

fn compare_prerelease(left: &str, right: &str) -> Ordering {
    let mut left = left.split('.');
    let mut right = right.split('.');
    loop {
        match (left.next(), right.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(a), Some(b)) => {
                let order = match (a.parse::<u32>(), b.parse::<u32>()) {
                    (Ok(a), Ok(b)) => a.cmp(&b),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => a.cmp(b),
                };
                if order != Ordering::Equal {
                    return order;
                }
            }
        }
    }
}

pub fn check_channel(value: &str) -> Result<String, String> {
    let wanted = value.trim().to_ascii_lowercase();
    if wanted == "preview" {
        return Ok("beta".to_string());
    }
    if CHANNELS.contains(&wanted.as_str()) {
        Ok(wanted)
    } else {
        Err(format!(
            "unknown update channel {value}, expected one of {}",
            CHANNELS.join(", ")
        ))
    }
}

pub fn feed_url(channel: &str) -> &'static str {
    if channel == "beta" || channel == "preview" {
        RELEASES
    } else {
        LATEST
    }
}

pub fn latest() -> Result<Latest, String> {
    latest_in(&crate::config::load().update_channel)
}

pub fn latest_in(channel: &str) -> Result<Latest, String> {
    let channel = check_channel(channel)?;
    let body = fetch(feed_url(&channel))?;
    let document: serde_json::Value = serde_json::from_str(&body)
        .map_err(|error| format!("cannot read the release feed: {error}"))?;
    select(&channel, &document)
}

fn select(channel: &str, document: &serde_json::Value) -> Result<Latest, String> {
    let items: Vec<&serde_json::Value> = match document {
        serde_json::Value::Array(items) => items.iter().collect(),
        single => vec![single],
    };
    let chosen = items
        .into_iter()
        .filter(|item| {
            !item
                .get("draft")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false)
        })
        .filter(|item| {
            channel == "beta"
                || !item
                    .get("prerelease")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false)
        })
        .filter(|item| {
            item.get("tag_name")
                .and_then(serde_json::Value::as_str)
                .is_some()
        })
        .max_by(|left, right| compare(tag(left), tag(right)))
        .ok_or_else(|| {
            if channel == "beta" {
                "the release feed has no release".to_string()
            } else {
                "the release feed has no stable release".to_string()
            }
        })?;
    release(chosen)
}

fn tag(item: &serde_json::Value) -> &str {
    item.get("tag_name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("0")
}

fn release(document: &serde_json::Value) -> Result<Latest, String> {
    let version = document
        .get("tag_name")
        .and_then(serde_json::Value::as_str)
        .ok_or("the release feed has no tag")?
        .trim_start_matches('v')
        .to_string();
    let notes_url = document
        .get("html_url")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    let notes = document
        .get("body")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    let asset_url = |wanted: &str| {
        document
            .get("assets")
            .and_then(serde_json::Value::as_array)
            .and_then(|assets| {
                assets.iter().find_map(|asset| {
                    (asset.get("name")?.as_str()? == wanted)
                        .then(|| {
                            asset
                                .get("browser_download_url")?
                                .as_str()
                                .map(str::to_string)
                        })
                        .flatten()
                })
            })
    };
    Ok(Latest {
        version,
        notes,
        notes_url,
        archive_url: asset_url(archive_name()),
        checksum_url: asset_url("SHA256SUMS.txt"),
    })
}

pub fn install(latest: &Latest) -> Result<PathBuf, String> {
    let url = latest
        .archive_url
        .as_deref()
        .ok_or_else(|| format!("release {} has no build for this platform", latest.version))?;
    let checksum_url = latest
        .checksum_url
        .as_deref()
        .ok_or_else(|| format!("release {} has no published checksums", latest.version))?;
    if !url.starts_with("https://") || !checksum_url.starts_with("https://") {
        return Err("the release downloads must use HTTPS".to_string());
    }
    if latest.version.is_empty()
        || !latest.version.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
    {
        return Err("the release version is invalid".to_string());
    }
    let sums = fetch(checksum_url)?;
    let expected = checksum_for(&sums, archive_name())?;
    report(true, "downloading", 0, &latest.version);
    let directory = std::env::temp_dir().join(format!("parlo-{}", latest.version));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let archive = directory.join(archive_name());

    download(url, &archive, &latest.version)?;
    report(true, "checking", 76, &latest.version);
    verify_archive(&archive, &expected)?;

    if cfg!(target_os = "windows") {
        report(true, "unpacking", 78, &latest.version);
        run(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                &format!(
                    "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                    archive.display().to_string().replace('\'', "''"),
                    directory.display().to_string().replace('\'', "''")
                ),
            ],
        )?;
    } else {
        report(true, "unpacking", 78, &latest.version);
        run(
            "tar",
            &[
                "-xzf",
                &archive.display().to_string(),
                "-C",
                &directory.display().to_string(),
            ],
        )?;
    }

    report(true, "checking", 92, &latest.version);
    let binary = directory.join(binary_name());
    if !binary.is_file() {
        return Err(format!("the archive did not contain {}", binary_name()));
    }
    report(true, "ready", 100, &latest.version);
    Ok(directory)
}

fn checksum_for(sums: &str, name: &str) -> Result<String, String> {
    let mut found = None;
    for line in sums.lines() {
        let mut parts = line.split_whitespace();
        let (Some(hash), Some(file)) = (parts.next(), parts.next()) else {
            continue;
        };
        if file.trim_start_matches('*') != name || parts.next().is_some() {
            continue;
        }
        if found.is_some() || hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(format!("the published checksum for {name} is invalid"));
        }
        found = Some(hash.to_ascii_lowercase());
    }
    found.ok_or_else(|| format!("the release has no checksum for {name}"))
}

fn verify_archive(path: &Path, expected: &str) -> Result<(), String> {
    let output = if cfg!(windows) {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-FileHash -LiteralPath $env:PARLO_UPDATE_ARCHIVE -Algorithm SHA256).Hash",
            ])
            .env("PARLO_UPDATE_ARCHIVE", path)
            .output()
    } else if cfg!(target_os = "macos") {
        Command::new("shasum")
            .args(["-a", "256"])
            .arg(path)
            .output()
    } else {
        Command::new("sha256sum").arg(path).output()
    }
    .map_err(|error| format!("cannot verify the downloaded update: {error}"))?;
    if !output.status.success() {
        return Err("cannot calculate the downloaded update's SHA-256".to_string());
    }
    let actual = String::from_utf8_lossy(&output.stdout);
    if !actual
        .split_whitespace()
        .next()
        .is_some_and(|hash| hash.eq_ignore_ascii_case(expected))
    {
        return Err("the downloaded update does not match the published checksum".to_string());
    }
    Ok(())
}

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

fn fetch(url: &str) -> Result<String, String> {
    let output = if cfg!(target_os = "windows") {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Invoke-WebRequest -UseBasicParsing -Uri $env:PARLO_RELEASE_URL).Content",
            ])
            .env("PARLO_RELEASE_URL", url)
            .output()
    } else {
        Command::new("curl").args(["-fsSL", url]).output()
    }
    .map_err(|error| format!("cannot reach the release feed: {error}"))?;

    if !output.status.success() {
        return Err(format!(
            "cannot read the release feed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn run(program: &str, args: &[&str]) -> Result<(), String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("cannot run {program}: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fourth_number_is_read_and_compared() {
        assert!(is_newer("0.2.1", "0.2.1.1"));
        assert!(!is_newer("0.2.1+1", "0.2.1.1"));
        assert!(!is_newer("0.2.1+1", "0.2.1"));
        assert!(is_newer("0.2.1.1", "0.2.2"));
    }

    #[test]
    fn a_curl_progress_line_gives_a_percentage() {
        assert_eq!(percent_from_curl("####                    45.3%"), Some(45));
        assert_eq!(percent_from_curl("100.0%"), Some(100));
        assert_eq!(percent_from_curl("no meter here"), None);
    }

    fn staging_with_every_payload(tag: &str) -> PathBuf {
        let staging =
            std::env::temp_dir().join(format!("parlo-stage-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&staging);
        fs::create_dir_all(&staging).unwrap();
        for name in payload_names() {
            if name.ends_with(".dll") || name == binary_name() || name == app_name() {
                fs::write(staging.join(name), b"new").unwrap();
            } else {
                fs::create_dir_all(staging.join(name)).unwrap();
                fs::write(staging.join(name).join("engine"), b"new").unwrap();
            }
        }
        staging
    }

    #[test]
    fn the_replacement_waits_then_moves_every_program_and_restarts() {
        let staging = staging_with_every_payload("windows");
        let install = Path::new("C:/apps/parlo");
        let script = replacement_script(4242, &staging, install, &install.join(app_name()));
        assert!(script.contains("PID eq 4242"));
        for name in payload_names() {
            assert!(
                script.contains(&format!(
                    "move /y \"{}\" \"{}\"",
                    staging.join(name).display(),
                    install.join(name).display()
                )),
                "{name} is not replaced"
            );
        }
        assert!(script.contains(&format!(
            "start \"\" \"{}\"\r\n",
            install.join(app_name()).display()
        )));
        fs::remove_dir_all(&staging).unwrap();
    }

    #[test]
    fn the_unix_replacement_moves_every_program_and_starts_it_again() {
        let staging = staging_with_every_payload("unix");
        let install = Path::new("/opt/parlo");
        let script = unix_replacement_script(77, &staging, install, &install.join(binary_name()));
        assert!(script.starts_with("#!/bin/sh"));
        assert!(script.contains("kill -0 77"));
        for name in payload_names() {
            assert!(
                script.contains(&format!("mv -f '{}'", staging.join(name).display())),
                "{name} is not replaced"
            );
        }
        assert!(script.contains("nohup"));
        fs::remove_dir_all(&staging).unwrap();
    }

    #[test]
    fn only_what_the_archive_carries_is_replaced() {
        let staging = std::env::temp_dir().join(format!("parlo-empty-{}", std::process::id()));
        let _ = fs::remove_dir_all(&staging);
        fs::create_dir_all(&staging).unwrap();
        assert!(payloads(&staging, Path::new("/opt/parlo")).is_empty());
        fs::remove_dir_all(&staging).unwrap();
    }

    #[test]
    fn the_restart_uses_the_program_that_was_running() {
        assert_eq!(restart_args(Path::new("/opt/parlo/parlo")), "app");
        assert_eq!(restart_args(Path::new("/opt/parlo/parlo-app")), "");
        assert_eq!(restart_args(Path::new("C:/apps/parlo.exe")), "app");
        assert_eq!(restart_args(Path::new("C:/apps/parlo-app.exe")), "");
    }

    #[test]
    fn newer_versions_are_detected() {
        assert!(is_newer("0.1.1", "0.1.2"));
        assert!(is_newer("0.1.11", "0.2.0"));
        assert!(is_newer("v0.1.1", "v0.2.0"));
        assert!(!is_newer("0.2.0", "0.1.9"));
        assert!(!is_newer("0.1.1", "0.1.1"));
    }

    #[test]
    fn short_versions_fill_missing_parts() {
        assert!(is_newer("0.2", "0.2.1"));
        assert!(!is_newer("0.2.1", "0.2"));
    }

    #[test]
    fn the_archive_matches_the_platform() {
        let name = archive_name();
        assert!(name.starts_with("parlo-"));
        if cfg!(target_os = "windows") {
            assert!(name.ends_with(".zip"));
        } else {
            assert!(name.ends_with(".tar.gz"));
        }
    }

    fn release(tag: &str, prerelease: bool) -> serde_json::Value {
        serde_json::json!({
            "tag_name": format!("v{tag}"),
            "html_url": format!("https://api.github.com/releases/{tag}"),
            "prerelease": prerelease,
            "draft": false,
            "assets": [{
                "name": archive_name(),
                "browser_download_url": format!("https://api.github.com/{tag}")
            }]
        })
    }

    #[test]
    fn a_beta_build_updates_to_the_newer_beta() {
        let feed = serde_json::json!([
            release("0.5.0-preview.1", true),
            release("0.5.0-preview.0", true),
            release("0.4.9", false)
        ]);
        let chosen = select("beta", &feed).unwrap();
        assert_eq!(chosen.version, "0.5.0-preview.1");
        assert!(is_newer("0.5.0-preview.0", &chosen.version));
        assert_eq!(
            chosen.archive_url.as_deref(),
            Some("https://api.github.com/0.5.0-preview.1")
        );
    }

    #[test]
    fn a_beta_build_updates_to_a_newer_stable() {
        let feed = serde_json::json!([
            release("0.4.0", false),
            release("0.3.9", false),
            release("0.3.9-preview.2", true)
        ]);
        let chosen = select("beta", &feed).unwrap();
        assert_eq!(chosen.version, "0.4.0");
        assert!(is_newer("0.4.0-preview.9", &chosen.version));
    }

    #[test]
    fn a_stable_build_never_jumps_to_a_preview() {
        let feed = serde_json::json!([release("0.9.0-preview.1", true), release("0.4.0", false)]);
        let chosen = select("stable", &feed).unwrap();
        assert_eq!(chosen.version, "0.4.0");
        assert!(!is_newer("0.4.0", &chosen.version));
    }

    #[test]
    fn a_draft_is_never_offered() {
        let mut draft = release("0.6.0", false);
        draft["draft"] = serde_json::Value::Bool(true);
        let feed = serde_json::json!([draft, release("0.4.0", false)]);
        assert_eq!(select("stable", &feed).unwrap().version, "0.4.0");
    }

    #[test]
    fn stable_and_beta_read_different_feeds() {
        assert_eq!(feed_url("stable"), LATEST);
        assert_eq!(feed_url("beta"), RELEASES);
        assert_eq!(feed_url("preview"), RELEASES);
        assert!(RELEASES.starts_with(LATEST.trim_end_matches("/latest")));
        assert!(RELEASES.contains("releases?"));
    }

    #[test]
    fn an_unknown_channel_is_refused() {
        assert!(check_channel("nightly").is_err());
        assert_eq!(check_channel(" Beta ").unwrap(), "beta");
        assert_eq!(check_channel("stable").unwrap(), "stable");
        assert_eq!(check_channel("preview").unwrap(), "beta");
        assert_eq!(CHANNELS, ["stable", "beta"]);
    }

    #[test]
    fn a_prerelease_sorts_below_its_stable_release() {
        assert!(is_newer("0.3.0-preview.1", "0.3.0"));
        assert!(!is_newer("0.3.0", "0.3.0-preview.1"));
        assert!(is_newer("0.3.0-preview.1", "0.3.0-preview.2"));
        assert!(is_newer("0.3.0-preview.2", "0.3.0-preview.10"));
        assert!(!is_newer("0.3.0-preview.2", "0.3.0-preview.2"));
    }

    #[test]
    fn checksums_must_name_the_exact_archive_once() {
        let hash = "a".repeat(64);
        assert_eq!(
            checksum_for(&format!("{hash}  *{}\n", archive_name()), archive_name()).unwrap(),
            hash
        );
        assert!(checksum_for(&format!("{hash}  other.zip"), archive_name()).is_err());
        assert!(checksum_for(&format!("short  {}", archive_name()), archive_name()).is_err());
        assert!(checksum_for(
            &format!("{hash}  {}\n{hash}  {}", archive_name(), archive_name()),
            archive_name()
        )
        .is_err());
    }

    #[test]
    fn archive_verification_rejects_changed_bytes() {
        let path = std::env::temp_dir().join(format!("parlo-checksum-test-{}", std::process::id()));
        fs::write(&path, b"abc").unwrap();
        let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(verify_archive(&path, hash).is_ok());
        fs::write(&path, b"changed").unwrap();
        assert!(verify_archive(&path, hash).is_err());
        fs::remove_file(path).unwrap();
    }

    fn root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
    }

    fn manifest_version() -> String {
        let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
        manifest
            .lines()
            .find_map(|line| line.strip_prefix("version = \""))
            .and_then(|line| line.split('"').next())
            .map(str::to_string)
            .expect("the workspace manifest carries a version")
    }

    #[test]
    fn the_manifest_version_has_release_notes() {
        let version = manifest_version();
        let notes = root()
            .join("docs")
            .join("releases")
            .join(format!("v{version}.md"));
        assert!(notes.is_file(), "{} is missing", notes.display());
    }

    #[test]
    fn the_changelog_names_the_manifest_version() {
        let version = manifest_version();
        let changelog = fs::read_to_string(root().join("CHANGELOG.md")).unwrap();
        assert!(
            changelog.contains(&format!("## [{version}]")),
            "CHANGELOG.md has no section for {version}"
        );
    }

    #[test]
    fn the_archive_this_platform_downloads_is_built_by_the_workflow() {
        let workflow =
            fs::read_to_string(root().join(".github").join("workflows").join("release.yml"))
                .unwrap();
        assert!(
            workflow.contains(archive_name()),
            "the updater downloads {} but the release workflow never builds it",
            archive_name()
        );
    }

    #[test]
    fn the_notes_of_the_release_on_disk_are_owed_once() {
        let latest = Latest {
            version: "0.9.9".to_string(),
            notes: "- A shorter hotkey\n- A quieter start".to_string(),
            notes_url: String::new(),
            archive_url: None,
            checksum_url: None,
        };
        assert!(whats_new("0.9.9", &latest, ""));
        assert!(whats_new("0.9.9", &latest, "0.9.8"));
        assert!(!whats_new("0.9.9", &latest, "0.9.9"));
        assert!(
            !whats_new("0.9.8", &latest, ""),
            "a release not installed yet is not shown"
        );
        let quiet = Latest {
            version: "0.9.9".to_string(),
            notes: "   ".to_string(),
            notes_url: String::new(),
            archive_url: None,
            checksum_url: None,
        };
        assert!(!whats_new("0.9.9", &quiet, ""));
    }

    #[test]
    fn a_missing_build_is_reported() {
        let latest = Latest {
            version: "0.9.9".to_string(),
            notes: String::new(),
            notes_url: String::new(),
            archive_url: None,
            checksum_url: None,
        };
        assert!(install(&latest).is_err());
    }
}
