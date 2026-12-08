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

/// The floor the background music drops to under a line, as the render takes
/// it: 0 is silence, 1 leaves it untouched. Anything else is refused before a
/// render starts, so the command line and the API reject the same values.
pub fn floor_argument(floor: f64) -> Result<String, String> {
    if !floor.is_finite() || !(0.0..=1.0).contains(&floor) {
        return Err(format!("the duck floor is between 0 and 1, not {floor}"));
    }
    Ok(format!("{floor}"))
}

/// Reads a floor that arrived as text, in a header or a body, and refuses it the
/// way a render would.
pub fn parse_floor(value: &str) -> Result<f64, String> {
    let floor: f64 = value
        .trim()
        .parse()
        .map_err(|_| format!("the duck floor {value:?} is not a number"))?;
    floor_argument(floor)?;
    Ok(floor)
}

/// A take is one reading of a line kept beside the active one, so a person can
/// listen to both and keep the better one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Take {
    /// Zero is the reading the mix plays; the rest are kept beside it.
    pub number: u32,
    pub name: String,
    pub bytes: u64,
    pub active: bool,
}

/// `<active>` without its extension, with `-take-N` on the end.
pub fn take_name(active: &str, number: u32) -> String {
    let stem = active.strip_suffix(".wav").unwrap_or(active);
    format!("{stem}-take-{number}.wav")
}

fn take_number(active: &str, name: &str) -> Option<u32> {
    let stem = active.strip_suffix(".wav").unwrap_or(active);
    let rest = name.strip_prefix(stem)?.strip_prefix("-take-")?;
    let digits = rest.strip_suffix(".wav")?;
    let number: u32 = digits.parse().ok()?;
    (number > 0).then_some(number)
}

fn safe_audio_name(active: &str, directory: &Path) -> Result<PathBuf, String> {
    if active.is_empty()
        || active.contains('/')
        || active.contains('\\')
        || active.contains("..")
        || !active.ends_with(".wav")
    {
        return Err("the line has an unsafe audio name".to_string());
    }
    Ok(directory.join(active))
}

/// The readings of a line: the one the mix plays first, marked active, then
/// the takes kept beside it, oldest first.
pub fn takes(directory: &Path, active: &str) -> Vec<Take> {
    let mut readings: Vec<Take> = Vec::new();
    if let Ok(data) = fs::metadata(directory.join(active)) {
        readings.push(Take {
            number: 0,
            name: active.to_string(),
            bytes: data.len(),
            active: true,
        });
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return readings;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(number) = take_number(active, &name) else {
            continue;
        };
        let bytes = entry.metadata().map(|data| data.len()).unwrap_or(0);
        readings.push(Take {
            number,
            name,
            bytes,
            active: false,
        });
    }
    readings.sort_by_key(|take| take.number);
    readings
}

/// Puts the chosen take in the place the mix reads, and keeps the reading that
/// was there as the next take, so both are still there afterwards.
pub fn promote_take(directory: &Path, active: &str, chosen: u32) -> Result<Vec<Take>, String> {
    let current = safe_audio_name(active, directory)?;
    if chosen == 0 {
        return Err("that reading is already in the mix".to_string());
    }
    let kept = takes(directory, active);
    let Some(take) = kept.iter().find(|take| take.number == chosen) else {
        return Err(format!("this line has no take {chosen}"));
    };
    let source = directory.join(&take.name);
    if !source.is_file() {
        return Err(format!("take {chosen} is missing from disk"));
    }
    if current.is_file() {
        let next = (kept.iter().map(|take| take.number).max().unwrap_or(0) + 1).max(1);
        fs::rename(&current, directory.join(take_name(active, next)))
            .map_err(|error| format!("cannot keep the current take: {error}"))?;
    }
    fs::copy(&source, &current)
        .map_err(|error| format!("cannot promote take {chosen}: {error}"))?;
    Ok(takes(directory, active))
}

pub struct LinesRequest {
    pub input: PathBuf,
    pub out: PathBuf,
    pub srt: PathBuf,
    pub report: PathBuf,
    pub lines_dir: PathBuf,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LinesReport {
    pub seconds: f64,
    pub rendered: usize,
    pub cached: usize,
    pub failed: usize,
    pub lines: Vec<Line>,
    #[serde(default)]
    pub qc: Qc,
}

/// A line is `overrun` when it reads more than 120 ms longer than its slot, so
/// it will push into the next one, and `short` when it reads more than 400 ms
/// shorter, which leaves the picture silent. Both numbers are the ones a
/// dubbing editor acts on, and they come from the rendered audio, not a guess.
pub const OVERRUN_MS: i64 = 120;
pub const SHORT_MS: i64 = 400;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Qc {
    pub clean: usize,
    pub overrun: usize,
    pub short: usize,
    pub failed: usize,
}

impl LinesReport {
    /// Fills in the drift and the verdict of every line, and the counts above
    /// them. Idempotent: reading a report that already carries them changes
    /// nothing.
    pub fn annotate(&mut self) {
        let mut qc = Qc::default();
        for line in &mut self.lines {
            if line.failed {
                line.drift_ms = None;
                line.verdict = Some("failed".to_string());
                qc.failed += 1;
                continue;
            }
            if line.seconds <= 0.0 {
                line.drift_ms = None;
                line.verdict = None;
                continue;
            }
            let slot_end = line.slot_end.unwrap_or(line.end);
            let planned = slot_end - line.start;
            if !planned.is_finite() || planned <= 0.0 {
                line.drift_ms = None;
                line.verdict = None;
                continue;
            }
            let drift = ((line.seconds - planned) * 1000.0).round() as i64;
            line.drift_ms = Some(drift);
            if drift > OVERRUN_MS {
                line.verdict = Some("overrun".to_string());
                qc.overrun += 1;
            } else if drift < -SHORT_MS {
                line.verdict = Some("short".to_string());
                qc.short += 1;
            } else {
                line.verdict = Some("clean".to_string());
                qc.clean += 1;
            }
        }
        self.qc = qc;
    }
}

pub const TIMING_MODES: [&str; 5] = ["natural", "concise", "smart-fit", "stretch", "lip-sync"];

pub fn check_timing(mode: &str, fastest: f64, slowest: f64) -> Result<(), String> {
    if !TIMING_MODES.contains(&mode) {
        return Err(format!("timing must be one of {}", TIMING_MODES.join(", ")));
    }
    if !fastest.is_finite() || !(1.0..=4.0).contains(&fastest) {
        return Err("fastest must be between 1 and 4".to_string());
    }
    if !slowest.is_finite() || !(0.25..=1.0).contains(&slowest) {
        return Err("slowest must be between 0.25 and 1".to_string());
    }
    Ok(())
}

pub fn run(request: &Request) -> Result<Dub, String> {
    let source = request
        .source
        .canonicalize()
        .map_err(|error| format!("{}: {error}", request.source.display()))?;
    if !source.is_file() {
        return Err(format!("{} is not a file", request.source.display()));
    }
    let here = env::current_dir().map_err(|error| error.to_string())?;
    let absolute = |path: &Option<PathBuf>| -> Option<PathBuf> {
        path.as_ref().map(|path| {
            if path.is_absolute() {
                path.clone()
            } else {
                here.join(path)
            }
        })
    };
    let out = absolute(&request.out);
    let srt = absolute(&request.srt);
    let cues = absolute(&request.cues);
    let track = absolute(&request.track);
    let lines_dir = absolute(&request.lines_dir);
    let work = absolute(&request.work);
    let previous = absolute(&request.previous);
    let report = match absolute(&request.report) {
        Some(path) => path,
        None => env::temp_dir().join(format!("parlo-dub-{}-{}.json", std::process::id(), stamp())),
    };
    let engine_dir = env::var("PARLO_CASCADE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_ENGINE_DIR))
        .canonicalize()
        .map_err(|error| format!("{DEFAULT_ENGINE_DIR}: {error}"))?;
    let script = engine_dir.join("scripts").join("dub.py");
    if !script.is_file() {
        return Err(format!(
            "cannot find {}; run dub from the source checkout",
            script.display()
        ));
    }

    let engine = crate::voice::default_engine()
        .ok_or_else(|| "no speech engine is in this build".to_string())?;
    crate::voice::for_language(engine.id, request.to)?;

    let python = crate::sidecar::python_for(&engine_dir);
    let fastest = request.fastest.to_string();
    let slowest = request.slowest.to_string();
    let mut command = Command::new(&python);
    crate::config::apply_huggingface(&mut command);
    command
        .arg(&script)
        .arg(&source)
        .args(["--from", request.from, "--to", request.to])
        .args(["--timing", request.timing])
        .args(["--fastest", &fastest, "--slowest", &slowest])
        .arg("--json")
        .arg(&report)
        .current_dir(&engine_dir)
        .env("PYTHONPATH", &engine_dir)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    if let Some(out) = &out {
        command.arg("--out").arg(out);
    }
    if let Some(srt) = &srt {
        command.arg("--srt").arg(srt);
    }
    if let Some(cues) = &cues {
        command.arg("--cues").arg(cues);
    }
    if let Some(track) = &track {
        command.arg("--track").arg(track);
    }
    let lines = match (&lines_dir, &out) {
        (Some(path), _) => Some(path.clone()),
        (None, Some(path)) => Some(path.parent().unwrap_or(Path::new(".")).join(format!(
            "{}-lines",
            path.file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_else(|| "dub".to_string())
        ))),
        (None, None) => None,
    };
    if let Some(lines) = &lines {
        command.arg("--lines-dir").arg(lines);
    }
    if let Some(work) = &work {
        command.arg("--work").arg(work);
    }
    if let Some(previous) = &previous {
        command.arg("--previous").arg(previous);
    }
    if let Some(retry) = &request.retry {
        command.arg("--retry").arg(retry);
    }
    if let Some(skip) = &request.skip {
        command.arg("--skip").arg(skip);
    }
    let models = crate::models::cascade_dir().join("models");
    let weights = models.join("chatterbox").join("conds.pt").is_file();
    let embedder = models
        .join("3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx")
        .is_file();
    let switched = crate::registry::engine("chatterbox").is_some_and(crate::registry::enabled);
    if clones_speakers(request.to, switched, weights, embedder) {
        command.arg("--clone-speakers");
    }
    if request.keep_background {
        command.arg("--keep-background");
    }
    if request.clean_voice {
        command.arg("--clean-voice");
    }
    if let Some(floor) = request.duck_floor {
        command.arg("--duck-floor").arg(floor_argument(floor)?);
    }

    let status = command.status().map_err(|error| {
        format!("cannot start {python}: {error}; install the cascade requirements first")
    })?;
    if !status.success() {
        fs::remove_file(&report).ok();
        return Err(format!(
            "dubbing stopped with {}; the reason is printed above",
            status
                .code()
                .map(|code| format!("status {code}"))
                .unwrap_or_else(|| "a signal".to_string())
        ));
    }

    let text = fs::read_to_string(&report)
        .map_err(|error| format!("cannot read the dub report {}: {error}", report.display()))?;
    if request.report.is_none() {
        fs::remove_file(&report).ok();
    }
    let mut dub: Dub =
        serde_json::from_str(&text).map_err(|error| format!("invalid dub report: {error}"))?;
    dub.engine = engine.id.to_string();
    dub.voices = record_voices(&mut dub.lines, engine.id)?;
    let (Some(target), Some(directory)) = (out.as_ref(), lines.as_ref()) else {
        return Ok(dub);
    };
    if !target.is_file() {
        return Ok(dub);
    }
    let placed: Vec<crate::retime::Placed> = dub
        .lines
        .iter()
        .filter(|line| !line.failed && !line.skipped)
        .filter_map(|line| {
            let name = line.file.clone()?;
            let slot = line.slot_end.unwrap_or(line.end) - line.start;
            let file = directory.join(name);
            if !file.is_file() || slot <= 0.0 {
                return None;
            }
            Some(crate::retime::Placed {
                id: line
                    .id
                    .clone()
                    .unwrap_or_else(|| format!("{:.2}s", line.start)),
                start: line.start,
                slot,
                file,
            })
        })
        .collect();
    if placed.is_empty() {
        return Ok(dub);
    }
    let scratch = env::temp_dir().join(format!(
        "parlo-retime-{}-{}.{}",
        std::process::id(),
        stamp(),
        "work"
    ));
    let retimed = crate::retime::apply(&placed, &source, target, &scratch)?;
    fs::remove_dir_all(&scratch).ok();
    dub.seconds = retimed.seconds;
    dub.retime = Some(retimed);
    Ok(dub)
}

fn clones_speakers(to: &str, switched: bool, weights: bool, embedder: bool) -> bool {
    to == "en" && switched && weights && embedder
}

pub(crate) fn record_voices(lines: &mut [Line], engine: &str) -> Result<Vec<String>, String> {
    let mut used: Vec<String> = Vec::new();
    for line in lines {
        let Some(voice) = line.voice.clone() else {
            continue;
        };
        let choice = crate::voice::resolve(engine, &voice)?;
        line.engine = Some(choice.engine.id.to_string());
        let id = choice.model.id.to_string();
        if !used.contains(&id) {
            used.push(id);
        }
    }
    Ok(used)
}

pub fn run_lines(request: &LinesRequest) -> Result<LinesReport, String> {
    let here = env::current_dir().map_err(|error| error.to_string())?;
    let absolute = |path: &Path| {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            here.join(path)
        }
    };
    let engine_dir = env::var("PARLO_CASCADE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_ENGINE_DIR))
        .canonicalize()
        .map_err(|error| format!("{DEFAULT_ENGINE_DIR}: {error}"))?;
    let script = engine_dir.join("scripts").join("dub.py");
    if !script.is_file() {
        return Err(format!(
            "cannot find {}; run dub from the source checkout",
            script.display()
        ));
    }
    let input = absolute(&request.input);
    let out = absolute(&request.out);
    let srt = absolute(&request.srt);
    let report = absolute(&request.report);
    let lines_dir = absolute(&request.lines_dir);
    let python = crate::sidecar::python_for(&engine_dir);
    let status = Command::new(&python)
        .arg(&script)
        .arg("--render-lines")
        .arg(&input)
        .arg("--out")
        .arg(&out)
        .arg("--srt")
        .arg(&srt)
        .arg("--lines-dir")
        .arg(&lines_dir)
        .arg("--json")
        .arg(&report)
        .current_dir(&engine_dir)
        .env("PYTHONPATH", &engine_dir)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|error| {
            format!("cannot start {python}: {error}; install the cascade requirements first")
        })?;
    if !status.success() {
        return Err(format!(
            "the story stopped with {}; the reason is printed above",
            status
                .code()
                .map(|code| format!("status {code}"))
                .unwrap_or_else(|| "a signal".to_string())
        ));
    }
    let text = fs::read_to_string(&report)
        .map_err(|error| format!("cannot read the story report {}: {error}", report.display()))?;
    let mut parsed: LinesReport =
        serde_json::from_str(&text).map_err(|error| format!("invalid story report: {error}"))?;
    parsed.annotate();
    // The report on disk carries the same verdicts as the answer, so a person
    // reading it later sees what the client saw, without recomputing anything.
    if let Ok(body) = serde_json::to_vec_pretty(&parsed) {
        let _ = fs::write(&report, body);
    }
    Ok(parsed)
}

fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default()
}

pub fn safe_name(value: &str) -> String {
    let stem = value
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default();
    let cleaned: String = stem
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || "-_. ".contains(character) {
                character
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').to_string();
    if trimmed.is_empty() {
        "file".to_string()
    } else {
        trimmed.chars().take(120).collect()
    }
}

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
