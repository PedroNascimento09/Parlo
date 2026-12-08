use super::*;

pub fn pick(
    engine: &SynthSpec,
    report: &Report,
    compute: &str,
    preference: Option<&str>,
) -> Device {
    let wanted: Vec<Family> = engine
        .devices
        .iter()
        .filter_map(|id| family_from_id(id))
        .filter(|family| *family != Family::Cpu)
        .collect();
    let chosen = preference
        .map(str::trim)
        .filter(|value| !value.is_empty() && !value.eq_ignore_ascii_case("auto"))
        .and_then(family_from_id);
    if let Some(family) = chosen {
        if family == Family::Cpu {
            return Device {
                family,
                reason: format!("the setting for {} keeps it on the processor", engine.id),
            };
        }
        if !wanted.contains(&family) {
            return Device {
                family: Family::Cpu,
                reason: format!(
                    "the setting for {} asks for {}, which {} does not offer, so it stays on the processor",
                    engine.id,
                    family.id(),
                    engine.id
                ),
            };
        }
        if let Some(card) = usable(report, family) {
            return Device {
                family,
                reason: format!(
                    "{} uses {}, {} because its setting asks for {}",
                    engine.id,
                    card.name,
                    memory_label(card.memory_bytes),
                    family.id()
                ),
            };
        }
        return Device {
            family: Family::Cpu,
            reason: fallback(engine, &[family], report),
        };
    }
    if wanted.is_empty() {
        return Device {
            family: Family::Cpu,
            reason: format!("{} runs on the processor", engine.id),
        };
    }
    if compute.trim().eq_ignore_ascii_case("cpu") {
        return Device {
            family: Family::Cpu,
            reason: format!("the setting keeps {} on the processor", engine.id),
        };
    }
    for family in &wanted {
        if let Some(card) = usable(report, *family) {
            return Device {
                family: *family,
                reason: format!(
                    "{} uses {}, {}",
                    engine.id,
                    card.name,
                    memory_label(card.memory_bytes)
                ),
            };
        }
    }
    Device {
        family: Family::Cpu,
        reason: fallback(engine, &wanted, report),
    }
}

pub(crate) fn usable(report: &Report, family: Family) -> Option<&Accelerator> {
    report
        .accelerators
        .iter()
        .find(|card| card.usable && card.family == family)
}

pub(crate) fn fallback(engine: &SynthSpec, wanted: &[Family], report: &Report) -> String {
    match report
        .accelerators
        .iter()
        .find(|card| wanted.contains(&card.family))
    {
        Some(card) => format!(
            "{} is present but no installed runtime reports it, so {} stays on the processor",
            card.name, engine.id
        ),
        None => format!(
            "{} asks for {} and this machine has none, so it stays on the processor",
            engine.id,
            names(wanted)
        ),
    }
}

pub(crate) fn names(families: &[Family]) -> String {
    let ids: Vec<&str> = families.iter().map(|family| family.id()).collect();
    match ids.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            format!("{} or {last}", rest.join(", "))
        }
        _ => ids.join(""),
    }
}
