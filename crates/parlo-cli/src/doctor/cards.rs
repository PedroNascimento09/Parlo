use super::*;

pub(crate) fn device_lines(report: &devices::Report) -> Vec<String> {
    let mut lines = Vec::new();
    for card in &report.accelerators {
        let state = if card.usable {
            devices::memory_label(card.memory_bytes)
        } else {
            "not usable by any installed runtime".to_string()
        };
        lines.push(format!("{:<7} {} · {state}", card.family.id(), card.name));
    }
    lines.push(format!(
        "{:<7} {} cores · {} memory",
        devices::Family::Cpu.id(),
        report.cores,
        devices::memory_label(report.memory_bytes)
    ));
    lines
}

pub(crate) fn synthesis_device_lines(
    report: &devices::Report,
    settings: &parlo_core::settings::Config,
) -> Vec<String> {
    let mut lines = Vec::new();
    for engine in registry::SYNTHESIS {
        let preference = settings.engine_devices.get(engine.id).map(String::as_str);
        let device = devices::pick(engine, report, &settings.compute, preference);
        let weights: u64 = registry::MODELS
            .iter()
            .filter(|model| engine.voices.contains(&model.id))
            .map(|model| model.bytes)
            .sum();
        lines.push(format!("{:<8} {}", engine.id, device.reason));
        lines.push(format!(
            "         {} of voice models against {} available",
            devices::memory_label(weights),
            devices::memory_label(report.available(device.family))
        ));
    }
    lines.push(format!(
        "pool     releases an engine idle for {} minutes and keeps residents inside the device budget",
        crate::synth::IDLE.as_secs() / 60
    ));
    lines
}

pub(crate) fn licence_checks() -> Vec<(bool, String)> {
    licence_checks_for(crate::registry::SYNTHESIS, crate::registry::MODELS)
}

pub(crate) fn licence_checks_for(
    engines: &[crate::registry::SynthSpec],
    models: &[crate::registry::ModelSpec],
) -> Vec<(bool, String)> {
    engines
        .iter()
        .map(|engine| {
            if engine.licence.trim().is_empty() {
                return (
                    false,
                    format!(
                        "{} names no runtime licence, so it cannot be offered",
                        engine.id
                    ),
                );
            }
            let mut unknown = Vec::new();
            let mut unlicensed = Vec::new();
            for voice in engine.voices {
                match models.iter().find(|spec| spec.id == *voice) {
                    Some(spec) if spec.licence.trim().is_empty() => unlicensed.push(*voice),
                    Some(_) => {}
                    None => unknown.push(*voice),
                }
            }
            if !unknown.is_empty() {
                return (
                    false,
                    format!(
                        "{} declares voices the catalogue does not name: {}",
                        engine.id,
                        unknown.join(", ")
                    ),
                );
            }
            if !unlicensed.is_empty() {
                return (
                    false,
                    format!(
                        "{} voices name no licence: {}",
                        engine.id,
                        unlicensed.join(", ")
                    ),
                );
            }
            if !engine.commercial && engine.default {
                return (
                    false,
                    format!(
                        "{} is the default and its licence forbids commercial use; choose another default",
                        engine.id
                    ),
                );
            }
            (
                true,
                format!(
                    "{} {} · {}",
                    engine.id,
                    engine.licence,
                    if engine.commercial {
                        "commercial use ok"
                    } else {
                        "non commercial, never the default"
                    }
                ),
            )
        })
        .collect()
}
