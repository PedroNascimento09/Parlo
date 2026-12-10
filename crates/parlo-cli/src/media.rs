// SPDX-License-Identifier: AGPL-3.0-only
//! Trimming, converting, levelling and cleaning one file, with ffmpeg doing the
//! sample work. These are the verbs a studio asks for first, and each one
//! refuses by name instead of failing inside the encoder.

use std::fs;
use std::path::{Path, PathBuf};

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

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let output = crate::quiet::command("ffmpeg")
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

/// The voice with the background noise taken out, as one file. This is the
/// voice isolator lite: ffmpeg's adaptive noise reduction, which estimates
/// the noise from the recording itself and keeps speech. It is a filter, not
/// a model, and it says so in every answer.
pub fn denoise(input: &Path, output: Option<&Path>) -> Result<PathBuf, String> {
    checked_input(input)?;
    let out = match output {
        Some(path) => path.to_path_buf(),
        None => output_for(input, "denoised", "wav"),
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
        "afftdn=nr=12".into(),
        "-c:a".into(),
        writer.into(),
        out.to_string_lossy().to_string(),
    ];
    run(&args)?;
    finish(&out, "denoise", input)
}

/// The voice and the background of one recording, as two files.
#[derive(Debug)]
pub struct Separated {
    pub vocals: PathBuf,
    pub background: PathBuf,
    pub note: String,
}

const ENGINE_DIR: &str = "engines/cascade";

/// Where the stems go when a caller does not say: beside the recording, in a
/// folder named after it.
pub fn stems_dir(input: &Path) -> PathBuf {
    let name = input
        .file_stem()
        .map(|stem| format!("{}-stems", stem.to_string_lossy()))
        .unwrap_or_else(|| "stems".to_string());
    match input.parent() {
        Some(folder) => folder.join(name),
        None => PathBuf::from(name),
    }
}

fn engine_directory() -> PathBuf {
    std::env::var("PARLO_CASCADE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(ENGINE_DIR))
}

/// The separator's weights are not covered by its MIT code licence: the author
/// states they are for scientific purposes only and they were trained on a
/// non-commercial corpus. Voice separation therefore stays off until a person
/// says so with `PARLO_SEPARATOR_LICENCE=accept-research-only`.
pub const SEPARATOR_LICENCE: &str =
    "voice separation uses the htdemucs weights, which are not MIT: their author says they are for \
     scientific purposes only and cannot be granted for other use. Set \
     PARLO_SEPARATOR_LICENCE=accept-research-only to use them anyway, and keep that use \
     non-commercial";

pub fn separator_allowed() -> bool {
    std::env::var("PARLO_SEPARATOR_LICENCE")
        .map(|value| value.trim() == "accept-research-only")
        .unwrap_or(false)
}

/// Pulls a recording apart into what someone says and what plays under it. The
/// separator ships with the engines; when it or its weights are missing the
/// refusal says so by name instead of half-writing a file, and when the licence
/// of the weights has not been accepted the refusal says that instead.
pub fn separate(source: &Path, out_dir: &Path) -> Result<Separated, String> {
    if !separator_allowed() {
        return Err(SEPARATOR_LICENCE.to_string());
    }
    separate_in(&engine_directory(), source, out_dir)
}

pub fn separate_in(engine_dir: &Path, source: &Path, out_dir: &Path) -> Result<Separated, String> {
    checked_input(source)?;
    let script = engine_dir.join("scripts").join("separation.py");
    if !script.is_file() {
        return Err(format!(
            "cannot find {}; the separator comes with the engines",
            script.display()
        ));
    }
    fs::create_dir_all(out_dir)
        .map_err(|error| format!("cannot create {}: {error}", out_dir.display()))?;
    let stem = source
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "audio".to_string());
    let vocals = out_dir.join(format!("{stem}-vocals.wav"));
    let background = out_dir.join(format!("{stem}-background.wav"));
    let engine_dir = engine_dir
        .canonicalize()
        .map_err(|error| format!("{}: {error}", engine_dir.display()))?;
    let python = crate::sidecar::python_for(&engine_dir);
    let output = crate::quiet::command(&python)
        .arg(&script)
        .arg(source)
        .arg("--vocals")
        .arg(&vocals)
        .arg("--background")
        .arg(&background)
        .current_dir(&engine_dir)
        .env("PYTHONPATH", &engine_dir)
        .output()
        .map_err(|error| {
            format!("cannot start {python}: {error}; install the cascade requirements first")
        })?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        let line = detail
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("the separator stopped");
        return Err(line.trim().to_string());
    }
    let note = serde_json::from_slice::<serde_json::Value>(&output.stdout)
        .ok()
        .and_then(|value| {
            value
                .get("note")
                .and_then(|note| note.as_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "The separator split the recording.".to_string());
    let _ = provenance::stamp(&vocals, "separate-vocals", Some(source));
    let _ = provenance::stamp(&background, "separate-background", Some(source));
    Ok(Separated {
        vocals,
        background,
        note,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!("parlo-{name}-{}", std::process::id()));
        fs::remove_dir_all(&directory).ok();
        fs::create_dir_all(&directory).expect("a scratch directory");
        directory
    }

    #[test]
    fn a_missing_separator_is_named_instead_of_starting_anything() {
        let directory = scratch("no-separator");
        let source = directory.join("song.wav");
        fs::write(&source, b"RIFF").unwrap();
        let refused = separate_in(&directory, &source, &directory.join("out")).unwrap_err();
        assert!(refused.contains("separation.py"), "{refused}");
        assert!(!directory.join("out").exists(), "nothing was created");
        fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn a_recording_that_is_not_there_is_refused_before_the_separator() {
        let directory = scratch("no-record");
        let refused = separate_in(
            &directory,
            &directory.join("missing.wav"),
            &directory.join("out"),
        )
        .unwrap_err();
        assert!(refused.contains("missing.wav"), "{refused}");
        fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn both_stems_come_back_from_the_script_the_render_starts() {
        // A stand-in separator covers the contract with the engine: the two
        // arguments, the note it answers and the files the route will serve.
        // The weights are what this cannot cover.
        if crate::quiet::command("python")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let directory = scratch("stems");
        fs::create_dir_all(directory.join("scripts")).unwrap();
        fs::write(
            directory.join("scripts").join("separation.py"),
            r#"import argparse, json
from pathlib import Path
parser = argparse.ArgumentParser()
parser.add_argument("source")
parser.add_argument("--vocals", required=True)
parser.add_argument("--background", required=True)
args = parser.parse_args()
Path(args.vocals).write_bytes(b"voice")
Path(args.background).write_bytes(b"music")
print(json.dumps({"vocals": args.vocals, "background": args.background, "note": "split"}))
"#,
        )
        .unwrap();
        let source = directory.join("song.wav");
        fs::write(&source, b"RIFF").unwrap();
        let done = separate_in(&directory, &source, &directory.join("out")).expect("two stems");
        assert_eq!(fs::read(&done.vocals).unwrap(), b"voice");
        assert_eq!(fs::read(&done.background).unwrap(), b"music");
        assert_eq!(done.note, "split");
        assert!(done.vocals.ends_with("song-vocals.wav"));
        assert!(done.background.ends_with("song-background.wav"));
        fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn a_recording_that_is_not_there_is_refused_before_the_filter() {
        let directory = scratch("no-denoise");
        let refused = denoise(&directory.join("missing.wav"), None).unwrap_err();
        assert!(refused.contains("missing.wav"), "{refused}");
        assert!(!directory.join("missing-denoised.wav").exists());
        fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn the_stems_go_beside_the_recording_when_nobody_says_where() {
        assert_eq!(
            stems_dir(Path::new("C:/audio/take.wav")),
            PathBuf::from("C:/audio/take-stems")
        );
    }
}
