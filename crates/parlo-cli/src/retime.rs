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

mod media;
pub(crate) use media::*;
mod stretch;
pub(crate) use stretch::*;
mod fit;
pub(crate) use fit::*;
mod assemble;
pub(crate) use assemble::*;
mod apply;
pub(crate) use apply::*;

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
