// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;

use super::*;
/// One sentence met a machine twice: the synthesizer wrote it, the recogniser
/// read it back, and the difference between what was asked and what was heard
/// is the number a user can feel.
pub(crate) struct Sample {
    pub(crate) reference: String,
    pub(crate) hypothesis: String,
    pub(crate) synth_s: f64,
    pub(crate) stt_s: f64,
    pub(crate) audio_s: f64,
    pub(crate) quality: Quality,
}
pub(crate) fn listen(
    pipeline: &mut parlo_core::Pipeline,
    pcm: &[u8],
    rate: u32,
) -> Result<(String, f64), String> {
    let started = std::time::Instant::now();
    let samples: Vec<f32> = pcm
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32_768.0)
        .collect();
    let mut resampler = parlo_core::Resampler::new(rate, 16_000);
    let mut moved = Vec::with_capacity(samples.len() * 16_000 / rate.max(1) as usize + 8);
    resampler.process(&samples, &mut moved);
    let pcm16: Vec<u8> = moved
        .iter()
        .flat_map(|sample| {
            let value = (sample * 32_768.0).clamp(-32_768.0, 32_767.0) as i16;
            value.to_le_bytes()
        })
        .collect();
    // `dictate` is the ear on its own: no translation pass is asked for, so a
    // missing translation model cannot turn into a warning on every sentence.
    let heard = pipeline
        .dictate(&pcm16)
        .map_err(|error| format!("the recogniser did not answer: {error}"))?;
    Ok((heard, started.elapsed().as_secs_f64()))
}
pub(crate) fn live(
    voice: Option<&str>,
    language: Option<&str>,
    stt: Option<&str>,
    out: Option<&str>,
) -> Result<(), String> {
    let stored = crate::config::load();
    let language = language.unwrap_or(&stored.from).to_string();
    let (engine, voice) = match voice {
        Some(voice) => (engine_of(voice)?.id, voice.to_string()),
        None => {
            let (engine, voice) = crate::design::catalogue_voice(&language)?;
            (engine, voice.to_string())
        }
    };
    let stt = stt.unwrap_or(&stored.stt).to_string();
    let sentences = corpus(&language)?;
    crate::inference::configure(&stt)?;
    let format = parlo_core::AudioFormat::mono(16_000).map_err(|error| error.to_string())?;
    let mut pipeline = parlo_core::Pipeline::new(
        parlo_core::PipelineConfig::new(format, format),
        crate::build_engine(&stored.engine)?,
    )
    .map_err(|error| error.to_string())?;
    // No language pair is set on purpose: the run asks for a transcript, not a
    // translation, and the corpus already fixes which language was spoken.
    println!(
        "parlo eval, {voice} through {engine}, {} sentences read back by {stt}",
        sentences.len()
    );
    let mut samples = Vec::new();
    for (index, sentence) in sentences.iter().enumerate() {
        let started = std::time::Instant::now();
        let (pcm, rate) = crate::synth::speak_paced(engine, sentence, &voice, None, None)?;
        let synth_s = started.elapsed().as_secs_f64();
        let audio_s = pcm.len() as f64 / 2.0 / f64::from(rate);
        let (heard, stt_s) = listen(&mut pipeline, &pcm, rate)?;
        println!("  {:>2}. {} Hz, {audio_s:.2} s", index + 1, rate);
        println!("      said  {sentence}");
        println!("      heard {heard}");
        let measured = quality(&pcm);
        samples.push(Sample {
            reference: (*sentence).to_string(),
            hypothesis: heard,
            synth_s,
            stt_s,
            audio_s,
            quality: measured,
        });
    }
    let document = run_json(engine, &voice, &language, &stt, &samples);
    print!("{}", report(&document));
    if let Some(path) = out {
        fs::write(
            path,
            serde_json::to_string_pretty(&document).unwrap_or_default(),
        )
        .map_err(|error| format!("cannot write {path}: {error}"))?;
        println!("wrote {path}; parlo eval --run {path} prints it again");
    }
    Ok(())
}
