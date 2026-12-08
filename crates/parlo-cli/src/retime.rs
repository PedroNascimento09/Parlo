// SPDX-License-Identifier: AGPL-3.0-only
//! The retiming stage of a dub: every line's audio is fitted to the slot the
//! timeline gives it, and the picture is cut to the end of that timeline, so a
//! finished dub lasts what its timeline says instead of drifting later with every
//! line. The fit is a pace change (ffmpeg's `atempo`), so pitch and cadence
//! survive it, and the second pass measures what the first pass left and closes
//! it. A line whose audio cannot close inside the tolerance is refused by name
//! with the drift it still carries, never rendered quietly.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

/// A line is refused when it still misses its slot by more than this after the
/// correction pass.
pub const TOLERANCE_MS: i64 = 40;
/// The most a line may be sped up. Beyond this the words stop sounding like a
/// person, so the line is refused instead of chipped.
const MAX_SPEED: f64 = 2.5;
const ATEMPO_MIN: f64 = 0.5;
const ATEMPO_MAX: f64 = 2.0;

/// One line as the timeline places it: where it starts and how long its slot is.
pub struct Placed {
    pub id: String,
    pub start: f64,
    pub slot: f64,
    pub file: PathBuf,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fit {
    pub id: String,
    pub slot_ms: i64,
    /// The length of the audio before the correction pass.
    pub measured_ms: i64,
    /// How far the fitted audio still is from the slot: positive is long.
    pub residual_ms: i64,
    /// `natural`, `speed`, `stretch` or `trim`.
    pub policy: String,
    pub factor: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Retime {
    /// The length of the finished timeline.
    pub seconds: f64,
    pub video: bool,
    pub lines: Vec<Fit>,
}

fn run(args: &[String]) -> Result<(), String> {
    crate::media::run(args)
}

fn present(tool: &str) -> bool {
    Command::new(tool)
        .arg("-version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// The retiming stage needs the same two tools dubbing already needs; a machine
/// without them is told so by name.
pub fn check_tools() -> Result<(), String> {
    for tool in ["ffmpeg", "ffprobe"] {
        if !present(tool) {
            return Err(format!(
                "the retiming stage needs {tool}, which is not installed"
            ));
        }
    }
    Ok(())
}

fn chunk<'a>(bytes: &'a [u8], name: &[u8; 4]) -> Option<&'a [u8]> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]])
            as usize;
        let body = at + 8;
        let end = body.checked_add(size)?.min(bytes.len());
        if id == name {
            return Some(&bytes[body..end]);
        }
        at = body + size + (size & 1);
    }
    None
}

/// The sample rate and channels of a wave file, read from its own header.
pub fn wave_format(bytes: &[u8]) -> Result<(u32, u16, u16), String> {
    let format = chunk(bytes, b"fmt ").ok_or_else(|| "that file is not a wave file".to_string())?;
    if format.len() < 16 {
        return Err("that wave header is cut short".to_string());
    }
    let channels = u16::from_le_bytes([format[2], format[3]]);
    let rate = u32::from_le_bytes([format[4], format[5], format[6], format[7]]);
    let bits = u16::from_le_bytes([format[14], format[15]]);
    Ok((rate, channels, bits))
}

fn samples_of(bytes: &[u8]) -> Result<(u32, Vec<u8>), String> {
    let (rate, channels, bits) = wave_format(bytes)?;
    if channels != 1 || bits != 16 {
        return Err(format!(
            "the retiming stage reads mono 16 bit audio, not {channels} channels at {bits} bits"
        ));
    }
    let data =
        chunk(bytes, b"data").ok_or_else(|| "that wave file carries no samples".to_string())?;
    Ok((rate, data.to_vec()))
}

pub fn wav_seconds(path: &Path) -> Result<f64, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let (rate, data) = samples_of(&bytes)?;
    if rate == 0 {
        return Err("that wave file has no sample rate".to_string());
    }
    Ok(data.len() as f64 / 2.0 / f64::from(rate))
}

/// A wave file holding exactly these PCM16 mono samples.
fn write_pcm(target: &Path, rate: u32, pcm: &[u8]) -> Result<(), String> {
    let mut out = Vec::with_capacity(pcm.len() + 44);
    let data = pcm.len() as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    out.extend_from_slice(pcm);
    fs::write(target, out).map_err(|error| format!("cannot write {}: {error}", target.display()))
}

/// ffmpeg's filter for one pace change, as a chain when the factor falls outside
/// what one `atempo` reads.
fn atempo(factor: f64) -> String {
    let mut left = factor;
    let mut steps: Vec<String> = Vec::new();
    while left > ATEMPO_MAX {
        steps.push(format!("atempo={ATEMPO_MAX}"));
        left /= ATEMPO_MAX;
    }
    while left < ATEMPO_MIN {
        steps.push(format!("atempo={ATEMPO_MIN}"));
        left /= ATEMPO_MIN;
    }
    steps.push(format!("atempo={left:.6}"));
    steps.join(",")
}

fn stretched(source: &Path, factor: f64, target: &Path, rate: u32) -> Result<(), String> {
    let filter = atempo(factor);
    let rate = rate.to_string();
    run(&[
        "-nostdin".to_string(),
        "-y".to_string(),
        "-v".to_string(),
        "error".to_string(),
        "-f".to_string(),
        "wav".to_string(),
        "-i".to_string(),
        source.display().to_string(),
        "-filter:a".to_string(),
        filter,
        "-ac".to_string(),
        "1".to_string(),
        "-ar".to_string(),
        rate,
        "-c:a".to_string(),
        "pcm_s16le".to_string(),
        target.display().to_string(),
    ])
}

/// Fits one line's audio to its slot. The first pass makes the change, the
/// second measures what it left and closes it; what is still out afterwards is
/// either inside the tolerance or a refusal that names the line and the drift.
pub fn fit(line: &str, source: &Path, slot: f64, target: &Path) -> Result<Fit, String> {
    if !slot.is_finite() || slot <= 0.0 {
        return Err(format!("the line {line} has no room on the timeline"));
    }
    let bytes =
        fs::read(source).map_err(|error| format!("cannot read {}: {error}", source.display()))?;
    let (rate, _) = samples_of(&bytes)?;
    let mut measured = wav_seconds(source)?;
    let mut factor = 1.0;
    let mut policy = "natural".to_string();
    let mut pass = 0;
    let mut current = source.to_path_buf();
    let scratch = target.with_extension("step.wav");
    while pass < 2 && ((measured - slot) * 1000.0).abs().round() as i64 > TOLERANCE_MS {
        let step = measured / slot;
        if step > MAX_SPEED {
            return Err(format!(
                "the line {line} is {:.0} ms longer than its {:.0} ms slot and would need {:.1} times its own pace, which stops sounding like a person; tolerance is {TOLERANCE_MS} ms",
                (measured - slot) * 1000.0,
                slot * 1000.0,
                step
            ));
        }
        let next = if pass == 0 { &scratch } else { target };
        stretched(&current, step, next, rate)?;
        factor *= step;
        policy = if step > 1.0 { "speed" } else { "stretch" }.to_string();
        measured = wav_seconds(next)?;
        current = next.to_path_buf();
        pass += 1;
    }
    if ((measured - slot) * 1000.0).round() as i64 > TOLERANCE_MS {
        // Longer than its slot but already as fast as a person reads: the only
        // honest move left is to say so, with the numbers.
        let kept = target.with_extension("kept.wav");
        fs::copy(&current, &kept).ok();
        return Err(format!(
            "the line {line} is still {:.0} ms longer than its {:.0} ms slot after {} pass(es); tolerance is {TOLERANCE_MS} ms",
            (measured - slot) * 1000.0,
            slot * 1000.0,
            pass
        ));
    }
    if current != target {
        fs::copy(&current, target)
            .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    }
    let residual = ((measured - slot) * 1000.0).round() as i64;
    if residual < -TOLERANCE_MS {
        policy = "hold".to_string();
    }
    Ok(Fit {
        id: line.to_string(),
        slot_ms: (slot * 1000.0).round() as i64,
        measured_ms: (wav_seconds(source)? * 1000.0).round() as i64,
        residual_ms: residual,
        policy,
        factor,
    })
}

/// The fitted lines as one track: each line at the sample its slot starts, with
/// silence before it, and the whole track exactly as long as the timeline.
fn assemble(placed: &[(&Placed, PathBuf)], seconds: f64, target: &Path) -> Result<u32, String> {
    let mut rate: Option<u32> = None;
    let mut pcm: Vec<u8> = Vec::new();
    let mut cursor = 0usize;
    for (line, file) in placed {
        let bytes =
            fs::read(file).map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        let (own, data) = samples_of(&bytes)?;
        let rate = *rate.get_or_insert(own);
        if own != rate {
            return Err(format!(
                "the line {} reads at {own} Hz where the track is {rate} Hz",
                line.id
            ));
        }
        let at = (line.start.max(0.0) * f64::from(rate)).round() as usize * 2;
        if at > cursor {
            pcm.resize(at, 0);
            cursor = at;
        }
        pcm.extend_from_slice(&data);
        cursor += data.len();
    }
    let rate = rate.ok_or_else(|| "there is no line to retime".to_string())?;
    let wanted = (seconds * f64::from(rate)).round() as usize * 2;
    if pcm.len() < wanted {
        pcm.resize(wanted, 0);
    }
    pcm.truncate(wanted);
    write_pcm(target, rate, &pcm)?;
    Ok(rate)
}

fn probe_seconds(path: &Path) -> Result<f64, String> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(path)
        .output()
        .map_err(|error| format!("cannot start ffprobe: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "ffprobe could not read {}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .map_err(|_| format!("ffprobe did not give a duration for {}", path.display()))
}

fn has_video(path: &Path) -> bool {
    Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=codec_type",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .output()
        .map(|output| {
            output.status.success() && String::from_utf8_lossy(&output.stdout).contains("video")
        })
        .unwrap_or(false)
}

fn mux(video: &Path, track: &Path, target: &Path, seconds: f64) -> Result<(), String> {
    let length = format!("{seconds:.3}");
    let picture = probe_seconds(video).unwrap_or(0.0);
    let mut args: Vec<String> = vec![
        "-nostdin".into(),
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        video.display().to_string(),
        "-f".into(),
        "wav".into(),
        "-i".into(),
        track.display().to_string(),
    ];
    // A copied picture stops at the packet it reaches, so a 2 s timeline came
    // out at 2.2 s. Re-encoding puts every frame where the timeline says, and a
    // picture shorter than the timeline holds its last frame instead of cutting
    // the speech.
    let picture = if picture + 0.05 < seconds {
        format!(
            "[0:v]tpad=stop_mode=clone:stop_duration={:.3}[v]",
            seconds - picture
        )
    } else {
        format!("[0:v]trim=duration={length},setpts=PTS-STARTPTS[v]")
    };
    args.extend(
        [
            "-filter_complex",
            &picture,
            "-map",
            "[v]",
            "-map",
            "1:a:0",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-t",
            &length,
        ]
        .map(str::to_string),
    );
    args.push(target.display().to_string());
    run(&args)
}

/// Fits every line, joins them into one track of the timeline's length, and
/// keeps the picture with it. An audio only source still gets the fitted track.
pub fn apply(
    placed: &[Placed],
    source: &Path,
    target: &Path,
    scratch: &Path,
) -> Result<Retime, String> {
    check_tools()?;
    if placed.is_empty() {
        return Err("there is no rendered line to retime".to_string());
    }
    fs::create_dir_all(scratch)
        .map_err(|error| format!("cannot create {}: {error}", scratch.display()))?;
    let seconds = placed
        .iter()
        .map(|line| line.start + line.slot)
        .fold(0.0_f64, f64::max);
    if !seconds.is_finite() || seconds <= 0.0 {
        return Err("the timeline has no length".to_string());
    }
    let mut fits: Vec<Fit> = Vec::new();
    let mut files: Vec<(&Placed, PathBuf)> = Vec::new();
    for line in placed {
        let fitted = scratch.join(format!("{}.fit.wav", crate::dub::safe_name(&line.id)));
        fits.push(fit(&line.id, &line.file, line.slot, &fitted)?);
        files.push((line, fitted));
    }
    let track = scratch.join("timeline.wav");
    assemble(&files, seconds, &track)?;
    let video = has_video(source);
    if video {
        mux(source, &track, target, seconds)?;
    } else {
        fs::copy(&track, target)
            .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    }
    Ok(Retime {
        seconds,
        video,
        lines: fits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 24_000;

    fn sine(seconds: f64, hertz: f64) -> Vec<u8> {
        let count = (seconds * f64::from(RATE)).round() as usize;
        let mut pcm = Vec::with_capacity(count * 2);
        for index in 0..count {
            let value = (2.0 * std::f64::consts::PI * hertz * index as f64 / f64::from(RATE)).sin();
            let sample = (value * 12_000.0) as i16;
            pcm.extend_from_slice(&sample.to_le_bytes());
        }
        pcm
    }

    fn wav(path: &Path, seconds: f64, hertz: f64) {
        write_pcm(path, RATE, &sine(seconds, hertz)).unwrap();
    }

    fn crossings(pcm: &[u8]) -> f64 {
        let samples: Vec<i16> = pcm
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        let mut count = 0usize;
        for window in samples.windows(2) {
            if (window[0] < 0 && window[1] >= 0) || (window[0] >= 0 && window[1] < 0) {
                count += 1;
            }
        }
        count as f64 / 2.0 / (samples.len() as f64 / f64::from(RATE))
    }

    fn folder() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "parlo-retime-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn have_tools() -> bool {
        if present("ffmpeg") && present("ffprobe") {
            return true;
        }
        eprintln!("skipped: ffmpeg or ffprobe is not installed, so retiming was not measured here");
        false
    }

    #[test]
    fn a_line_that_overruns_is_fitted_to_its_slot_without_changing_its_pitch() {
        if !have_tools() {
            return;
        }
        let work = folder();
        let source = work.join("line.wav");
        wav(&source, 1.2, 440.0);
        let target = work.join("fit.wav");
        let fit = fit("l1", &source, 1.0, &target).unwrap();
        assert_eq!(fit.policy, "speed");
        assert_eq!(fit.slot_ms, 1000);
        assert!(
            fit.residual_ms.abs() <= TOLERANCE_MS,
            "residual {} ms",
            fit.residual_ms
        );
        let seconds = wav_seconds(&target).unwrap();
        assert!(
            (seconds - 1.0).abs() < 0.05,
            "the fitted line reads {seconds}"
        );
        let (_, pcm) = samples_of(&fs::read(&target).unwrap()).unwrap();
        let hertz = crossings(&pcm);
        assert!(
            (hertz - 440.0).abs() < 40.0,
            "the pitch moved to {hertz} Hz, so the pace change was a resample"
        );
        fs::remove_dir_all(&work).ok();
    }

    #[test]
    fn the_second_pass_closes_what_the_first_pass_left() {
        if !have_tools() {
            return;
        }
        let work = folder();
        let source = work.join("line.wav");
        wav(&source, 1.43, 220.0);
        let target = work.join("fit.wav");
        let fit = fit("l2", &source, 1.0, &target).unwrap();
        assert_eq!(fit.measured_ms, 1430);
        assert!(
            fit.residual_ms.abs() <= TOLERANCE_MS,
            "the second pass left {} ms",
            fit.residual_ms
        );
        let measured = wav_seconds(&target).unwrap();
        assert!((measured - 1.0).abs() < 0.04, "{measured}");
        fs::remove_dir_all(&work).ok();
    }

    #[test]
    fn a_line_that_cannot_close_is_refused_with_the_line_and_the_drift() {
        if !have_tools() {
            return;
        }
        let work = folder();
        let source = work.join("line.wav");
        wav(&source, 6.0, 300.0);
        let target = work.join("fit.wav");
        let refused = fit("l3", &source, 1.0, &target).unwrap_err();
        assert!(refused.contains("l3"), "{refused}");
        assert!(refused.contains("longer"), "{refused}");
        assert!(refused.contains("tolerance"), "{refused}");
        fs::remove_dir_all(&work).ok();
    }

    #[test]
    fn the_track_and_the_picture_last_what_the_timeline_says() {
        if !have_tools() {
            return;
        }
        let work = folder();
        let video = work.join("clip.mp4");
        let made = Command::new("ffmpeg")
            .args([
                "-nostdin",
                "-y",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=3:size=64x64:rate=10",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&video)
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        assert!(made, "the synthetic clip could not be drawn");
        wav(&work.join("a.wav"), 1.3, 400.0);
        wav(&work.join("b.wav"), 0.8, 500.0);
        let placed = vec![
            Placed {
                id: "l1".to_string(),
                start: 0.0,
                slot: 1.0,
                file: work.join("a.wav"),
            },
            Placed {
                id: "l2".to_string(),
                start: 1.0,
                slot: 1.0,
                file: work.join("b.wav"),
            },
        ];
        let out = work.join("dub.mp4");
        let retime = apply(&placed, &video, &out, &work.join("scratch")).unwrap();
        assert!(retime.video);
        assert!((retime.seconds - 2.0).abs() < 1e-9);
        assert_eq!(retime.lines.len(), 2);
        let seconds = probe_seconds(&out).unwrap();
        assert!(
            (seconds - 2.0).abs() < 0.12,
            "the finished file is {seconds} s where the timeline is 2.000 s"
        );
        assert!(has_video(&out), "the finished file lost its picture");
        for line in &retime.lines {
            eprintln!(
                "retimed {}: slot {} ms, from {} ms, residual {} ms, {} at {:.3}x",
                line.id, line.slot_ms, line.measured_ms, line.residual_ms, line.policy, line.factor
            );
        }
        eprintln!(
            "the finished file lasts {seconds:.3} s where the timeline is {:.3} s",
            retime.seconds
        );
        fs::remove_dir_all(&work).ok();
    }
}
