// SPDX-License-Identifier: AGPL-3.0-only
//! The switch that turns a gated engine on, and the receipt that remembers the
//! exact licence the user accepted, so nobody has to learn an environment
//! variable to clone in their own voice.
//!
//! Both live in the settings file the window already reads and writes. The
//! switch never turns itself on: `parlo voice setup` installs and records the
//! acceptance, and turning the engine on stays a separate, visible choice.

use std::time::{SystemTime, UNIX_EPOCH};

use parlo_core::settings::{Acceptance, Config};

use crate::registry::{self, SynthSpec};

/// The text a receipt pins. For a non commercial engine it carries the address
/// the terms it was logged under.
pub fn licence_text(engine: &SynthSpec) -> String {
    if !engine.commercial && !engine.terms.is_empty() {
        format!("{}; {}", engine.licence, engine.terms)
    } else {
        engine.licence.to_string()
    }
}

/// What the screen says before the terms are accepted. It names the user's own
/// responsibility, and where the terms are narrower than non commercial it says
/// that instead of folding every gate into one sentence.
pub fn notice(engine: &SynthSpec) -> Option<&'static str> {
    if engine.commercial {
        return None;
    }
    Some(match engine.id {
        "omnivoice" => "OmniVoice is CC-BY-NC-4.0: it may not be used for commercial purposes, and neither may the audio it generates. Accepting these terms lets you use it for your own non commercial work; it does not make commercial use allowed. You are responsible for how you use it, not the maintainer.",
        "parlo-v1" => "Parlo v1 is a fine-tune of OmniVoice, so it inherits CC-BY-NC-4.0: neither the weights nor the audio they generate may be used for commercial purposes. The checkpoint is not published; the recipe is. Accepting these terms does not make a commercial use allowed, and you are responsible for how you use it, not the maintainer.",
        "fish" => "Fish S2-Pro ships under a research licence, which is narrower than non commercial. Accepting it does not turn a commercial use into a research use, and it does not authorise professional or commercial use of the model or of the audio it generates. You are responsible for how you use it, not the maintainer.",
        _ => "These weights are non commercial: neither the model nor the audio it generates may be used for commercial purposes. Accepting the terms does not change that, and you are responsible for how you use it, not the maintainer.",
    })
}

/// The engine that will read a request: a design id reads with the design
/// engine, a known voice names its own engine, and anything else falls back to
/// the engine this build reads with.
pub fn reader(voice: Option<&str>, engine: Option<&str>) -> Option<&'static SynthSpec> {
    if let Some(spec) = engine.map(str::trim).and_then(registry::engine) {
        return Some(spec);
    }
    if let Some(voice) = voice.map(str::trim).filter(|voice| !voice.is_empty()) {
        if crate::design::by_id(voice).is_some() {
            return crate::voice::design_engine();
        }
        if let Some(spec) = crate::voice::engine_for(voice) {
            return Some(spec);
        }
    }
    crate::voice::default_engine()
}

/// The refusal a request gets when the engine that will read is non commercial
/// and its licence was never accepted on this copy of Parlo. A request may not
/// claim acceptance on its own: the only receipt that counts is the one the
/// person accepted in the app (or with `parlo voice setup <engine>
/// --accept-non-commercial`), pinned to the exact terms. It carries the same
/// fields as the download gate, so one dialog serves both.
pub fn demand(engine: &SynthSpec) -> Option<serde_json::Value> {
    if accepted(engine) {
        return None;
    }
    Some(serde_json::json!({
        "error": format!(
            "{} is non commercial; accept its licence before it reads",
            engine.name
        ),
        "licence_required": true,
        "engine": engine.id,
        "name": engine.name,
        "licence": licence_text(engine),
    }))
}

pub fn accepted_in(config: &Config, engine: &SynthSpec) -> bool {
    if engine.commercial {
        return true;
    }
    config
        .acceptances
        .get(engine.id)
        .is_some_and(|receipt| receipt.licence == licence_text(engine))
}

pub fn accepted(engine: &SynthSpec) -> bool {
    accepted_in(&crate::config::load(), engine)
}

/// A model whose terms live on the model itself, with no engine of its own,
/// keeps the same kind of receipt: the exact licence text the person read.
pub fn accepted_model(id: &str) -> bool {
    accepted_model_in(&crate::config::load(), id)
}

pub fn accepted_model_in(config: &Config, id: &str) -> bool {
    let Some(spec) = registry::model(id).filter(|_| registry::non_commercial(id)) else {
        return true;
    };
    config
        .acceptances
        .get(spec.id)
        .is_some_and(|receipt| receipt.licence == spec.licence)
}

pub fn accept_model(spec: &registry::ModelSpec) -> Result<Acceptance, String> {
    if !registry::non_commercial(spec.id) {
        return Err(format!("{} carries no terms to accept", spec.name));
    }
    let mut config = crate::config::load();
    let receipt = Acceptance {
        licence: spec.licence.to_string(),
        accepted_at: now(),
    };
    config
        .acceptances
        .insert(spec.id.to_string(), receipt.clone());
    crate::config::save(&config)
        .map_err(|error| format!("the acceptance was not saved: {error}"))?;
    Ok(receipt)
}

const REVIEW: &str =
    "Not reviewed by Parlo. Built from the licence text the project declares. Not legal advice.";

/// The fingerprint a receipt pins. It is the hash of the exact text the person
/// read, so two people can compare receipts, and a change in the terms shows.
pub fn fingerprint(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("v2:{:012x}", hash & 0x0000_ffff_ffff_ffff)
}

fn allowance(id: &str, label: &str, detail: &str, verdict: registry::Verdict) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "label": label,
        "detail": detail,
        "state": verdict.state(),
        "verdict": verdict.label(),
    })
}

fn allows(sheet: Option<&registry::Sheet>, commercial: bool) -> Vec<serde_json::Value> {
    let (model_use, audio_use, sharing, consent) = match sheet {
        Some(sheet) => (
            sheet.model_use,
            sheet.audio_use,
            sheet.sharing,
            sheet.consent,
        ),
        None if commercial => (
            registry::Verdict::Allowed,
            registry::Verdict::Allowed,
            registry::Verdict::Allowed,
            registry::Verdict::Yours,
        ),
        None => (
            registry::Verdict::NotAllowed,
            registry::Verdict::NotAllowed,
            registry::Verdict::Unverified,
            registry::Verdict::Yours,
        ),
    };
    vec![
        allowance(
            "model",
            "Commercial use of the model",
            "Paid or professional work with the model itself.",
            model_use,
        ),
        allowance(
            "audio",
            "Commercial use of the generated audio",
            "Paid or professional work with what the model makes.",
            audio_use,
        ),
        allowance(
            "sharing",
            "Sharing the model files",
            "Giving copies of the model to other people.",
            sharing,
        ),
        allowance(
            "consent",
            "Voice consent and recording",
            "The permission you need from the person whose voice or recording you use.",
            consent,
        ),
    ]
}

fn engine_document(engine: &'static SynthSpec) -> serde_json::Value {
    let sheet = registry::sheet(engine.id);
    let config = crate::config::load();
    let receipt = config.acceptances.get(engine.id);
    let text = licence_text(engine);
    let accepted = accepted_in(&config, engine);
    let notes = match sheet {
        Some(sheet) => sheet.notes.iter().map(|line| line.to_string()).collect(),
        None => vec![format!(
            "Parlo shows the licence this engine declares: {}.",
            engine.licence
        )],
    };
    let technical = match sheet {
        Some(sheet) => sheet
            .technical
            .iter()
            .map(|line| line.to_string())
            .collect(),
        None => vec![
            format!(
                "Engine id {}, sidecar {}, runs on {}.",
                engine.id,
                engine.sidecar,
                engine.devices.join(" and ")
            ),
            format!("It reads {} languages.", engine.languages().len()),
        ],
    };
    let install = match sheet {
        Some(sheet) => sheet.install.iter().map(|line| line.to_string()).collect(),
        None => vec![
            format!(
                "The runtime and the weights of {} come from its own setup, not from Parlo.",
                engine.name
            ),
            "The Models page lists what is on disk and where it lives.".to_string(),
        ],
    };
    serde_json::json!({
        "id": engine.id,
        "kind": "engine",
        "name": engine.name,
        "title": engine.name,
        "subtitle": sheet.map(|sheet| sheet.rights).unwrap_or(engine.licence),
        "code": sheet.map(|sheet| sheet.code).unwrap_or(engine.licence),
        "rights": sheet.map(|sheet| sheet.rights).unwrap_or(""),
        "review": REVIEW,
        "licence_url": sheet.map(|sheet| sheet.licence_url).unwrap_or(""),
        "model_url": sheet.map(|sheet| sheet.model_url).unwrap_or(""),
        "notice": sheet
            .map(|sheet| sheet.notice.to_string())
            .or_else(|| notice(engine).map(str::to_string))
            .unwrap_or_else(|| format!("{} declares {}.", engine.name, engine.licence)),
        "allows": allows(sheet, engine.commercial),
        "notes": notes,
        "technical": technical,
        "install": install,
        "components": sheet
            .map(|sheet| {
                sheet
                    .components
                    .iter()
                    .map(|component| serde_json::json!({
                        "name": component.name,
                        "licence": component.licence,
                        "url": component.url,
                        "note": component.note,
                    }))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default(),
        "accepted": accepted,
        "accepted_at": receipt.map(|receipt| receipt.accepted_at),
        "fingerprint": fingerprint(&text),
        "commercial": engine.commercial,
        "can_accept": !engine.commercial,
        "can_withdraw": accepted && !engine.commercial,
        "switch": switch_on_in(&config, engine.id),
        "cloning": engine.cloning(),
    })
}

fn catalogue_source(id: &str) -> String {
    crate::catalog::artifacts()
        .iter()
        .find(|row| row["unit"].as_str() == Some(id))
        .and_then(|row| row["source"].as_str())
        .filter(|url| url.starts_with("http"))
        .unwrap_or("")
        .to_string()
}

fn model_document(model: &'static registry::ModelSpec) -> serde_json::Value {
    let engine = registry::engine_of(model.id);
    let sheet =
        registry::sheet(model.id).or_else(|| engine.and_then(|spec| registry::sheet(spec.id)));
    let config = crate::config::load();
    let receipt = config
        .acceptances
        .get(model.id)
        .or_else(|| engine.and_then(|spec| config.acceptances.get(spec.id)));
    let accepted = match engine {
        Some(spec) => accepted_in(&config, spec),
        None => accepted_model_in(&config, model.id),
    };
    let gated = registry::non_commercial(model.id);
    let notes = match sheet {
        Some(sheet) => sheet.notes.iter().map(|line| line.to_string()).collect(),
        None => vec![format!("Parlo lists this model under {}.", model.licence)],
    };
    let technical = match sheet {
        Some(sheet) => sheet
            .technical
            .iter()
            .map(|line| line.to_string())
            .collect(),
        None => vec![
            format!(
                "Model id {}, {}, runs on {}.",
                model.id,
                model.kind,
                model.devices.join(" and ")
            ),
            format!("It covers {} languages.", model.languages.len()),
        ],
    };
    let install = match sheet {
        Some(sheet) => sheet.install.iter().map(|line| line.to_string()).collect(),
        None => vec![
            format!(
                "Parlo fetches the files of {} into the models folder.",
                model.name
            ),
            "The Models page shows what is on disk.".to_string(),
        ],
    };
    serde_json::json!({
        "id": model.id,
        "kind": "model",
        "name": model.name,
        "title": model.name,
        "subtitle": sheet.map(|sheet| sheet.rights).unwrap_or(model.licence),
        "code": sheet.map(|sheet| sheet.code).unwrap_or(model.licence),
        "rights": sheet.map(|sheet| sheet.rights).unwrap_or(""),
        "review": REVIEW,
        "licence_url": sheet.map(|sheet| sheet.licence_url).unwrap_or(""),
        "model_url": sheet
            .map(|sheet| sheet.model_url)
            .filter(|url| !url.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| catalogue_source(model.id)),
        "notice": sheet
            .map(|sheet| sheet.notice.to_string())
            .unwrap_or_else(|| format!("{} declares {}.", model.name, model.licence)),
        "allows": allows(sheet, !gated),
        "notes": notes,
        "technical": technical,
        "install": install,
        "components": sheet
            .map(|sheet| {
                sheet
                    .components
                    .iter()
                    .map(|component| serde_json::json!({
                        "name": component.name,
                        "licence": component.licence,
                        "url": component.url,
                        "note": component.note,
                    }))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default(),
        "accepted": accepted,
        "accepted_at": receipt.map(|receipt| receipt.accepted_at),
        "fingerprint": fingerprint(&match engine {
            Some(spec) => licence_text(spec),
            None => model.licence.to_string(),
        }),
        "commercial": !gated,
        "engine": engine.map(|spec| spec.id),
        "can_accept": gated,
        "can_withdraw": gated && accepted && engine.is_none(),
        "source": crate::models::source_of(model.id),
        "bytes": model.bytes,
        "languages": model.languages,
    })
}

/// The whole licence sheet for an engine or a model: what the terms allow, what
/// the project declares, what the install does, and the receipt this copy keeps.
pub fn document(id: &str) -> Option<serde_json::Value> {
    if let Some(engine) = registry::engine(id.trim()) {
        return Some(engine_document(engine));
    }
    registry::model(id.trim()).map(model_document)
}

pub fn switch_on_in(config: &Config, engine: &str) -> bool {
    config.switches.get(engine).copied().unwrap_or(false)
}

pub fn switch_on(engine: &str) -> bool {
    switch_on_in(&crate::config::load(), engine)
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

/// Write the receipt for the licence the user just agreed to. Nothing is
/// written for a commercial engine, which asks nothing of them.
pub fn accept(engine: &SynthSpec) -> Result<Option<Acceptance>, String> {
    if engine.commercial {
        return Ok(None);
    }
    let mut config = crate::config::load();
    let receipt = Acceptance {
        licence: licence_text(engine),
        accepted_at: now(),
    };
    config
        .acceptances
        .insert(engine.id.to_string(), receipt.clone());
    crate::config::save(&config)
        .map_err(|error| format!("the acceptance was not saved: {error}"))?;
    Ok(Some(receipt))
}

pub fn set_in(config: &mut Config, engine: &SynthSpec, on: bool) -> Result<(), String> {
    if on && !accepted_in(config, engine) {
        return Err(format!(
            "{} is non commercial, so its licence has to be accepted before it is switched on: read {} and run `parlo voice setup {} --accept-non-commercial`",
            engine.name,
            licence_text(engine),
            engine.id
        ));
    }
    config.switches.insert(engine.id.to_string(), on);
    Ok(())
}

pub fn turn(engine_id: &str, on: bool) -> Result<&'static SynthSpec, String> {
    let wanted = engine_id.trim();
    let engine = registry::engine(wanted).ok_or_else(|| {
        let names: Vec<&str> = crate::setup::engines().map(|engine| engine.id).collect();
        format!(
            "there is no {wanted} speech engine to switch; this build switches {}",
            names.join(" and ")
        )
    })?;
    let mut config = crate::config::load();
    set_in(&mut config, engine, on)?;
    crate::config::save(&config).map_err(|error| format!("the switch was not saved: {error}"))?;
    Ok(engine)
}

pub fn command(args: &[String]) -> Result<(), String> {
    let config = crate::config::load();
    match args.first().map(String::as_str) {
        None => {
            println!("the engines that clone, and their switch. A switch is a setting, not a variable:");
            println!("`parlo voice switch on chatterbox` turns one on, and `off` turns it back.");
            println!();
            for engine in crate::setup::engines() {
                let installed = crate::models::status()
                    .iter()
                    .any(|model| model.installed && engine.voices.contains(&model.id));
                println!(
                    "  {:<11} {} | {} | weights {} | licence {}",
                    engine.id,
                    if switch_on_in(&config, engine.id) {
                        "on "
                    } else {
                        "off"
                    },
                    if engine.commercial {
                        "nothing to accept"
                    } else if accepted_in(&config, engine) {
                        "accepted"
                    } else {
                        "not accepted"
                    },
                    if installed {
                        "installed"
                    } else {
                        "not installed"
                    },
                    if engine.commercial {
                        "commercial use ok"
                    } else {
                        "non commercial"
                    }
                );
            }
            Ok(())
        }
        Some("accept") => {
            let Some(engine) = args.get(1) else {
                return Err("say which engine's licence to accept: parlo voice accept xtts".to_string());
            };
            let Some(spec) = registry::engine(engine.trim()) else {
                return Err(format!("there is no {engine} speech engine in this build"));
            };
            if let Some(text) = notice(spec) {
                println!("{text}");
                println!();
            }
            match accept(spec)? {
                Some(receipt) => {
                    println!("accepted {} for {} at {}.", licence_text(spec), spec.id, receipt.accepted_at);
                    println!("the receipt is kept in the settings; if a later release changes the terms, Parlo asks again.");
                    println!("now switch it on with parlo voice switch on {}", spec.id);
                    Ok(())
                }
                None => {
                    println!("{} is commercial, so there is nothing to accept.", spec.name);
                    Ok(())
                }
            }
        }
        Some("on" | "off") => {
            let direction = args.first().map(String::as_str).unwrap_or("on") == "on";
            let Some(engine) = args.get(1) else {
                return Err(format!(
                    "say which engine to switch {}: parlo voice switch {} chatterbox",
                    if direction { "on" } else { "off" },
                    if direction { "on" } else { "off" }
                ));
            };
            let engine = turn(engine, direction)?;
            println!(
                "{} is now {}. {}",
                engine.name,
                if direction { "on" } else { "off" },
                if direction {
                    "A saved profile in the languages it reads now clones through it."
                } else {
                    "The catalogue voices read those languages again."
                }
            );
            Ok(())
        }
        Some(other) => Err(format!(
            "there is no switch {other}; it offers on, off and accept, as parlo voice switch on xtts"
        )),
    }
}

#[cfg(test)]
mod tests;
