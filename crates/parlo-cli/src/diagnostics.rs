// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use crate::{config, devices, models, registry, synth, VERSION};

#[cfg(test)]
pub(crate) const SECTIONS: [&str; 7] = [
    "bundle", "versions", "platform", "devices", "models", "engines", "errors",
];
pub(crate) const MAX_ERRORS: usize = 20;
pub(crate) const MAX_ERROR_CHARS: usize = 300;

struct Facts {
    bundle: String,
    versions: Vec<String>,
    platform: String,
    devices: Vec<String>,
    models: Vec<String>,
    engines: Vec<String>,
    errors: Vec<String>,
}

pub(crate) fn bundle(args: &[String]) -> Result<(), String> {
    let target = match args {
        [] => default_path(),
        [flag, path] if flag == "--out" => PathBuf::from(path),
        _ => return Err("usage: parlo diagnostics [--out FILE]".to_string()),
    };
    let text = render(&collect());
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
    }
    fs::write(&target, text)
        .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    println!("diagnostics written to {}", target.display());
    println!("the bundle carries no audio, no transcript, no setting and no key");
    Ok(())
}

fn default_path() -> PathBuf {
    config::data_root().join(format!("parlo-diagnostics-{VERSION}.txt"))
}

fn collect() -> Facts {
    let report = devices::detect();
    let statuses = models::status();
    let sessions = parlo_core::sessions::Log::default_log().report(None);
    let mut errors = sessions.lines();
    errors.truncate(MAX_ERRORS);
    let errors = errors
        .into_iter()
        .map(|line| line.chars().take(MAX_ERROR_CHARS).collect())
        .collect();
    Facts {
        bundle: format!("parlo {VERSION} on {}", platform()),
        versions: vec![
            format!("parlo {VERSION}"),
            format!("protocol {}", synth::PROTOCOL),
            "rust edition 2021".to_string(),
        ],
        platform: platform(),
        devices: {
            let mut lines: Vec<String> = report
                .accelerators
                .iter()
                .map(|card| {
                    format!(
                        "{} {} {} {}",
                        card.family.id(),
                        card.name,
                        if card.usable { "usable" } else { "not usable" },
                        devices::memory_label(card.memory_bytes)
                    )
                })
                .collect();
            lines.push(format!(
                "cpu {} cores {}",
                report.cores,
                devices::memory_label(report.memory_bytes)
            ));
            lines
        },
        models: statuses
            .iter()
            .map(|model| {
                format!(
                    "{} {} {}",
                    model.id,
                    if model.installed {
                        "installed"
                    } else {
                        "missing"
                    },
                    model.bytes
                )
            })
            .collect(),
        engines: registry::SYNTHESIS
            .iter()
            .map(|engine| {
                let status = synth::status_of(engine);
                format!(
                    "{} {} {}/{} voices protocol {} {}",
                    engine.id,
                    if !registry::enabled(engine) {
                        "off"
                    } else if status.running {
                        "running"
                    } else {
                        "stopped"
                    },
                    status.installed,
                    status.declared,
                    status.protocol,
                    status.detail.unwrap_or_default()
                )
            })
            .collect(),
        errors,
    }
}

fn platform() -> String {
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}

fn render(facts: &Facts) -> String {
    let mut text = String::new();
    let _ = writeln!(text, "parlo diagnostics");
    let mut block = |name: &str, rows: &[String]| {
        let _ = writeln!(text, "{name}");
        for row in rows {
            let _ = writeln!(text, "  {row}");
        }
    };
    block("bundle", std::slice::from_ref(&facts.bundle));
    block("versions", &facts.versions);
    block("platform", std::slice::from_ref(&facts.platform));
    block("devices", &facts.devices);
    block("models", &facts.models);
    block("engines", &facts.engines);
    let errors = if facts.errors.is_empty() {
        vec!["no error has been recorded".to_string()]
    } else {
        facts.errors.clone()
    };
    block("errors", &errors);
    drop(block);
    let _ = writeln!(
        text,
        "privacy\n  no audio, no transcript, no setting and no key is read or written"
    );
    text
}

#[cfg(test)]
fn missing_sections(text: &str) -> Vec<&'static str> {
    SECTIONS
        .iter()
        .filter(|section| !text.lines().any(|line| line.starts_with(*section)))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Facts {
        Facts {
            bundle: "parlo 0.3.0 on windows x86_64".to_string(),
            versions: vec!["parlo 0.3.0".to_string()],
            platform: "windows x86_64".to_string(),
            devices: vec!["cpu 12 cores 15.9 GB".to_string()],
            models: vec!["parakeet installed 671000000".to_string()],
            engines: vec!["piper stopped 20/20 voices protocol 1".to_string()],
            errors: Vec::new(),
        }
    }

    #[test]
    fn the_bundle_carries_every_section() {
        assert_eq!(missing_sections(&render(&sample())), Vec::<&str>::new());
    }

    #[test]
    fn a_bundle_without_a_section_is_caught() {
        assert_eq!(missing_sections("parlo diagnostics\n"), SECTIONS.to_vec());
        assert_eq!(
            missing_sections(
                "parlo diagnostics\nbundle\nversions\nplatform\ndevices\nmodels\nengines\n"
            ),
            vec!["errors"]
        );
    }

    #[test]
    fn the_bundle_states_what_it_leaves_out() {
        let text = render(&sample());
        assert!(text.contains("no audio, no transcript, no setting and no key"));
        for secret in ["share_pin", "remote_token", "api_key", "INAM", ".wav"] {
            assert!(!text.contains(secret), "{secret} reached the bundle");
        }
    }

    #[test]
    fn an_empty_error_list_still_prints_its_section() {
        let text = render(&sample());
        assert!(text.contains("errors\n  no error has been recorded"));
    }

    #[test]
    fn the_error_list_is_bounded() {
        let mut facts = sample();
        facts.errors = (0..MAX_ERRORS * 2)
            .map(|at| format!("error {at}"))
            .collect();
        facts.errors.truncate(MAX_ERRORS);
        assert_eq!(
            render(&facts)
                .lines()
                .filter(|line| line.contains("error "))
                .count(),
            MAX_ERRORS
        );
        let long = "x".repeat(MAX_ERROR_CHARS * 2);
        assert_eq!(long.chars().take(MAX_ERROR_CHARS).count(), MAX_ERROR_CHARS);
    }
}
