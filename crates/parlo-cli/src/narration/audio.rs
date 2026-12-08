use super::*;

pub fn check_audio(wave: &Wav, rate: u32) -> Result<(f32, f32, f32), String> {
    let seconds = wave.samples.len() as f32 / rate as f32;
    if seconds < MIN_SECONDS {
        return Err(format!(
            "the engine wrote {seconds:.2} seconds of audio, and a narration needs at least {MIN_SECONDS}"
        ));
    }
    if seconds > MAX_SECONDS {
        return Err(format!(
            "the engine wrote {seconds:.0} seconds of audio, longer than the {MAX_SECONDS:.0} a run allows"
        ));
    }
    let peak = wave
        .samples
        .iter()
        .fold(0.0_f32, |loudest, sample| loudest.max(sample.abs()));
    if peak < MIN_PEAK {
        return Err(format!(
            "the engine wrote near silence: the loudest sample is at {peak:.3}, and a narration needs {MIN_PEAK}"
        ));
    }
    let frame = (rate / (1_000 / FRAME_MS)).max(1) as usize;
    let frames: Vec<&[f32]> = wave.samples.chunks(frame).collect();
    let voiced = frames
        .iter()
        .filter(|samples| rms(samples) >= QUIET)
        .count();
    let speech = if frames.is_empty() {
        0.0
    } else {
        voiced as f32 / frames.len() as f32
    };
    if speech < MIN_SPEECH {
        return Err(format!(
            "only {:.0} of every 100 frames carry a voice, and a narration needs {:.0}",
            speech * 100.0,
            MIN_SPEECH * 100.0
        ));
    }
    Ok((seconds, peak, speech))
}

pub(crate) fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let power = samples.iter().map(|sample| sample * sample).sum::<f32>();
    (power / samples.len() as f32).sqrt()
}

pub(crate) fn part_path(out: &Path) -> PathBuf {
    let name = out
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "narration.wav".to_string());
    out.with_file_name(format!(".{name}.part.wav"))
}

pub(crate) fn text_file_for(out: &Path) -> PathBuf {
    let name = out
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "narration.wav".to_string());
    out.with_file_name(format!(".{name}.text"))
}

pub(crate) fn script_path() -> PathBuf {
    let root = match std::env::var("PARLO_TTS_ROOT") {
        Ok(directory) => PathBuf::from(directory),
        Err(_) => Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
    };
    root.join("engines/tts-pocket/say.py")
}

pub(crate) fn python() -> PathBuf {
    if let Ok(configured) = std::env::var("PARLO_PYTHON") {
        return PathBuf::from(configured);
    }
    for candidate in [".venv/Scripts/python.exe", ".venv/bin/python"] {
        let path = PathBuf::from(candidate);
        if path.is_file() {
            return path;
        }
    }
    PathBuf::from("python")
}

pub fn skipped_cloning() -> &'static str {
    "cloning was skipped: the voice cloning weights sit behind an automatic gate on huggingface.co/kyutai/pocket-tts that no free account on this machine has accepted, so this run used a catalogue voice"
}
