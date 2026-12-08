use super::*;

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
