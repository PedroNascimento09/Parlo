// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::*;
const MAX_UPDATE_BYTES: u64 = 512 * 1024 * 1024;

pub(crate) fn download(url: &str, archive: &Path, version: &str) -> Result<(), String> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let agent = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(None)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_body(Some(Duration::from_secs(60)))
            .build(),
    );
    let response = agent
        .get(url)
        .call()
        .map_err(|error| format!("the download did not finish: {error}"))?;
    let body = response.into_body();
    let total = body.content_length();
    let mut reader = body.into_with_config().limit(MAX_UPDATE_BYTES).reader();
    let mut file =
        fs::File::create(archive).map_err(|error| format!("{}: {error}", archive.display()))?;
    let mut buffer = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;
    let mut shown: u8 = 0;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| format!("the download did not finish: {error}"))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .map_err(|error| format!("{}: {error}", archive.display()))?;
        downloaded = downloaded.saturating_add(read as u64);
        if let Some(total) = total.filter(|total| *total > 0) {
            let percent = ((downloaded.min(total) * 100) / total) as u8;
            let scaled = percent.saturating_mul(3) / 4;
            if scaled > shown {
                shown = scaled;
                report(true, "downloading", scaled, version);
            }
        }
    }
    file.flush()
        .map_err(|error| format!("{}: {error}", archive.display()))?;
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
    remember_stage(&directory);
    report(false, "ready", 100, &latest.version);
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
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut file = fs::File::open(path)
        .map_err(|error| format!("cannot verify the downloaded update: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|error| {
            format!("cannot calculate the downloaded update's SHA-256: {error}")
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finalize();
    let actual: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    if !actual.eq_ignore_ascii_case(expected) {
        return Err("the downloaded update does not match the published checksum".to_string());
    }
    Ok(())
}
