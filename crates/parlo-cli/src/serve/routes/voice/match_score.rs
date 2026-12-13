// SPDX-License-Identifier: AGPL-3.0-only
//! What a step count costs the voice: one short sentence is read in the clone at
//! the count the request asks for, the speaker match is measured against the
//! reference, and the answer carries both the number and the time it took.

use super::*;
use crate::serve::auth::authorised;
use crate::serve::http::{error_json, respond_json, Stream};
use crate::serve::{voice_store, Flow};
use parlo_core::wav::{self, Wav};
use parlo_core::AudioFormat;

const MIN_STEPS: u32 = 4;
const MAX_STEPS: u32 = 64;
const MAX_TEXT: usize = 200;

fn default_steps() -> u32 {
    32
}

fn default_line(language: &str) -> &'static str {
    if language.to_lowercase().starts_with("pt") {
        "Esta é a minha voz, lida com calma."
    } else {
        "This is my voice, read with care."
    }
}
fn gate(bytes: &[u8], on: bool) -> Vec<u8> {
    if !on {
        return bytes.to_vec();
    }
    let Some(wav) = wav::read_pcm16(bytes).ok() else {
        return bytes.to_vec();
    };
    let format = wav.format;
    let rate = format.sample_rate();
    if rate == 0 {
        return bytes.to_vec();
    }
    let samples = gated_samples(&wav.samples, rate);
    wav::write_pcm16(&Wav { format, samples })
}

fn gated_samples(samples: &[f32], rate: u32) -> Vec<f32> {
    let frame = (rate as usize * 20 / 1000).max(1);
    let frames = samples.chunks(frame).count();
    if frames == 0 {
        return samples.to_vec();
    }
    let mut energy: Vec<f32> = Vec::with_capacity(frames);
    for chunk in samples.chunks(frame) {
        let power = chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32;
        energy.push(power.sqrt());
    }
    let mut sorted = energy.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let floor = sorted[(sorted.len() * 2 / 10).min(sorted.len() - 1)];
    let threshold = (floor * 3.0).max(0.004);
    let gains: Vec<f32> = energy
        .iter()
        .map(|level| (level / threshold).min(1.0))
        .collect();
    let mut out = Vec::with_capacity(samples.len());
    for (index, sample) in samples.iter().enumerate() {
        let there = index / frame;
        let next = (there + 1).min(gains.len() - 1);
        let rest = (index % frame) as f32 / frame as f32;
        out.push(sample * (gains[there] + (gains[next] - gains[there]) * rest));
    }
    out
}

pub(crate) fn post_voice_match(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    #[derive(serde::Deserialize)]
    struct MatchRequest {
        profile: String,
        #[serde(default)]
        text: String,
        #[serde(default = "default_steps")]
        steps: u32,
        #[serde(default)]
        denoise: bool,
    }
    let request: MatchRequest = match serde_json::from_slice(body) {
        Ok(request) => request,
        Err(error) => {
            return respond_json(stream, "400 Bad Request", &error_json(&error.to_string()))
                .map(|()| Flow::Serve)
        }
    };
    if !(MIN_STEPS..=MAX_STEPS).contains(&request.steps) {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json(&format!(
                "the step count is {}; it goes from {MIN_STEPS} to {MAX_STEPS}",
                request.steps
            )),
        )
        .map(|()| Flow::Serve);
    }
    let store = voice_store();
    let profile = match store.get(&request.profile) {
        Ok(profile) => profile,
        Err(error) => {
            return respond_json(stream, "404 Not Found", &error_json(&error.to_string()))
                .map(|()| Flow::Serve)
        }
    };
    if !profile.usable() {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json(&format!(
                "voice profile {} was revoked, so it cannot be measured. Make a new clone, or pick another voice.",
                profile.id
            )),
        )
        .map(|()| Flow::Serve);
    }
    let cloner = match crate::voice::cloner(&profile.language) {
        Ok(cloner) => cloner,
        Err(reason) => {
            return respond_json(stream, "400 Bad Request", &error_json(&reason))
                .map(|()| Flow::Serve)
        }
    };
    if cloner.engine.id != "omnivoice" {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json(&format!(
                "the step count belongs to OmniVoice, and {} clones this voice. This measurement needs a voice cloned by OmniVoice.",
                cloner.engine.name
            )),
        )
        .map(|()| Flow::Serve);
    }
    let text = if request.text.trim().is_empty() {
        default_line(&profile.language).to_string()
    } else {
        request.text.trim().to_string()
    };
    if text.chars().count() > MAX_TEXT {
        return respond_json(
            stream,
            "400 Bad Request",
            &error_json(&format!(
                "the sentence is longer than {MAX_TEXT} characters; the measurement reads one short line"
            )),
        )
        .map(|()| Flow::Serve);
    }
    let sample = match store.sample(&profile.id) {
        Ok(sample) => sample,
        Err(error) => {
            return respond_json(stream, "404 Not Found", &error_json(&error.to_string()))
                .map(|()| Flow::Serve)
        }
    };
    let voice = crate::clone::voice_id(&profile.id);
    let reference = match crate::voices::keep_reference(
        &if request.denoise {
            format!("{voice}-denoised")
        } else {
            voice.clone()
        },
        &gate(&sample, request.denoise),
    ) {
        Ok(path) => path,
        Err(error) => {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!("cannot keep the reference: {error}")),
            )
            .map(|()| Flow::Serve)
        }
    };
    let started = std::time::Instant::now();
    let (pcm, rate) = match crate::synth::speak_cloned_at(
        cloner.engine.id,
        &text,
        &voice,
        1.0,
        &reference,
        &profile.language,
        Some(request.steps),
    ) {
        Ok(answer) => answer,
        Err(error) => {
            return respond_json(stream, "500 Internal Server Error", &error_json(&error))
                .map(|()| Flow::Serve)
        }
    };
    let samples: Vec<f32> = pcm
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / i16::MAX as f32)
        .collect();
    let format = match AudioFormat::mono(rate) {
        Ok(format) => format,
        Err(error) => {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &error_json(&format!(
                    "the engine said {rate} Hz, which is no sample rate: {error}"
                )),
            )
            .map(|()| Flow::Serve)
        }
    };
    let wave = Wav { format, samples };
    let audio = wav::write_pcm16(&wave);
    let voice_match = crate::voice_match::score(&sample, &audio);
    let seconds = (started.elapsed().as_secs_f64() * 10.0).round() / 10.0;
    let take = keep_clip(
        &profile,
        cloner.engine.name,
        &text,
        1.0,
        Some(request.steps),
        &audio,
        voice_match,
    );
    let speech_seconds = (wave.samples.len() as f64 / f64::from(rate) * 10.0).round() / 10.0;
    let mut answer = serde_json::json!({
        "profile": profile.id,
        "engine": cloner.engine.name,
        "steps": request.steps,
        "denoise": request.denoise,
        "text": text,
        "seconds": seconds,
        "speech_seconds": speech_seconds,
        "voice_match": voice_match,
        "take": take,
    });
    if voice_match.is_none() {
        answer["note"] = serde_json::json!(
            "The speaker model is not installed, so the voice match could not be measured. The take is kept."
        );
    }
    respond_json(stream, "200 OK", &answer.to_string()).map(|()| Flow::Serve)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quiet_room_passes_the_reference_unchanged() {
        let mut speech = vec![0.001f32; 12_000];
        speech.extend(vec![0.2f32; 72_000]);
        speech.extend(vec![0.001f32; 12_000]);
        let gated = gated_samples(&speech, 24_000);
        let body_before =
            (speech[12_000..84_000].iter().map(|s| s * s).sum::<f32>() / 72_000.0).sqrt();
        let body_after =
            (gated[12_000..84_000].iter().map(|s| s * s).sum::<f32>() / 72_000.0).sqrt();
        assert!(
            body_after >= body_before * 0.95,
            "{body_before} became {body_after}"
        );
    }

    #[test]
    fn room_noise_between_speech_loses_volume() {
        let mut samples = vec![0.01f32; 24_000];
        samples.extend(vec![0.25f32; 72_000]);
        samples.extend(vec![0.01f32; 24_000]);
        let gated = gated_samples(&samples, 24_000);
        let head_before = (samples[..24_000].iter().map(|s| s * s).sum::<f32>() / 24_000.0).sqrt();
        let head_after = (gated[..24_000].iter().map(|s| s * s).sum::<f32>() / 24_000.0).sqrt();
        let body_before =
            (samples[24_000..96_000].iter().map(|s| s * s).sum::<f32>() / 72_000.0).sqrt();
        let body_after =
            (gated[24_000..96_000].iter().map(|s| s * s).sum::<f32>() / 72_000.0).sqrt();
        assert!(
            head_after <= head_before * 0.6,
            "{head_before} became {head_after}"
        );
        assert!(
            body_after >= body_before * 0.85,
            "{body_before} became {body_after}"
        );
    }
}
