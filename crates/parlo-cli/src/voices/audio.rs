use super::*;

/// A WAV file of mono 16 bit samples at the rate the engine answered with.
pub fn wav(pcm: &[u8], rate: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(44 + pcm.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + pcm.len()) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    out.extend_from_slice(pcm);
    out
}

#[derive(Debug)]
pub struct Rendered {
    pub entry: Entry,
    pub audio: Vec<u8>,
}

/// Reads the text with the engine and voice the request names, falling back to
/// the engine chosen in the app, writes the WAV beside the history and records
/// the line that says what happened.
pub fn say(
    engine: Option<&str>,
    voice: Option<&str>,
    text: &str,
    speed: Option<f32>,
) -> Result<Rendered, String> {
    let named = voice.map(str::trim).filter(|id| !id.is_empty());
    let unnamed_engine = engine.map(str::trim).filter(|id| !id.is_empty()).is_none();
    if unnamed_engine {
        if let Some(named) = named {
            if let Some(listed) = crate::design::by_id(named) {
                let tags = listed.tags.clone();
                return match crate::voice::design_engine() {
                    Some(spec) => record(spec.id, named, text, speed, |engine, _, text, speed| {
                        crate::synth::speak_designed(engine, text, &tags, speed)
                    }),
                    None => fallback(text, speed),
                };
            }
        }
    }
    say_with(engine, voice, text, speed, |engine, voice, text, speed| {
        crate::synth::speak_paced(engine, text, voice, speed, None)
    })
}

/// Reads with the best voice that is installed, for a stored choice that names
/// a designed voice when the designing engine is gone.
fn fallback(text: &str, speed: Option<f32>) -> Result<Rendered, String> {
    let best = crate::voice::best_for_language("en").ok_or_else(|| {
        "the designing voice is not installed and no other voice can read this".to_string()
    })?;
    record(
        best.engine.id,
        best.model.id,
        text,
        speed,
        |engine, voice, text, speed| crate::synth::speak_paced(engine, text, voice, speed, None),
    )
}

pub fn say_with<F>(
    engine: Option<&str>,
    voice: Option<&str>,
    text: &str,
    speed: Option<f32>,
    speak: F,
) -> Result<Rendered, String>
where
    F: FnOnce(&str, &str, &str, Option<f32>) -> Result<(Vec<u8>, u32), String>,
{
    let text = checked(text)?;
    let spec = match engine.map(str::trim).filter(|id| !id.is_empty()) {
        Some(id) => crate::registry::engine(id)
            .ok_or_else(|| format!("this build has no {id} speech engine; it offers {}", ids()))?,
        None => voice
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .and_then(crate::voice::engine_for)
            .or_else(active)
            .ok_or_else(|| "this build has no speech engine to read with".to_string())?,
    };
    let voice = match voice.map(str::trim).filter(|id| !id.is_empty()) {
        Some(id) => id.to_string(),
        None => spec
            .voices
            .first()
            .map(|id| id.to_string())
            .ok_or_else(|| {
                format!(
                    "the {} speech engine has no voice of its own; it reads a voice built from words",
                    spec.id
                )
            })?,
    };
    let choice = crate::voice::resolve(spec.id, &voice)?;
    record(spec.id, choice.model.id, text, speed, speak)
}

fn checked(text: &str) -> Result<&str, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("there is no text to read".to_string());
    }
    if text.chars().count() > 4_000 {
        return Err("the text is longer than 4000 characters".to_string());
    }
    Ok(text)
}

fn record<F>(
    engine: &str,
    voice: &str,
    text: &str,
    speed: Option<f32>,
    speak: F,
) -> Result<Rendered, String>
where
    F: FnOnce(&str, &str, &str, Option<f32>) -> Result<(Vec<u8>, u32), String>,
{
    let text = checked(text)?;
    let started = Instant::now();
    let (pcm, rate) = speak(engine, voice, text, speed)?;
    if pcm.is_empty() {
        return Err(format!(
            "the {engine} speech engine answered with no samples"
        ));
    }
    let audio = wav(&pcm, rate);
    let at = now_seconds();
    let id = format!("say-{at}-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    fs::create_dir_all(audio_root())
        .map_err(|error| format!("could not make {}: {error}", audio_root().display()))?;
    let file = format!("{id}.wav");
    fs::write(audio_root().join(&file), &audio)
        .map_err(|error| format!("could not write the audio: {error}"))?;
    let mut short = text.to_string();
    if short.chars().count() > 120 {
        short = short.chars().take(120).collect::<String>() + "…";
    }
    let entry = Entry {
        id,
        at,
        engine: engine.to_string(),
        voice: voice.to_string(),
        text: short,
        chars: text.chars().count(),
        seconds: (pcm.len() as f64 / 2.0) / f64::from(rate.max(1)),
        rate,
        ms: started.elapsed().as_millis() as u64,
        bytes: audio.len(),
        file,
    };
    let mut list = history();
    list.push(entry.clone());
    if list.len() > HISTORY_LIMIT {
        let cut = list.len() - HISTORY_LIMIT;
        list.drain(..cut);
    }
    let _ = fs::create_dir_all(root());
    let text_out = list
        .iter()
        .map(|entry| serde_json::to_string(entry).unwrap_or_default())
        .collect::<Vec<_>>()
        .join(
            "
",
        );
    fs::write(
        history_path(),
        format!(
            "{text_out}
"
        ),
    )
    .map_err(|error| format!("could not record the synthesis: {error}"))?;
    Ok(Rendered { entry, audio })
}

pub fn peaks_of(id: &str, count: usize) -> Option<Vec<f32>> {
    let bytes = audio_of(id)?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut channels = 1usize;
    let mut bits = 16usize;
    let mut data: Option<&[u8]> = None;
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let name = &bytes[at..at + 4];
        let size = u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]])
            as usize;
        let body = at + 8;
        if body + size > bytes.len() {
            break;
        }
        if name == b"fmt " && size >= 16 {
            channels = u16::from_le_bytes([bytes[body + 2], bytes[body + 3]]).max(1) as usize;
            bits = u16::from_le_bytes([bytes[body + 14], bytes[body + 15]]) as usize;
        } else if name == b"data" {
            data = Some(&bytes[body..body + size]);
            break;
        }
        at = body + size + (size % 2);
    }
    let data = data?;
    if bits != 16 {
        return None;
    }
    let frame = channels * 2;
    if frame == 0 || data.len() < frame {
        return None;
    }
    let frames = data.len() / frame;
    let buckets = count.clamp(24, 512);
    let mut peaks = Vec::with_capacity(buckets);
    for bucket in 0..buckets {
        let start = bucket * frames / buckets;
        let end = ((bucket + 1) * frames / buckets).max(start + 1).min(frames);
        let mut peak = 0u16;
        for frame_index in start..end {
            for channel in 0..channels {
                let offset = frame_index * frame + channel * 2;
                let sample = i16::from_le_bytes([data[offset], data[offset + 1]]);
                peak = peak.max(sample.unsigned_abs());
            }
        }
        peaks.push((peak as f32 / 32768.0).min(1.0));
    }
    Some(peaks)
}

pub fn audio_of(id: &str) -> Option<Vec<u8>> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    let file = format!("{id}.wav");
    if !history().iter().any(|entry| entry.file == file) {
        return None;
    }
    fs::read(audio_root().join(file)).ok()
}
