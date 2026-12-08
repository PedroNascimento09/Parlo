// SPDX-License-Identifier: AGPL-3.0-only
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const DEFAULT_ENGINE_DIR: &str = "engines/cascade";

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Line {
    pub start: f64,
    pub end: f64,
    pub source: String,
    pub translated: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub voice: Option<String>,
    #[serde(default)]
    pub speaker: Option<String>,
    #[serde(default)]
    pub engine: Option<String>,
    #[serde(default)]
    pub slot_end: Option<f64>,
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub issues: Vec<String>,
    #[serde(default)]
    pub failed: bool,
    #[serde(default)]
    pub failure: Option<String>,
    #[serde(default)]
    pub skipped: bool,
    #[serde(default)]
    pub cached: bool,
    #[serde(default = "one")]
    pub tempo: f64,
    #[serde(default)]
    pub dropped: u32,
    #[serde(default)]
    pub capped: bool,
    /// How long the line really reads, measured from the audio it produced.
    #[serde(default)]
    pub seconds: f64,
    /// The rendered length minus the slot it was given, in milliseconds.
    #[serde(default)]
    pub drift_ms: Option<i64>,
    /// `clean`, `overrun`, `short` or `failed`, decided by the numbers above.
    #[serde(default)]
    pub verdict: Option<String>,
}

fn one() -> f64 {
    1.0
}

#[derive(Deserialize)]
pub struct Export {
    pub format: String,
    pub label: String,
    pub path: String,
}

#[derive(Deserialize)]
pub struct Dub {
    pub out: String,
    pub srt: String,
    pub seconds: f64,
    pub lines: Vec<Line>,
    #[serde(default)]
    pub engine: String,
    #[serde(default)]
    pub voices: Vec<String>,
    #[serde(default)]
    pub exports: Vec<Export>,
    #[serde(default)]
    pub separation: String,
    /// What the retiming stage did: the timeline's length and, per line, the
    /// slot, the audio it started from and the drift it still carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retime: Option<crate::retime::Retime>,
    #[serde(default)]
    pub separation_note: Option<String>,
}

pub struct Request<'a> {
    pub source: &'a Path,
    pub from: &'a str,
    pub to: &'a str,
    pub out: Option<PathBuf>,
    pub srt: Option<PathBuf>,
    pub cues: Option<PathBuf>,
    pub track: Option<PathBuf>,
    pub lines_dir: Option<PathBuf>,
    pub work: Option<PathBuf>,
    pub report: Option<PathBuf>,
    pub previous: Option<PathBuf>,
    pub retry: Option<String>,
    pub skip: Option<String>,
    pub keep_background: bool,
    pub clean_voice: bool,
    pub duck_floor: Option<f64>,
    pub timing: &'a str,
    pub fastest: f64,
    pub slowest: f64,
}

mod takes;
pub(crate) use takes::*;
mod reports;
pub(crate) use reports::*;
mod running;
pub(crate) use running::*;
mod lines;
pub(crate) use lines::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!("parlo-{name}-{}", std::process::id()));
        fs::remove_dir_all(&directory).ok();
        fs::create_dir_all(&directory).expect("a scratch directory");
        directory
    }

    #[test]
    fn a_line_is_judged_by_the_audio_it_produced() {
        let mut report: LinesReport = serde_json::from_str(
            r#"{"seconds": 3.0, "rendered": 4, "cached": 0, "failed": 0, "lines": [
                {"start": 0.0, "end": 2.0, "source": "a", "translated": "a", "seconds": 2.05},
                {"start": 2.0, "end": 4.0, "source": "b", "translated": "b", "seconds": 2.9},
                {"start": 4.0, "end": 6.0, "source": "c", "translated": "c", "seconds": 1.1},
                {"start": 6.0, "end": 8.0, "source": "d", "translated": "d", "failed": true}
            ]}"#,
        )
        .expect("a report");
        report.annotate();
        assert_eq!(report.qc.clean, 1);
        assert_eq!(report.qc.overrun, 1);
        assert_eq!(report.qc.short, 1);
        assert_eq!(report.qc.failed, 1);
        assert_eq!(report.lines[0].drift_ms, Some(50));
        assert_eq!(report.lines[1].verdict.as_deref(), Some("overrun"));
        assert_eq!(report.lines[2].drift_ms, Some(-900));
        assert_eq!(report.lines[3].drift_ms, None);
        report.annotate();
        assert_eq!(report.qc.overrun, 1, "a second pass changes nothing");
    }

    #[test]
    fn keeps_plain_names_and_drops_paths() {
        assert_eq!(safe_name("video.mp4"), "video.mp4");
        assert_eq!(safe_name("../../etc/passwd"), "passwd");
        assert_eq!(safe_name("C:\\Users\\pedro\\clip.mov"), "clip.mov");
    }

    #[test]
    fn replaces_unsafe_characters() {
        assert_eq!(safe_name("a<b>c?.mkv"), "a_b_c_.mkv");
        assert_eq!(safe_name("olá.mp4"), "ol_.mp4");
    }

    #[test]
    fn never_returns_an_empty_name() {
        assert_eq!(safe_name(".."), "file");
        assert_eq!(safe_name(""), "file");
        assert_eq!(safe_name("/"), "file");
    }

    #[test]
    fn accepts_every_timing_mode_with_sane_limits() {
        for mode in TIMING_MODES {
            assert!(check_timing(mode, 1.25, 0.9).is_ok());
        }
    }

    #[test]
    fn refuses_an_unknown_mode_and_bad_limits() {
        assert!(check_timing("fast", 1.25, 0.9)
            .unwrap_err()
            .contains("timing"));
        assert!(check_timing("smart-fit", 0.5, 0.9)
            .unwrap_err()
            .contains("fastest"));
        assert!(check_timing("smart-fit", 1.25, 1.5)
            .unwrap_err()
            .contains("slowest"));
        assert!(check_timing("smart-fit", f64::NAN, 0.9).is_err());
    }

    #[test]
    fn clones_only_when_the_engine_and_both_models_are_there() {
        assert!(clones_speakers("en", true, true, true));
        assert!(!clones_speakers("pt", true, true, true));
        assert!(!clones_speakers("en", false, true, true));
        assert!(!clones_speakers("en", true, false, true));
        assert!(!clones_speakers("en", true, true, false));
    }

    fn line(voice: Option<&str>) -> Line {
        Line {
            start: 0.0,
            end: 1.0,
            source: "Olá.".to_string(),
            translated: "Hello.".to_string(),
            voice: voice.map(str::to_string),
            ..Line::default()
        }
    }

    #[test]
    fn the_report_says_which_engine_and_voice_played() {
        let mut lines = vec![
            line(Some("pt_PT-tugão-medium")),
            line(Some("voice-pt")),
            line(None),
        ];
        let used = record_voices(&mut lines, "piper").unwrap();
        assert_eq!(lines[0].engine.as_deref(), Some("piper"));
        assert_eq!(lines[1].engine.as_deref(), Some("piper"));
        assert_eq!(lines[2].engine, None);
        assert_eq!(used, vec!["voice-pt".to_string()]);
    }

    #[test]
    fn a_line_in_a_voice_the_engine_lacks_names_both() {
        let mut lines = vec![line(Some("pt_BR-cadu-medium"))];
        let refused = record_voices(&mut lines, "piper").unwrap_err();
        assert!(refused.contains("piper"), "{refused}");
        assert!(refused.contains("pt_BR-cadu-medium"), "{refused}");
    }

    #[test]
    fn a_target_language_the_engine_cannot_read_is_refused_before_it_starts() {
        let refused = crate::voice::for_language("piper", "ja").unwrap_err();
        assert!(refused.contains("ja"), "{refused}");
    }

    #[test]
    fn a_floor_outside_the_range_is_refused_before_a_render_starts() {
        assert_eq!(floor_argument(0.2).as_deref(), Ok("0.2"));
        assert_eq!(floor_argument(0.0).as_deref(), Ok("0"));
        assert!(floor_argument(1.5).is_err());
        assert!(floor_argument(-0.1).is_err());
        assert!(floor_argument(f64::NAN).is_err());
        assert!(parse_floor("half").is_err());
        assert_eq!(parse_floor(" 0.2 ").as_ref().copied(), Ok(0.2));
    }

    #[test]
    fn a_promoted_take_is_what_the_next_mix_reads() {
        let directory = scratch("takes");
        fs::write(directory.join("l1.wav"), b"old").unwrap();
        fs::write(directory.join("l1-take-1.wav"), b"new").unwrap();
        let takes = promote_take(&directory, "l1.wav", 1).expect("a promotion");
        assert_eq!(fs::read(directory.join("l1.wav")).unwrap(), b"new");
        assert_eq!(
            fs::read(directory.join("l1-take-2.wav")).unwrap(),
            b"old",
            "the reading that was active is kept, not overwritten"
        );
        assert_eq!(
            takes.iter().map(|take| take.number).collect::<Vec<u32>>(),
            [0, 1, 2],
            "the promoted reading is active and both readings stay listed"
        );
        assert!(takes[0].active);
        assert!(!takes[1].active);
        assert!(!takes[2].active);
        fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn a_line_without_takes_keeps_the_reading_it_has() {
        let directory = scratch("no-takes");
        fs::write(directory.join("l1.wav"), b"only").unwrap();
        let readings = takes(&directory, "l1.wav");
        assert_eq!(readings.len(), 1);
        assert_eq!(readings[0].number, 0);
        assert!(readings[0].active);
        assert!(promote_take(&directory, "l1.wav", 1).is_err());
        assert!(promote_take(&directory, "../l1.wav", 1).is_err());
        assert_eq!(fs::read(directory.join("l1.wav")).unwrap(), b"only");
        fs::remove_dir_all(&directory).ok();
    }
}
