// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::registry::SynthSpec;

pub const HISTORY_LIMIT: usize = 100;
pub const PRESET_LIMIT: usize = 50;

static NEXT: AtomicU64 = AtomicU64::new(0);

fn base() -> PathBuf {
    #[cfg(test)]
    if let Ok(dir) = std::env::var("PARLO_VOICES_TEST_DIR") {
        return PathBuf::from(dir);
    }
    crate::config::data_root()
}

pub fn root() -> PathBuf {
    base().join("voices")
}

fn audio_root() -> PathBuf {
    root().join("audio")
}

fn previews_root() -> PathBuf {
    let legacy = root().join("previews");
    if legacy.is_dir() {
        let _ = fs::remove_dir_all(&legacy);
    }
    base().join("previews")
}

fn preview_path(id: &str, language: &str) -> PathBuf {
    let safe: String = id
        .chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() || letter == '-' || letter == '_' {
                letter
            } else {
                '-'
            }
        })
        .collect();
    let language: String = language
        .chars()
        .filter(|letter| letter.is_ascii_alphanumeric())
        .collect();
    previews_root().join(format!("{safe}-{language}.wav"))
}

/// A preview is the same sentence in the same voice every time, so the first
/// render is kept on disk and every later click answers from the file.
pub fn read_preview(id: &str, language: &str) -> Option<Vec<u8>> {
    fs::read(preview_path(id, language)).ok()
}

pub fn write_preview(id: &str, language: &str, bytes: &[u8]) -> std::io::Result<()> {
    let path = preview_path(id, language);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes)
}

fn selection_path() -> PathBuf {
    root().join("engine.txt")
}

fn presets_path() -> PathBuf {
    root().join("presets.json")
}

fn history_path() -> PathBuf {
    root().join("history.jsonl")
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

fn reading(path: &PathBuf) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// The engine chosen in the app, which survives a restart because it is a file
/// next to the presets.
pub fn selected() -> Option<&'static SynthSpec> {
    let id = reading(&selection_path());
    let id = id.trim();
    if id.is_empty() {
        return None;
    }
    crate::registry::engine(id)
}

pub fn active() -> Option<&'static SynthSpec> {
    selected().or_else(crate::voice::default_engine)
}

pub fn select(id: &str) -> Result<&'static SynthSpec, String> {
    let Some(spec) = crate::registry::engine(id.trim()) else {
        return Err(format!(
            "this build has no {id} speech engine; it offers {}",
            ids()
        ));
    };
    if let Err(error) = fs::create_dir_all(root()) {
        return Err(format!("could not write {}: {error}", root().display()));
    }
    fs::write(selection_path(), format!("{}\n", spec.id))
        .map_err(|error| format!("could not keep the choice: {error}"))?;
    Ok(spec)
}

fn ids() -> String {
    crate::registry::SYNTHESIS
        .iter()
        .map(|spec| spec.id)
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn engines() -> Value {
    let chosen = active().map(|spec| spec.id);
    let rows: Vec<Value> = crate::registry::SYNTHESIS
        .iter()
        .map(|spec| {
            let status = crate::synth::status_of(spec);
            json!({
                "id": spec.id,
                "name": spec.name,
                "licence": spec.licence,
                "languages": spec.languages(),
                "voices": spec.voices,
                "commercial": spec.commercial,
                "accepted": crate::licence::accepted(spec),
                "licence_text": crate::licence::licence_text(spec),
                "switched_on": crate::licence::switch_on(spec.id),
                "cloning": crate::registry::flag_for(spec.id).is_some(),
                "design": spec.design,
                "running": status.running,
                "installed": status.installed,
                "detail": status.detail,
                "selected": chosen == Some(spec.id),
            })
        })
        .collect();
    json!({
        "engines": rows,
        "selected": chosen,
        "count": rows.len(),
    })
}

/// The receipt the app writes when a person accepts a non commercial engine.
/// Accepting also turns the engine on, because the switch is the thing the
/// licence gates and a second hidden step would leave it looking broken.
pub fn accept_licence(id: &str) -> Result<Value, String> {
    let Some(spec) = crate::registry::engine(id.trim()) else {
        return Err(format!(
            "this build has no {id} speech engine; it offers {}",
            ids()
        ));
    };
    if spec.commercial {
        return Ok(json!({
            "accepted": true,
            "already": true,
            "licence": spec.licence,
        }));
    }
    let receipt = crate::licence::accept(spec)?;
    if crate::registry::flag_for(spec.id).is_some() {
        crate::licence::turn(spec.id, true)?;
    }
    Ok(json!({
        "accepted": true,
        "already": false,
        "licence": spec.licence,
        "accepted_at": receipt.map(|receipt| receipt.accepted_at),
        "switched_on": crate::licence::switch_on(spec.id),
    }))
}

fn carries_the_pack(models: &[&crate::registry::ModelSpec]) -> Vec<&'static str> {
    models
        .iter()
        .filter(|model| {
            matches!(model.source, crate::registry::Source::Voice(_))
                && models.iter().any(|other| {
                    !std::ptr::eq(*other, **model)
                        && crate::voice::model_path(other) == crate::voice::model_path(model)
                })
        })
        .map(|model| model.id)
        .collect()
}

pub fn catalogue() -> Value {
    let engine = active();
    let ordered: Vec<&crate::registry::SynthSpec> = engine
        .into_iter()
        .chain(
            crate::registry::SYNTHESIS
                .iter()
                .filter(move |spec| Some(spec.id) != engine.map(|engine| engine.id)),
        )
        .filter(|spec| crate::registry::enabled(spec) && !spec.cloning())
        .collect();
    let mut voices: Vec<Value> = Vec::new();
    for spec in ordered {
        let models: Vec<&crate::registry::ModelSpec> = spec
            .voices
            .iter()
            .filter_map(|id| crate::registry::model(id))
            .collect();
        let carriers = carries_the_pack(&models);
        for model in models {
            if carriers.contains(&model.id) {
                continue;
            }
            let meta = crate::voice_meta::of(model.id, model);
            let mut voice = json!({
                "id": model.id,
                "name": model.name,
                "languages": model.languages,
                "licence": model.licence,
                "engine": spec.id,
                "tier": crate::registry::tier(spec),
                "size_mb": model.bytes / 1_000_000,
                // A built in voice is the build itself, so it is installed on
                // every machine the build runs on.
                "installed": matches!(model.source, crate::registry::Source::Builtin)
                    || crate::voice::model_path(model).is_file(),
            });
            if let Some(accent) = meta.accent {
                voice["accent"] = accent.into();
            }
            if let Some(gender) = meta.gender {
                voice["gender"] = gender.into();
            }
            if let Some(variant) = meta.variant {
                voice["variant"] = variant.into();
            }
            voices.push(voice);
        }
    }
    let best: serde_json::Map<String, Value> = voices
        .iter()
        .filter_map(|voice| voice.get("languages")?.as_array())
        .flatten()
        .filter_map(|language| language.as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter_map(|language| {
            crate::voice::best_for_language(language)
                .map(|choice| (language.to_string(), json!(choice.model.id)))
        })
        .collect();
    json!({
        "engine": engine.map(|spec| json!({
            "id": spec.id,
            "name": spec.name,
            "licence": spec.licence,
            "design": spec.design,
        })),
        "voices": voices,
        "best": best,
        "presets": presets().iter().map(Preset::value).collect::<Vec<_>>(),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub engine: String,
    pub voice: String,
    pub speed: f32,
    pub at: u64,
}

impl Preset {
    pub fn value(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "engine": self.engine,
            "voice": self.voice,
            "speed": self.speed,
            "at": self.at,
        })
    }
}

pub fn presets() -> Vec<Preset> {
    let text = reading(&presets_path());
    serde_json::from_str::<Vec<Preset>>(&text).unwrap_or_default()
}

fn write_presets(list: &[Preset]) -> Result<(), String> {
    fs::create_dir_all(root())
        .map_err(|error| format!("could not make the voices folder: {error}"))?;
    let text = serde_json::to_string_pretty(list).map_err(|error| error.to_string())?;
    fs::write(presets_path(), text).map_err(|error| format!("could not keep the presets: {error}"))
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    for character in name.trim().chars() {
        if character.is_ascii_alphanumeric() {
            out.push(character.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

pub fn create_preset(name: &str, voice: &str, speed: f32) -> Result<Preset, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("a preset needs a name".to_string());
    }
    if name.chars().count() > 60 {
        return Err("a preset name is at most 60 characters".to_string());
    }
    if !(0.5..=2.0).contains(&speed) {
        return Err("a preset speed is between 0.5 and 2".to_string());
    }
    let Some(engine) = active() else {
        return Err("this build has no speech engine to keep a preset for".to_string());
    };
    let choice = crate::voice::resolve(engine.id, voice)?;
    let mut list = presets();
    if list
        .iter()
        .any(|preset| preset.name.eq_ignore_ascii_case(name))
    {
        return Err(format!("there is already a preset named {name}"));
    }
    if list.len() >= PRESET_LIMIT {
        return Err(format!(
            "there are already {PRESET_LIMIT} presets; remove one first"
        ));
    }
    let base = slug(name);
    let mut id = base.clone();
    let mut count = 2;
    while list.iter().any(|preset| preset.id == id) {
        id = format!("{base}-{count}");
        count += 1;
    }
    let preset = Preset {
        id,
        name: name.to_string(),
        engine: engine.id.to_string(),
        voice: choice.model.id.to_string(),
        speed,
        at: now_seconds(),
    };
    list.push(preset.clone());
    write_presets(&list)?;
    Ok(preset)
}

pub fn remove_preset(id: &str) -> Result<bool, String> {
    let mut list = presets();
    let before = list.len();
    list.retain(|preset| preset.id != id);
    if list.len() == before {
        return Ok(false);
    }
    write_presets(&list)?;
    Ok(true)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub at: u64,
    pub engine: String,
    pub voice: String,
    pub text: String,
    pub chars: usize,
    pub seconds: f64,
    pub rate: u32,
    pub ms: u64,
    pub bytes: usize,
    pub file: String,
}

impl Entry {
    pub fn value(&self) -> Value {
        json!({
            "id": self.id,
            "at": self.at,
            "engine": self.engine,
            "voice": self.voice,
            "text": self.text,
            "chars": self.chars,
            "seconds": self.seconds,
            "rate": self.rate,
            "ms": self.ms,
            "bytes": self.bytes,
            "file": self.file,
            "path": self.path().display().to_string(),
        })
    }

    pub fn path(&self) -> PathBuf {
        audio_root().join(&self.file)
    }
}

pub fn history() -> Vec<Entry> {
    reading(&history_path())
        .lines()
        .filter_map(|line| serde_json::from_str::<Entry>(line).ok())
        .collect()
}

pub fn clear_history() -> Result<usize, String> {
    let entries = history();
    let _ = fs::remove_dir_all(audio_root());
    match fs::remove_file(history_path()) {
        Ok(()) => Ok(entries.len()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(format!("could not clear the history: {error}")),
    }
}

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
    say_with(engine, voice, text, speed, |engine, voice, text, speed| {
        crate::synth::speak_paced(engine, text, voice, speed, None)
    })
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
    let text = text.trim();
    if text.is_empty() {
        return Err("there is no text to read".to_string());
    }
    if text.chars().count() > 4_000 {
        return Err("the text is longer than 4000 characters".to_string());
    }
    let spec = match engine.map(str::trim).filter(|id| !id.is_empty()) {
        Some(id) => crate::registry::engine(id)
            .ok_or_else(|| format!("this build has no {id} speech engine; it offers {}", ids()))?,
        None => {
            active().ok_or_else(|| "this build has no speech engine to read with".to_string())?
        }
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
    let started = Instant::now();
    let (pcm, rate) = speak(spec.id, choice.model.id, text, speed)?;
    if pcm.is_empty() {
        return Err(format!(
            "the {} speech engine answered with no samples",
            spec.id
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
        engine: spec.id.to_string(),
        voice: choice.model.id.to_string(),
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
        .join("\n");
    fs::write(history_path(), format!("{text_out}\n"))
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

#[cfg(test)]
pub(crate) static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::MutexGuard;

    fn sandbox(name: &str) -> (MutexGuard<'static, ()>, PathBuf) {
        let guard = super::ENV.lock().unwrap_or_else(|error| error.into_inner());
        let dir = std::env::temp_dir().join(format!("parlo-voices-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        std::env::set_var("PARLO_VOICES_TEST_DIR", &dir);
        (guard, dir)
    }

    #[test]
    fn a_preview_is_kept_once_and_read_back() {
        let (_guard, dir) = sandbox("preview");
        assert!(read_preview("voice-kokoro-af-heart", "en").is_none());
        write_preview("voice-kokoro-af-heart", "en", b"RIFF").unwrap();
        assert_eq!(
            read_preview("voice-kokoro-af-heart", "en").unwrap(),
            b"RIFF"
        );
        assert!(read_preview("voice-kokoro-af-heart", "pt").is_none());
        assert!(preview_path("../escape", "en").starts_with(previews_root()));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_catalogue_carries_the_engines_the_build_has() {
        let (_guard, dir) = sandbox("catalogue");
        let list = engines();
        let rows = list["engines"].as_array().unwrap();
        assert_eq!(rows.len(), crate::registry::SYNTHESIS.len());
        assert!(rows.len() >= 23);
        assert!(rows.iter().any(|row| row["id"] == "espeak-ng"));
        assert!(rows.iter().any(|row| row["id"] == "sapi"));
        assert!(rows.iter().all(|row| row["licence"].as_str().is_some()));
        assert_eq!(
            list["selected"],
            json!(crate::voice::default_engine().unwrap().id)
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_engine_stays_chosen_after_it_is_written() {
        let (_guard, dir) = sandbox("select");
        let chosen = select("espeak-ng").unwrap();
        assert_eq!(chosen.id, "espeak-ng");
        assert_eq!(selected().unwrap().id, "espeak-ng");
        assert!(select("no-such-engine").is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_preset_is_kept_listed_and_removed() {
        let (_guard, dir) = sandbox("presets");
        select("espeak-ng").unwrap();
        let preset = create_preset("Slow Portuguese", "voice-espeak-ng-pt", 0.9).unwrap();
        assert_eq!(preset.id, "slow-portuguese");
        assert_eq!(presets().len(), 1);
        assert!(create_preset("Slow Portuguese", "voice-espeak-ng-pt", 0.9).is_err());
        assert!(create_preset("Elsewhere", "voice-piper-pt", 1.0).is_err());
        assert!(remove_preset(&preset.id).unwrap());
        assert!(!remove_preset(&preset.id).unwrap());
        assert!(presets().is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_synthesis_is_written_as_wav_and_recorded() {
        let (_guard, dir) = sandbox("say");
        select("espeak-ng").unwrap();
        let rendered = say_with(
            None,
            None,
            "bom dia",
            Some(1.1),
            |engine, voice, text, speed| {
                assert_eq!(engine, "espeak-ng");
                assert_eq!(voice, "voice-espeak-ng-pt");
                assert_eq!(text, "bom dia");
                assert_eq!(speed, Some(1.1));
                Ok((vec![0u8; 4_800], 24_000))
            },
        )
        .unwrap();
        assert_eq!(&rendered.audio[..4], b"RIFF");
        assert_eq!(rendered.entry.engine, "espeak-ng");
        assert!((rendered.entry.seconds - 0.1).abs() < 0.001);
        assert!(rendered.entry.path().is_file());
        assert_eq!(history().len(), 1);
        assert!(audio_of(&rendered.entry.id).is_some());
        assert!(audio_of("say-nope").is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_engine_error_is_returned_and_records_nothing() {
        let (_guard, dir) = sandbox("error");
        let error = say_with(None, None, "ola", None, |_, _, _, _| {
            Err("the espeak-ng command is not installed here".to_string())
        })
        .unwrap_err();
        assert!(error.contains("espeak-ng"));
        assert!(history().is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn clearing_the_history_removes_the_lines_and_the_audio() {
        let (_guard, dir) = sandbox("clear");
        select("native").unwrap();
        say_with(None, Some("voice-native-en"), "one", None, |_, _, _, _| {
            Ok((vec![0u8; 320], 16_000))
        })
        .unwrap();
        assert_eq!(clear_history().unwrap(), 1);
        assert!(history().is_empty());
        let _ = fs::remove_dir_all(dir);
    }
}
