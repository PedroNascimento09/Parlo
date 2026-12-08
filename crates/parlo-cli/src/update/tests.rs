// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;
use std::path::{Path, PathBuf};

use super::*;
#[test]
pub(crate) fn a_fourth_number_is_read_and_compared() {
    assert!(is_newer("0.2.1", "0.2.1.1"));
    assert!(!is_newer("0.2.1+1", "0.2.1.1"));
    assert!(!is_newer("0.2.1+1", "0.2.1"));
    assert!(is_newer("0.2.1.1", "0.2.2"));
}
#[test]
pub(crate) fn a_curl_progress_line_gives_a_percentage() {
    assert_eq!(percent_from_curl("####                    45.3%"), Some(45));
    assert_eq!(percent_from_curl("100.0%"), Some(100));
    assert_eq!(percent_from_curl("no meter here"), None);
}
pub(crate) fn staging_with_every_payload(tag: &str) -> PathBuf {
    let staging = std::env::temp_dir().join(format!("parlo-stage-{tag}-{}", std::process::id()));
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
pub(crate) fn the_replacement_waits_then_moves_every_program_and_restarts() {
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
pub(crate) fn the_unix_replacement_moves_every_program_and_starts_it_again() {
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
pub(crate) fn only_what_the_archive_carries_is_replaced() {
    let staging = std::env::temp_dir().join(format!("parlo-empty-{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).unwrap();
    assert!(payloads(&staging, Path::new("/opt/parlo")).is_empty());
    fs::remove_dir_all(&staging).unwrap();
}
#[test]
pub(crate) fn the_restart_uses_the_program_that_was_running() {
    assert_eq!(restart_args(Path::new("/opt/parlo/parlo")), "app");
    assert_eq!(restart_args(Path::new("/opt/parlo/parlo-app")), "");
    assert_eq!(restart_args(Path::new("C:/apps/parlo.exe")), "app");
    assert_eq!(restart_args(Path::new("C:/apps/parlo-app.exe")), "");
}
#[test]
pub(crate) fn newer_versions_are_detected() {
    assert!(is_newer("0.1.1", "0.1.2"));
    assert!(is_newer("0.1.11", "0.2.0"));
    assert!(is_newer("v0.1.1", "v0.2.0"));
    assert!(!is_newer("0.2.0", "0.1.9"));
    assert!(!is_newer("0.1.1", "0.1.1"));
}
#[test]
pub(crate) fn short_versions_fill_missing_parts() {
    assert!(is_newer("0.2", "0.2.1"));
    assert!(!is_newer("0.2.1", "0.2"));
}
#[test]
pub(crate) fn the_archive_matches_the_platform() {
    let name = archive_name();
    assert!(name.starts_with("parlo-"));
    if cfg!(target_os = "windows") {
        assert!(name.ends_with(".zip"));
    } else {
        assert!(name.ends_with(".tar.gz"));
    }
}
pub(crate) fn release(tag: &str, prerelease: bool) -> serde_json::Value {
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
pub(crate) fn a_beta_build_updates_to_the_newer_beta() {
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
pub(crate) fn a_beta_build_updates_to_a_newer_stable() {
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
pub(crate) fn a_stable_build_never_jumps_to_a_preview() {
    let feed = serde_json::json!([release("0.9.0-preview.1", true), release("0.4.0", false)]);
    let chosen = select("stable", &feed).unwrap();
    assert_eq!(chosen.version, "0.4.0");
    assert!(!is_newer("0.4.0", &chosen.version));
}
#[test]
pub(crate) fn a_draft_is_never_offered() {
    let mut draft = release("0.6.0", false);
    draft["draft"] = serde_json::Value::Bool(true);
    let feed = serde_json::json!([draft, release("0.4.0", false)]);
    assert_eq!(select("stable", &feed).unwrap().version, "0.4.0");
}
#[test]
pub(crate) fn stable_and_beta_read_different_feeds() {
    assert_eq!(feed_url("stable"), LATEST);
    assert_eq!(feed_url("beta"), RELEASES);
    assert_eq!(feed_url("preview"), RELEASES);
    assert!(RELEASES.starts_with(LATEST.trim_end_matches("/latest")));
    assert!(RELEASES.contains("releases?"));
}
#[test]
pub(crate) fn an_unknown_channel_is_refused() {
    assert!(check_channel("nightly").is_err());
    assert_eq!(check_channel(" Beta ").unwrap(), "beta");
    assert_eq!(check_channel("stable").unwrap(), "stable");
    assert_eq!(check_channel("preview").unwrap(), "beta");
    assert_eq!(CHANNELS, ["stable", "beta"]);
}
#[test]
pub(crate) fn a_prerelease_sorts_below_its_stable_release() {
    assert!(is_newer("0.3.0-preview.1", "0.3.0"));
    assert!(!is_newer("0.3.0", "0.3.0-preview.1"));
    assert!(is_newer("0.3.0-preview.1", "0.3.0-preview.2"));
    assert!(is_newer("0.3.0-preview.2", "0.3.0-preview.10"));
    assert!(!is_newer("0.3.0-preview.2", "0.3.0-preview.2"));
}
#[test]
pub(crate) fn checksums_must_name_the_exact_archive_once() {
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
pub(crate) fn archive_verification_rejects_changed_bytes() {
    let path = std::env::temp_dir().join(format!("parlo-checksum-test-{}", std::process::id()));
    fs::write(&path, b"abc").unwrap();
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert!(verify_archive(&path, hash).is_ok());
    fs::write(&path, b"changed").unwrap();
    assert!(verify_archive(&path, hash).is_err());
    fs::remove_file(path).unwrap();
}
pub(crate) fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}
pub(crate) fn manifest_version() -> String {
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|line| line.split('"').next())
        .map(str::to_string)
        .expect("the workspace manifest carries a version")
}
#[test]
pub(crate) fn the_manifest_version_has_release_notes() {
    let version = manifest_version();
    let notes = root()
        .join("docs")
        .join("releases")
        .join(format!("v{version}.md"));
    assert!(notes.is_file(), "{} is missing", notes.display());
}
#[test]
pub(crate) fn the_changelog_names_the_manifest_version() {
    let version = manifest_version();
    let changelog = fs::read_to_string(root().join("CHANGELOG.md")).unwrap();
    assert!(
        changelog.contains(&format!("## [{version}]")),
        "CHANGELOG.md has no section for {version}"
    );
}
#[test]
pub(crate) fn the_archive_this_platform_downloads_is_built_by_the_workflow() {
    let workflow =
        fs::read_to_string(root().join(".github").join("workflows").join("release.yml")).unwrap();
    assert!(
        workflow.contains(archive_name()),
        "the updater downloads {} but the release workflow never builds it",
        archive_name()
    );
}
#[test]
pub(crate) fn the_notes_of_the_release_on_disk_are_owed_once() {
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
pub(crate) fn a_missing_build_is_reported() {
    let latest = Latest {
        version: "0.9.9".to_string(),
        notes: String::new(),
        notes_url: String::new(),
        archive_url: None,
        checksum_url: None,
    };
    assert!(install(&latest).is_err());
}
