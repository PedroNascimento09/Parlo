// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

use crate::registry;
use std::fs;
use std::path::Path;

pub(crate) fn render(preset: &Preset, text: &str, out: &Path) -> Result<(), String> {
    render_with(preset, text, out, crate::voice::design_engine())
}

/// The words go to the engine as a description, and what comes back is a wave
/// beside a record of the words, the engine and the licence they were made
/// under. An engine that designs nothing is a named refusal, never silence.
pub(crate) fn render_with(
    preset: &Preset,
    text: &str,
    out: &Path,
    engine: Option<&'static registry::SynthSpec>,
) -> Result<(), String> {
    let engine = engine.ok_or_else(no_design_engine)?;
    let (pcm16, rate) =
        crate::synth::speak_designed(engine.id, text, &preset.instruction, Some(preset.speed))?;
    if pcm16.is_empty() {
        return Err(format!("{} produced no audio", engine.name));
    }
    let samples: Vec<f32> = pcm16
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32_768.0)
        .collect();
    let peak = samples
        .iter()
        .fold(0.0_f32, |loudest, sample| loudest.max(sample.abs()));
    let seconds = samples.len() as f32 / rate as f32;
    let format = parlo_core::AudioFormat::mono(rate).map_err(|error| error.to_string())?;
    let wav = parlo_core::wav::write_pcm16(&parlo_core::Wav { format, samples });
    fs::write(out, &wav).map_err(|error| format!("cannot write {}: {error}", out.display()))?;
    println!(
        "{} designed the voice for \"{}\"",
        engine.name, preset.instruction
    );
    println!(
        "wrote {} ({:.2} s at {} Hz, loudest sample {:.2})",
        out.display(),
        seconds,
        rate,
        peak
    );
    let metadata = serde_json::json!({
        "preset": preset.name,
        "engine": engine.id,
        "licence": engine.licence,
        "instruction": preset.instruction,
        "language": preset.language,
        "speed": preset.speed,
        "seconds": seconds,
        "rate": rate,
        "peak": peak,
    });
    let sidecar = out.with_extension("json");
    fs::write(
        &sidecar,
        serde_json::to_string_pretty(&metadata).unwrap_or_else(|_| metadata.to_string()),
    )
    .map_err(|error| format!("cannot write {}: {error}", sidecar.display()))?;
    println!(
        "the words and the engine are written beside it in {}",
        sidecar.display()
    );
    Ok(())
}

pub(crate) fn no_design_engine() -> String {
    "voice design needs an engine this build can run: voxcpm (VoxCPM2) and cosyvoice (CosyVoice-2 Instruct) are Apache-2.0 and PARLO_TTS_DESIGN=1 turns them on, and omnivoice designs a voice from tags once PARLO_TTS_OMNIVOICE=1 is set and its terms are accepted; without one a preset is only words".to_string()
}
