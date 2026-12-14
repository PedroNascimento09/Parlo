// SPDX-License-Identifier: AGPL-3.0-only
use std::ops::Range;

pub const MIN_SECONDS: u32 = 5;
pub const MAX_SECONDS: u32 = 60;

const RATE: usize = 16_000;
const FRAME: usize = 320;
const FLOOR: f32 = 0.006;
const REACH: usize = 8 * RATE;
const PAUSE_FRAMES: usize = 3;

pub fn check(value: u32) -> Result<u32, String> {
    if value > MAX_SECONDS {
        return Err(format!(
            "a long recording is cut into blocks of at most {MAX_SECONDS} s, or kept in one piece with 0"
        ));
    }
    Ok(value)
}

pub fn windows(pcm16: &[u8], seconds: u32) -> Vec<Range<usize>> {
    let samples = pcm16.len() / 2;
    if samples == 0 {
        return Vec::new();
    }
    let chunk = seconds as usize * RATE;
    let mut ranges = Vec::new();
    let mut start = 0;
    if seconds >= MIN_SECONDS {
        while samples - start > chunk {
            let target = start + chunk;
            let earliest = start + MIN_SECONDS as usize * RATE;
            let from = target.saturating_sub(REACH).max(earliest);
            let cut = pause_before(pcm16, from, target).unwrap_or(target);
            ranges.push(start..cut);
            start = cut;
        }
    }
    ranges.push(start..samples);
    ranges
}

fn pause_before(pcm16: &[u8], from: usize, to: usize) -> Option<usize> {
    if to <= from {
        return None;
    }
    let mut best: Option<(f32, usize)> = None;
    let mut run: Vec<(f32, usize)> = Vec::new();
    let mut at = from;
    let consider = |run: &mut Vec<(f32, usize)>, best: &mut Option<(f32, usize)>| {
        if run.len() >= PAUSE_FRAMES {
            let middle = run[run.len() / 2];
            let quietest = run.iter().map(|(rms, _)| *rms).fold(f32::MAX, f32::min);
            if best.is_none_or(|(kept, _)| quietest <= kept) {
                *best = Some((quietest, middle.1));
            }
        }
        run.clear();
    };
    while at + FRAME <= to {
        let rms = rms_at(pcm16, at);
        if rms < FLOOR {
            run.push((rms, at));
        } else {
            consider(&mut run, &mut best);
        }
        at += FRAME;
    }
    consider(&mut run, &mut best);
    best.map(|(_, at)| at)
}

fn rms_at(pcm16: &[u8], at: usize) -> f32 {
    let count = pcm16.len() / 2;
    let from = at.min(count);
    let to = (at + FRAME).min(count);
    if to <= from {
        return f32::MAX;
    }
    let mut sum = 0u64;
    for index in from..to {
        let sample = i16::from_le_bytes([pcm16[index * 2], pcm16[index * 2 + 1]]) as i64;
        sum += (sample * sample) as u64;
    }
    ((sum as f64 / (to - from) as f64).sqrt() / 32_768.0) as f32
}

pub fn trim(pcm16: &[u8]) -> Range<usize> {
    let frames = pcm16.len() / 2 / FRAME;
    let mut first = frames;
    let mut last = 0;
    for frame in 0..frames {
        if rms_at(pcm16, frame * FRAME) >= FLOOR {
            if first == frames {
                first = frame;
            }
            last = frame;
        }
    }
    if first == frames {
        return Range { start: 0, end: 0 };
    }
    first * FRAME..((last + 1) * FRAME).min(pcm16.len() / 2)
}

pub fn join(texts: &[String]) -> String {
    let mut joined = String::new();
    let mut previous: Vec<String> = Vec::new();
    for text in texts {
        let words: Vec<&str> = text.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let shared = repeated_tail(&previous, &words);
        for word in &words[shared..] {
            if !joined.is_empty() {
                let capital = word.chars().next().is_some_and(|c| c.is_uppercase());
                let ended = joined
                    .chars()
                    .last()
                    .is_some_and(|c| matches!(c, '.' | '!' | '?' | ':' | ';'));
                joined.push_str(if capital && !ended { ". " } else { " " });
            }
            joined.push_str(word);
        }
        previous = words.iter().map(|word| word.to_string()).collect();
    }
    joined
}

fn repeated_tail(previous: &[String], next: &[&str]) -> usize {
    let most = previous.len().min(next.len()).min(6);
    for count in (3..=most).rev() {
        let tail = &previous[previous.len() - count..];
        if tail.iter().zip(next).all(|(kept, word)| kept == word) {
            return count;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::{join, trim, windows, RATE};

    fn speech(seconds: f64, pauses: &[(f64, f64)]) -> Vec<u8> {
        let count = (seconds * RATE as f64) as usize;
        let mut pcm = Vec::with_capacity(count * 2);
        for index in 0..count {
            let at = index as f64 / RATE as f64;
            let quiet = pauses.iter().any(|(from, to)| at >= *from && at < *to);
            let value = if quiet { 0.0 } else { 0.2 };
            let sample = (value * i16::MAX as f32) as i16;
            pcm.extend_from_slice(&sample.to_le_bytes());
        }
        pcm
    }

    #[test]
    fn a_cut_lands_in_the_pause_that_is_quietest_near_the_target() {
        let pcm = speech(70.0, &[(26.0, 27.0), (29.5, 30.0)]);
        let ranges = windows(&pcm, 30);
        assert_eq!(ranges.len(), 3);
        let cut = ranges[0].end as f64 / RATE as f64;
        assert!((29.5..30.0).contains(&cut), "cut at {cut} s");
        assert_eq!(ranges.last().map(|range| range.end), Some(70 * RATE));
    }

    #[test]
    fn audio_without_a_pause_is_cut_at_the_chunk_length() {
        let pcm = speech(65.0, &[]);
        let ranges = windows(&pcm, 30);
        assert_eq!(
            ranges.iter().map(|range| range.end).collect::<Vec<_>>(),
            vec![30 * RATE, 60 * RATE, 65 * RATE]
        );
    }

    #[test]
    fn a_tail_written_by_two_blocks_is_written_once() {
        let texts = vec![
            "Deixei o livro azul".to_string(),
            "o livro azul em cima da mesa.".to_string(),
            String::new(),
            "Amanhã compramos pão.".to_string(),
        ];
        assert_eq!(
            join(&texts),
            "Deixei o livro azul em cima da mesa. Amanhã compramos pão."
        );
        assert_eq!(
            join(&["Bom dia. Bom dia.".to_string()]),
            "Bom dia. Bom dia."
        );
    }

    #[test]
    fn silence_at_the_edges_is_cut_and_the_middle_keeps() {
        let pcm = speech(10.0, &[(0.0, 2.0), (8.0, 10.0)]);
        assert_eq!(trim(&pcm), 2 * RATE..8 * RATE);
    }

    #[test]
    fn all_quiet_audio_trims_to_nothing() {
        let pcm = speech(3.0, &[(0.0, 3.0)]);
        assert_eq!(trim(&pcm), 0..0);
    }

    #[test]
    fn a_new_sentence_from_the_next_block_gets_a_full_stop() {
        let texts = vec![
            "Estou a ler o livro".to_string(),
            "Amanhã continuo a ler.".to_string(),
        ];
        assert_eq!(join(&texts), "Estou a ler o livro. Amanhã continuo a ler.");
    }

    #[test]
    fn a_short_recording_is_one_piece_and_switching_off_never_cuts() {
        assert_eq!(windows(&speech(20.0, &[]), 30), vec![0..20 * RATE]);
        assert_eq!(windows(&speech(120.0, &[]), 0), vec![0..120 * RATE]);
    }
}
