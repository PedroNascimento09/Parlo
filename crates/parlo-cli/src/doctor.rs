// SPDX-License-Identifier: AGPL-3.0-only
use std::env;

use parlo_core::{AudioFormat, LatencyBudget};

use crate::{config, devices, engines, models, registry, sidecar, ENGINE_LATENCY_MS, VERSION};

pub(crate) fn doctor() -> Result<(), String> {
    let input = AudioFormat::mono(48_000).map_err(|e| e.to_string())?;
    let output = AudioFormat::mono(16_000).map_err(|e| e.to_string())?;
    let budget = LatencyBudget::new(20, ENGINE_LATENCY_MS, 5);

    println!("parlo {VERSION} doctor");
    println!();
    println!(
        "platform          {} {}",
        env::consts::OS,
        env::consts::ARCH
    );
    println!(
        "capture format    {} Hz mono, 20 ms frames",
        input.sample_rate()
    );
    println!("engine format     {} Hz mono", output.sample_rate());
    println!("engines           cascade (default), echo, sidecar (protocol reference only)");
    println!();
    println!("latency budget");
    println!("  capture         {:>5} ms", budget.capture_ms);
    println!("  engine          {:>5} ms", budget.engine_ms);
    println!("  output          {:>5} ms", budget.output_ms);
    println!(
        "  total           {:>5} ms (target {} ms)",
        budget.total_ms(),
        LatencyBudget::TARGET_MS
    );
    println!();
    if budget.is_within_target() {
        println!("status            within target");
    } else if budget.is_within_ceiling() {
        println!("status            above target, within ceiling");
    } else {
        println!("status            above the usable ceiling");
    }
    println!("privacy           local only, no network calls, no telemetry");
    println!("engine binary     {}", engine_binary());
    println!("models            {}", models_summary());
    println!("config            {}", config_summary());
    println!("start at login    {}", crate::autostart_cmd::summary());
    println!("data              {}", config::data_root().display());
    if let Ok(exe) = std::env::current_exe() {
        if parlo_core::settings::portable_root(&exe).is_some() {
            println!("portable          yes, everything stays beside this executable");
        }
    }
    println!("ffmpeg            {}", ffmpeg_version());
    println!();
    println!("sessions");
    for line in parlo_core::sessions::Log::default_log()
        .report(Some(parlo_core::sessions::current()))
        .lines()
    {
        println!("  {line}");
    }

    let cores = engines::detect_cores();
    let profile = engines::profile_for_cores(cores);
    println!(
        "profile           {} ({} cores), voice level {}",
        profile.label(),
        cores,
        engines::fidelity_for(profile)
    );
    println!();
    let report = devices::detect();
    println!("devices");
    for line in device_lines(&report) {
        println!("  {line}");
    }
    println!();
    println!("inference");
    let stored = config::load();
    let choice = crate::inference::choose(
        &stored.stt,
        &report,
        Some(&stored.inference),
        crate::inference::built(),
    );
    println!("  {} ({})", choice.backend, choice.reason);
    println!(
        "  speech gate: {} (the engine falls back to the volume gate and says why when the model is missing)",
        stored.vad
    );
    println!();
    println!("synthesis devices");
    for line in synthesis_device_lines(&report, &config::load()) {
        println!("  {line}");
    }
    println!();
    println!("licences");
    let licences = licence_checks();
    let mut failed = licences.iter().filter(|(ok, _)| !ok).count();
    for (ok, line) in &licences {
        println!("  {:<4} {line}", if *ok { "ok" } else { "fail" });
    }
    println!();
    println!("first session");
    let checks = first_session_checks();
    for (ok, line) in &checks {
        if !ok {
            failed += 1;
        }
        println!("  {:<4} {line}", if *ok { "ok" } else { "fail" });
    }
    println!();
    if failed > 0 {
        println!("status            not ready: {failed} checks need attention");
        if let Some(advice) = next_step(failed, &missing_for_first_session()) {
            println!("next              {advice}");
        }
        parlo_core::sessions::finish_current();
        std::process::exit(1);
    }
    println!("status            ready for a first session");
    Ok(())
}

mod cards;
pub(crate) use cards::*;
mod session;
pub(crate) use session::*;
mod summary;
pub(crate) use summary::*;

#[cfg(test)]
mod device_tests {
    use super::*;

    #[test]
    fn a_setting_for_one_engine_changes_the_line_the_doctor_prints() {
        let report = devices::Report {
            accelerators: Vec::new(),
            cores: 12,
            memory_bytes: 16 * 1024 * 1024 * 1024,
        };
        let mut settings = parlo_core::settings::Config::default();
        settings
            .engine_devices
            .insert("piper".to_string(), "cuda".to_string());
        let lines = synthesis_device_lines(&report, &settings);
        assert!(lines[0].contains("does not offer"), "{}", lines[0]);
    }

    #[test]
    fn the_doctor_names_the_device_the_reason_and_the_budget() {
        let report = devices::Report {
            accelerators: Vec::new(),
            cores: 12,
            memory_bytes: 16 * 1024 * 1024 * 1024,
        };
        let lines = synthesis_device_lines(&report, &parlo_core::settings::Config::default());
        assert!(!lines.is_empty());
        assert!(lines[0].contains("piper"), "{}", lines[0]);
        assert!(lines[0].contains("processor"), "{}", lines[0]);
        assert!(lines[1].contains("of voice models"), "{}", lines[1]);
        assert!(lines[1].contains("16.0 GB"), "{}", lines[1]);
        let devices = device_lines(&report);
        assert_eq!(devices.len(), 1);
        assert!(devices[0].contains("12 cores"), "{}", devices[0]);
    }

    #[test]
    fn a_card_the_runtime_cannot_use_is_shown_as_such() {
        let report = devices::Report {
            accelerators: vec![devices::Accelerator {
                family: devices::Family::Rocm,
                name: "AMD Radeon RX 6600".to_string(),
                memory_bytes: 0,
                usable: false,
            }],
            cores: 8,
            memory_bytes: 8 * 1024 * 1024 * 1024,
        };
        let lines = device_lines(&report);
        assert!(lines[0].contains("rocm"), "{}", lines[0]);
        assert!(
            lines[0].contains("not usable by any installed runtime"),
            "{}",
            lines[0]
        );
    }
}

#[cfg(test)]
mod licence_tests {
    use super::*;
    use crate::registry::{ModelSpec, RefWindow, SynthSpec};

    const ENGINE: SynthSpec = SynthSpec {
        id: "piper",
        name: "Piper",
        licence: "GPL-3.0-or-later runtime, MIT voices",
        terms: "",
        commercial: true,
        devices: &["cpu"],
        sidecar: "engines/tts-piper",
        protocol: 1,
        voices: &["voice-pt"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: crate::registry::Speed::Native,
        tune: None,
        default: true,
    };

    const VOICE: ModelSpec = ModelSpec {
        id: "voice-pt",
        name: "Portuguese voice",
        kind: "voice",
        feature: "Read aloud",
        unit: Some("voice"),
        licence: "MIT",
        languages: &["pt"],
        devices: &["cpu"],
        bytes: 63_000_000,
        capabilities: &["speak"],
        source: crate::registry::Source::Voice("pt_PT-tugão-medium.onnx"),
        default: false,
        gender: None,
        accent: None,
    };

    #[test]
    fn a_commercial_engine_with_licensed_voices_passes() {
        let checks = licence_checks_for(&[ENGINE], &[VOICE]);
        assert_eq!(checks.len(), 1);
        assert!(checks[0].0, "{}", checks[0].1);
        assert!(checks[0].1.contains("commercial use ok"), "{}", checks[0].1);
    }

    #[test]
    fn an_engine_without_a_runtime_licence_is_refused() {
        let broken = SynthSpec {
            licence: "  ",
            ..ENGINE
        };
        let checks = licence_checks_for(&[broken], &[VOICE]);
        assert!(!checks[0].0);
        assert!(checks[0].1.contains("piper"), "{}", checks[0].1);
        assert!(
            checks[0].1.contains("no runtime licence"),
            "{}",
            checks[0].1
        );
    }

    #[test]
    fn a_non_commercial_engine_is_never_the_default() {
        let broken = SynthSpec {
            licence: "CC BY-NC-SA 4.0",
            terms: "",
            commercial: false,
            ..ENGINE
        };
        let refused = licence_checks_for(&[broken], &[VOICE]);
        assert!(!refused[0].0);
        assert!(
            refused[0].1.contains("forbids commercial use"),
            "{}",
            refused[0].1
        );
        let optional = SynthSpec {
            licence: "CC BY-NC-SA 4.0",
            terms: "",
            commercial: false,
            default: false,
            ..ENGINE
        };
        let passed = licence_checks_for(&[optional], &[VOICE]);
        assert!(passed[0].0, "{}", passed[0].1);
        assert!(
            passed[0].1.contains("non commercial, never the default"),
            "{}",
            passed[0].1
        );
    }

    #[test]
    fn a_voice_without_a_licence_is_refused() {
        let broken = ModelSpec {
            licence: " ",
            ..VOICE
        };
        let checks = licence_checks_for(&[ENGINE], &[broken]);
        assert!(!checks[0].0);
        assert!(checks[0].1.contains("voice-pt"), "{}", checks[0].1);
        assert!(checks[0].1.contains("name no licence"), "{}", checks[0].1);
    }

    #[test]
    fn a_voice_the_catalogue_does_not_name_is_refused() {
        let broken = SynthSpec {
            voices: &["voice-gone"],
            ..ENGINE
        };
        let checks = licence_checks_for(&[broken], &[VOICE]);
        assert!(!checks[0].0);
        assert!(checks[0].1.contains("voice-gone"), "{}", checks[0].1);
    }

    #[test]
    fn the_shipped_registry_passes_the_gate() {
        let checks = licence_checks();
        assert_eq!(checks.len(), crate::registry::SYNTHESIS.len());
        for (ok, line) in checks {
            assert!(ok, "{line}");
        }
    }
}

#[cfg(test)]
mod next_step_tests {
    use super::*;

    #[test]
    fn a_ready_machine_gets_no_advice() {
        assert_eq!(next_step(0, &[]), None);
    }

    #[test]
    fn missing_models_point_at_the_window() {
        let advice = next_step(2, &["Whisper base".to_string()]).expect("advice");
        assert!(advice.contains("parlo app"), "{advice}");
        assert!(advice.contains("Whisper base"), "{advice}");
        assert!(advice.contains("Download models"), "{advice}");
    }

    #[test]
    fn another_failure_points_at_the_failed_lines() {
        let advice = next_step(1, &[]).expect("advice");
        assert!(advice.contains("marked fail"), "{advice}");
    }
}
