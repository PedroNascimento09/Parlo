// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;

pub(crate) const MIN_RATINGS: usize = 5;

#[derive(Debug, Clone, PartialEq)]
pub struct Mos {
    pub mean: f64,
    pub half_width: f64,
    pub ratings: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Drift {
    pub lines: usize,
    pub mean_ms: f64,
    pub p95_ms: u64,
    pub max_ms: u64,
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|character: char| !character.is_alphanumeric() && character != '\'')
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn distance(reference: &[String], hypothesis: &[String]) -> usize {
    let mut previous: Vec<usize> = (0..=hypothesis.len()).collect();
    let mut current = vec![0; hypothesis.len() + 1];
    for (row, word) in reference.iter().enumerate() {
        current[0] = row + 1;
        for (column, other) in hypothesis.iter().enumerate() {
            let substitute = previous[column] + usize::from(word != other);
            current[column + 1] = substitute
                .min(previous[column + 1] + 1)
                .min(current[column] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[hypothesis.len()]
}

pub fn word_error_rate(reference: &str, hypothesis: &str) -> Result<f64, String> {
    let reference = words(reference);
    if reference.is_empty() {
        return Err("a reference line with no words has no word error rate".to_string());
    }
    let hypothesis = words(hypothesis);
    Ok(distance(&reference, &hypothesis) as f64 / reference.len() as f64)
}

pub fn cosine(left: &[f32], right: &[f32]) -> Result<f64, String> {
    if left.is_empty() || left.len() != right.len() {
        return Err(format!(
            "two speaker embeddings of {} and {} values cannot be compared",
            left.len(),
            right.len()
        ));
    }
    let dot: f64 = left
        .iter()
        .zip(right)
        .map(|(a, b)| *a as f64 * *b as f64)
        .sum();
    let left_norm: f64 = left
        .iter()
        .map(|value| (*value as f64).powi(2))
        .sum::<f64>()
        .sqrt();
    let right_norm: f64 = right
        .iter()
        .map(|value| (*value as f64).powi(2))
        .sum::<f64>()
        .sqrt();
    if left_norm == 0.0 || right_norm == 0.0 {
        return Err("a speaker embedding of zeros has no direction".to_string());
    }
    Ok(dot / (left_norm * right_norm))
}

pub fn mos(ratings: &[u8]) -> Result<Mos, String> {
    if ratings.len() < MIN_RATINGS {
        return Err(format!(
            "a listening panel of {} ratings is too small; {MIN_RATINGS} is the minimum",
            ratings.len()
        ));
    }
    if let Some(rating) = ratings
        .iter()
        .copied()
        .find(|rating| !(1..=5).contains(rating))
    {
        return Err(format!("a rating of {rating} is outside the 1 to 5 scale"));
    }
    let count = ratings.len() as f64;
    let mean = ratings.iter().map(|rating| *rating as f64).sum::<f64>() / count;
    let variance = ratings
        .iter()
        .map(|rating| (*rating as f64 - mean).powi(2))
        .sum::<f64>()
        / (count - 1.0);
    Ok(Mos {
        mean,
        half_width: 1.96 * variance.sqrt() / count.sqrt(),
        ratings: ratings.len(),
    })
}

pub fn drift(planned: &[u64], actual: &[u64]) -> Result<Drift, String> {
    if planned.is_empty() || planned.len() != actual.len() {
        return Err(format!(
            "{} planned and {} actual line times cannot be compared",
            planned.len(),
            actual.len()
        ));
    }
    let mut offsets: Vec<u64> = planned
        .iter()
        .zip(actual)
        .map(|(planned, actual)| planned.abs_diff(*actual))
        .collect();
    let mean_ms = offsets.iter().sum::<u64>() as f64 / offsets.len() as f64;
    offsets.sort_unstable();
    let index = ((offsets.len() as f64 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(offsets.len() - 1);
    Ok(Drift {
        lines: offsets.len(),
        mean_ms,
        p95_ms: offsets[index],
        max_ms: *offsets.last().unwrap_or(&0),
    })
}

/// The sentences a run measures. No digits and no abbreviations, because a
/// recogniser spelling out or contracting a number would be counted as an
/// error that has nothing to do with the voice or the ear.
const CORPUS: &[(&str, &[&str])] = &[
    (
        "pt",
        &[
            "Bom dia, esta frase serve para medir a voz que a lê.",
            "O comboio parte às sete e meia da estação do oriente.",
            "A chuva caiu durante toda a tarde sem parar um instante.",
            "Queria duas entradas para o concerto de sábado à noite.",
            "O meu irmão vive numa casa branca perto do rio.",
            "Amanhã levanto-me cedo para apanhar o primeiro autocarro.",
        ],
    ),
    (
        "en",
        &[
            "Good morning, this sentence exists to measure the voice that reads it.",
            "The train leaves at half past seven from the eastern station.",
            "It rained all afternoon without stopping for a single moment.",
            "I would like two tickets for the concert on Saturday night.",
            "My brother lives in a white house near the river.",
            "Tomorrow I get up early to catch the first bus.",
        ],
    ),
    (
        "es",
        &[
            "Buenos días, esta frase sirve para medir la voz que la lee.",
            "El tren sale a las siete y media de la estación del este.",
            "Quería dos entradas para el concierto del sábado por la noche.",
        ],
    ),
    (
        "fr",
        &[
            "Bonjour, cette phrase sert à mesurer la voix qui la lit.",
            "Le train part à sept heures et demie de la gare de l'est.",
            "Je voudrais deux billets pour le concert de samedi soir.",
        ],
    ),
    (
        "de",
        &[
            "Guten Morgen, dieser Satz misst die Stimme, die ihn liest.",
            "Der Zug fährt um halb acht vom Ostbahnhof ab.",
            "Ich möchte zwei Karten für das Konzert am Samstagabend.",
        ],
    ),
    (
        "it",
        &[
            "Buongiorno, questa frase serve a misurare la voce che la legge.",
            "Il treno parte alle sette e mezza dalla stazione est.",
            "Vorrei due biglietti per il concerto di sabato sera.",
        ],
    ),
];

fn corpus(language: &str) -> Result<&'static [&'static str], String> {
    let base = language
        .split('-')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    CORPUS
        .iter()
        .find(|(code, _)| *code == base)
        .map(|(_, sentences)| *sentences)
        .ok_or_else(|| {
            let read: Vec<&str> = CORPUS.iter().map(|(code, _)| *code).collect();
            format!(
                "there is no corpus for {language} yet; a run measures {}",
                read.join(", ")
            )
        })
}

pub(crate) fn command(args: &[String]) -> Result<(), String> {
    let mut run = None;
    let mut voice = None;
    let mut language = None;
    let mut stt = None;
    let mut out = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--run" => {
                run = Some(args.get(index + 1).ok_or("--run needs a file")?.to_string());
                index += 2;
            }
            "--voice" | "--language" | "--stt" | "--out" => {
                let flag = args[index].clone();
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| format!("{flag} needs a value"))?
                    .clone();
                match flag.as_str() {
                    "--voice" => voice = Some(value),
                    "--language" => language = Some(value),
                    "--stt" => stt = Some(value),
                    _ => out = Some(value),
                }
                index += 2;
            }
            other => return Err(format!("unknown option: {other}")),
        }
    }
    if run.is_some() && voice.is_some() {
        return Err("--run reads a written run; drop --voice to measure a new one".to_string());
    }
    let run = match run {
        Some(run) => run,
        None => {
            return live(
                voice.as_deref(),
                language.as_deref(),
                stt.as_deref(),
                out.as_deref(),
            )
        }
    };
    let text = fs::read_to_string(&run).map_err(|error| format!("cannot read {run}: {error}"))?;
    let document: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| format!("{run} is not json: {error}"))?;
    print!("{}", report(&document));
    Ok(())
}

/// The engine a catalogue voice belongs to, so a run can name both.
fn engine_of(voice: &str) -> Result<&'static crate::registry::SynthSpec, String> {
    for engine in crate::registry::SYNTHESIS {
        if engine.voices.contains(&voice) {
            return Ok(engine);
        }
    }
    let known: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .flat_map(|engine| engine.voices.iter().copied())
        .collect();
    Err(format!(
        "there is no voice called {voice}; this build reads with {}",
        known.join(", ")
    ))
}

/// What the sentence's own audio says, before a recogniser hears it: how loud
/// it gets, how much of it clips, how much is silence, and how much the energy
/// moves between frames. A voice with clipped samples, long silences, or an
/// energy that never moves is not yet a human being, whatever the word error
/// rate says, and these four numbers say that without asking anyone to listen.
#[derive(Debug, Clone, PartialEq)]
struct Quality {
    peak: f64,
    clipped: f64,
    silence: f64,
    energy_std: f64,
}

fn quality(pcm: &[u8]) -> Quality {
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

/// One sentence met a machine twice: the synthesizer wrote it, the recogniser
/// read it back, and the difference between what was asked and what was heard
/// is the number a user can feel.
struct Sample {
    reference: String,
    hypothesis: String,
    synth_s: f64,
    stt_s: f64,
    audio_s: f64,
    quality: Quality,
}

fn listen(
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

fn live(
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

fn run_json(
    engine: &str,
    voice: &str,
    language: &str,
    stt: &str,
    samples: &[Sample],
) -> serde_json::Value {
    let rates: Vec<f64> = samples
        .iter()
        .filter_map(|sample| word_error_rate(&sample.reference, &sample.hypothesis).ok())
        .collect();
    let mean = if rates.is_empty() {
        None
    } else {
        Some(rates.iter().sum::<f64>() / rates.len() as f64)
    };
    let measurements: Vec<serde_json::Value> = samples
        .iter()
        .map(|sample| {
            let speech = sample.audio_s.max(0.001);
            serde_json::json!({
                "reference": sample.reference,
                "hypothesis": sample.hypothesis,
                "wer": word_error_rate(&sample.reference, &sample.hypothesis).ok(),
                "audio_s": sample.audio_s,
                "synthesis_s": sample.synth_s,
                "synthesis_rtf": sample.synth_s / speech,
                "recognition_s": sample.stt_s,
                "recognition_rtf": sample.stt_s / speech,
                "peak": sample.quality.peak,
                "clipped_share": sample.quality.clipped,
                "silence_share": sample.quality.silence,
                "energy_std": sample.quality.energy_std,
            })
        })
        .collect();
    serde_json::json!({
        "corpus": format!("parlo eval {language}, {} fixed sentences", samples.len()),
        "conditions": format!(
            "synthesized on this machine by {engine} {voice} and read back by {stt}, so every number crossed the two; the sentences are fixed text, not human speech"
        ),
        "mean_wer": mean,
        "recognisers": [{
            "id": stt,
            "reference": samples.iter().map(|sample| sample.reference.clone()).collect::<Vec<_>>().join(" "),
            "hypothesis": samples.iter().map(|sample| sample.hypothesis.clone()).collect::<Vec<_>>().join(" "),
        }],
        "measurements": measurements,
    })
}

fn report(run: &serde_json::Value) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "parlo eval, corpus {}\n",
        run["corpus"].as_str().unwrap_or("unspecified")
    ));
    out.push_str(&format!(
        "conditions  {}\n",
        run["conditions"].as_str().unwrap_or("not written down")
    ));
    out.push_str("recognisers\n");
    let mut rows = 0;
    for entry in run["recognisers"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        match (entry["reference"].as_str(), entry["hypothesis"].as_str()) {
            (Some(reference), Some(hypothesis)) => match word_error_rate(reference, hypothesis) {
                Ok(rate) => {
                    out.push_str(&format!("  {id:<16} WER {rate:.3}\n"));
                    rows += 1;
                }
                Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
            },
            _ => out.push_str(&format!("  {id:<16} not measured\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out.push_str("clones\n");
    let mut rows = 0;
    for entry in run["clones"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        let left: Vec<f32> = entry["reference_embedding"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_f64().map(|v| v as f32))
                    .collect()
            })
            .unwrap_or_default();
        let right: Vec<f32> = entry["cloned_embedding"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_f64().map(|v| v as f32))
                    .collect()
            })
            .unwrap_or_default();
        match cosine(&left, &right) {
            Ok(value) => {
                out.push_str(&format!("  {id:<16} cosine {value:.3}\n"));
                rows += 1;
            }
            Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out.push_str("synthesisers\n");
    let mut rows = 0;
    for entry in run["synthesisers"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        let ratings: Vec<u8> = entry["ratings"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_u64().map(|rating| rating as u8))
                    .collect()
            })
            .unwrap_or_default();
        match mos(&ratings) {
            Ok(value) => {
                out.push_str(&format!(
                    "  {id:<16} proxy {:.2} plus or minus {:.2} from {} ratings\n",
                    value.mean, value.half_width, value.ratings
                ));
                rows += 1;
            }
            Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    out.push_str("dubs\n");
    let mut rows = 0;
    for entry in run["dubs"].as_array().into_iter().flatten() {
        let id = entry["id"].as_str().unwrap_or("unnamed");
        let planned: Vec<u64> = entry["planned_ms"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(serde_json::Value::as_u64)
                    .collect()
            })
            .unwrap_or_default();
        let actual: Vec<u64> = entry["actual_ms"]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(serde_json::Value::as_u64)
                    .collect()
            })
            .unwrap_or_default();
        match drift(&planned, &actual) {
            Ok(value) => {
                out.push_str(&format!(
                    "  {id:<16} drift mean {:.0} ms, p95 {} ms, max {} ms over {} lines\n",
                    value.mean_ms, value.p95_ms, value.max_ms, value.lines
                ));
                rows += 1;
            }
            Err(error) => out.push_str(&format!("  {id:<16} {error}\n")),
        }
    }
    if rows == 0 {
        out.push_str("  not measured\n");
    }
    if let Some(entries) = run["measurements"]
        .as_array()
        .filter(|list| !list.is_empty())
    {
        out.push_str("measured\n");
        out.push_str(&format!(
            "  {:>3}  {:>7}  {:>10}  {:>10}  sentence\n",
            "", "WER", "synthesis", "recognition"
        ));
        let mut worst_synth: f64 = 0.0;
        let mut worst_ear: f64 = 0.0;
        let mut worst_peak: f64 = 0.0;
        let mut worst_clipped: f64 = 0.0;
        let mut worst_silence: f64 = 0.0;
        let mut flat_energy: f64 = f64::INFINITY;
        for (index, entry) in entries.iter().enumerate() {
            let wer = entry["wer"].as_f64();
            let synthesis = entry["synthesis_rtf"].as_f64().unwrap_or(0.0);
            let recognition = entry["recognition_rtf"].as_f64().unwrap_or(0.0);
            worst_peak = worst_peak.max(entry["peak"].as_f64().unwrap_or(0.0));
            worst_clipped = worst_clipped.max(entry["clipped_share"].as_f64().unwrap_or(0.0));
            worst_silence = worst_silence.max(entry["silence_share"].as_f64().unwrap_or(0.0));
            flat_energy = flat_energy.min(entry["energy_std"].as_f64().unwrap_or(0.0));
            worst_synth = worst_synth.max(synthesis);
            worst_ear = worst_ear.max(recognition);
            out.push_str(&format!(
                "  {:>3}  {:>7}  {:>9.2}x  {:>9.2}x  {}\n",
                index + 1,
                match wer {
                    Some(value) => format!("{value:.3}"),
                    None => "not measured".to_string(),
                },
                synthesis,
                recognition,
                entry["reference"].as_str().unwrap_or("")
            ));
        }
        if let Some(mean) = run["mean_wer"].as_f64() {
            out.push_str(&format!(
                "  mean WER {mean:.3}; slowest sentence {worst_synth:.2}x to speak, {worst_ear:.2}x to hear (both are times real audio)\n"
            ));
        }
        out.push_str(&format!(
            "  voice quality worst peak {worst_peak:.3}, clipped {worst_clipped:.3}, silence {worst_silence:.3}; flattest energy movement {flat_energy:.4}\n"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_word_error_rate_counts_edits_over_reference_words() {
        assert_eq!(word_error_rate("Bom dia", "Bom dia").unwrap(), 0.0);
        assert_eq!(word_error_rate("a b c d", "a x c d").unwrap(), 0.25);
        assert_eq!(word_error_rate("a b c d", "a b c").unwrap(), 0.25);
        assert_eq!(word_error_rate("a b c d", "a b c d e").unwrap(), 0.25);
        assert_eq!(
            word_error_rate("", "a").unwrap_err(),
            "a reference line with no words has no word error rate"
        );
    }

    #[test]
    fn the_cosine_compares_two_speaker_embeddings() {
        assert_eq!(cosine(&[1.0, 0.0], &[2.0, 0.0]).unwrap(), 1.0);
        assert_eq!(cosine(&[1.0, 0.0], &[0.0, 1.0]).unwrap(), 0.0);
        assert!(cosine(&[1.0, 0.0], &[-1.0, 0.0]).unwrap() < 0.0);
        assert!(cosine(&[1.0], &[1.0, 0.0]).is_err());
        assert!(cosine(&[0.0, 0.0], &[1.0, 0.0]).is_err());
    }

    #[test]
    fn the_mos_proxy_needs_a_panel_and_reports_its_interval() {
        let value = mos(&[4, 4, 4, 4, 4]).unwrap();
        assert_eq!(value.mean, 4.0);
        assert_eq!(value.half_width, 0.0);
        assert!(mos(&[4, 4, 4, 4]).is_err());
        assert!(mos(&[0, 4, 4, 4, 4]).is_err());
    }

    #[test]
    fn drift_is_the_distance_between_planned_and_played_offsets() {
        let value = drift(&[1000, 2000, 3000], &[1010, 1990, 3060]).unwrap();
        assert_eq!(value.lines, 3);
        assert_eq!(value.max_ms, 60);
        assert!((value.mean_ms - 26.666).abs() < 0.01);
        assert!(drift(&[1000], &[]).is_err());
    }

    #[test]
    fn the_corpus_is_fixed_per_language_and_an_unknown_one_lists_what_it_has() {
        assert_eq!(corpus("pt-br").unwrap().len(), 6);
        assert_eq!(corpus("pt").unwrap().len(), 6);
        assert_eq!(corpus("en").unwrap().len(), 6);
        let refused = corpus("tlh").unwrap_err();
        assert!(refused.contains("pt, en, es, fr, de"), "{refused}");
    }

    #[test]
    fn a_measured_run_keeps_every_number_the_report_prints() {
        let flat = Quality {
            peak: 0.5,
            clipped: 0.0,
            silence: 0.1,
            energy_std: 0.02,
        };
        let samples = vec![
            Sample {
                reference: "Bom dia, esta frase serve".to_string(),
                hypothesis: "bom dia esta frase serve".to_string(),
                synth_s: 0.42,
                stt_s: 0.21,
                audio_s: 3.0,
                quality: flat.clone(),
            },
            Sample {
                reference: "O comboio parte as sete".to_string(),
                hypothesis: "o comboio parte as sete e meia".to_string(),
                synth_s: 0.6,
                stt_s: 0.3,
                audio_s: 3.0,
                quality: Quality {
                    peak: 0.9,
                    clipped: 0.01,
                    silence: 0.2,
                    energy_std: 0.05,
                },
            },
        ];
        let run = run_json("piper", "voice-br", "pt-br", "parakeet", &samples);
        let printed = report(&run);
        assert!(printed.contains("mean WER 0.200"), "{printed}");
        assert!(
            printed.contains("0.20x to speak, 0.10x to hear"),
            "the times real audio of the slowest sentence: {printed}"
        );
        assert_eq!(run["measurements"].as_array().unwrap().len(), 2);
        assert!(
            printed.contains("voice quality worst peak 0.900"),
            "{printed}"
        );
        assert!(printed.contains("clipped 0.010"), "{printed}");
        assert!(
            printed.contains("flattest energy movement 0.0200"),
            "{printed}"
        );
        let mean = run["mean_wer"].as_f64().unwrap();
        assert!((mean - 0.2).abs() < 1e-9, "mean {mean}");
    }

    fn pcm_of(samples: &[f32]) -> Vec<u8> {
        samples
            .iter()
            .flat_map(|sample| {
                let value = (sample * 32_768.0).clamp(-32_768.0, 32_767.0) as i16;
                value.to_le_bytes()
            })
            .collect()
    }

    #[test]
    fn quality_reads_peak_silence_clipping_and_energy() {
        assert_eq!(quality(&[]).silence, 1.0);
        let quiet = pcm_of(&[0.0; 1_024]);
        assert_eq!(quality(&quiet).silence, 1.0);
        assert_eq!(quality(&quiet).peak, 0.0);
        let loud = pcm_of(&[1.0; 1_024]);
        assert_eq!(quality(&loud).clipped, 1.0);
        assert!(quality(&loud).peak > 0.99);
        let wave: Vec<f32> = (0..4_096)
            .map(|index| {
                let loud = if index < 2_048 { 0.5 } else { 0.05 };
                (index as f32 * 0.05).sin() * loud
            })
            .collect();
        let measured = quality(&pcm_of(&wave));
        assert!(measured.energy_std > 0.01, "{measured:?}");
        assert!(measured.silence < 0.5, "{measured:?}");
    }

    #[test]
    fn no_voice_in_the_registry_is_named_with_the_ones_there_are() {
        let refused = match engine_of("voice-xx") {
            Err(reason) => reason,
            Ok(_) => panic!("voice-xx is not a voice"),
        };
        assert!(
            refused.contains("voice-br") || refused.contains("voice-pt"),
            "{refused}"
        );
        assert_eq!(engine_of("voice-br").unwrap().id, "piper");
    }

    #[test]
    fn a_run_without_measurements_publishes_not_measured() {
        let text = report(&serde_json::json!({"corpus": "v1"}));
        assert_eq!(text.matches("not measured").count(), 4);
        assert!(text.contains("conditions  not written down"));
    }

    #[test]
    fn a_run_with_measurements_prints_them_beside_the_corpus() {
        let text = report(&serde_json::json!({
            "corpus": "v1",
            "conditions": "one speaker, 16 kHz, this machine",
            "recognisers": [{"id": "parakeet", "reference": "a b", "hypothesis": "a b"}],
            "clones": [{"id": "voice", "reference_embedding": [1.0, 0.0], "cloned_embedding": [1.0, 0.0]}],
            "synthesisers": [{"id": "piper", "ratings": [4, 5, 4, 5, 4]}],
            "dubs": [{"id": "ep", "planned_ms": [1000], "actual_ms": [1004]}],
        }));
        assert!(text.contains("corpus v1"));
        assert!(text.contains("conditions  one speaker, 16 kHz, this machine"));
        assert!(text.contains("WER 0.000"));
        assert!(text.contains("cosine 1.000"));
        assert!(text.contains("from 5 ratings"));
        assert!(text.contains("max 4 ms over 1 lines"));
    }
}
