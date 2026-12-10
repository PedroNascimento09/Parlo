// SPDX-License-Identifier: AGPL-3.0-only
use crate::{config, remote, set_direction, update};

pub(crate) fn command(args: &[String]) -> Result<(), String> {
    let mut config = config::load();
    let mut written = false;
    let mut index = 0;
    while index < args.len() {
        let option = args[index].as_str();
        index += 1;
        let value = args
            .get(index)
            .cloned()
            .ok_or(format!("{option} needs a value"))?;
        match option {
            "--engine" => config.engine = value,
            "--stt" => {
                config::check_stt(&value)?;
                config.stt = value
            }
            "--inference" => config.inference = crate::inference::check(&value)?,
            "--vad" => config.vad = crate::vad::check(&value)?,
            "--microphone" => config.microphone = config::check_microphone(&value)?,
            "--always-on" => {
                config.always_on = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("always listening is either on or off".to_string()),
                }
            }
            "--trailing-space" => {
                config.trailing_space = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("the trailing space is either on or off".to_string()),
                }
            }
            "--submit" => {
                config.submit = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("sending after dictation is either on or off".to_string()),
                }
            }
            "--mute" => {
                config.mute_playing = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("muting while recording is either on or off".to_string()),
                }
            }
            "--dictate" => {
                config.dictation_enabled = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("dictation is either on or off".to_string()),
                }
            }
            "--remove-fillers" => {
                config.remove_fillers = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("removing fillers is either on or off".to_string()),
                }
            }
            "--corrections" => {
                config.apply_corrections = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("applying corrections is either on or off".to_string()),
                }
            }
            "--keep-terms" => {
                config.preserve_technical = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("keeping technical terms is either on or off".to_string()),
                }
            }
            "--echo-cancel" => {
                config.echo_cancel = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("echo cancellation is either on or off".to_string()),
                }
            }
            "--compact-island" => {
                config.compact_island = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("a compact island is either on or off".to_string()),
                }
            }
            "--hold-threshold" => {
                let ms: u32 = value
                    .trim_end_matches("ms")
                    .parse()
                    .map_err(|_| "the tap threshold is a number of milliseconds".to_string())?;
                if ms > 5_000 {
                    return Err("a tap is at most five seconds".to_string());
                }
                config.hold_threshold_ms = ms;
            }
            "--tap-record" => {
                config.tap_records = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("tap to record is either on or off".to_string()),
                }
            }
            "--insert" => config.insert_mode = crate::insert::check_mode(&value)?,
            "--start-hidden" => {
                config.start_hidden = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("starting hidden is either on or off".to_string()),
                }
            }
            "--fillers" => {
                let mut kept: Vec<String> = Vec::new();
                for filler in value.split(',') {
                    if filler.trim().is_empty() {
                        continue;
                    }
                    let word = crate::cleanup::check_filler(filler)?;
                    if !kept.contains(&word) {
                        kept.push(word);
                    }
                }
                config.fillers = kept;
            }
            "--write" => {
                if value.is_empty() || value == "off" {
                    config.write.clear();
                } else if config::check_language(&value) {
                    config.write = value;
                } else {
                    return Err(
                        "the translation language needs a two letter code, or off".to_string()
                    );
                }
            }
            "--from" => config.from = value,
            "--to" => config.to = value,
            "--languages" => {
                config.languages = crate::language::check_list(&crate::language::split(&value))?
            }
            "--auto-language" => {
                config.auto_language = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("the language detection is either on or off".to_string()),
                }
            }
            "--shortcut" => config.shortcut = parlo_core::Shortcut::parse(&value)?.text(),
            "--port" => {
                config.port = value
                    .parse()
                    .map_err(|_| "port must be a number".to_string())?
            }
            "--channel" => config.update_channel = update::check_channel(&value)?,
            "--share" => {
                config.share = match value.as_str() {
                    "on" | "true" | "yes" => true,
                    "off" | "false" | "no" => false,
                    _ => return Err("share is either on or off".to_string()),
                }
            }
            "--pin" => config.share_pin = parlo_core::settings::check_pin(&value)?,
            "--remote-url" => config.remote_url = remote::check_url(&value)?,
            "--remote-token" => config.remote_token = value,
            "--remote-ca" => config.remote_ca = value,
            "--chunk" => {
                let seconds: u32 = value
                    .trim_end_matches('s')
                    .parse()
                    .map_err(|_| "the long recording block is a number of seconds".to_string())?;
                config.chunk = crate::chunk::check(seconds)?;
            }
            "--share-port" => {
                config.share_port = value
                    .parse()
                    .map_err(|_| "the share port must be a number".to_string())?;
                if config.share_port < 1024 {
                    return Err("the share port must be 1024 or higher".to_string());
                }
            }
            "--device" => {
                config.device = Some(
                    value
                        .parse()
                        .map_err(|_| "device must be a number".to_string())?,
                )
            }
            other => return Err(format!("unknown option: {other}")),
        }
        written = true;
        index += 1;
    }

    if written {
        if config.share && config.share_pin.is_empty() {
            return Err("set a PIN with --pin before sharing this computer".to_string());
        }
        set_direction(&config.from, &config.to)?;
        let path = config::save(&config)?;
        println!("written {}", path.display());
    } else {
        println!("file       {}", config::path().display());
    }
    println!("  engine   {}", config.engine);
    println!("  stt      {}", config.stt);
    println!("  from     {}", config.from);
    println!("  to       {}", config.to);
    println!(
        "  detect   {}",
        if config.auto_language { "on" } else { "off" }
    );
    println!("  prefers  {}", config.preferred_languages().join(", "));
    println!("  shortcut {}", config.shortcut);
    println!("  chunk    {} s", config.chunk);
    println!("  infer    {}", config.inference);
    println!("  vad      {}", config.vad);
    if config.microphone.is_empty() {
        println!("  mic      the system default");
    } else {
        println!("  mic      {}", config.microphone);
    }
    println!("  always   {}", if config.always_on { "on" } else { "off" });
    println!(
        "  space    {}",
        if config.trailing_space { "on" } else { "off" }
    );
    println!("  send     {}", if config.submit { "on" } else { "off" });
    println!(
        "  mute     {}",
        if config.mute_playing { "on" } else { "off" }
    );
    println!(
        "  dictate  {} (fillers {}, corrections {}, terms {}, compact island {}, echo-cancel {})",
        if config.dictation_enabled {
            "on"
        } else {
            "off"
        },
        if config.remove_fillers { "on" } else { "off" },
        if config.apply_corrections {
            "on"
        } else {
            "off"
        },
        if config.preserve_technical {
            "on"
        } else {
            "off"
        },
        if config.compact_island { "on" } else { "off" },
        if config.echo_cancel { "on" } else { "off" },
    );
    if config.hold_threshold_ms == 0 {
        println!("  tap      off");
    } else {
        println!("  tap      {} ms", config.hold_threshold_ms);
    }
    println!(
        "  tap      record on a tap: {}",
        if config.tap_records { "on" } else { "off" }
    );
    println!("  insert   {}", config.insert_mode);
    println!(
        "  hidden   {}",
        if config.start_hidden { "on" } else { "off" }
    );
    if config.fillers.is_empty() {
        println!("  fillers  none");
    } else {
        println!("  fillers  {}", config.fillers.join(", "));
    }
    if config.write.is_empty() {
        println!("  write    off");
    } else {
        println!("  write    {}", config.write);
    }
    println!("  port     {}", config.port);
    println!("  channel  {}", config.update_channel);
    if config.share {
        println!("  share    on, port {}", config.share_port);
    } else {
        println!("  share    off");
    }
    if config.remote_url.is_empty() {
        println!("  remote   off");
    } else {
        println!("  remote   {}", config.remote_url);
    }
    println!("  locale   {}", config.locale);
    match config.device {
        Some(device) => println!("  device   {device}"),
        None => println!("  device   the system default"),
    }
    Ok(())
}
