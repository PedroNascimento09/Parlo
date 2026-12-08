// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn record(root: &Path, args: &[String]) -> Result<(), String> {
    let mut reference = None;
    let mut name = String::new();
    let mut language = crate::config::load().to;
    let mut transcript = String::new();
    let mut licence = String::new();
    let mut consent = String::new();
    let mut portrait = None;
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--name" | "--language" | "--transcript" | "--licence" | "--consent"
            | "--portrait" => {
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| format!("{argument} needs a value"))?;
                match argument {
                    "--name" => name = value.clone(),
                    "--language" => language = value.clone(),
                    "--transcript" => transcript = value.clone(),
                    "--licence" => licence = value.clone(),
                    "--consent" => consent = value.clone(),
                    _ => portrait = Some(value.clone()),
                }
                index += 2;
            }
            other if other.starts_with("--") => {
                return Err(format!(
                    "there is no {other} flag; record takes --name, --language, --transcript, --licence, --consent and --portrait"
                ))
            }
            other => {
                if reference.is_some() {
                    return Err("a profile takes one recording".to_string());
                }
                reference = Some(other.to_string());
                index += 1;

            }
        }
    }
    let reference = reference.ok_or(
        "name the recording, as parlo voice record ana.wav --name Ana --transcript \"what it says\" --licence \"recorded by me\" --consent \"I agree\"",
    )?;
    if name.trim().is_empty() {
        return Err("--name says what to call the profile".to_string());
    }
    let profile = crate::profiles::create(
        root,
        Path::new(&reference),
        portrait.as_deref().map(Path::new),
        &crate::profiles::Draft {
            name,
            language,
            transcript,
            licence,
            consent,
        },
    )?;
    println!(
        "saved \"{}\" for {}, {:.1} s of reference at {} Hz",
        profile.name, profile.language, profile.seconds, profile.rate
    );
    println!(
        "the reference is kept in {} and the consent is written with it",
        profile.id
    );
    Ok(())
}

pub(crate) fn say(root: &Path, args: &[String]) -> Result<(), String> {
    let mut text = String::new();
    let mut script = None;
    let mut profile = None;
    let mut voice = None;
    let mut language = None;
    let mut out = PathBuf::from("narration.wav");
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--script" | "--profile" | "--voice" | "--language" | "--out" => {
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| format!("{argument} needs a value"))?;
                match argument {
                    "--script" => script = Some(PathBuf::from(value)),
                    "--profile" => profile = Some(value.clone()),
                    "--voice" => voice = Some(value.clone()),
                    "--language" => language = Some(value.clone()),
                    _ => out = PathBuf::from(value),
                }
                index += 2;
            }
            other if other.starts_with("--") => {
                return Err(format!(
                    "there is no {other} flag; say takes --script, --profile, --voice, --language and --out"
                ))
            }
            other => {
                if !text.is_empty() {
                    return Err("a narration takes one piece of text, or --script FILE".to_string());
                }
                text = other.to_string();
                index += 1;
            }
        }
    }
    let body = match (script.as_deref(), text.is_empty()) {
        (Some(path), _) => fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?,
        (None, false) => text,
        (None, true) => {
            return Err(
                "say what to read, as parlo voice say \"uma frase\" or parlo voice say --script notes.txt"
                    .to_string(),
            )
        }
    };
    let held = match profile {
        Some(name) => {
            let wanted = name.trim().to_lowercase();
            let found = crate::profiles::load(root)?
                .into_iter()
                .find(|profile| profile.id == wanted || profile.name.to_lowercase() == wanted)
                .ok_or_else(|| {
                    format!(
                        "there is no voice profile called \"{name}\"; parlo voice profiles lists them"
                    )
                })?;
            Some(found)
        }
        None => None,
    };
    let language = match &held {
        Some(profile) => profile.language.clone(),
        None => language.unwrap_or_else(|| crate::config::load().from),
    };
    let profile_name = held.as_ref().map(|profile| profile.name.clone());
    let cloned = match &held {
        Some(profile) => match crate::voice::cloner(&profile.language) {
            Ok(cloner) => Some(crate::clone::Voice::from_profile(
                profile,
                &crate::profiles::folder(root, &profile.id).join(&profile.reference),
                &cloner,
            )),
            Err(reason) => {
                println!(
                    "profile \"{}\" chose the language; {reason}; this run reads the text with a catalogue voice instead",
                    profile.name
                );
                None
            }
        },
        None => None,
    };
    let request = crate::narration::Request {
        text: body,
        language: language.clone(),
        voice: voice.clone(),
        profile: profile_name.clone(),
        cloning: cloned.as_ref().map(|voice| voice.engine_name.to_string()),
        reference: None,
        licence: cloned.as_ref().and_then(|voice| voice.licence()),
    };
    use crate::narration::Engine as _;

    let engine = crate::narration::Pocket;
    let summary = match &cloned {
        Some(voice) => crate::narration::narrate(voice, &request, &out)?,
        None => crate::narration::narrate(&engine, &request, &out)?,
    };
    let through = cloned
        .as_ref()
        .map(|voice| voice.engine_name)
        .unwrap_or_else(|| engine.name());
    println!("voice {} for {language} through {through}", summary.voice);
    match &cloned {
        Some(_) => println!(
            "cloned the voice from the profile reference in {:.2} s",
            summary.timing.condition
        ),
        None => println!(
            "loaded the model in {:.2} s, conditioned the voice in {:.2} s, generated in {:.2} s",
            summary.timing.load, summary.timing.condition, summary.timing.generate
        ),
    }
    println!(
        "wrote {} ({:.2} s at {} Hz, loudest sample {:.2}, speech in {:.0}% of it)",
        out.display(),
        summary.seconds,
        summary.rate,
        summary.peak,
        summary.speech * 100.0
    );
    let cloning = match (&cloned, &profile_name) {
        (Some(cloned), Some(name)) => {
            println!(
                "profile \"{name}\" cloned through {}, and the wave says so",
                cloned.engine_name
            );
            cloned.note()
        }
        (None, Some(name)) => {
            println!(
                "profile \"{name}\" chose the language; {}",
                crate::narration::skipped_cloning()
            );
            crate::narration::skipped_cloning().to_string()
        }
        _ => String::new(),
    };
    let licence = cloned.as_ref().and_then(|voice| voice.licence());
    let metadata = serde_json::json!({
        "engine": through,
        "voice": summary.voice,
        "language": language,
        "profile": profile_name,
        "cloning": cloning,
        "licence": licence,
        "seconds": summary.seconds,
        "rate": summary.rate,
        "peak": summary.peak,
        "speech": summary.speech,
        "load": summary.timing.load,
        "condition": summary.timing.condition,
        "generate": summary.timing.generate,
    });
    let sidecar = out.with_extension("json");
    fs::write(
        &sidecar,
        serde_json::to_string_pretty(&metadata).unwrap_or_else(|_| metadata.to_string()),
    )
    .map_err(|error| format!("cannot write {}: {error}", sidecar.display()))?;
    println!(
        "the wave itself says it is synthetic narration, with the engine, the voice and the language inside it"
    );
    println!("the run is written beside it in {}", sidecar.display());
    Ok(())
}
