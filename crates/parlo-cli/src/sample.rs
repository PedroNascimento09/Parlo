// SPDX-License-Identifier: AGPL-3.0-only
const FRAME_SECONDS: f64 = 0.02;
const SILENT_PEAK: f32 = 0.002;
const MIN_RMS: f32 = 0.01;
const SPEECH_PEAK: f32 = 0.02;
const MIN_SPEECH: f64 = 0.35;
const CLIPPED_PEAK: f32 = 0.995;
const MAX_CLIPPED: f64 = 0.01;
const JOIN_GAP_MS: f64 = 150.0;
const MIN_CLONE_SECONDS: f64 = 10.0;
const STEADY_SECONDS: f64 = 20.0;

pub fn problem(samples: &[f32], seconds: f64) -> Option<String> {
    let peak = samples
        .iter()
        .fold(0f32, |highest, sample| highest.max(sample.abs()));
    if peak < SILENT_PEAK {
        return Some(
            "the sample is silent; speak into the microphone and record again".to_string(),
        );
    }

    let frames = ((seconds / FRAME_SECONDS).round() as usize).max(1);
    let width = (samples.len() / frames).max(1);
    let mut speech = 0usize;
    let mut frames_seen = 0usize;
    let mut clipped = 0usize;
    let mut energy = 0f64;
    let mut counted = 0usize;

    for chunk in samples.chunks(width) {
        let loudest = chunk
            .iter()
            .fold(0f32, |highest, sample| highest.max(sample.abs()));
        if loudest >= SPEECH_PEAK {
            speech += 1;
        }
        frames_seen += 1;
        clipped += chunk
            .iter()
            .filter(|sample| sample.abs() >= CLIPPED_PEAK)
            .count();
        energy += chunk
            .iter()
            .map(|sample| f64::from(*sample) * f64::from(*sample))
            .sum::<f64>();
        counted += chunk.len();
    }

    let clipped_share = clipped as f64 / counted as f64;
    if clipped_share > MAX_CLIPPED {
        return Some(format!(
            "{:.1}% of the sample is clipped; lower the microphone gain and record again",
            clipped_share * 100.0
        ));
    }

    let rms = (energy / counted as f64).sqrt();
    if rms < f64::from(MIN_RMS) {
        return Some(format!(
            "the sample is too quiet at {:.0} dBFS; move closer to the microphone and record again",
            20.0 * rms.log10()
        ));
    }

    let speech_share = speech as f64 / frames_seen as f64;
    if speech_share < MIN_SPEECH {
        return Some(format!(
            "only {:.0}% of the sample carries speech; fill the ten seconds with talking",
            speech_share * 100.0
        ));
    }

    None
}

/// Where the talking is: the start of the loudest `seconds` of a longer
/// recording. A minute of reference is cut around the speech instead of at its
/// first second, which is what the engines actually learn from.
pub fn best_window(samples: &[f32], rate: u32, seconds: f64) -> usize {
    let width = ((f64::from(rate) * FRAME_SECONDS).round() as usize).max(1);
    let wanted = (seconds * f64::from(rate)) as usize;
    if samples.len() <= wanted {
        return 0;
    }
    let frames: Vec<f64> = samples
        .chunks(width)
        .map(|chunk| {
            chunk
                .iter()
                .map(|sample| f64::from(*sample) * f64::from(*sample))
                .sum()
        })
        .collect();
    let span = ((seconds / FRAME_SECONDS).round() as usize)
        .max(1)
        .min(frames.len());
    let mut sum: f64 = frames[..span].iter().sum();
    let mut best = sum;
    let mut best_at = 0usize;
    for start in 1..=(frames.len() - span) {
        sum += frames[start + span - 1] - frames[start - 1];
        // Ties go to the later window: an equal amount of talking with less
        // silence in front of it is the better reference.
        if sum >= best {
            best = sum;
            best_at = start;
        }
    }
    (best_at * width).min(samples.len().saturating_sub(wanted))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    pub peak_db: f64,
    pub clipped_share: f64,
    pub silent_share: f64,
}

/// What a made clip sounds like from its samples alone: how loud it peaks, how
/// much of it touches the ceiling and how much of it is silence. It does not
/// judge the voice -- that is the engine's business -- it only says when the
/// numbers are worth a second listen.
pub fn join(first: &[u8], next: &[u8]) -> Result<Vec<u8>, String> {
    let before = parlo_core::wav::read_pcm16(first).map_err(|error| error.to_string())?;
    let after = parlo_core::wav::read_pcm16(next).map_err(|error| error.to_string())?;
    if before.format.sample_rate() != after.format.sample_rate()
        || before.format.channels() != after.format.channels()
    {
        return Err("the samples must share a sample rate and a channel count".to_string());
    }
    let gap = (f64::from(before.format.sample_rate()) * JOIN_GAP_MS / 1000.0).round() as usize;
    let channels = before.format.channels() as usize;
    let mut samples = before.samples;
    samples.extend(std::iter::repeat(0.0f32).take(gap * channels));
    samples.extend(after.samples);
    Ok(parlo_core::wav::write_pcm16(&parlo_core::wav::Wav {
        format: before.format,
        samples,
    }))
}

#[derive(Debug, serde::Serialize)]
pub struct Assessment {
    pub seconds: f64,
    pub clips: usize,
    pub peak_db: f64,
    pub clipped_share: f64,
    pub silent_share: f64,
    pub verdict: String,
    pub enough: bool,
}

#[derive(Debug)]
pub struct Readiness {
    pub verdict: &'static str,
    pub enough: bool,
}

pub fn readiness(seconds: f64, heard: &Quality) -> Readiness {
    if seconds < MIN_CLONE_SECONDS {
        return Readiness {
            verdict: "A clone wants ten seconds of speech. Add another clip.",
            enough: false,
        };
    }
    if heard.clipped_share > MAX_CLIPPED {
        return Readiness {
            verdict: "Some peaks clip. Lower the gain and record that clip again.",
            enough: false,
        };
    }
    if heard.silent_share > 0.5 {
        return Readiness {
            verdict: "More than half is silence. Add a clip with steady talking.",
            enough: false,
        };
    }
    if seconds < STEADY_SECONDS {
        return Readiness {
            verdict: "Enough to clone. One more clip makes the voice steadier.",
            enough: true,
        };
    }
    Readiness {
        verdict: "Good: steady speech, no clipping, room to spare.",
        enough: true,
    }
}

pub fn assess(samples: &[f32], rate: u32, channels: u16, clips: usize) -> Assessment {
    let width = f64::from(rate.max(1)) * f64::from(channels.max(1));
    let seconds = samples.len() as f64 / width;
    let heard = quality(samples, seconds);
    let read = readiness(seconds, &heard);
    Assessment {
        seconds: (seconds * 10.0).round() / 10.0,
        clips,
        peak_db: (heard.peak_db * 10.0).round() / 10.0,
        clipped_share: heard.clipped_share,
        silent_share: heard.silent_share,
        verdict: read.verdict.to_string(),
        enough: read.enough,
    }
}

pub fn quality(samples: &[f32], seconds: f64) -> Quality {
    let peak = samples
        .iter()
        .fold(0f32, |highest, sample| highest.max(sample.abs()));
    let width = ((seconds.max(0.0) / FRAME_SECONDS).round() as usize).max(1);
    let frame = (samples.len() / width).max(1);
    let mut silent = 0usize;
    let mut clipped = 0usize;
    let mut frames = 0usize;
    for chunk in samples.chunks(frame) {
        let loudest = chunk
            .iter()
            .fold(0f32, |highest, sample| highest.max(sample.abs()));
        if loudest < SILENT_PEAK {
            silent += 1;
        }
        clipped += chunk
            .iter()
            .filter(|sample| sample.abs() >= CLIPPED_PEAK)
            .count();
        frames += 1;
    }
    Quality {
        peak_db: if peak > 0.0 {
            20.0 * f64::from(peak).log10()
        } else {
            -120.0
        },
        clipped_share: clipped as f64 / samples.len().max(1) as f64,
        silent_share: silent as f64 / frames.max(1) as f64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: usize = 16_000;

    fn tone(seconds: f64, level: f32) -> Vec<f32> {
        vec![level; (seconds * RATE as f64) as usize]
    }

    #[test]
    fn silence_is_refused() {
        let problem = problem(&tone(10.0, 0.0), 10.0).expect("a refusal");
        assert!(problem.contains("silent"), "{problem}");
    }

    #[test]
    fn a_quiet_recording_names_the_level() {
        let problem = problem(&tone(10.0, 0.004), 10.0).expect("a refusal");
        assert!(problem.contains("too quiet"), "{problem}");
        assert!(problem.contains("dBFS"), "{problem}");
    }

    #[test]
    fn a_clipped_recording_names_the_share() {
        let problem = problem(&tone(10.0, 1.0), 10.0).expect("a refusal");
        assert!(problem.contains("clipped"), "{problem}");
    }

    #[test]
    fn a_recording_that_is_mostly_pauses_is_refused() {
        let mut samples = tone(10.0, 0.0);
        let speech = (1.0 * RATE as f64) as usize;
        for sample in samples.iter_mut().take(speech) {
            *sample = 0.2;
        }
        let problem = problem(&samples, 10.0).expect("a refusal");
        assert!(problem.contains("carries speech"), "{problem}");
    }

    #[test]
    fn ten_seconds_of_speech_pass() {
        assert_eq!(problem(&tone(10.0, 0.2), 10.0), None);
    }

    #[test]
    fn a_long_recording_is_cut_around_the_speech() {
        let rate = 16_000u32;
        let mut samples = tone(60.0, 0.0);
        let from = 24 * rate as usize;
        let to = 29 * rate as usize;
        for sample in samples.iter_mut().take(to).skip(from) {
            *sample = 0.3;
        }
        let start = best_window(&samples, rate, 30.0);
        let seconds = start as f64 / f64::from(rate);
        assert!(
            (seconds - 24.0).abs() <= 0.1,
            "the window starts on the speech, not at {seconds} s"
        );
        assert!(
            start + 30 * rate as usize >= to,
            "the window ends before it"
        );
    }

    #[test]
    fn a_short_recording_keeps_its_start() {
        assert_eq!(best_window(&tone(10.0, 0.2), RATE as u32, 30.0), 0);
    }

    #[test]
    fn a_clipped_clip_is_named_by_its_numbers() {
        let mut samples = tone(1.0, 0.25);
        for sample in samples.iter_mut().take(200) {
            *sample = 1.0;
        }
        let quality = quality(&samples, 1.0);
        assert!(quality.clipped_share > 0.01, "{quality:?}");
        assert!(quality.peak_db.abs() < 0.1, "{quality:?}");
        assert!(quality.silent_share < 0.5, "{quality:?}");
    }

    #[test]
    fn a_silent_clip_says_how_much_of_it_is_silence() {
        let quality = quality(&tone(2.0, 0.0), 2.0);
        assert_eq!(quality.silent_share, 1.0);
        assert!(quality.peak_db < -100.0);
    }

    #[test]
    fn joining_two_clips_keeps_both_with_a_short_gap() {
        let format = parlo_core::audio::AudioFormat::mono(RATE as u32).unwrap();
        let clip = || {
            parlo_core::wav::write_pcm16(&parlo_core::wav::Wav {
                format: format.clone(),
                samples: tone(1.0, 0.2),
            })
        };
        let joined = join(&clip(), &clip()).expect("a joined sample");
        let read = parlo_core::wav::read_pcm16(&joined).expect("a readable wav");
        let gap = (RATE as f64 * JOIN_GAP_MS / 1000.0) as usize;
        assert_eq!(read.samples.len(), 2 * RATE + gap);
    }

    #[test]
    fn joining_clips_at_different_rates_is_refused() {
        let mono = parlo_core::audio::AudioFormat::mono(16_000).unwrap();
        let other = parlo_core::audio::AudioFormat::mono(24_000).unwrap();
        let at = |format| {
            parlo_core::wav::write_pcm16(&parlo_core::wav::Wav {
                format,
                samples: tone(1.0, 0.2),
            })
        };
        let refused = join(&at(mono), &at(other)).expect_err("a refusal");
        assert!(refused.contains("sample rate"), "{refused}");
    }

    #[test]
    fn five_seconds_are_not_enough_and_twenty_are() {
        let short = assess(&tone(5.0, 0.2), RATE as u32, 1, 1);
        assert!(!short.enough);
        assert!(short.verdict.contains("ten seconds"), "{}", short.verdict);
        let long = assess(&tone(25.0, 0.2), RATE as u32, 1, 2);
        assert!(long.enough);
        assert!(long.verdict.contains("Good"), "{}", long.verdict);
        assert_eq!(long.clips, 2);
    }

    #[test]
    fn a_clipped_set_is_not_ready() {
        let mut samples = tone(25.0, 0.2);
        for sample in samples.iter_mut().take(8_000) {
            *sample = 1.0;
        }
        let read = assess(&samples, RATE as u32, 1, 3);
        assert!(!read.enough);
        assert!(read.verdict.contains("clip"), "{}", read.verdict);
    }

    #[test]
    fn the_frame_width_follows_the_duration() {
        let mut samples = tone(20.0, 0.2);
        let quiet = samples.len() * 9 / 10;
        for sample in samples.iter_mut().take(quiet) {
            *sample = 0.0;
        }
        let problem = problem(&samples, 20.0).expect("a refusal");
        assert!(problem.contains("carries speech"), "{problem}");
    }
}
