// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::*;

pub(crate) fn demo_clone() -> bool {
    std::env::var("PARLO_CLONE_DEMO")
        .map(|value| !value.is_empty() && value != "0")
        .unwrap_or(false)
}

pub(crate) fn demo_clone_audio(text: &str) -> Result<Vec<u8>, String> {
    let rate: u32 = 22_050;
    let seconds = (0.4 + 0.05 * text.chars().count() as f64).clamp(0.6, 3.0);
    let frames = (seconds * f64::from(rate)) as usize;
    let mut pcm = Vec::with_capacity(frames * 2);
    for index in 0..frames {
        let moment = index as f64 / f64::from(rate);
        let fading = 1.0 - moment / seconds;
        let tone = (0.18 * (2.0 * std::f64::consts::PI * 180.0 * moment).sin() * fading) * 32_767.0;
        pcm.extend_from_slice(&(tone as i16).to_le_bytes());
    }
    synthesized_wav(&pcm, rate)
}

pub(crate) fn one_speed() -> f32 {
    1.0
}

pub(crate) fn keep_clip(
    profile: &parlo_core::voice::Profile,
    engine: &str,
    text: &str,
    speed: f32,
    steps: Option<u32>,
    audio: &[u8],
    voice_match: Option<f64>,
) -> Option<String> {
    let created_at = now_seconds();
    let quality = parlo_core::wav::read_pcm16(audio).ok().map(|wav| {
        let measured = crate::sample::quality(&wav.samples, wav_seconds(audio));
        crate::clone_takes::Quality {
            peak_db: measured.peak_db,
            clipped: measured.clipped_share,
            silent: measured.silent_share,
        }
    });
    let id = crate::clone_takes::id_for(created_at, crate::clone_takes::list().len());
    let take = crate::clone_takes::Take {
        id: id.clone(),
        profile: profile.id.clone(),
        label: profile.label.clone(),
        language: profile.language.clone(),
        engine: engine.to_string(),
        text: text.trim().to_string(),
        seconds: wav_seconds(audio),
        bytes: audio.len() as u64,
        created_at,
        // To the hundredth: the clip was read at 1.15, not at 1.1499999.
        speed: (speed * 100.0).round() / 100.0,
        quality,
        voice_match,
        steps,
    };
    crate::clone_takes::save(&take, audio).ok().map(|()| id)
}

pub(crate) fn millis(samples: usize, rate: u32) -> u32 {
    if rate == 0 {
        return 0;
    }
    (samples as f64 * 1_000.0 / f64::from(rate)).round() as u32
}

pub(crate) fn respond_clip(
    stream: &mut dyn Stream,
    audio: &[u8],
    take: Option<String>,
    voice_match: Option<f64>,
) -> Result<Flow, String> {
    let mut exposed: Vec<&str> = Vec::new();
    let mut extra = String::new();
    if let Some(id) = take {
        extra.push_str(&format!("X-Parlo-Take: {id}\n"));
        exposed.push("X-Parlo-Take");
    }
    if let Some(value) = voice_match {
        extra.push_str(&format!("X-Parlo-Match: {value:.2}\n"));
        exposed.push("X-Parlo-Match");
    }
    if !exposed.is_empty() {
        extra.push_str(&format!(
            "Access-Control-Expose-Headers: {}\n",
            exposed.join(", ")
        ));
    }
    respond_audio_with(stream, audio, "", &extra).map(|()| Flow::Serve)
}
