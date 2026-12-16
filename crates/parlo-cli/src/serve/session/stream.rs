// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use parlo_core::engine::EngineError;

impl Session {
    pub(crate) fn languages(&self) -> (String, String) {
        let chosen = self.chosen();
        (chosen.from.clone(), chosen.to.clone())
    }

    pub(crate) fn switch_languages(&self, from: &str, to: &str) -> Result<(), String> {
        self.pipeline()
            .set_languages(from, to)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn diarize(
        &self,
        pcm16: &[u8],
        hint: Option<usize>,
    ) -> Result<crate::diarize::Diarization, String> {
        let _working = self.working();
        let samples: Vec<f32> = pcm16
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32_768.0)
            .collect();
        const RATE: usize = 16_000;
        const WINDOW: usize = 24_000;
        const HOP: usize = 12_000;
        const FLOOR: f32 = 0.003;
        if samples.len() < RATE {
            return Err("speaker separation needs at least a second of audio".to_string());
        }
        let mut pipeline = self.pipeline();
        if let Ok(turns) = pipeline.diarize(pcm16, hint) {
            if !turns.is_empty() {
                let speakers = turns.iter().map(|turn| turn.speaker).max().unwrap_or(0);
                return Ok(crate::diarize::Diarization {
                    speakers,
                    hint,
                    turns: turns
                        .into_iter()
                        .map(|turn| crate::diarize::Turn {
                            start: turn.start,
                            end: turn.end,
                            speaker: turn.speaker,
                        })
                        .collect(),
                });
            }
        }
        let mut vectors = Vec::new();
        let mut starts = Vec::new();
        let mut ends = Vec::new();
        let mut offset = 0;
        while offset + WINDOW <= samples.len() {
            let window = &samples[offset..offset + WINDOW];
            let energy = window.iter().map(|sample| sample * sample).sum::<f32>() / WINDOW as f32;
            if energy.sqrt() >= FLOOR {
                let mut bytes = Vec::with_capacity(WINDOW * 2);
                for sample in window {
                    bytes.extend_from_slice(
                        &((sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes(),
                    );
                }
                match pipeline.embed(&bytes) {
                    Ok(vector) if !vector.is_empty() => {
                        vectors.push(vector);
                        starts.push((offset as u64 * 1_000) / RATE as u64);
                        ends.push(((offset + WINDOW) as u64 * 1_000) / RATE as u64);
                    }
                    Ok(_) => {}
                    Err(EngineError::Rejected(_)) => {}
                    Err(error) => return Err(error.to_string()),
                }
            }
            offset += HOP;
        }
        drop(pipeline);
        let result = crate::diarize::group(&vectors, &starts, &ends, hint);
        if result.turns.is_empty() {
            return Err("no voice was found in that recording".to_string());
        }
        Ok(result)
    }

    pub(crate) fn write(
        &self,
        pcm16: &[u8],
        target: &str,
        clean: Option<&str>,
    ) -> Result<(String, String), String> {
        if let Ok(text) = std::env::var("PARLO_SELFTEST_TRANSCRIPT") {
            if !text.trim().is_empty() {
                return Ok((text.clone(), text));
            }
        }
        let _working = self.working();
        let target = if target.is_empty() {
            None
        } else {
            Some(target)
        };
        self.pipeline()
            .write(pcm16, target, clean)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn write_pair(
        &self,
        pcm16: &[u8],
        from: &str,
        to: &str,
        clean: Option<&str>,
    ) -> Result<(String, String), String> {
        let chosen = self.chosen();
        let stored = (chosen.from.clone(), chosen.to.clone());
        drop(chosen);
        let _working = self.working();
        let mut pipeline = self.pipeline();
        let swapped = (stored.0.as_str(), stored.1.as_str()) != (from, to);
        if swapped {
            pipeline
                .set_languages(from, to)
                .map_err(|error| error.to_string())?;
        }
        let wrote = pipeline
            .write(pcm16, Some(to), clean)
            .map_err(|error| error.to_string());
        if swapped {
            let _ = pipeline.set_languages(&stored.0, &stored.1);
        }
        wrote
    }

    pub(crate) fn stream_window(
        &self,
        samples: &[f32],
        segment: Option<f32>,
    ) -> Result<Vec<parlo_core::engine::StreamPiece>, String> {
        let _working = self.working();
        let mut pipeline = self.pipeline();
        match segment {
            Some(segment) => pipeline.stream_window(samples, segment),
            None => pipeline.stream(samples),
        }
        .map_err(|error| error.to_string())
    }

    pub(crate) fn finish_stream(&self) -> Result<Vec<parlo_core::engine::StreamPiece>, String> {
        let _working = self.working();
        self.pipeline()
            .close_stream()
            .map_err(|error| error.to_string())
    }
}
