use super::*;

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
