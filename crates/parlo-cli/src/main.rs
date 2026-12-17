// SPDX-License-Identifier: AGPL-3.0-only
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use parlo_core::gain::{normalize, peak as peak_amplitude};
use parlo_core::wav::write_pcm16;
use parlo_core::{EchoEngine, Engine, Wav};

mod actions;
mod activity;
mod agents;
mod ask;
mod audiobook;
mod autostart_cmd;
mod batch;
mod bench;
mod calls;
mod captions_cmd;
mod captures;
mod catalog;
mod chunk;
mod cleanup;
mod cli_extra;
mod clipboard;
mod clone;
mod clone_takes;
mod commands;
mod compare;
mod config;
mod config_cmd;
mod decisions;
mod design;
mod devices;
mod diagnostics;
mod diarize;
mod dictate;
mod direction;
mod directive;
mod doctor;
#[cfg(test)]
mod drift;
mod dub;
mod dub_jobs;
mod effects;
mod engines;
mod engines_cmd;
mod epub;
mod evaluation;
mod finish;
mod generate;
mod hardware;
mod history;
mod inference;
mod ingest;
mod insert;
mod install;
mod intelligence;
mod jobs;
mod language;
mod licence;
mod listen;
mod loopback;
mod manuscript;
mod mcp;
mod media;
mod meet_system;
mod meeting;
mod meeting_jobs;
mod mic;
mod models;
mod mute;
mod narration;
#[cfg(test)]
mod network;
mod notes;
mod onboarding;
mod packs;
mod playback;
mod profiles;
mod project;
mod pronounce;
mod pronounce_store;
mod provenance;
mod questions;
mod quiet;
mod recommend;
mod record;
mod refine;
mod registry;
mod remote;
mod retention;
mod retime;
mod sample;
mod screen;
mod secure;
mod serve;
pub(crate) use cli_extra::synthetic_speech;
use cli_extra::{app_command, remote_command, retention_command, serve_command, update_command};
mod setup;
mod sidecar;
mod snippets;
mod soak;
mod speakers;
mod store;
mod story;
mod style;
mod subtitles;
mod summary;
mod synth;
mod textnorm;
mod transcript_hook;
mod translate;
mod translation_store;
mod update;
mod vad;
mod voice;
mod voice_match;
mod voicefile;
mod voices;
mod watch;
mod workflow;
mod writer;

pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");
pub(crate) const ENGINE_LATENCY_MS: u32 = 1_500;

fn main() -> ExitCode {
    let sessions = parlo_core::sessions::Log::default_log();
    parlo_core::sessions::install_hook(sessions.clone());
    let session = sessions.begin();
    let args: Vec<String> = env::args().skip(1).collect();
    let outcome = match args.first().map(String::as_str) {
        Some("doctor") => doctor::doctor(),
        Some("demo") => engines_cmd::demo(args.get(1).map(String::as_str)),
        Some("bench") => engines_cmd::bench(&args[1..]),
        Some("diagnostics") => diagnostics::bundle(&args[1..]),
        Some("eval") => evaluation::command(&args[1..]),
        Some("translate") => translate::translate(&args[1..]),
        Some("stream") => translate::stream(&args[1..]),
        Some("dub") => dub_command(&args[1..]),
        Some("mic") => mic::command(&args[1..]),
        Some("record") => record_command(&args[1..]),
        Some("listen") => listen::command(&args[1..]),
        Some("captions") => captions_cmd::captions(&args[1..]),
        Some("dictate") => captions_cmd::dictate(&args[1..]),
        Some("app") => app_command(&args[1..]),
        Some("mcp") => mcp::serve(),
        Some("retention") => retention_command(&args[1..]),
        Some("remote") => remote_command(&args[1..]),
        Some("serve") => serve_command(&args[1..]),
        Some("soak") => soak::command(&args[1..]),
        Some("pronounce") => pronounce::command(&args[1..]),
        Some("voice") => design::command(&args[1..]),
        Some("undo") => undo_command(),
        Some("autostart") => autostart_cmd::command(&args[1..]),
        Some("update") => update_command(&args[1..]),
        Some("config") => config_cmd::command(&args[1..]),
        Some("snippet") => snippets::command(&args[1..]),
        Some("pair") => translate::pair(&args[1..]),
        Some("workflow") => workflow::command(&args[1..]),
        Some("engines") => engines_cmd::list_engines(),
        Some("speakers") => engines_cmd::list_speakers(),
        Some("models") => models::verify::command(&args[1..]),
        Some("install") => engines_cmd::install(&args[1..]),
        Some("uninstall") => engines_cmd::uninstall(&args[1..]),
        Some("profile") => engines_cmd::print_profile(),
        Some("--version" | "-V") => {
            println!("parlo {VERSION}");
            Ok(())
        }
        Some("--help" | "-h") | None => {
            print_help();
            Ok(())
        }
        Some(other) => Err(format!("unknown command: {other}")),
    };

    session.finish();
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!("parlo {VERSION} - speak your language, be heard in theirs");
    println!();
    println!("usage: parlo <command>");
    println!();
    println!("commands:");
    println!("  doctor                             check the local audio setup");
    println!(
        "  soak [--seconds N] [--interval S] [--report PATH] [--chart PATH]  run the server and record its memory"
    );
    println!(
        "  pronounce [word] [--text TEXT]   show how a name is spoken before the engine says it"
    );
    println!(
        "  voice record|check|profiles|forget  keep a voice from a recording, measure one, list them, delete one"
    );
    println!(
        "  voice say <text|--script FILE>   read it aloud into a wave file through Pocket TTS"
    );
    println!("  voice say --profile NAME         read it in the voice of that profile, cloned");
    println!(
        "  voice design|presets|remove      keep a starting voice from words, list it, or remove it\n  voice setup [ENGINE]              install what a cloning engine needs, or list them
  voice switch on|off ENGINE        turn a cloning engine on or off in the settings"
    );
    println!("  undo                               take back what the last dictation wrote");
    println!("  autostart [on|off]                 start Parlo when you sign in");
    println!("  demo [out.wav]                     run the pipeline on synthetic speech");
    println!("  diagnostics [--out FILE]           write versions, devices, model and engine states and the last errors to one file");
    println!("  eval [--voice V --language L]      read a fixed corpus aloud and back, and print the word error rate and both times real audio");
    println!("  eval --run FILE                    print word error rate, speaker similarity, the rating proxy and dub drift for one run");
    println!("  bench [--json]                     measure every engine on this machine");
    println!("  bench dictate [--runs N] [--json]  measure end of audio to text, with the stages");
    println!("  app [--from X --to Y] [--stt NAME] open the Parlo window");
    println!("  translate <in.wav> <out.wav>       translate a mono pcm16 wave file");
    println!("            [--engine echo|sidecar|cascade]  pick the engine, default echo");
    println!("            [--from pt --to en]             language pair for the cascade");
    println!(
        "  stream <in.wav>                    show partial, stable and final text as it arrives"
    );
    println!("            [--from pt --to en] [--stt parakeet|whisper] [--chunk MS]");
    println!("  dub <video|audio>                  dub a file into another language, offline");
    println!("            [--from pt --to en] [--out PATH] [--srt PATH] [--keep-background]");
    println!("  mic setup|status|remove            the virtual microphone: linux sets it up, windows routes a cable");
    println!("  record [out.wav] [--seconds N]     capture the microphone (--list for devices)");
    println!("  listen [out.wav] [--seconds N]     translate the microphone live");
    println!("            [--play --speaker N]            play it to an output device");
    println!("  speakers                           list output devices by number");
    println!("  install [--dir PATH] [--no-shortcut]  install for this user with a menu entry");
    println!("  uninstall [--purge]                remove the install, keep models unless purged");
    println!("  models verify [--record]           hash the weights on disk and compare with the receipt");
    println!("  captions [--seconds N]             translate the microphone as text, no voice");
    println!(
        "  dictate [--from pt] [--seconds N]  type with your voice, text lands in the clipboard"
    );
    println!("            [--window S] [--no-copy]        no translation and no voice");
    println!(
        "  snippet add|list|remove [cue] [text]  say a cue and Parlo types the phrase you saved"
    );
    println!(
        "  workflow check|run <recipe.json>   run a local recipe of steps, check says it is valid"
    );
    println!("  serve [--port N] [--token T]       local authenticated api on 127.0.0.1");
    println!(
        "  mcp                                meetings and dictations for an MCP client, on stdio"
    );
    println!("  retention [--days N] [--apply]     delete meetings older than N days, dry run by default");
    println!("  update [--check]                   install the latest release in place");
    println!("  engines                            list engines, licenses and voice levels");
    println!("  config [--engine NAME] [--from X]  show or write the defaults in the config file");
    println!("         [--to X] [--port N] [--device N]");
    println!("  profile                            detect hardware and recommend a mode");
    println!();
    println!("audio never leaves this machine.");
}

fn dub_command(args: &[String]) -> Result<(), String> {
    let stored = config::load();
    let mut from = stored.from.clone();
    let mut to = stored.to.clone();
    let mut out = None;
    let mut srt = None;
    let mut keep_background = false;
    let mut clean_voice = false;
    let mut duck_floor: Option<f64> = None;
    let mut source = None;
    let mut index = 0;

    while index < args.len() {
        let argument = args[index].as_str();
        index += 1;
        match argument {
            "--from" => from = args.get(index).cloned().ok_or("--from needs a value")?,
            "--to" => to = args.get(index).cloned().ok_or("--to needs a value")?,
            "--out" => {
                out = Some(PathBuf::from(
                    args.get(index).cloned().ok_or("--out needs a value")?,
                ))
            }
            "--srt" => {
                srt = Some(PathBuf::from(
                    args.get(index).cloned().ok_or("--srt needs a value")?,
                ))
            }
            "--keep-background" => {
                keep_background = true;
                continue;
            }
            "--clean-voice" => {
                clean_voice = true;
                continue;
            }
            "--duck-floor" => {
                let value = args
                    .get(index)
                    .cloned()
                    .ok_or("--duck-floor needs a value")?;
                index += 1;
                duck_floor = Some(dub::parse_floor(&value)?);
            }
            other if other.starts_with("--") => return Err(format!("unknown option: {other}")),
            other => {
                if source.is_some() {
                    return Err("dub takes one file".to_string());
                }
                source = Some(PathBuf::from(other));
                continue;
            }
        }
        index += 1;
    }

    let source = source.ok_or(
        "usage: parlo dub <video|audio> [--from pt] [--to en] [--out PATH] [--srt PATH] \
         [--keep-background] [--clean-voice] [--duck-floor 0.35]",
    )?;
    let (from, to) = (from.to_ascii_lowercase(), to.to_ascii_lowercase());
    set_direction(&from, &to)?;

    let result = dub::run(&dub::Request {
        source: &source,
        from: &from,
        to: &to,
        out,
        srt,
        cues: None,
        track: None,
        lines_dir: None,
        work: None,
        report: None,
        previous: None,
        retry: None,
        skip: None,
        keep_background,
        clean_voice,
        duck_floor,
        timing: "natural",
        fastest: 1.25,
        slowest: 0.9,
    })?;

    println!();
    println!("dubbed {} into {}", source.display(), to);
    println!("  output      {}", result.out);
    println!("  subtitles   {}", result.srt);
    println!("  lines       {}", result.lines.len());
    println!("  engine      {}", result.engine);
    println!(
        "  voice       {}",
        if result.voices.is_empty() {
            "the engine default".to_string()
        } else {
            result.voices.join(", ")
        }
    );
    Ok(())
}

pub(crate) fn set_direction(from: &str, to: &str) -> Result<(), String> {
    config::check_pair(from, to)?;
    env::set_var("PARLO_CASCADE_SOURCE", from.to_ascii_lowercase());
    env::set_var("PARLO_CASCADE_TARGET", to.to_ascii_lowercase());
    Ok(())
}

pub(crate) fn build_engine(name: &str) -> Result<Box<dyn Engine>, String> {
    match name {
        "echo" => Ok(Box::new(EchoEngine::new("echo", ENGINE_LATENCY_MS, 1.0))),
        "sidecar" => spawn_sidecar("PARLO_HIBIKI_DIR", Path::new("engines/hibiki")),
        "cascade" => spawn_sidecar("PARLO_CASCADE_DIR", &crate::models::cascade_dir()),
        other => Err(format!(
            "unknown engine: {other}, expected echo, sidecar or cascade"
        )),
    }
}

pub(crate) fn build_offline_engine(name: &str) -> Result<Box<dyn Engine>, String> {
    match name {
        "echo" => Ok(Box::new(EchoEngine::new("echo", ENGINE_LATENCY_MS, 1.0))),
        "sidecar" => spawn_offline_sidecar("PARLO_HIBIKI_DIR", Path::new("engines/hibiki")),
        "cascade" => spawn_offline_sidecar("PARLO_CASCADE_DIR", &crate::models::cascade_dir()),
        other => Err(format!(
            "unknown engine: {other}, expected echo, sidecar or cascade"
        )),
    }
}

fn spawn_offline_sidecar(variable: &str, fallback: &Path) -> Result<Box<dyn Engine>, String> {
    let dir = env::var(variable)
        .map(PathBuf::from)
        .unwrap_or_else(|_| fallback.to_path_buf());
    let mut engine =
        sidecar::SidecarEngine::spawn_offline(&dir).map_err(|error| error.to_string())?;
    configure_remote(&mut engine)?;
    Ok(Box::new(engine))
}

fn spawn_sidecar(variable: &str, fallback: &Path) -> Result<Box<dyn Engine>, String> {
    let dir = env::var(variable)
        .map(PathBuf::from)
        .unwrap_or_else(|_| fallback.to_path_buf());
    let mut engine = sidecar::SidecarEngine::spawn(&dir).map_err(|error| error.to_string())?;
    configure_remote(&mut engine)?;
    Ok(Box::new(engine))
}

fn configure_remote(engine: &mut sidecar::SidecarEngine) -> Result<(), String> {
    let config = config::load();
    if config.stt != "remote" {
        return Ok(());
    }
    engine
        .set_remote(&config.stt_url, &config.stt_model, &config.stt_key)
        .map_err(|error| error.to_string())
}

fn record_command(args: &[String]) -> Result<(), String> {
    let mut path = PathBuf::from("out/recording.wav");
    let mut seconds = 5.0f32;
    let mut device = None;
    let mut list = false;
    let mut probe = false;
    let mut system = false;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--list" => list = true,
            "--probe" => probe = true,
            "--system" => system = true,
            "--seconds" => {
                index += 1;
                seconds = args
                    .get(index)
                    .ok_or("--seconds needs a value")?
                    .parse()
                    .map_err(|_| "seconds must be a number".to_string())?;
            }
            "--device" => {
                index += 1;
                device = Some(
                    args.get(index)
                        .ok_or("--device needs a value")?
                        .parse()
                        .map_err(|_| "device must be a number".to_string())?,
                );
            }
            other if other.starts_with("--") => return Err(format!("unknown option: {other}")),
            other => path = PathBuf::from(other),
        }
        index += 1;
    }

    if system && (list || probe) {
        return Err(
            "--system records the speakers, so --list and --probe do not apply".to_string(),
        );
    }

    if list {
        for (index, name) in record::devices()?.iter().enumerate() {
            println!("{index}  {name}");
        }
        return Ok(());
    }

    if probe {
        let seconds = seconds.max(1.0);
        println!("listening to every input for {seconds:.0} s, speak normally throughout");
        for (index, name, peak) in record::probe(seconds)? {
            let decibels = if peak > 0.0 {
                20.0 * peak.log10()
            } else {
                -120.0
            };
            println!("{index}  {name:<40} {decibels:>7.1} dBFS");
        }
        return Ok(());
    }

    let mut recording = if system {
        loopback::capture(seconds)?
    } else {
        record::capture(seconds, device)?
    };
    let rate = recording.format.sample_rate();
    let duration = recording.samples.len() as f32 / rate as f32;
    let peak = peak_amplitude(&recording.samples);
    let gain = normalize(&mut recording.samples);
    let wav = Wav {
        format: recording.format,
        samples: recording.samples,
    };
    fs::write(&path, write_pcm16(&wav)).map_err(|error| format!("{}: {error}", path.display()))?;
    let decibels = if peak > 0.0 {
        20.0 * peak.log10()
    } else {
        -120.0
    };
    println!(
        "recorded {duration:.1} s at {rate} Hz to {}",
        path.display()
    );
    println!("  peak             {decibels:.1} dBFS");
    if gain > 1.0 {
        println!("  gain             {:+.1} dB", 20.0 * gain.log10());
    }
    if peak < 0.001 {
        if system {
            println!("  warning          the speakers played almost nothing, start some audio and record again");
        } else {
            println!("  warning          the microphone captured almost nothing, check the input device, mute and gain");
        }
    }
    Ok(())
}

fn undo_command() -> Result<(), String> {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::time::Duration;
    let text = fs::read_to_string(serve::address_path()).map_err(|_| {
        "Parlo is not running, so there is no dictation to undo. Start Parlo and dictate first."
            .to_string()
    })?;
    let number = |key: &str| {
        text.split(&format!("\"{key}\":"))
            .nth(1)
            .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|digits| digits.parse::<u16>().ok())
    };
    let port = number("port").ok_or_else(|| "the running address is unreadable".to_string())?;
    let token = text
        .split("\"token\":\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .ok_or_else(|| "the running address carries no token".to_string())?;
    let mut stream = TcpStream::connect(("127.0.0.1", port))
        .map_err(|_| "Parlo is not answering, so there is no dictation to undo.".to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let request = format!("POST /undo HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {token}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    stream
        .write_all(request.as_bytes())
        .map_err(|error| error.to_string())?;
    let mut answer = String::new();
    stream
        .read_to_string(&mut answer)
        .map_err(|error| error.to_string())?;
    if answer.starts_with("HTTP/1.1 200") {
        println!("undone");
        Ok(())
    } else {
        Err(answer
            .lines()
            .last()
            .unwrap_or("undo failed")
            .trim()
            .to_string())
    }
}
