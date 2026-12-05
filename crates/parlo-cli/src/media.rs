//! Trimming, converting and levelling one file, with ffmpeg doing the sample
//! work. These are the three verbs a studio asks for first, and each one refuses
//! by name instead of failing inside the encoder.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::provenance;

pub const FORMATS: [&str; 4] = ["wav", "flac", "mp3", "ogg"];

fn checked_input(input: &Path) -> Result<(), String> {
    let meta = fs::metadata(input)
        .map_err(|error| format!("there is no file at {}: {error}", input.display()))?;
    if !meta.is_file() {
        return Err(format!("{} is not a file", input.display()));
    }
    Ok(())
}

fn output_for(input: &Path, suffix: &str, extension: &str) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "audio".to_string());
    let name = format!("{stem}-{suffix}.{extension}");
    match input.parent() {
        Some(folder) => folder.join(name),
        None => PathBuf::from(name),
    }
}

fn codec(format: &str) -> Result<(&'static str, &'static str), String> {
    match format {
        "wav" => Ok(("pcm_s16le", "audio/wav")),
        "flac" => Ok(("flac", "audio/flac")),
        "mp3" => Ok(("libmp3lame", "audio/mpeg")),
        "ogg" => Ok(("libvorbis", "audio/ogg")),
        other => Err(format!(
            "there is no {} writer here; ask for one of {}",
            other,
            FORMATS.join(", ")
        )),
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let output = Command::new("ffmpeg")
        .args(args)
        .output()
        .map_err(|error| format!("cannot start ffmpeg: {error}"))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        let line = detail
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("ffmpeg failed");
        return Err(format!("ffmpeg could not finish: {}", line.trim()));
    }
    Ok(())
}

fn finish(output: &Path, operation: &str, source: &Path) -> Result<PathBuf, String> {
    let _ = provenance::stamp(output, operation, Some(source));
    Ok(output.to_path_buf())
}

pub fn trim(
    input: &Path,
    start_ms: u64,
    end_ms: u64,
    output: Option<&Path>,
) -> Result<PathBuf, String> {
    checked_input(input)?;
    if end_ms <= start_ms {
        return Err(format!(
            "the end ({end_ms} ms) must come after the start ({start_ms} ms)"
        ));
    }
    let out = match output {
        Some(path) => path.to_path_buf(),
        None => output_for(input, &format!("trim-{start_ms}-{end_ms}"), "wav"),
    };
    let mut args: Vec<String> = vec![
        "-nostdin".into(),
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-ss".into(),
        format!("{:.3}", start_ms as f64 / 1000.0),
        "-to".into(),
        format!("{:.3}", end_ms as f64 / 1000.0),
        "-i".into(),
        input.to_string_lossy().to_string(),
    ];
    let (writer, _) = codec("wav")?;
    args.extend([
        "-c:a".into(),
        writer.into(),
        out.to_string_lossy().to_string(),
    ]);
    run(&args)?;
    finish(&out, "trim", input)
}

pub fn convert(input: &Path, format: &str, output: Option<&Path>) -> Result<PathBuf, String> {
    checked_input(input)?;
    let (writer, _) = codec(format)?;
    let out = match output {
        Some(path) => path.to_path_buf(),
        None => output_for(input, "converted", format),
    };
    let args: Vec<String> = vec![
        "-nostdin".into(),
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        input.to_string_lossy().to_string(),
        "-c:a".into(),
        writer.into(),
        out.to_string_lossy().to_string(),
    ];
    run(&args)?;
    finish(&out, "convert", input)
}

pub fn normalise(input: &Path, output: Option<&Path>) -> Result<PathBuf, String> {
    checked_input(input)?;
    let out = match output {
        Some(path) => path.to_path_buf(),
        None => output_for(input, "normalised", "wav"),
    };
    let (writer, _) = codec("wav")?;
    let args: Vec<String> = vec![
        "-nostdin".into(),
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        input.to_string_lossy().to_string(),
        "-af".into(),
        "loudnorm=I=-16:TP=-1.5:LRA=11".into(),
        "-c:a".into(),
        writer.into(),
        out.to_string_lossy().to_string(),
    ];
    run(&args)?;
    finish(&out, "normalise", input)
}
