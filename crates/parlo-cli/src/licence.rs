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
/// the terms ask recipients of an output to receive.
pub fn licence_text(engine: &SynthSpec) -> String {
    if engine.commercial {
        engine.licence.to_string()
    } else {
        format!("{}; https://coqui.ai/cpml", engine.licence)
    }
}

pub fn accepted_in(config: &Config, engine: &SynthSpec) -> bool {
    if engine.commercial {
        return true;
    }
    if accepted_by_environment() {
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

fn accepted_by_environment() -> bool {
    std::env::var("PARLO_ACCEPT_NONCOMMERCIAL")
        .map(|value| !value.is_empty() && value != "0")
        .unwrap_or(false)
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
            "https://coqui.ai/cpml",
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
mod tests {
    use super::*;

    fn engine(id: &str) -> &'static SynthSpec {
        registry::engine(id).expect("a shipped engine")
    }

    #[test]
    fn a_non_commercial_engine_asks_before_it_is_switched_on() {
        let mut config = Config::default();
        let xtts = engine("xtts");
        assert!(!accepted_in(&config, xtts), "a fresh file accepts nothing");
        let refused = set_in(&mut config, xtts, true).unwrap_err();
        assert!(refused.contains("non commercial"), "{refused}");
        assert!(refused.contains("coqui.ai/cpml"), "{refused}");
        assert!(refused.contains("--accept-non-commercial"), "{refused}");
        assert!(!switch_on_in(&config, "xtts"), "a refusal changes nothing");
        config.acceptances.insert(
            "xtts".to_string(),
            Acceptance {
                licence: licence_text(xtts),
                accepted_at: 1,
            },
        );
        assert!(accepted_in(&config, xtts));
        assert!(set_in(&mut config, xtts, true).is_ok());
        assert!(switch_on_in(&config, "xtts"));
        assert!(set_in(&mut config, engine("chatterbox"), true).is_ok());
    }

    #[test]
    fn a_receipt_for_other_terms_does_not_count() {
        let mut config = Config::default();
        config.acceptances.insert(
            "xtts".to_string(),
            Acceptance {
                licence: "CPML, an older version".to_string(),
                accepted_at: 1,
            },
        );
        assert!(!accepted_in(&config, engine("xtts")));
    }

    #[test]
    fn a_commercial_engine_has_nothing_to_accept() {
        let config = Config::default();
        assert!(accepted_in(&config, engine("chatterbox")));
        assert!(accept(engine("chatterbox")).expect("no receipt").is_none());
    }

    #[test]
    fn the_receipt_pins_the_terms_the_user_saw() {
        let text = licence_text(engine("xtts"));
        assert!(text.contains("CPML"), "{text}");
        assert!(text.contains("https://coqui.ai/cpml"), "{text}");
        let commercial = licence_text(engine("chatterbox"));
        assert!(!commercial.contains("coqui.ai"), "{commercial}");
    }
}
