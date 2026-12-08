// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use parlo_core::wav::{self, Wav};
use serde::{Deserialize, Serialize};

pub const MIN_SECONDS: f32 = 10.0;
pub const MAX_SECONDS: f32 = 30.0;
pub const MIN_RATE: u32 = 16_000;
pub const MAX_RATE: u32 = 48_000;

const QUIET: f32 = 0.0032;
const CLIPPED: f32 = 0.999;
const MAX_GAP_SECONDS: f32 = 2.0;
const MIN_SPEECH: f32 = 0.5;
const MAX_CLIPPING: f32 = 0.01;
const FRAME_MS: u32 = 20;
const MAX_PORTRAIT_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub seconds: f32,
    pub rate: u32,
    pub channels: u16,
    pub speech: f32,
    pub longest_gap: f32,
    pub clipping: f32,
}

impl Report {
    pub fn line(&self) -> String {
        format!(
            "{:.1} s at {} Hz in {} channel{}, speech in {:.0}% of it, longest gap {:.1} s, {:.1}% of the samples at full scale",
            self.seconds,
            self.rate,
            self.channels,
            if self.channels == 1 { "" } else { "s" },
            self.speech * 100.0,
            self.longest_gap,
            self.clipping * 100.0
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub language: String,
    pub transcript: String,
    pub licence: String,
    pub consent: String,
    pub reference: String,
    #[serde(default)]
    pub portrait: String,
    pub seconds: f32,
    pub rate: u32,
    pub created_at: u64,
}

pub fn check(path: &Path) -> Result<Report, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let wave = wav::read_pcm16(&bytes).map_err(|error| {
        format!(
            "{} is not a 16 bit wave file: {error}; record the reference as a wave file",
            path.display()
        )
    })?;
    check_wav(&wave)
}

pub fn check_wav(wave: &Wav) -> Result<Report, String> {
    let rate = wave.format.sample_rate();
    let channels = wave.format.channels();
    if channels != 1 {
        return Err(format!(
            "channels: a reference is recorded in one channel, and this file has {channels}"
        ));
    }
    if !(MIN_RATE..=MAX_RATE).contains(&rate) {
        return Err(format!(
            "sample rate: a reference is recorded between {MIN_RATE} and {MAX_RATE} Hz, and this file is at {rate} Hz"
        ));
    }
    let seconds = wave.samples.len() as f32 / rate as f32;
    if seconds < MIN_SECONDS {
        return Err(format!(
            "duration: a reference lasts between {MIN_SECONDS:.0} and {MAX_SECONDS:.0} seconds, and this one lasts {seconds:.1}"
        ));
    }
    if seconds > MAX_SECONDS {
        return Err(format!(
            "duration: a reference lasts between {MIN_SECONDS:.0} and {MAX_SECONDS:.0} seconds, and this one lasts {seconds:.1}; trim it and try again"
        ));
    }
    let clipping = fraction(&wave.samples, |sample| sample.abs() >= CLIPPED);
    if clipping > MAX_CLIPPING {
        return Err(format!(
            "clipping: {:.1} of every 100 samples sit at full scale, and a reference allows {:.0}; record it again with more headroom",
            clipping * 100.0,
            MAX_CLIPPING * 100.0
        ));
    }
    let frame = (rate / (1_000 / FRAME_MS)).max(1) as usize;
    let voiced: Vec<bool> = wave
        .samples
        .chunks(frame)
        .map(|chunk| rms(chunk) >= QUIET)
        .collect();
    let speech = fraction_bools(&voiced);
    let longest_gap = longest_run(&voiced, false) as f32 * FRAME_MS as f32 / 1_000.0;
    if speech < MIN_SPEECH {
        return Err(format!(
            "speech: only {:.0} of every 100 frames carry a voice, and a reference needs {:.0}",
            speech * 100.0,
            MIN_SPEECH * 100.0
        ));
    }
    if longest_gap > MAX_GAP_SECONDS {
        return Err(format!(
            "silence: the longest gap is {longest_gap:.1} seconds, and a reference allows {MAX_GAP_SECONDS:.1}; record it without a pause"
        ));
    }
    Ok(Report {
        seconds,
        rate,
        channels,
        speech,
        longest_gap,
        clipping,
    })
}

fn fraction(samples: &[f32], test: impl Fn(f32) -> bool) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let counted = samples.iter().filter(|sample| test(**sample)).count();
    counted as f32 / samples.len() as f32
}

fn fraction_bools(flags: &[bool]) -> f32 {
    if flags.is_empty() {
        return 0.0;
    }
    let counted = flags.iter().filter(|flag| **flag).count();
    counted as f32 / flags.len() as f32
}

fn longest_run(flags: &[bool], value: bool) -> usize {
    let mut longest = 0;
    let mut run = 0;
    for flag in flags {
        if *flag == value {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    longest
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let power = samples.iter().map(|sample| sample * sample).sum::<f32>();
    (power / samples.len() as f32).sqrt()
}

pub fn root(base: &Path) -> PathBuf {
    base.join("voices")
}

pub fn folder(base: &Path, id: &str) -> PathBuf {
    root(base).join(id)
}

pub fn load(base: &Path) -> Result<Vec<Profile>, String> {
    let directory = root(base);
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let mut profiles = Vec::new();
    let entries = fs::read_dir(&directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    for entry in entries.flatten() {
        let file = entry.path().join("profile.json");
        if !file.is_file() {
            continue;
        }
        let text = fs::read_to_string(&file)
            .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        match serde_json::from_str::<Profile>(&text) {
            Ok(profile) => profiles.push(profile),
            Err(_) => {
                return Err(format!(
                    "{} is not a readable voice profile; move it away and record again",
                    file.display()
                ))
            }
        }
    }
    profiles.sort_by_key(|profile| profile.name.to_lowercase());
    Ok(profiles)
}

#[derive(Debug, Clone, Default)]
pub struct Draft {
    pub name: String,
    pub language: String,
    pub transcript: String,
    pub licence: String,
    pub consent: String,
}

pub fn create(
    base: &Path,
    reference: &Path,
    portrait: Option<&Path>,
    draft: &Draft,
) -> Result<Profile, String> {
    let name = draft.name.trim();
    let language = draft.language.as_str();
    let transcript = draft.transcript.as_str();
    let licence = draft.licence.as_str();
    let consent = draft.consent.as_str();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("a voice profile needs a name between 1 and 40 characters".to_string());
    }
    let language = language.trim().to_ascii_lowercase().replace('_', "-");
    let code = language.split('-').next().unwrap_or("");
    if code.chars().count() != 2 || !code.chars().all(|character| character.is_ascii_lowercase()) {
        return Err(format!(
            "\"{language}\" is not a language code; it looks like pt or en"
        ));
    }
    if transcript.trim().chars().count() < 10 {
        return Err(
            "the transcript says what the reference says, and it is at least 10 characters"
                .to_string(),
        );
    }
    if licence.trim().is_empty() {
        return Err("say under which licence this voice may be used".to_string());
    }
    if consent.trim().is_empty() {
        return Err(
            "a profile carries the consent of the person who recorded it, written down".to_string(),
        );
    }
    let existing = load(base)?;
    if let Some(taken) = existing
        .iter()
        .find(|profile| profile.name.to_lowercase() == name.to_lowercase())
    {
        return Err(format!(
            "\"{}\" is already a voice profile; forget it first or pick another name",
            taken.name
        ));
    }
    let report = check(reference)?;
    let bytes = fs::read(reference)
        .map_err(|error| format!("cannot read {}: {error}", reference.display()))?;
    let wave = wav::read_pcm16(&bytes)
        .map_err(|error| format!("{} is not a 16 bit wave file: {error}", reference.display()))?;
    let id = slug(name);
    let folder = folder(base, &id);
    fs::create_dir_all(&folder)
        .map_err(|error| format!("cannot create {}: {error}", folder.display()))?;
    fs::write(folder.join("reference.wav"), wav::write_pcm16(&wave))
        .map_err(|error| format!("cannot write the reference: {error}"))?;
    let portrait_name = match portrait {
        Some(path) => copy_portrait(path, &folder)?,
        None => String::new(),
    };
    let profile = Profile {
        id,
        name: name.to_string(),
        language,
        transcript: transcript.trim().to_string(),
        licence: licence.trim().to_string(),
        consent: consent.trim().to_string(),
        reference: "reference.wav".to_string(),
        portrait: portrait_name,
        seconds: report.seconds,
        rate: report.rate,
        created_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or_default(),
    };
    let file = folder.join("profile.json");
    let text = serde_json::to_string_pretty(&profile)
        .map_err(|error| format!("cannot write the profile: {error}"))?;
    fs::write(&file, text).map_err(|error| format!("cannot write {}: {error}", file.display()))?;
    Ok(profile)
}

fn copy_portrait(path: &Path, folder: &Path) -> Result<String, String> {
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if !["png", "jpg", "jpeg", "webp"].contains(&extension.as_str()) {
        return Err(
            "a portrait is a png, jpg, jpeg or webp picture, and this file is none of them"
                .to_string(),
        );
    }
    let size = fs::metadata(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?
        .len();
    if size > MAX_PORTRAIT_BYTES {
        return Err(format!(
            "a portrait is at most {} MB, and this one is {} MB",
            MAX_PORTRAIT_BYTES / (1024 * 1024),
            size / (1024 * 1024)
        ));
    }
    let name = format!("portrait.{extension}");
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    fs::write(folder.join(&name), bytes)
        .map_err(|error| format!("cannot write the portrait: {error}"))?;
    Ok(name)
}

pub fn forget(base: &Path, name: &str) -> Result<Profile, String> {
    let wanted = name.trim().to_lowercase();
    let profile = load(base)?
        .into_iter()
        .find(|profile| profile.id == wanted || profile.name.to_lowercase() == wanted)
        .ok_or_else(|| format!("there is no voice profile called \"{name}\""))?;
    let folder = folder(base, &profile.id);
    fs::remove_dir_all(&folder)
        .map_err(|error| format!("cannot delete {}: {error}", folder.display()))?;
    Ok(profile)
}

fn slug(name: &str) -> String {
    let mut slug = String::new();
    for character in name.trim().chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        format!("voice-{}", std::process::id())
    } else {
        slug
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parlo_core::AudioFormat;
    use std::f32::consts::TAU;

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("parlo-profiles-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn tone(seconds: f32, amplitude: f32) -> Wav {
        let rate = 22_050;
        let total = (rate as f32 * seconds) as usize;
        let samples = (0..total)
            .map(|index| amplitude * (TAU * 220.0 * index as f32 / rate as f32).sin())
            .collect();
        Wav {
            format: AudioFormat::mono(rate).unwrap(),
            samples,
        }
    }

    fn write(folder: &Path, name: &str, wave: &Wav) -> PathBuf {
        let path = folder.join(name);
        fs::write(&path, wav::write_pcm16(wave)).unwrap();
        path
    }

    fn draft() -> Draft {
        Draft {
            name: "Ana".to_string(),
            language: "pt".to_string(),
            transcript: "uma frase qualquer para o perfil".to_string(),
            licence: "recorded by me".to_string(),
            consent: "I recorded this and I agree".to_string(),
        }
    }

    fn record(folder: &Path, path: &Path) -> Result<Profile, String> {
        create(folder, path, None, &draft())
    }

    #[test]
    fn a_clean_reference_is_measured_and_kept() {
        let folder = scratch("keep");
        let path = write(&folder, "ana.wav", &tone(12.0, 0.4));
        let profile = record(&folder, &path).unwrap();
        assert_eq!(profile.id, "ana");
        assert_eq!(profile.language, "pt");
        assert!((profile.seconds - 12.0).abs() < 0.1);
        assert_eq!(profile.reference, "reference.wav");
        assert!(super::folder(&folder, "ana")
            .join("reference.wav")
            .is_file());
        assert_eq!(load(&folder).unwrap(), vec![profile.clone()]);
        let report = check(&path).unwrap();
        assert!(report.speech > 0.9, "{}", report.line());
        assert!(report.line().contains("22"), "{}", report.line());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_short_reference_names_the_duration_check() {
        let folder = scratch("short");
        let path = write(&folder, "short.wav", &tone(3.0, 0.4));
        let refused = record(&folder, &path).unwrap_err();
        assert!(refused.starts_with("duration:"), "{refused}");
        assert!(refused.contains("3.0"), "{refused}");
        assert!(load(&folder).unwrap().is_empty());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_silent_reference_names_the_speech_check() {
        let folder = scratch("silent");
        let path = write(&folder, "silent.wav", &tone(12.0, 0.0));
        let refused = check(&path).unwrap_err();
        assert!(refused.starts_with("speech:"), "{refused}");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_reference_with_a_long_pause_names_the_silence_check() {
        let folder = scratch("gap");
        let mut wave = tone(12.0, 0.4);
        let filler = wave.format.sample_rate() as usize * 4;
        for sample in wave.samples.iter_mut().skip(1_000).take(filler) {
            *sample = 0.0;
        }
        let path = write(&folder, "gap.wav", &wave);
        let refused = check(&path).unwrap_err();
        assert!(refused.starts_with("silence:"), "{refused}");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_reference_that_hits_the_ceiling_names_the_clipping_check() {
        let folder = scratch("clip");
        let path = write(&folder, "clip.wav", &tone(12.0, 1.0));
        let refused = check(&path).unwrap_err();
        assert!(refused.starts_with("clipping:"), "{refused}");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_stereo_reference_names_the_channel_check() {
        let folder = scratch("stereo");
        let mono = tone(12.0, 0.4);
        let samples = mono
            .samples
            .iter()
            .flat_map(|sample| [*sample, *sample])
            .collect();
        let wave = Wav {
            format: AudioFormat::new(22_050, 2).unwrap(),
            samples,
        };
        let path = write(&folder, "stereo.wav", &wave);
        let refused = check(&path).unwrap_err();
        assert!(refused.starts_with("channels:"), "{refused}");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_profile_without_consent_is_refused() {
        let folder = scratch("consent");
        let path = write(&folder, "ana.wav", &tone(12.0, 0.4));
        let mut without = draft();
        without.consent = "  ".to_string();
        let refused = create(&folder, &path, None, &without).unwrap_err();
        assert!(refused.contains("consent"), "{refused}");
        assert!(load(&folder).unwrap().is_empty());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_same_name_twice_is_refused_and_the_first_one_stays() {
        let folder = scratch("duplicate");
        let path = write(&folder, "ana.wav", &tone(12.0, 0.4));
        let first = record(&folder, &path).unwrap();
        let refused = record(&folder, &path).unwrap_err();
        assert!(refused.contains("already a voice profile"), "{refused}");
        assert_eq!(load(&folder).unwrap(), vec![first]);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_profile_is_forgotten_with_its_files() {
        let folder = scratch("forget");
        let path = write(&folder, "ana.wav", &tone(12.0, 0.4));
        let profile = record(&folder, &path).unwrap();
        let reference = super::folder(&folder, &profile.id);
        assert!(reference.join("reference.wav").is_file());
        let gone = forget(&folder, "ANA").unwrap();
        assert_eq!(gone.id, "ana");
        assert!(!reference.exists());
        assert!(load(&folder).unwrap().is_empty());
        assert!(forget(&folder, "ana").is_err());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_portrait_is_kept_with_the_profile_and_a_foreign_file_is_refused() {
        let folder = scratch("portrait");
        let path = write(&folder, "ana.wav", &tone(12.0, 0.4));
        let picture = folder.join("ana.png");
        fs::write(&picture, b"\x89PNG\r\n\x1a\n").unwrap();
        let profile = create(&folder, &path, Some(&picture), &draft()).unwrap();
        assert_eq!(profile.portrait, "portrait.png");
        assert!(super::folder(&folder, "ana").join("portrait.png").is_file());
        let wrong = folder.join("notes.txt");
        fs::write(&wrong, b"hello").unwrap();
        let mut other = draft();
        other.name = "Other".to_string();
        let refused = create(&folder, &path, Some(&wrong), &other).unwrap_err();
        assert!(refused.contains("portrait"), "{refused}");
        fs::remove_dir_all(&folder).unwrap();
    }
}
