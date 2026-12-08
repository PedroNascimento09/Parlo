// SPDX-License-Identifier: AGPL-3.0-only

/// What the sentence's own audio says, before a recogniser hears it: how loud
/// it gets, how much of it clips, how much is silence, and how much the energy
/// moves between frames. A voice with clipped samples, long silences, or an
/// energy that never moves is not yet a human being, whatever the word error
/// rate says, and these four numbers say that without asking anyone to listen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Quality {
    pub(crate) peak: f64,
    pub(crate) clipped: f64,
    pub(crate) silence: f64,
    pub(crate) energy_std: f64,
}
pub(crate) fn quality(pcm: &[u8]) -> Quality {
    let samples: Vec<f32> = pcm
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32_768.0)
        .collect();
    if samples.is_empty() {
        return Quality {
            peak: 0.0,
            clipped: 0.0,
            silence: 1.0,
            energy_std: 0.0,
        };
    }
    let peak = samples
        .iter()
        .map(|sample| sample.abs())
        .fold(0.0_f32, f32::max) as f64;
    let count = samples.len() as f64;
    let clipped = samples
        .iter()
        .filter(|sample| sample.abs() >= 0.999)
        .count() as f64
        / count;
    let silence = samples.iter().filter(|sample| sample.abs() < 0.01).count() as f64 / count;
    const FRAME: usize = 256;
    let frames: Vec<f64> = samples
        .chunks(FRAME)
        .map(|frame| {
            let sum: f32 = frame.iter().map(|sample| sample * sample).sum();
            (sum / frame.len() as f32).sqrt() as f64
        })
        .collect();
    let energy_std = if frames.is_empty() {
        0.0
    } else {
        let mean = frames.iter().sum::<f64>() / frames.len() as f64;
        let variance = frames
            .iter()
            .map(|frame| (frame - mean).powi(2))
            .sum::<f64>()
            / frames.len() as f64;
        variance.sqrt()
    };
    Quality {
        peak,
        clipped,
        silence,
        energy_std,
    }
}
