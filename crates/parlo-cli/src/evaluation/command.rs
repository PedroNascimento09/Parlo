// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;

use super::*;
pub(crate) fn corpus(language: &str) -> Result<&'static [&'static str], String> {
    let base = language
        .split('-')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    CORPUS
        .iter()
        .find(|(code, _)| *code == base)
        .map(|(_, sentences)| *sentences)
        .ok_or_else(|| {
            let read: Vec<&str> = CORPUS.iter().map(|(code, _)| *code).collect();
            format!(
                "there is no corpus for {language} yet; a run measures {}",
                read.join(", ")
            )
        })
}
pub(crate) fn command(args: &[String]) -> Result<(), String> {
    let mut run = None;
    let mut voice = None;
    let mut language = None;
    let mut stt = None;
    let mut out = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--run" => {
                run = Some(args.get(index + 1).ok_or("--run needs a file")?.to_string());
                index += 2;
            }
            "--voice" | "--language" | "--stt" | "--out" => {
                let flag = args[index].clone();
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| format!("{flag} needs a value"))?
                    .clone();
                match flag.as_str() {
                    "--voice" => voice = Some(value),
                    "--language" => language = Some(value),
                    "--stt" => stt = Some(value),
                    _ => out = Some(value),
                }
                index += 2;
            }
            other => return Err(format!("unknown option: {other}")),
        }
    }
    if run.is_some() && voice.is_some() {
        return Err("--run reads a written run; drop --voice to measure a new one".to_string());
    }
    let run = match run {
        Some(run) => run,
        None => {
            return live(
                voice.as_deref(),
                language.as_deref(),
                stt.as_deref(),
                out.as_deref(),
            )
        }
    };
    let text = fs::read_to_string(&run).map_err(|error| format!("cannot read {run}: {error}"))?;
    let document: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| format!("{run} is not json: {error}"))?;
    print!("{}", report(&document));
    Ok(())
}
/// The engine a catalogue voice belongs to, so a run can name both.
pub(crate) fn engine_of(voice: &str) -> Result<&'static crate::registry::SynthSpec, String> {
    for engine in crate::registry::SYNTHESIS {
        if engine.voices.contains(&voice) {
            return Ok(engine);
        }
    }
    let known: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .flat_map(|engine| engine.voices.iter().copied())
        .collect();
    Err(format!(
        "there is no voice called {voice}; this build reads with {}",
        known.join(", ")
    ))
}
