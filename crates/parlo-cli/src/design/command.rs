// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

use std::path::{Path, PathBuf};

pub fn command(args: &[String]) -> Result<(), String> {
    let root = crate::config::data_root();
    match args.first().map(String::as_str) {
        Some("design") => create(&root, &args[1..]),
        Some("record") => record(&root, &args[1..]),
        Some("say") => say(&root, &args[1..]),
        Some("check") => {
            let path = args
                .get(1)
                .ok_or("name the recording to check, as parlo voice check ana.wav")?;
            let report = crate::profiles::check(Path::new(path))?;
            println!("{}", report.line());
            Ok(())
        }
        Some("profiles") => list_profiles(&root),
        Some("forget") => {
            let name = args
                .get(1)
                .ok_or("name the profile to forget, as parlo voice forget \"Ana\"")?;
            let profile = crate::profiles::forget(&root, name)?;
            println!(
                "forgot the voice profile \"{}\" and deleted its reference",
                profile.name
            );
            Ok(())
        }
        Some("setup") => crate::setup::command(&args[1..]),
        Some("switch") => crate::licence::command(&args[1..]),
        Some("presets") => list(&root),
        Some("remove") => {
            let name = args
                .get(1)
                .ok_or("name the preset to remove, as parlo voice remove \"Warm Ana\"")?;
            remove(&root, name.as_str())?;
            println!("removed the preset \"{}\"", name.trim());
            Ok(())
        }
        Some(other) => Err(format!(
            "there is no voice {other} command; it offers record, check, profiles, forget, say, design, setup, switch, presets and remove"
        )),
        None => Err(
            "say what to do with a voice: parlo voice record ana.wav --name Ana, parlo voice profiles, or parlo voice design \"Warm Ana\" --language pt"
                .to_string(),
        ),
    }
}

pub(crate) fn create(root: &Path, args: &[String]) -> Result<(), String> {
    let mut name = String::new();
    let mut language = crate::config::load().to;
    let mut words = Words::default();
    let mut instruction = None;
    let mut say = None;
    let mut out = PathBuf::from("design.wav");
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--language" | "--age" | "--gender" | "--pace" | "--timbre" | "--accent"
            | "--instruction" | "--say" | "--out" => {
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| format!("{argument} needs a value"))?;
                match argument {
                    "--language" => language = value.clone(),
                    "--instruction" => instruction = Some(value.clone()),
                    "--say" => say = Some(value.clone()),
                    "--out" => out = PathBuf::from(value),
                    axis => words.set(&axis[2..], value.as_str())?,
                }
                index += 2;
            }
            other if other.starts_with("--") => {
                return Err(format!(
                    "there is no {other} flag; design takes --language, --age, --gender, --pace, --timbre, --accent, --instruction, --say and --out"
                ))
            }
            other => {
                if !name.is_empty() {
                    return Err(format!(
                        "a preset takes one name, and it already has \"{name}\""
                    ));
                }
                name = other.to_string();
                index += 1;
            }
        }
    }
    let mut preset = design(&name, &language, &words)?;
    if let Some(words) = instruction.as_deref() {
        set_instruction(&mut preset, words)?;
    }
    keep(root, &preset)?;
    println!(
        "{} for {}, at {:.2} speed through {} {}",
        preset.name, preset.language, preset.speed, preset.engine, preset.voice
    );
    println!("{}", note(&preset));
    if let Some(body) = say.as_deref() {
        let body = body.trim();
        if body.is_empty() {
            return Err("--say needs the sentence to read".to_string());
        }
        render(&preset, body, &out)?;
    }
    Ok(())
}
