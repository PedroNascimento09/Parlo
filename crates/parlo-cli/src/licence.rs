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
/// and the request did not say it accepts those terms. It carries the same
/// fields as the download gate, so one dialog serves both.
pub fn demand(engine: &SynthSpec, accept: bool) -> Option<serde_json::Value> {
    if accept || accepted(engine) {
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

/// A model whose terms live on the model itself, with no engine of its own,
/// keeps the same kind of receipt: the exact licence text the person read.
pub fn accepted_model(id: &str) -> bool {
    accepted_model_in(&crate::config::load(), id)
}

pub fn accepted_model_in(config: &Config, id: &str) -> bool {
    let Some(spec) = registry::model(id).filter(|_| registry::non_commercial(id)) else {
        return true;
    };
    accepted_by_environment()
        || config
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
    fn a_non_commercial_reader_is_refused_until_the_request_accepts_it() {
        let omnivoice = engine("omnivoice");
        let refused = demand(omnivoice, false).expect("nothing was accepted yet");
        assert_eq!(refused["licence_required"], true);
        assert_eq!(refused["engine"], "omnivoice");
        assert_eq!(refused["name"], omnivoice.name);
        assert!(refused["licence"]
            .as_str()
            .unwrap()
            .contains("CC-BY-NC-4.0"));
        assert!(demand(omnivoice, true).is_none(), "the request accepted it");
        assert!(
            demand(engine("kokoro"), false).is_none(),
            "a commercial reader asks nothing"
        );
    }

    #[test]
    fn the_reader_of_a_request_is_the_engine_that_will_read() {
        let designed = crate::design::all()
            .first()
            .expect("the gallery lists a voice")
            .id
            .clone();
        assert_eq!(
            reader(Some(&designed), None).map(|spec| spec.id),
            crate::voice::design_engine().map(|spec| spec.id),
            "a designed voice reads with the designing engine"
        );
        assert_eq!(
            reader(Some("voice-kokoro-en"), None).map(|spec| spec.id),
            Some("kokoro")
        );
        assert_eq!(
            reader(None, Some("omnivoice")).map(|spec| spec.id),
            Some("omnivoice")
        );
        assert_eq!(
            reader(None, None).map(|spec| spec.id),
            crate::voice::default_engine().map(|spec| spec.id)
        );
    }

    #[test]
    fn a_model_with_its_own_terms_asks_before_it_downloads() {
        let config = Config::default();
        assert!(crate::registry::non_commercial("mt-nllb-200"));
        assert!(!accepted_model_in(&config, "mt-nllb-200"));
        assert!(
            accepted_model_in(&config, "mt-pt-en"),
            "a commercial pair asks nothing"
        );
        let mut config = Config::default();
        config.acceptances.insert(
            "mt-nllb-200".to_string(),
            Acceptance {
                licence: "an older set of terms".to_string(),
                accepted_at: 1,
            },
        );
        assert!(!accepted_model_in(&config, "mt-nllb-200"));
        let spec = registry::model("mt-nllb-200").expect("the translator");
        config.acceptances.insert(
            spec.id.to_string(),
            Acceptance {
                licence: spec.licence.to_string(),
                accepted_at: 1,
            },
        );
        assert!(accepted_model_in(&config, "mt-nllb-200"));
    }

    #[test]
    fn a_commercial_engine_has_nothing_to_accept() {
        let config = Config::default();
        assert!(accepted_in(&config, engine("chatterbox")));
        assert!(accept(engine("chatterbox")).expect("no receipt").is_none());
    }

    #[test]
    fn the_notice_names_the_users_own_responsibility_and_the_narrower_licence() {
        let omnivoice = notice(engine("omnivoice")).expect("a gated engine has a notice");
        assert!(omnivoice.contains("CC-BY-NC-4.0"), "{omnivoice}");
        assert!(!omnivoice.contains("safe"), "{omnivoice}");
        assert!(!omnivoice.contains("risk"), "{omnivoice}");
        let fish = notice(engine("fish")).expect("a gated engine has a notice");
        assert!(fish.contains("narrower than non commercial"), "{fish}");
        assert!(fish.contains("research"), "{fish}");
        assert!(!fish.contains("safe"), "{fish}");
        for id in ["omnivoice", "parlo-v1", "fish", "xtts"] {
            let text = notice(engine(id)).expect("a notice");
            assert!(
                text.contains("responsible") || text.contains("responsibility"),
                "{id} does not say whose responsibility it is: {text}"
            );
        }
        assert!(
            notice(engine("qwen3")).is_none(),
            "a commercial engine asks nothing"
        );
    }

    #[test]
    fn every_gated_engine_pins_its_own_terms() {
        let omnivoice = licence_text(engine("omnivoice"));
        assert!(
            omnivoice.contains("https://huggingface.co/k2-fsa/OmniVoice"),
            "{omnivoice}"
        );
        let fish = licence_text(engine("fish"));
        assert!(
            fish.contains("https://huggingface.co/fishaudio/s2-pro"),
            "{fish}"
        );
        assert_ne!(omnivoice, fish);
        assert!(licence_text(engine("qwen3")).contains("Apache-2.0"));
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
