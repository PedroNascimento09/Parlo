// SPDX-License-Identifier: AGPL-3.0-only
use std::time::{Duration, Instant};

const SAMPLE_RATE: usize = 16_000;
const TAPS: usize = 512;
const STEP_SIZE: f32 = 0.1;
const WARMUP_STEP_SIZE: f32 = 0.5;
const WARMUP_SECONDS: f32 = 0.5;
const LEAKAGE: f32 = 0.9999;
const DOUBLE_TALK_RHO: f32 = 0.6;
const FAR_END_BUFFER_SECONDS: f32 = 0.5;
const FAR_END_STALE: Duration = Duration::from_millis(250);
const SILENCE_FLOOR: f32 = 1e-3;

fn far_capacity() -> usize {
    let by_buffer = (SAMPLE_RATE as f32 * FAR_END_BUFFER_SECONDS) as usize;
    std::cmp::max(TAPS * 2, by_buffer)
}

pub struct EchoCanceller {
    taps: usize,
    step_size: f32,
    warmup_step_size: f32,
    warmup_samples: usize,
    leakage: f32,
    double_talk_rho: f32,
    weights: Vec<f32>,
    far: Vec<f32>,
    processed_samples: usize,
    last_far_push: Option<Instant>,
    frames_processed: usize,
    double_talk_frames: usize,
}

impl EchoCanceller {
    pub fn new() -> Self {
        Self {
            taps: TAPS,
            step_size: STEP_SIZE,
            warmup_step_size: WARMUP_STEP_SIZE,
            warmup_samples: (WARMUP_SECONDS * SAMPLE_RATE as f32) as usize,
            leakage: LEAKAGE,
            double_talk_rho: DOUBLE_TALK_RHO,
            weights: vec![0.0; TAPS],
            far: Vec::new(),
            processed_samples: 0,
            last_far_push: None,
            frames_processed: 0,
            double_talk_frames: 0,
        }
    }

    pub fn push_far_end(&mut self, samples: &[f32]) {
        if samples.is_empty() {
            return;
        }
        self.far.extend_from_slice(samples);
        let capacity = far_capacity();
        if self.far.len() > capacity {
            self.far.drain(..self.far.len() - capacity);
        }
        self.last_far_push = Some(Instant::now());
    }

    pub fn process_near_end(&mut self, near: &[f32]) -> Vec<f32> {
        if near.is_empty() {
            return Vec::new();
        }
        if self.far.len() < self.taps {
            return near.to_vec();
        }
        if let Some(pushed) = self.last_far_push {
            if Instant::now() - pushed > FAR_END_STALE {
                return near.to_vec();
            }
        }
        let need = self.taps + near.len() - 1;
        let available = self.far.len().min(need);
        let start = self.far.len() - available;
        let mut window = self.far[start..].to_vec();
        if window.len() < need {
            window.resize(need, 0.0);
        }
        let far_max = window.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
        let near_max = near.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
        if far_max <= SILENCE_FLOOR {
            return near.to_vec();
        }
        let double_talk = near_max > self.double_talk_rho * far_max;
        if double_talk {
            self.double_talk_frames += 1;
        }
        let step = if self.processed_samples < self.warmup_samples {
            self.warmup_step_size
        } else {
            self.step_size
        };
        let mut out = Vec::with_capacity(near.len());
        for (index, sample) in near.iter().enumerate() {
            let mut estimate = 0.0f32;
            let mut norm = 0.0f32;
            for (tap, weight) in self.weights.iter().enumerate() {
                let position = index + tap;
                let x = if position < window.len() {
                    window[position]
                } else {
                    0.0
                };
                estimate += weight * x;
                norm += x * x;
            }
            let error = sample - estimate;
            out.push(error);
            if !double_talk {
                let norm = norm + 1e-6f32;
                let coefficient = step * error / norm;
                for (tap, weight) in self.weights.iter_mut().enumerate() {
                    let position = index + tap;
                    let x = if position < window.len() {
                        window[position]
                    } else {
                        0.0
                    };
                    *weight = *weight * self.leakage + coefficient * x;
                }
            }
        }
        self.processed_samples += near.len();
        self.frames_processed += 1;
        out
    }

    pub fn reset(&mut self) {
        self.far.clear();
        self.weights.fill(0.0);
        self.processed_samples = 0;
        self.last_far_push = None;
        self.frames_processed = 0;
        self.double_talk_frames = 0;
    }

    pub fn frames_processed(&self) -> usize {
        self.frames_processed
    }

    pub fn double_talk_frames(&self) -> usize {
        self.double_talk_frames
    }
}

impl Default for EchoCanceller {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(freq: f32, count: usize, amplitude: f32) -> Vec<f32> {
        (0..count)
            .map(|index| {
                amplitude
                    * (2.0 * std::f32::consts::PI * freq * index as f32 / SAMPLE_RATE as f32).sin()
            })
            .collect()
    }

    fn rms(samples: &[f32]) -> f32 {
        if samples.is_empty() {
            return 0.0;
        }
        let sum: f32 = samples.iter().map(|s| s * s).sum();
        (sum / samples.len() as f32).sqrt()
    }

    #[test]
    fn a_frame_without_playback_is_passed_through() {
        let mut canceller = EchoCanceller::new();
        let near = tone(300.0, 64, 0.5);
        assert_eq!(canceller.process_near_end(&near), near);
    }

    #[test]
    fn a_frame_without_full_far_end_history_is_passed_through() {
        let mut canceller = EchoCanceller::new();
        canceller.push_far_end(&tone(500.0, 64, 0.5));
        let near = tone(300.0, 64, 0.5);
        assert_eq!(canceller.process_near_end(&near), near);
    }

    #[test]
    fn an_empty_frame_is_an_empty_output() {
        let mut canceller = EchoCanceller::new();
        assert!(canceller.process_near_end(&[]).is_empty());
    }

    #[test]
    fn a_stale_far_end_is_ignored() {
        let mut canceller = EchoCanceller::new();
        canceller.push_far_end(&tone(500.0, 600, 0.5));
        std::thread::sleep(Duration::from_millis(300));
        let near = tone(300.0, 64, 0.5);
        assert_eq!(canceller.process_near_end(&near), near);
    }

    #[test]
    fn a_scaled_copy_of_the_playback_is_removed() {
        let mut canceller = EchoCanceller::new();
        let mut output: Vec<f32> = Vec::new();
        let mut near_all: Vec<f32> = Vec::new();
        for _ in 0..120 {
            let far = tone(500.0, 320, 0.5);
            canceller.push_far_end(&far);
            let near: Vec<f32> = far.iter().map(|s| s * 0.6).collect();
            near_all.extend_from_slice(&near);
            output.extend_from_slice(&canceller.process_near_end(&near));
        }
        let tail_output = &output[output.len() / 2..];
        let tail_near = &near_all[near_all.len() / 2..];
        assert!(rms(tail_output) < 0.1 * rms(tail_near));
    }

    #[test]
    fn double_talk_keeps_the_user_and_counts_it() {
        let mut canceller = EchoCanceller::new();
        canceller.push_far_end(&tone(500.0, 600, 0.5));
        let far = tone(500.0, 320, 0.5);
        let user = tone(180.0, 320, 0.6);
        let near: Vec<f32> = far
            .iter()
            .zip(user.iter())
            .map(|(f, u)| f * 0.5 + u)
            .collect();
        let out = canceller.process_near_end(&near);
        assert!(canceller.double_talk_frames() >= 1);
        assert!(rms(&out) > 0.5 * rms(&user));
    }

    #[test]
    fn reset_clears_the_history() {
        let mut canceller = EchoCanceller::new();
        canceller.push_far_end(&tone(500.0, 600, 0.5));
        let near = tone(300.0, 64, 0.5);
        canceller.process_near_end(&near);
        canceller.reset();
        assert_eq!(canceller.process_near_end(&near), near);
        assert_eq!(canceller.frames_processed(), 0);
        assert_eq!(canceller.double_talk_frames(), 0);
    }
}
