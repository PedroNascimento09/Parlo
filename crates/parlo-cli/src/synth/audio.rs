// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// The level and the pace travel as numbers to two decimals, so a reader of the
/// protocol reads `1.2` and not the binary tail of a 32 bit float.
pub(crate) fn level_of(value: f32) -> f64 {
    (f64::from(value) * 100.0).round() / 100.0
}

/// Whether an engine can read at this pace, and the sentence that says so when
/// it cannot. A factor of 1.0 is always allowed: it is the pace a request has
/// when nothing was asked for.
pub fn speed_policy(engine: &SynthSpec, speed: f32) -> Result<(), String> {
    if !(0.5..=2.0).contains(&speed) {
        return Err("the speed must be between 0.5 and 2.0".to_string());
    }
    if engine.speed.accepts() || (speed - 1.0).abs() < 1e-6 {
        return Ok(());
    }
    let offers: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .filter(|engine| engine.speed.accepts())
        .map(|engine| engine.id)
        .collect();
    if offers.is_empty() {
        return Err(format!(
            "the {} speech engine takes no speed, and no engine in this build does",
            engine.id
        ));
    }
    Err(format!(
        "the {} speech engine takes no speed; {} take one",
        engine.id,
        offers.join(", ")
    ))
}

/// A rate change for the engines that have no pace of their own: the samples are
/// resampled to `rate * factor`, so the audio gets shorter and keeps its pitch,
/// and the sample rate that comes back is the one the audio really has.
pub(crate) fn stretch_pcm(pcm: &[u8], rate: u32, factor: f32) -> (Vec<u8>, u32) {
    if (factor - 1.0).abs() < 1e-6 || pcm.len() < 4 {
        return (pcm.to_vec(), rate);
    }
    let source: Vec<i16> = pcm
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let wanted = ((source.len() as f64) / f64::from(factor)).round().max(1.0) as usize;
    let mut out: Vec<u8> = Vec::with_capacity(wanted * 2);
    for index in 0..wanted {
        let position = index as f64 * f64::from(factor);
        let left = (position.floor() as usize).min(source.len() - 1);
        let right = (left + 1).min(source.len() - 1);
        let weight = position - position.floor();
        let value = f64::from(source[left]) * (1.0 - weight) + f64::from(source[right]) * weight;
        let sample = value.round().clamp(-32768.0, 32767.0) as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }
    let stretched = (f64::from(rate) * f64::from(factor)).round().max(1.0) as u32;
    (out, stretched)
}

pub(crate) const TARGET_RMS: f32 = 3_000.0;
pub(crate) const PEAK_CEILING: f32 = 32_000.0;

pub(crate) fn target_level(emotion: Option<f32>) -> f32 {
    TARGET_RMS * (0.8 + 0.2 * emotion.unwrap_or(1.0).clamp(0.0, 2.0))
}

pub(crate) fn even_level(pcm: &mut [u8], target: f32) {
    if pcm.len() < 2 {
        return;
    }
    let mut energy = 0.0f64;
    let mut peak = 0.0f32;
    for pair in pcm.chunks_exact(2) {
        let sample = f32::from(i16::from_le_bytes([pair[0], pair[1]]));
        energy += f64::from(sample) * f64::from(sample);
        peak = peak.max(sample.abs());
    }
    let rms = (energy / (pcm.len() / 2) as f64).sqrt() as f32;
    if rms <= 1.0 || peak <= 0.0 {
        return;
    }
    let gain = (target / rms).clamp(0.7, 1.4).min(PEAK_CEILING / peak);
    if (gain - 1.0).abs() < 0.02 {
        return;
    }
    for pair in pcm.chunks_exact_mut(2) {
        let sample = f32::from(i16::from_le_bytes([pair[0], pair[1]]));
        let scaled = (sample * gain).round().clamp(-32_768.0, 32_767.0) as i16;
        pair.copy_from_slice(&scaled.to_le_bytes());
    }
}

pub(crate) fn manner(part: &str, position: usize) -> (f32, u32) {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in part.bytes().chain(position.to_le_bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let pace = 0.96 + (hash % 9) as f32 * 0.01;
    let breath = (part.chars().count() / 120).min(70) as u32;
    let pause = pause_for(part) + breath + (hash >> 8) as u32 % 61;
    (pace, pause)
}

/// How long the silence after a part is, before the breath and the nudge the
/// part's own text adds.
pub(crate) fn pause_for(part: &str) -> u32 {
    match part.trim_end().chars().last() {
        Some('.') => PART_PAUSE_MS - 20,
        Some('!') => PART_PAUSE_MS,
        Some('?') => PART_PAUSE_MS + 20,
        Some(':') => PART_PAUSE_MS - 70,
        Some(',') | Some(';') | Some('—') | Some('–') => 70,
        _ => 40,
    }
}

pub(crate) fn pause_bytes(rate: u32, millis: u32) -> usize {
    (rate as usize * millis as usize / 1000) * 2
}
