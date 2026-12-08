// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
pub(crate) fn run_json(
    engine: &str,
    voice: &str,
    language: &str,
    stt: &str,
    samples: &[Sample],
) -> serde_json::Value {
    let rates: Vec<f64> = samples
        .iter()
        .filter_map(|sample| word_error_rate(&sample.reference, &sample.hypothesis).ok())
        .collect();
    let mean = if rates.is_empty() {
        None
    } else {
        Some(rates.iter().sum::<f64>() / rates.len() as f64)
    };
    let measurements: Vec<serde_json::Value> = samples
        .iter()
        .map(|sample| {
            let speech = sample.audio_s.max(0.001);
            serde_json::json!({
                "reference": sample.reference,
                "hypothesis": sample.hypothesis,
                "wer": word_error_rate(&sample.reference, &sample.hypothesis).ok(),
                "audio_s": sample.audio_s,
                "synthesis_s": sample.synth_s,
                "synthesis_rtf": sample.synth_s / speech,
                "recognition_s": sample.stt_s,
                "recognition_rtf": sample.stt_s / speech,
                "peak": sample.quality.peak,
                "clipped_share": sample.quality.clipped,
                "silence_share": sample.quality.silence,
                "energy_std": sample.quality.energy_std,
            })
        })
        .collect();
    serde_json::json!({
        "corpus": format!("parlo eval {language}, {} fixed sentences", samples.len()),
        "conditions": format!(
            "synthesized on this machine by {engine} {voice} and read back by {stt}, so every number crossed the two; the sentences are fixed text, not human speech"
        ),
        "mean_wer": mean,
        "recognisers": [{
            "id": stt,
            "reference": samples.iter().map(|sample| sample.reference.clone()).collect::<Vec<_>>().join(" "),
            "hypothesis": samples.iter().map(|sample| sample.hypothesis.clone()).collect::<Vec<_>>().join(" "),
        }],
        "measurements": measurements,
    })
}
pub(crate) fn report(run: &serde_json::Value) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "parlo eval, corpus {}\n",
        run["corpus"].as_str().unwrap_or("unspecified")
    ));
    out.push_str(&format!(
        "conditions  {}\n",
        run["conditions"].as_str().unwrap_or("not written down")
    ));
    out.push_str("recognisers\n");
    let mut rows = 0;
    for entry in run["recognisers"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        match (entry["reference"].as_str(), entry["hypothesis"].as_str()) {
            (Some(reference), Some(hypothesis)) => match word_error_rate(reference, hypothesis) {
                Ok(rate) => {
                    out.push_str(&format!("  {id:<16} WER {rate:.3}\n"));
                    rows += 1;
                }
                Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
            },
            _ => out.push_str(&format!("  {id:<16} not measured\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out.push_str("clones\n");
    let mut rows = 0;
    for entry in run["clones"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        let left: Vec<f32> = entry["reference_embedding"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_f64().map(|v| v as f32))
                    .collect()
            })
            .unwrap_or_default();
        let right: Vec<f32> = entry["cloned_embedding"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_f64().map(|v| v as f32))
                    .collect()
            })
            .unwrap_or_default();
        match cosine(&left, &right) {
            Ok(value) => {
                out.push_str(&format!("  {id:<16} cosine {value:.3}\n"));
                rows += 1;
            }
            Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out.push_str("synthesisers\n");
    let mut rows = 0;
    for entry in run["synthesisers"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        let ratings: Vec<u8> = entry["ratings"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_u64().map(|rating| rating as u8))
                    .collect()
            })
            .unwrap_or_default();
        match mos(&ratings) {
            Ok(value) => {
                out.push_str(&format!(
                    "  {id:<16} proxy {:.2} plus or minus {:.2} from {} ratings\n",
                    value.mean, value.half_width, value.ratings
                ));
                rows += 1;
            }
            Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out.push_str("dubs\n");
    let mut rows = 0;
    for entry in run["dubs"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        let planned: Vec<u64> = entry["planned_ms"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(serde_json::Value::as_u64)
                    .collect()
            })
            .unwrap_or_default();
        let actual: Vec<u64> = entry["actual_ms"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(serde_json::Value::as_u64)
                    .collect()
            })
            .unwrap_or_default();
        match drift(&planned, &actual) {
            Ok(value) => {
                out.push_str(&format!(
                    "  {id:<16} drift mean {:.0} ms, p95 {} ms, max {} ms over {} lines\n",
                    value.mean_ms, value.p95_ms, value.max_ms, value.lines
                ));
                rows += 1;
            }
            Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    if let Some(entries) = run["measurements"]
        .as_array()
        .filter(|list| !list.is_empty())
    {
        out.push_str("measured\n");
        out.push_str(&format!(
            "  {:>3}  {:>7}  {:>10}  {:>10}  sentence\n",
            "", "WER", "synthesis", "recognition"
        ));
        let mut worst_synth: f64 = 0.0;
        let mut worst_ear: f64 = 0.0;
        let mut worst_peak: f64 = 0.0;
        let mut worst_clipped: f64 = 0.0;
        let mut worst_silence: f64 = 0.0;
        let mut flat_energy: f64 = f64::INFINITY;
        for (index, entry) in entries.iter().enumerate() {
            let wer = entry["wer"].as_f64();
            let synthesis = entry["synthesis_rtf"].as_f64().unwrap_or(0.0);
            let recognition = entry["recognition_rtf"].as_f64().unwrap_or(0.0);
            worst_peak = worst_peak.max(entry["peak"].as_f64().unwrap_or(0.0));
            worst_clipped = worst_clipped.max(entry["clipped_share"].as_f64().unwrap_or(0.0));
            worst_silence = worst_silence.max(entry["silence_share"].as_f64().unwrap_or(0.0));
            flat_energy = flat_energy.min(entry["energy_std"].as_f64().unwrap_or(0.0));
            worst_synth = worst_synth.max(synthesis);
            worst_ear = worst_ear.max(recognition);
            out.push_str(&format!(
                "  {:>3}  {:>7}  {:>9.2}x  {:>9.2}x  {}\n",
                index + 1,
                match wer {
                    Some(value) => format!("{value:.3}"),
                    None => "not measured".to_string(),
                },
                synthesis,
                recognition,
                entry["reference"].as_str().unwrap_or("")
            ));
        }
        if let Some(mean) = run["mean_wer"].as_f64() {
            out.push_str(&format!(
                "  mean WER {mean:.3}; slowest sentence {worst_synth:.2}x to speak, {worst_ear:.2}x to hear (both are times real audio)\n"
            ));
        }
        out.push_str(&format!(
            "  voice quality worst peak {worst_peak:.3}, clipped {worst_clipped:.3}, silence {worst_silence:.3}; flattest energy movement {flat_energy:.4}\n"
        ));
    }
    out
}
