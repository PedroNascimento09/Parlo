// SPDX-License-Identifier: AGPL-3.0-only
//! How much of a speaker a clone kept: the cosine between the reference and the
//! take, both embedded by the cascade engine's speaker model.
//!
//! The number is optional everywhere it is used. A missing speaker model, a
//! clip shorter than a second or an engine that cannot answer all end at `None`,
//! so a clone is never refused because the measurement could not be made.

use parlo_core::resample::Resampler;
use parlo_core::wav;

const RATE: u32 = 16_000;
const MIN_SECONDS: f64 = 1.0;

pub fn score(reference: &[u8], cloned: &[u8]) -> Option<f64> {
    if !speaker_model() {
        return None;
    }
    let left = speech(reference)?;
    let right = speech(cloned)?;
    let mut engine = crate::build_engine("cascade").ok()?;
    let measured = engine.embed(&left).ok().zip(engine.embed(&right).ok());
    let _ = engine.finish();
    let (from_reference, from_clone) = measured?;
    crate::evaluation::cosine(&from_reference, &from_clone).ok()
}

fn speaker_model() -> bool {
    let name = "3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx";
    crate::models::models_root().join(name).is_file()
        || crate::models::cascade_dir()
            .join("models")
            .join(name)
            .is_file()
}

fn speech(bytes: &[u8]) -> Option<Vec<u8>> {
    let wav = wav::read_pcm16(bytes).ok()?;
    let rate = wav.format.sample_rate();
    if rate == 0 || wav.samples.len() < (f64::from(rate) * MIN_SECONDS) as usize {
        return None;
    }
    let samples = if rate == RATE {
        wav.samples
    } else {
        let mut out = Vec::with_capacity(wav.samples.len() * RATE as usize / rate as usize + 2);
        Resampler::new(rate, RATE).process(&wav.samples, &mut out);
        out
    };
    let mut pcm = Vec::with_capacity(samples.len() * 2);
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        pcm.extend_from_slice(&value.to_le_bytes());
    }
    Some(pcm)
}

#[cfg(test)]
mod tests {
    use super::*;
    use parlo_core::AudioFormat;

    fn clip(rate: u32, seconds: f64) -> Vec<u8> {
        let format = AudioFormat::mono(rate).expect("a rate");
        let samples = (rate as f64 * seconds) as usize;
        wav::write_pcm16(&wav::Wav {
            format,
            samples: vec![0.1; samples],
        })
    }

    #[test]
    fn a_clip_shorter_than_a_second_is_not_scored() {
        assert!(score(&clip(24_000, 0.5), &clip(24_000, 0.5)).is_none());
    }

    #[test]
    fn something_that_is_not_a_wave_is_not_scored() {
        assert!(score(b"not a wave", b"not a wave").is_none());
    }

    #[test]
    fn speech_is_resampled_to_sixteen_kilohertz() {
        let pcm = speech(&clip(24_000, 2.0)).expect("a measured clip");
        assert_eq!(pcm.len(), 16_000 * 2 * 2);
    }

    #[test]
    fn a_clip_already_at_sixteen_kilohertz_is_left_alone() {
        let pcm = speech(&clip(16_000, 2.0)).expect("a measured clip");
        assert_eq!(pcm.len(), 16_000 * 2 * 2);
    }
}
