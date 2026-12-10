// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use super::*;
pub(crate) fn download(url: &str, archive: &Path, version: &str) -> Result<(), String> {
    let mut child = crate::quiet::command("curl")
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
pub(crate) fn checksum_for(sums: &str, name: &str) -> Result<String, String> {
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
pub(crate) fn verify_archive(path: &Path, expected: &str) -> Result<(), String> {
    let output = if cfg!(windows) {
        crate::quiet::command("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-FileHash -LiteralPath $env:PARLO_UPDATE_ARCHIVE -Algorithm SHA256).Hash",
            ])
            .env("PARLO_UPDATE_ARCHIVE", path)
            .output()
    } else if cfg!(target_os = "macos") {
        crate::quiet::command("shasum")
            .args(["-a", "256"])
            .arg(path)
            .output()
    } else {
        crate::quiet::command("sha256sum").arg(path).output()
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
