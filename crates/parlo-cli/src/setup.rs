// SPDX-License-Identifier: AGPL-3.0-only
//! The pieces a cloning engine needs before it can speak: its Python packages,
//! its weights and the switch that turns it on.
//!
//! The weights never enter a release archive, and the non commercial ones are
//! never downloaded without the command that carries the acceptance, so this is
//! also the only path the app has to offer the same install with one click.

use std::path::{Path, PathBuf};

use crate::models;
use crate::registry::{self, ModelSpec, SynthSpec};

#[derive(Debug)]
pub struct Plan {
    pub engine: &'static str,
    pub name: &'static str,
    pub commercial: bool,
    pub switch: Option<&'static str>,
    pub steps: Vec<Step>,
}

#[derive(Debug)]
pub enum Step {
    Install {
        what: &'static str,
        program: PathBuf,
        args: Vec<String>,
    },
    Weights {
        what: &'static str,
        model: &'static str,
    },
}

pub fn engines() -> impl Iterator<Item = &'static SynthSpec> {
    registry::SYNTHESIS
        .iter()
        .filter(|engine| engine.cloning() && engine.tune.is_none())
}

fn voice_of(engine: &SynthSpec) -> Option<&'static ModelSpec> {
    engine
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .find(|spec| spec.capabilities.contains(&"clone"))
}

pub fn plan(id: &str, accepted: bool) -> Result<Plan, String> {
    let wanted = id.trim();
    let engine = registry::engine(wanted)
        .filter(|engine| engine.cloning() || requirements_of(engine).is_some())
        .ok_or_else(|| {
            let names: Vec<&str> = engines().map(|engine| engine.id).collect();
            format!(
                "there is no engine {wanted} that this checkout can install; it can install {}",
                names.join(", ")
            )
        })?;
    let voice = voice_of(engine)
        .or_else(|| {
            engine
                .voices
                .iter()
                .filter_map(|id| registry::model(id))
                .find(|spec| matches!(spec.source, registry::Source::Voice(_)))
        })
        .ok_or_else(|| format!("{} declares no voice file", engine.name))?;
    if !engine.commercial && !accepted {
        return Err(format!(
            "the {} weights are non commercial use only, and every voice cloned with them keeps that limit.\n\n{}\n\nRead {}, then accept the licence in Parlo first (or run `parlo voice setup {} --accept-non-commercial` in a terminal, which records the acceptance).",
            engine.name,
            crate::licence::notice(engine).unwrap_or(""),
            crate::licence::licence_text(engine),
            engine.id
        ));
    }
    let requirements = requirements_of(engine).ok_or_else(|| {
        format!(
            "{} is not here; cloning needs the source checkout that holds {}",
            Path::new(engine.sidecar).join("requirements.txt").display(),
            engine.sidecar
        )
    })?;
    Ok(Plan {
        engine: engine.id,
        name: engine.name,
        commercial: engine.commercial,
        switch: registry::flag_for(engine.id),
        steps: vec![
            Step::Install {
                what: "the Python packages",
                program: models::python_path(),
                args: vec![
                    "-m".to_string(),
                    "pip".to_string(),
                    "install".to_string(),
                    "-r".to_string(),
                    requirements.display().to_string(),
                ],
            },
            Step::Weights {
                what: "the weights",
                model: voice.id,
            },
        ],
    })
}

fn requirements_of(engine: &SynthSpec) -> Option<PathBuf> {
    let relative = Path::new(engine.sidecar).join("requirements.txt");
    let mut base = std::env::current_dir().ok()?;
    for _ in 0..4 {
        let candidate = base.join(&relative);
        if candidate.is_file() {
            return Some(candidate);
        }
        if !base.pop() {
            break;
        }
    }
    None
}

/// The weights mirror the tests use: with it set the packages are not touched,
/// because the harness only exercises the download, its stop and its resume.
fn mirror_only() -> bool {
    std::env::var("PARLO_MODELS_SOURCE")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false)
}

pub fn run(plan: &Plan) -> Result<(), String> {
    for step in &plan.steps {
        match step {
            Step::Install { what, .. } if mirror_only() => {
                println!("{}: skipping {what}, the weights mirror is set", plan.name);
            }
            Step::Install {
                what,
                program,
                args,
            } => {
                println!("{}: {what}", plan.name);
                println!("  {} {}", program.display(), args.join(" "));
                models::run_visible(program, args).map_err(|_| {
                    format!(
                        "{what} did not install for {}; check the interpreter Parlo runs with (PARLO_PYTHON) and that it can reach the package index",
                        program.display()
                    )
                })?;
            }
            Step::Weights { what, model } => {
                println!(
                    "{}: {what} (one large download, from the source named in its licence)",
                    plan.name
                );
                models::install_visible(&[model], true)?;
            }
        }
    }
    let engine = crate::registry::engine(plan.engine)
        .ok_or_else(|| format!("{} is not a speech engine in this build", plan.engine))?;
    if let Some(receipt) = crate::licence::accept(engine)? {
        println!();
        if let Some(text) = crate::licence::notice(engine) {
            println!("{text}");
            println!();
        }
        println!(
            "the licence was accepted and the receipt kept in the settings, pinned to the terms you saw (accepted at {}).",
            receipt.accepted_at
        );
    }
    println!();
    println!("{} ({}) is installed.", plan.name, plan.engine);
    if plan.switch.is_some() {
        println!("Turn it on, then read a text in the voice of a saved profile:");
        println!(
            "  parlo voice switch on {}   (or the same switch in Parlo)",
            plan.engine
        );
        println!("  parlo voice say \"Hello\" --profile \"Ana\"");
    } else {
        println!("It reads a text as soon as it is asked for. Nothing else to turn on.");
    }
    if let Some(flag) = plan.switch {
        println!("the variable {flag}=1 still works for a script that prefers it.");
    }
    if !plan.commercial {
        println!();
        println!(
            "A voice cloned with {} keeps the licence of its weights, and so does anything published from it. The reference recording stays on this computer.",
            plan.name
        );
    }
    Ok(())
}

pub fn command(args: &[String]) -> Result<(), String> {
    if let Some(flag) = args.first().filter(|arg| arg.starts_with("--")) {
        return Err(format!(
            "there is no {flag} flag; setup takes an engine name or nothing, and the only flag is --accept-non-commercial"
        ));
    }
    let Some(engine) = args.first() else {
        return list();
    };
    let mut accepted = false;
    for argument in &args[1..] {
        if argument == "--accept-non-commercial" {
            accepted = true;
        } else {
            return Err(format!(
                "there is no {argument} flag; setup takes --accept-non-commercial and nothing else"
            ));
        }
    }
    let plan = plan(engine, accepted)?;
    run(&plan)
}

fn list() -> Result<(), String> {
    println!("cloning reads a saved profile in the voice of its recording, and two engines do it.");
    println!("The weights never come with Parlo: this command fetches them once, from the source");
    println!("named in their licence.");
    println!();
    let installed = models::status();
    for engine in engines() {
        let voice = voice_of(engine);
        let ready = voice.is_some_and(|voice| {
            installed
                .iter()
                .any(|model| model.id == voice.id && model.installed)
        });
        let bytes = voice.map(|voice| voice.bytes).unwrap_or(0);
        println!(
            "  {} ({}) - {}{}",
            engine.id,
            engine.name,
            engine.licence,
            if engine.commercial {
                ", commercial use ok"
            } else {
                ""
            }
        );
        println!("      reads {}", engine.languages().join(", "));
        println!(
            "      {} | {:.1} GB | switch {}",
            if ready { "installed" } else { "not installed" },
            bytes as f64 / 1e9,
            registry::flag_for(engine.id).unwrap_or("none"),
        );
        if engine.commercial {
            println!("      install with parlo voice setup {}", engine.id);
        } else {
            println!(
                "      install with parlo voice setup {} --accept-non-commercial",
                engine.id
            );
        }
        println!();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engines_that_clone_are_the_ones_a_setup_can_install() {
        let mut ids: Vec<&str> = engines().map(|engine| engine.id).collect();
        ids.sort_unstable();
        assert_eq!(
            ids,
            [
                "chatterbox",
                "confucius",
                "dots",
                "fish",
                "gpt-sovits",
                "indextts",
                "ming",
                "moss",
                "omnivoice",
                "outetts",
                "qwen3",
                "voxcpm",
                "xtts"
            ]
        );
    }

    #[test]
    fn a_non_commercial_engine_waits_for_the_acceptance_and_names_the_licence() {
        let refused = plan("xtts", false).unwrap_err();
        assert!(refused.contains("responsible"), "{refused}");
        let fish = plan("fish", false).unwrap_err();
        assert!(fish.contains("narrower than non commercial"), "{fish}");
        assert!(fish.contains("responsible"), "{fish}");
        assert!(refused.contains("non commercial"), "{refused}");
        assert!(refused.contains("coqui.ai/cpml"), "{refused}");
        assert!(refused.contains("--accept-non-commercial"), "{refused}");
        assert!(plan("xtts", true).is_ok());
    }

    #[test]
    fn the_plan_installs_the_packages_and_then_the_weights_of_that_engine() {
        let plan = plan("chatterbox", false).expect("a commercial engine needs no acceptance");
        assert_eq!(plan.engine, "chatterbox");
        assert_eq!(plan.switch, Some("PARLO_TTS_EXPRESSIVE"));
        assert_eq!(plan.steps.len(), 2);
        match &plan.steps[0] {
            Step::Install { program, args, .. } => {
                assert!(args.contains(&"pip".to_string()));
                assert!(args.iter().any(|arg| {
                    arg.contains("tts-chatterbox") && arg.ends_with("requirements.txt")
                }));
                assert!(!program.as_os_str().is_empty());
            }
            Step::Weights { .. } => panic!("the packages come first"),
        }
        match &plan.steps[1] {
            Step::Weights { model, .. } => assert_eq!(*model, "voice-chatterbox-en"),
            Step::Install { .. } => panic!("the weights come second"),
        }
    }

    #[test]
    fn the_multilingual_plan_points_at_the_non_commercial_weights() {
        let plan = plan("xtts", true).expect("an accepted licence opens the plan");
        assert_eq!(plan.switch, Some("PARLO_TTS_MULTILINGUAL"));
        assert!(matches!(
            &plan.steps[1],
            Step::Weights {
                model: "voice-xtts-multi",
                ..
            }
        ));
    }

    #[test]
    fn a_reading_engine_installs_its_packages_and_its_voice() {
        let plan = plan("kokoro", false).expect("kokoro is Apache-2.0 and needs no acceptance");
        assert_eq!(plan.engine, "kokoro");
        assert_eq!(plan.switch, None);
        assert!(matches!(
            &plan.steps[0],
            Step::Install { args, .. } if args.iter().any(|arg| arg.ends_with("requirements.txt"))
        ));
        assert!(matches!(
            &plan.steps[1],
            Step::Weights {
                model: "voice-kokoro-en",
                ..
            }
        ));
    }

    #[test]
    fn an_unknown_engine_names_the_ones_that_clone() {
        let error = plan("demucs", false).unwrap_err();
        assert!(error.contains("chatterbox"), "{error}");
        assert!(error.contains("xtts"), "{error}");
    }

    #[test]
    fn setup_refuses_a_flag_it_does_not_know() {
        let args = ["xtts".to_string(), "--yes".to_string()];
        let error = command(&args).unwrap_err();
        assert!(error.contains("--yes"), "{error}");
        assert!(error.contains("--accept-non-commercial"), "{error}");
    }
}
