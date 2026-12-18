use super::*;

pub(super) fn serve_command(args: &[String]) -> Result<(), String> {
    let stored = config::load();
    let mut port = stored.port;
    let mut token = None;
    let mut certificate = None;
    let mut key = None;
    let mut engine = stored.engine.clone();
    let mut stt = stored.stt.clone();
    let mut from = stored.from.clone();
    let mut to = stored.to.clone();
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--from" => {
                index += 1;
                from = args.get(index).cloned().ok_or("--from needs a value")?;
            }
            "--to" => {
                index += 1;
                to = args.get(index).cloned().ok_or("--to needs a value")?;
            }
            "--port" => {
                index += 1;
                port = args
                    .get(index)
                    .ok_or("--port needs a value")?
                    .parse()
                    .map_err(|_| "port must be a number".to_string())?;
            }
            "--token" => {
                index += 1;
                token = Some(args.get(index).ok_or("--token needs a value")?.clone());
            }
            "--tls-cert" => {
                index += 1;
                certificate = Some(std::path::PathBuf::from(
                    args.get(index).ok_or("--tls-cert needs a value")?,
                ));
            }
            "--tls-key" => {
                index += 1;
                key = Some(std::path::PathBuf::from(
                    args.get(index).ok_or("--tls-key needs a value")?,
                ));
            }
            "--engine" => {
                index += 1;
                engine = args.get(index).cloned().ok_or("--engine needs a value")?;
            }
            "--stt" => {
                index += 1;
                stt = args.get(index).cloned().ok_or("--stt needs a value")?;
            }
            other => return Err(format!("unknown option: {other}")),
        }
        index += 1;
    }

    set_direction(&from, &to)?;
    config::check_stt(&stt)?;
    let token = match token {
        Some(token) => token,
        None => match std::env::var("PARLO_TOKEN") {
            Ok(token) if !token.trim().is_empty() => token,
            _ => serve::new_token()?,
        },
    };
    match (certificate, key) {
        (Some(certificate), Some(key)) => serve::run_tls(
            port,
            token,
            serve::TlsFiles { certificate, key },
            engine,
            stt,
            from,
            to,
        ),
        (None, None) => serve::run(port, token, engine, stt, from, to),
        _ => Err("--tls-cert and --tls-key go together".to_string()),
    }
}

pub(super) fn remote_command(args: &[String]) -> Result<(), String> {
    let file = args.first().ok_or("remote needs a 16 kHz mono wav file")?;
    let bytes = std::fs::read(file).map_err(|error| format!("{file}: {error}"))?;
    let config = config::load();
    let answer = remote::post(&config, "/translate", "audio/wav", &bytes)?;
    if answer.status != 200 {
        return Err(format!(
            "the remote backend answered {}: {}",
            answer.status,
            String::from_utf8_lossy(&answer.body).trim()
        ));
    }
    let transcript = answer
        .headers
        .iter()
        .find(|(name, _)| name == "x-parlo-transcript")
        .and_then(|(_, value)| {
            use base64::Engine as _;
            base64::engine::general_purpose::STANDARD.decode(value).ok()
        })
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    if transcript.is_empty() {
        println!("{} bytes of audio returned", answer.body.len());
    } else {
        println!("{transcript}");
    }
    Ok(())
}

pub(super) fn update_command(args: &[String]) -> Result<(), String> {
    let mut check = false;
    let mut rollback = false;
    for argument in args {
        match argument.as_str() {
            "--check" => check = true,
            "--rollback" => rollback = true,
            other => return Err(format!("unknown option: {other}")),
        }
    }
    if check && rollback {
        return Err("choose either --check or --rollback".to_string());
    }
    if rollback {
        update::rollback()?;
        println!("  restoring the previous version one second after this exits");
        return Ok(());
    }

    let latest = update::latest()?;
    if !update::is_newer(VERSION, &latest.version) {
        println!(
            "parlo {VERSION} is up to date, the latest release is {}",
            latest.version
        );
        return Ok(());
    }

    println!("parlo {VERSION} can update to {}", latest.version);
    if !latest.notes_url.is_empty() {
        println!("  notes      {}", latest.notes_url);
    }
    if check {
        return Ok(());
    }

    let staging = update::install(&latest)?;
    println!("  staged     {}", staging.display());
    update::schedule_replacement(&staging)?;
    println!("  replacing every program one second after this exits");
    Ok(())
}

pub(super) fn app_command(args: &[String]) -> Result<(), String> {
    let stored = config::load();
    let mut engine = stored.engine.clone();
    let mut stt = stored.stt.clone();
    let mut from = stored.from.clone();
    let mut to = stored.to.clone();
    let mut hidden = false;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--hidden" => hidden = true,
            "--from" => {
                index += 1;
                from = args.get(index).cloned().ok_or("--from needs a value")?;
            }
            "--to" => {
                index += 1;
                to = args.get(index).cloned().ok_or("--to needs a value")?;
            }
            "--port" => {
                return Err(
                    "the Parlo window picks its own port; use parlo serve --port for the local api"
                        .to_string(),
                )
            }
            "--engine" => {
                index += 1;
                engine = args.get(index).cloned().ok_or("--engine needs a value")?;
            }
            "--stt" => {
                index += 1;
                stt = args.get(index).cloned().ok_or("--stt needs a value")?;
            }
            other => return Err(format!("unknown option: {other}")),
        }
        index += 1;
    }

    set_direction(&from, &to)?;
    config::check_stt(&stt)?;
    let mut current = config::load();
    if current.engine != engine || current.stt != stt {
        current.engine = engine;
        current.stt = stt;
        config::save(&current)?;
    }

    let window = install::window_binary().ok_or_else(|| {
        "the Parlo window is not beside this program; install the latest release".to_string()
    })?;
    let mut command = crate::quiet::command(&window);
    if hidden || stored.start_hidden {
        command.arg("--hidden");
    }
    command
        .spawn()
        .map_err(|error| format!("cannot open {}: {error}", window.display()))?;
    Ok(())
}

pub(super) fn retention_command(args: &[String]) -> Result<(), String> {
    let mut days: u64 = 30;
    let mut apply = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--days" => {
                index += 1;
                days = args
                    .get(index)
                    .ok_or("--days needs a number")?
                    .parse()
                    .map_err(|_| "--days needs a number".to_string())?;
            }
            "--apply" => apply = true,
            other => {
                return Err(format!(
                    "unknown option {other}; usage: parlo retention [--days N] [--apply]"
                ))
            }
        }
        index += 1;
    }
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default();
    let cutoff = retention::cutoff_ms(days, now_ms)?;
    let stale = retention::stale(&crate::meeting::list(), cutoff);
    if !apply {
        println!(
            "{days} days or older: {} meeting(s) would be deleted",
            stale.len()
        );
        if !stale.is_empty() {
            println!("run the same command with --apply to delete them");
        }
        return Ok(());
    }
    let mut removed = 0;
    for id in &stale {
        crate::meeting::delete(id)?;
        removed += 1;
    }
    println!("{removed} meeting(s) older than {days} days were deleted");
    println!(
        "dictations were not touched: the library keeps the last {} entries",
        crate::history::LIMIT
    );
    Ok(())
}

pub(crate) fn synthetic_speech(sample_rate: u32, duration_ms: u32) -> Vec<f32> {
    let total = (sample_rate as u64 * duration_ms as u64 / 1000) as usize;
    let bursts = [(0.0, 600.0), (800.0, 700.0), (1_700.0, 600.0)];
    let mut samples = vec![0.0; total];

    for (start_ms, length_ms) in bursts {
        let start = (sample_rate as f64 * start_ms / 1000.0) as usize;
        let length = (sample_rate as f64 * length_ms / 1000.0) as usize;
        for offset in 0..length.min(total.saturating_sub(start)) {
            let t = offset as f32 / sample_rate as f32;
            let envelope = (std::f32::consts::PI * offset as f32 / length as f32).sin();
            let voice = (2.0 * std::f32::consts::PI * 140.0 * t).sin()
                + 0.5 * (2.0 * std::f32::consts::PI * 280.0 * t).sin();
            samples[start + offset] = 0.25 * envelope * voice;
        }
    }
    samples
}
