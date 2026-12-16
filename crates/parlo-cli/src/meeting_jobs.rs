// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::serve::Session;

pub const EXTENSIONS: [&str; 16] = [
    "wav", "mp3", "m4a", "m4b", "mp4", "m4v", "mov", "webm", "mkv", "ogg", "oga", "opus", "flac",
    "aac", "wma", "mpga",
];

const CHUNK_BYTES: usize = 16_000 * 2 * 20;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Step {
    pub key: String,
    pub label: String,
    pub done: bool,
    pub current: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub title: String,
    pub filename: String,
    pub source_ext: String,
    pub speakers: Option<usize>,
    pub language: Option<String>,
    pub state: String,
    pub stage: String,
    pub progress: f32,
    pub steps: Vec<Step>,
    pub meeting_id: Option<String>,
    pub error: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    pub created_at: u64,
    pub updated_at: u64,
}

enum Failure {
    Stop,
    Message(String),
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Failure::Message(message)
    }
}

struct LanguageRestore<'a> {
    session: &'a Session,
    from: String,
    to: String,
}

impl Drop for LanguageRestore<'_> {
    fn drop(&mut self) {
        let _ = self.session.switch_languages(&self.from, &self.to);
    }
}

const DETECT_SECONDS: usize = 10;

fn detect_language(session: &Session, pcm16: &[u8]) -> Option<String> {
    if pcm16.len() < 32_000 {
        return None;
    }
    let mut end = (DETECT_SECONDS * 32_000).min(pcm16.len());
    end -= end % 2;
    let (heard, _) = session.write(&pcm16[..end], "", None).ok()?;
    let preferred = crate::config::load().preferred_languages();
    crate::language::guess(&heard, &preferred).map(|guess| guess.language)
}

fn switch_language<'a>(session: &'a Session, language: &str) -> Option<LanguageRestore<'a>> {
    let current = session.languages();
    if language == current.0 {
        return None;
    }
    let pair_to = if language == current.1 {
        current.0.clone()
    } else {
        current.1.clone()
    };
    session.switch_languages(language, &pair_to).ok()?;
    Some(LanguageRestore {
        session,
        from: current.0,
        to: current.1,
    })
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default()
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

pub fn folder() -> PathBuf {
    crate::meeting::folder().join("jobs")
}

pub fn dir(id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err("a job id is made of letters, digits and dashes".to_string());
    }
    Ok(folder().join(id))
}

pub fn extension(name: &str) -> Option<String> {
    let extension = Path::new(name)
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())?;
    EXTENSIONS
        .contains(&extension.as_str())
        .then_some(extension)
}

pub fn title_from(name: &str) -> String {
    Path::new(name)
        .file_stem()
        .and_then(|value| value.to_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(120).collect())
        .unwrap_or_else(|| "Meeting".to_string())
}

fn steps() -> Vec<Step> {
    [
        ("read", "Read the audio"),
        ("speakers", "Separate speakers"),
        ("transcribe", "Transcribe speech"),
        ("notes", "Write notes and tasks"),
    ]
    .into_iter()
    .map(|(key, label)| Step {
        key: key.to_string(),
        label: label.to_string(),
        done: false,
        current: false,
    })
    .collect()
}

pub fn new_job(
    id: &str,
    title: &str,
    filename: &str,
    source_ext: &str,
    speakers: Option<usize>,
    language: Option<String>,
) -> Job {
    let stamp = now();
    Job {
        id: id.to_string(),
        title: title.to_string(),
        filename: filename.to_string(),
        source_ext: source_ext.to_string(),
        speakers,
        language,
        state: "running".to_string(),
        stage: "reading".to_string(),
        progress: 0.02,
        steps: steps(),
        meeting_id: None,
        error: None,
        note: None,
        created_at: stamp,
        updated_at: stamp,
    }
}

fn active() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    static ACTIVE: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    ACTIVE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn begin(id: &str) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    active()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .insert(id.to_string(), Arc::clone(&flag));
    flag
}

pub fn end(id: &str) {
    active()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .remove(id);
}

pub fn is_active(id: &str) -> bool {
    active()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .contains_key(id)
}

pub fn cancel(id: &str) -> bool {
    let guard = active().lock().unwrap_or_else(|error| error.into_inner());
    match guard.get(id) {
        Some(flag) => {
            flag.store(true, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

pub fn write(dir: &Path, job: &mut Job) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    job.updated_at = now();
    let text = serde_json::to_string_pretty(job)
        .map_err(|error| format!("cannot encode the job: {error}"))?;
    let path = dir.join("manifest.json");
    fs::write(&path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub fn read(dir: &Path) -> Result<Job, String> {
    let path = dir.join("manifest.json");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

fn stale(job: &mut Job, dir: &Path) {
    if job.state == "running" && !is_active(&job.id) {
        job.state = "failed".to_string();
        job.error = Some("Parlo closed before this job finished.".to_string());
        for step in &mut job.steps {
            step.current = false;
        }
        let _ = write(dir, job);
    }
}

pub fn read_job(id: &str) -> Result<Job, String> {
    let dir = dir(id)?;
    if !dir.is_dir() {
        return Err("no such job".to_string());
    }
    let mut job = read(&dir)?;
    stale(&mut job, &dir);
    Ok(job)
}

pub fn list() -> Vec<Job> {
    let Ok(entries) = fs::read_dir(folder()) else {
        return Vec::new();
    };
    let mut jobs: Vec<Job> = entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            read_job(&name).ok()
        })
        .collect();
    jobs.sort_by_key(|job| std::cmp::Reverse(job.created_at));
    jobs.truncate(30);
    jobs
}

pub fn remove(id: &str) -> Result<(), String> {
    let dir = dir(id)?;
    if is_active(id) {
        return Err("stop this job before removing it".to_string());
    }
    match fs::remove_dir_all(&dir) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", dir.display())),
    }
}

pub fn source_file(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("source.") {
            return Some(path);
        }
    }
    None
}

fn stop(flag: &AtomicBool) -> Result<(), Failure> {
    if flag.load(Ordering::Relaxed) {
        Err(Failure::Stop)
    } else {
        Ok(())
    }
}

fn decode(source: &Path, extension: &str, dir: &Path) -> Result<(Vec<u8>, f32), String> {
    let raw =
        fs::read(source).map_err(|error| format!("cannot read {}: {error}", source.display()))?;
    if extension == "wav" {
        if let Ok(decoded) = crate::serve::audio::decode(&raw) {
            return Ok(decoded);
        }
    }
    let decoded = dir.join("decoded.wav");
    let args: Vec<String> = vec![
        "-nostdin".into(),
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        source.to_string_lossy().to_string(),
        "-vn".into(),
        "-ac".into(),
        "1".into(),
        "-ar".into(),
        "16000".into(),
        "-c:a".into(),
        "pcm_s16le".into(),
        decoded.to_string_lossy().to_string(),
    ];
    crate::media::run(&args)?;
    let bytes =
        fs::read(&decoded).map_err(|error| format!("cannot read the decoded audio: {error}"))?;
    let _ = fs::remove_file(&decoded);
    crate::serve::audio::decode(&bytes)
}

fn speaker_at(turns: &[crate::diarize::Turn], start_ms: u64, end_ms: u64) -> usize {
    let mut best = (0u64, 1usize);
    for turn in turns {
        let overlap = turn
            .end
            .min(end_ms)
            .saturating_sub(turn.start.max(start_ms));
        if overlap > best.0 {
            best = (overlap, turn.speaker);
        }
    }
    best.1.max(1)
}

fn transcribe(
    session: &Session,
    dir: &Path,
    job: &mut Job,
    source: &Path,
    flag: &AtomicBool,
) -> Result<String, Failure> {
    stop(flag)?;
    job.stage = "reading".to_string();
    for step in &mut job.steps {
        step.current = step.key == "read";
    }
    write(dir, job)?;
    let (pcm16, seconds) = decode(source, &job.source_ext, dir)?;
    let _language = if job.language.is_none() {
        detect_language(session, &pcm16).and_then(|language| {
            let restore = switch_language(session, &language);
            if restore.is_some() {
                job.language = Some(language);
            }
            restore
        })
    } else {
        None
    };
    for step in &mut job.steps {
        if step.key == "read" {
            step.done = true;
            step.current = false;
        }
    }
    job.progress = 0.2;
    job.stage = "speakers".to_string();
    for step in &mut job.steps {
        if step.key == "speakers" {
            step.current = true;
        }
    }
    write(dir, job)?;
    stop(flag)?;
    let turns = match session.diarize(&pcm16, job.speakers) {
        Ok(diarization) => diarization.turns,
        Err(error) => {
            if error.contains("no voice") || error.contains("at least a second") {
                job.note = Some(
                    "Speakers could not be separated, so every line is Speaker 1.".to_string(),
                );
            } else {
                job.note = Some(
                    "Speaker separation is not ready on this computer, so every line is Speaker 1."
                        .to_string(),
                );
            }
            Vec::new()
        }
    };
    for step in &mut job.steps {
        if step.key == "speakers" {
            step.done = true;
            step.current = false;
        }
    }
    job.progress = 0.36;
    job.stage = "transcribing".to_string();
    for step in &mut job.steps {
        if step.key == "transcribe" {
            step.current = true;
        }
    }
    write(dir, job)?;
    let total = pcm16.len();
    let mut offset = 0usize;
    let mut pieces: Vec<(u64, String, String)> = Vec::new();
    while offset < total {
        stop(flag)?;
        let end = (offset + CHUNK_BYTES).min(total);
        let start_ms = ((offset as u64) * 1_000) / (16_000 * 2);
        let end_ms = ((end as u64) * 1_000) / (16_000 * 2);
        let text = session.dictate(&pcm16[offset..end])?;
        let spoken = text.trim();
        if !spoken.is_empty() {
            let speaker = speaker_at(&turns, start_ms, end_ms.max(start_ms + 1));
            pieces.push((start_ms, format!("Speaker {speaker}"), spoken.to_string()));
        }
        offset = end;
        let fraction = offset as f32 / total.max(1) as f32;
        job.progress = 0.36 + 0.5 * fraction;
        job.stage = "transcribing".to_string();
        write(dir, job)?;
    }
    if pieces.is_empty() {
        return Err(Failure::Message(
            "No speech was found in this recording.".to_string(),
        ));
    }
    for step in &mut job.steps {
        if step.key == "transcribe" {
            step.done = true;
            step.current = false;
        }
    }
    stop(flag)?;
    job.progress = 0.9;
    job.stage = "notes".to_string();
    for step in &mut job.steps {
        if step.key == "notes" {
            step.current = true;
        }
    }
    write(dir, job)?;
    let mut meeting = crate::meeting::start_with(&job.title, job.speakers)?;
    for (at_ms, speaker, text) in &pieces {
        crate::meeting::append(&mut meeting, speaker, text, *at_ms)?;
    }
    if seconds > 0.0 && meeting.segments.is_empty() {
        return Err(Failure::Message(
            "No speech was found in this recording.".to_string(),
        ));
    }
    for named in crate::speakers::infer(&meeting.segments) {
        let _ = crate::meeting::name_speaker(
            &mut meeting,
            &named.speaker,
            Some(&named.name),
            &named.evidence,
        );
    }
    let original =
        fs::read(source).map_err(|error| format!("cannot read {}: {error}", source.display()))?;
    crate::meeting::save_recording(&meeting.id, &job.source_ext, &original)?;
    crate::meeting::save(&meeting)?;
    for step in &mut job.steps {
        if step.key == "notes" {
            step.done = true;
            step.current = false;
        }
    }
    Ok(meeting.id)
}

pub fn run(session: &Session, dir: &Path, job: &mut Job, source: &Path, flag: &AtomicBool) {
    let stored = session.languages();
    let mut switched = false;
    if let Some(language) = job.language.as_deref() {
        if language != stored.0 {
            let pair_to = if language == stored.1 {
                stored.0.clone()
            } else {
                stored.1.clone()
            };
            match session.switch_languages(language, &pair_to) {
                Ok(()) => switched = true,
                Err(_) => {
                    job.note = Some(format!(
                        "The speech model could not switch to {language}, so it read the audio in its current language."
                    ));
                }
            }
        }
    }
    let result = transcribe(session, dir, job, source, flag);
    if switched {
        let _ = session.switch_languages(&stored.0, &stored.1);
    }
    match result {
        Ok(id) => {
            let _ = fs::remove_file(source);
            job.state = "done".to_string();
            job.stage = "done".to_string();
            job.progress = 1.0;
            job.meeting_id = Some(id);
            job.error = None;
        }
        Err(Failure::Stop) => {
            job.state = "cancelled".to_string();
            job.stage = "cancelled".to_string();
            for step in &mut job.steps {
                step.current = false;
            }
            job.error = Some("Stopped before this job finished.".to_string());
        }
        Err(Failure::Message(message)) => {
            job.state = "failed".to_string();
            job.stage = "failed".to_string();
            for step in &mut job.steps {
                step.current = false;
            }
            job.error = Some(message);
        }
    }
    let _ = write(dir, job);
    end(&job.id);
}
