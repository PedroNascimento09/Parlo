// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicU64 = AtomicU64::new(0);

use serde::{Deserialize, Serialize};

pub(crate) mod live;
mod names;
pub use names::infer_names;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Name {
    pub name: String,
    pub evidence: String,
    pub inferred: bool,
    pub applied_at: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub at_ms: u64,
    pub speaker: String,
    pub text: String,
    #[serde(default)]
    pub name: Option<Name>,
}

impl Segment {
    pub fn spoken_by(&self) -> &str {
        self.name
            .as_ref()
            .map(|name| name.name.as_str())
            .unwrap_or(&self.speaker)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ManualKind {
    Task,
    Decision,
    Question,
}

impl ManualKind {
    pub fn parse(text: &str) -> Result<Self, String> {
        match text.trim() {
            "task" => Ok(Self::Task),
            "decision" => Ok(Self::Decision),
            "question" => Ok(Self::Question),
            _ => Err("an added item is a task, a decision or a question".to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualItem {
    pub kind: ManualKind,
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Meeting {
    pub id: String,
    pub title: String,
    pub started_at: u64,
    #[serde(default)]
    pub segments: Vec<Segment>,
    #[serde(default)]
    pub speaker_hint: Option<usize>,
    #[serde(default)]
    pub done: Vec<u64>,
    #[serde(default)]
    pub manual: Vec<ManualItem>,
}

impl Meeting {
    pub fn set_done(&mut self, at_ms: u64, done: bool) {
        self.done.retain(|moment| *moment != at_ms);
        if done {
            self.done.push(at_ms);
        }
    }

    pub fn add_manual(&mut self, kind: ManualKind, text: &str) -> Result<(), String> {
        let spoken = text.trim();
        if spoken.is_empty() {
            return Err("an added item needs words".to_string());
        }
        if spoken.chars().count() > 400 {
            return Err("an added item is at most 400 characters".to_string());
        }
        if self.manual.iter().filter(|item| item.kind == kind).count() >= 100 {
            return Err("a meeting keeps at most 100 added items of one kind".to_string());
        }
        self.manual.push(ManualItem {
            kind,
            text: spoken.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn set_manual_done(
        &mut self,
        kind: ManualKind,
        index: usize,
        done: bool,
    ) -> Result<(), String> {
        if kind != ManualKind::Task {
            return Err("only a task can be marked done".to_string());
        }
        let item = self
            .manual
            .get_mut(index)
            .filter(|item| item.kind == kind)
            .ok_or_else(|| "no added task carries that number".to_string())?;
        item.done = done;
        Ok(())
    }

    pub fn remove_manual(&mut self, kind: ManualKind, index: usize) -> Result<(), String> {
        if self.manual.get(index).map(|item| item.kind) != Some(kind) {
            return Err("no added item carries that number".to_string());
        }
        self.manual.remove(index);
        Ok(())
    }

    pub fn edit_segment(&mut self, at_ms: u64, speaker: &str, text: &str) -> Result<(), String> {
        let spoken = text.trim();
        if spoken.is_empty() {
            return Err("a segment needs a sentence".to_string());
        }
        let segment = self
            .segments
            .iter_mut()
            .find(|segment| segment.at_ms == at_ms && segment.speaker == speaker)
            .ok_or_else(|| "no line carries that moment".to_string())?;
        segment.text = spoken.to_string();
        Ok(())
    }

    pub fn speakers(&self) -> Vec<String> {
        let mut speakers: Vec<String> = Vec::new();
        for segment in &self.segments {
            let speaker = segment.spoken_by().to_string();
            if !speakers.contains(&speaker) {
                speakers.push(speaker);
            }
        }
        speakers
    }
}

pub fn folder() -> PathBuf {
    if let Ok(folder) = std::env::var("PARLO_MEETINGS_DIR") {
        return PathBuf::from(folder);
    }
    crate::config::data_root().join("meetings")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default()
}

fn new_id() -> String {
    let counter = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("m{}-{}-{counter}", now(), std::process::id())
}

fn path_for(folder: &Path, id: &str) -> Result<PathBuf, String> {
    let valid = !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-');
    if !valid {
        return Err("a meeting id is made of letters, digits and dashes".to_string());
    }
    Ok(folder.join(format!("{id}.json")))
}

pub fn save(meeting: &Meeting) -> Result<(), String> {
    save_in(&folder(), meeting)
}

pub fn load(id: &str) -> Result<Meeting, String> {
    load_in(&folder(), id)
}

pub fn list() -> Vec<Meeting> {
    list_in(&folder())
}

pub fn delete(id: &str) -> Result<(), String> {
    delete_in(&folder(), id)
}

const CLIP_LIMIT: usize = 8 * 1024 * 1024;

pub fn save_clip(id: &str, at_ms: u64, wav: &[u8]) -> Result<(), String> {
    save_clip_in(&folder(), id, at_ms, wav)
}

pub fn clip(id: &str, at_ms: u64) -> Result<Vec<u8>, String> {
    clip_in(&folder(), id, at_ms)
}

pub fn save_recording(id: &str, extension: &str, bytes: &[u8]) -> Result<(), String> {
    path_for(&folder(), id)?;
    let valid = !extension.is_empty()
        && extension.len() <= 8
        && extension
            .chars()
            .all(|character| character.is_ascii_alphanumeric());
    if !valid {
        return Err("the recording extension is not valid".to_string());
    }
    if bytes.is_empty() {
        return Err("the recording is empty".to_string());
    }
    let dir = folder().join("recordings");
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let path = dir.join(format!("{id}.{extension}"));
    fs::write(&path, bytes).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn recording(id: &str) -> Result<(PathBuf, String), String> {
    path_for(&folder(), id)?;
    let dir = folder().join("recordings");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Err("this meeting keeps no recording".to_string());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if let Some((stem, extension)) = name.rsplit_once('.') {
            if stem == id && path.is_file() {
                return Ok((path, extension.to_string()));
            }
        }
    }
    Err("this meeting keeps no recording".to_string())
}

pub fn has_recording(id: &str) -> bool {
    recording(id).is_ok()
}

pub fn clips(id: &str) -> Vec<u64> {
    clips_in(&folder(), id)
}

fn save_clip_in(folder: &Path, id: &str, at_ms: u64, wav: &[u8]) -> Result<(), String> {
    if wav.len() <= 44 || wav.len() > CLIP_LIMIT {
        return Err("a clip is a wav file of at most 8 MB".to_string());
    }
    if &wav[..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return Err("a clip must be a wav file".to_string());
    }
    load_in(folder, id)?;
    let dir = folder.join("audio").join(id);
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let path = dir.join(format!("{at_ms}.wav"));
    fs::write(&path, wav).map_err(|error| format!("{}: {error}", path.display()))
}

fn clip_in(folder: &Path, id: &str, at_ms: u64) -> Result<Vec<u8>, String> {
    path_for(folder, id)?;
    let path = folder.join("audio").join(id).join(format!("{at_ms}.wav"));
    fs::read(&path).map_err(|_| "this meeting keeps no sound for that line".to_string())
}

fn clips_in(folder: &Path, id: &str) -> Vec<u64> {
    if path_for(folder, id).is_err() {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(folder.join("audio").join(id)) else {
        return Vec::new();
    };
    let mut found: Vec<u64> = entries
        .flatten()
        .filter(|entry| {
            entry
                .path()
                .extension()
                .map(|extension| extension == "wav")
                .unwrap_or(false)
        })
        .filter_map(|entry| {
            entry
                .path()
                .file_stem()
                .and_then(|stem| stem.to_str().and_then(|stem| stem.parse().ok()))
        })
        .collect();
    found.sort_unstable();
    found
}

pub fn clear() -> Result<(), String> {
    clear_in(&folder())
}

pub fn name_speaker(
    meeting: &mut Meeting,
    speaker: &str,
    name: Option<&str>,
    evidence: &str,
) -> Result<usize, String> {
    let label = name.map(|value| value.trim()).unwrap_or("");
    let spoken = meeting
        .segments
        .iter()
        .any(|segment| segment.speaker == speaker);
    if !spoken {
        return Err(format!("no line is spoken by {speaker}"));
    }
    if !label.is_empty() && evidence.trim().is_empty() {
        return Err("a name needs the sentence that supports it".to_string());
    }
    let applied = if label.is_empty() {
        None
    } else {
        Some(Name {
            name: label.to_string(),
            evidence: evidence.trim().to_string(),
            inferred: true,
            applied_at: now(),
        })
    };
    let mut touched = 0;
    for segment in meeting
        .segments
        .iter_mut()
        .filter(|segment| segment.speaker == speaker)
    {
        segment.name = applied.clone();
        touched += 1;
    }
    Ok(touched)
}

pub fn import(title: &str, text: &str) -> Result<Meeting, String> {
    let segments = parse(text);
    if segments.is_empty() {
        return Err("no line carries a speaker and a sentence".to_string());
    }
    let started_at = now();
    Ok(Meeting {
        id: new_id(),
        title: if title.trim().is_empty() {
            "Meeting".to_string()
        } else {
            title.trim().to_string()
        },
        started_at,
        segments,
        speaker_hint: None,
        done: Vec::new(),
        manual: Vec::new(),
    })
}

pub fn start_with(title: &str, hint: Option<usize>) -> Result<Meeting, String> {
    if let Some(count) = hint {
        if !(1..=20).contains(&count) {
            return Err("a speaker count must be between 1 and 20".to_string());
        }
    }
    Ok(build(title, hint))
}

const TITLE_PREFIXES: &[&str] = &[
    "we agreed",
    "agreed",
    "decidimos",
    "foi decidido",
    "entao fica combinado",
    "então fica combinado",
];

pub fn suggested_title(meeting: &Meeting) -> Option<String> {
    let first = crate::decisions::for_meeting(meeting).into_iter().next()?;
    let lowered = first.text.to_lowercase();
    let mut rest = first.text.as_str();
    for prefix in TITLE_PREFIXES {
        if lowered.starts_with(prefix) {
            rest = &first.text[prefix.len()..];
            break;
        }
    }
    let rest =
        rest.trim_start_matches(|character: char| character == ':' || character.is_whitespace());
    if rest.is_empty() {
        return None;
    }
    let mut title = String::with_capacity(rest.len());
    let mut chars = rest.chars();
    if let Some(head) = chars.next() {
        title.extend(head.to_uppercase());
        title.extend(chars);
    }
    if title.chars().count() > 60 {
        title = title
            .chars()
            .take(60)
            .collect::<String>()
            .trim_end()
            .to_string()
            + "…";
    }
    Some(title)
}

fn build(title: &str, speaker_hint: Option<usize>) -> Meeting {
    let label = title.trim();
    Meeting {
        id: new_id(),
        title: if label.is_empty() {
            "Meeting".to_string()
        } else {
            label.to_string()
        },
        started_at: now(),
        segments: Vec::new(),
        speaker_hint,
        done: Vec::new(),
        manual: Vec::new(),
    }
}

pub fn append(
    meeting: &mut Meeting,
    speaker: &str,
    text: &str,
    at_ms: u64,
) -> Result<usize, String> {
    let spoken = text.trim();
    if spoken.is_empty() {
        return Err("a segment needs a sentence".to_string());
    }
    let label = speaker.trim();
    let name = meeting
        .segments
        .iter()
        .rev()
        .find(|segment| segment.speaker == label)
        .and_then(|segment| segment.name.clone());
    meeting.segments.push(Segment {
        at_ms,
        speaker: if label.is_empty() {
            "Me".to_string()
        } else {
            label.to_string()
        },
        text: spoken.to_string(),
        name,
    });
    Ok(meeting.segments.len())
}

fn stamp_ms(stamp: &str) -> Option<u64> {
    let parts: Vec<u64> = stamp
        .split(':')
        .map(|part| part.trim().parse::<u64>().ok())
        .collect::<Option<Vec<u64>>>()?;
    match parts.as_slice() {
        [minutes, seconds] if *seconds < 60 => Some(minutes * 60 + seconds),
        [hours, minutes, seconds] if *seconds < 60 && *minutes < 60 => {
            Some(hours * 3600 + minutes * 60 + seconds)
        }
        _ => None,
    }
}

fn leading_time(text: &str) -> (u64, &str) {
    let Some(rest) = text.strip_prefix('[') else {
        return (0, text);
    };
    let Some((stamp, after)) = rest.split_once(']') else {
        return (0, text);
    };
    match stamp_ms(stamp) {
        Some(seconds) => (seconds * 1000, after.trim()),
        None => (0, text),
    }
}

fn subtitle_ms(stamp: &str) -> Option<u64> {
    let stamp = stamp.split_whitespace().next()?;
    let (clock, fraction) = match stamp.find([',', '.']) {
        Some(at) => (&stamp[..at], Some(&stamp[at + 1..])),
        None => (stamp, None),
    };
    let millis = match fraction {
        Some(value) => {
            let digits: String = value.chars().take(3).collect();
            format!("{digits:0<3}").parse::<u64>().ok()?
        }
        None => 0,
    };
    let parts: Vec<u64> = clock
        .split(':')
        .map(|part| part.parse::<u64>().ok())
        .collect::<Option<Vec<u64>>>()?;
    let base = match parts.as_slice() {
        [minutes, seconds] if *seconds < 60 => {
            minutes.checked_mul(60_000)?.checked_add(seconds * 1_000)?
        }
        [hours, minutes, seconds] if *minutes < 60 && *seconds < 60 => hours
            .checked_mul(3_600_000)?
            .checked_add(minutes.checked_mul(60_000)?)?
            .checked_add(seconds * 1_000)?,
        _ => return None,
    };
    base.checked_add(millis)
}

fn cue_start(line: &str) -> Option<u64> {
    let (start, _) = line.split_once("-->")?;
    subtitle_ms(start)
}

fn speaker_time(clean: &str) -> Option<(String, u64, &str)> {
    let open_at = clean
        .char_indices()
        .find(|(_, character)| *character == '(' || *character == '[')?
        .0;
    let close = if clean[open_at..].starts_with('(') {
        ')'
    } else {
        ']'
    };
    let close_at = open_at + 1 + clean[open_at + 1..].find(close)?;
    let rest = clean[close_at + 1..].trim_start().strip_prefix(':')?;
    let name = clean[..open_at].trim();
    let seconds = stamp_ms(clean[open_at + 1..close_at].trim())?;
    if name.is_empty() || name.chars().count() > 40 {
        return None;
    }
    Some((name.to_string(), seconds * 1_000, rest.trim()))
}

fn parse(text: &str) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut last: Option<String> = None;
    let mut pending = 0u64;
    for line in text.lines() {
        let raw = line.trim();
        if raw.is_empty()
            || raw.starts_with("WEBVTT")
            || raw.starts_with("NOTE ")
            || raw.chars().all(|character| character.is_ascii_digit())
        {
            continue;
        }
        if let Some(at) = cue_start(raw) {
            pending = at;
            continue;
        }
        let (leading, clean) = leading_time(raw);
        let (speaker, rest, inside) = match speaker_time(clean) {
            Some((name, at, rest)) => (name, rest, at),
            None => match clean.split_once(':') {
                Some((head, tail)) if !head.trim().is_empty() && head.trim().len() <= 40 => {
                    (head.trim().to_string(), tail.trim(), 0)
                }
                _ => (
                    last.clone().unwrap_or_else(|| "Speaker 1".to_string()),
                    clean,
                    0,
                ),
            },
        };
        let (after, spoken) = leading_time(rest);
        let at_ms = if inside > 0 {
            inside
        } else if after > 0 {
            after
        } else if leading > 0 {
            leading
        } else {
            pending
        };
        pending = 0;
        last = Some(speaker.clone());
        segments.push(Segment {
            at_ms,
            speaker,
            text: spoken.to_string(),
            name: None,
        });
    }
    segments
}

fn save_in(folder: &Path, meeting: &Meeting) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let path = path_for(folder, &meeting.id)?;
    let text = serde_json::to_string_pretty(meeting).map_err(|error| error.to_string())?;
    fs::write(&path, text + "\n").map_err(|error| format!("{}: {error}", path.display()))
}

fn load_in(folder: &Path, id: &str) -> Result<Meeting, String> {
    let path = path_for(folder, id)?;
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("{} is not a readable meeting: {error}", path.display()))
}

fn list_in(folder: &Path) -> Vec<Meeting> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut meetings: Vec<Meeting> = entries
        .flatten()
        .filter(|entry| {
            entry
                .path()
                .extension()
                .map(|extension| extension == "json")
                .unwrap_or(false)
        })
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .filter_map(|text| serde_json::from_str::<Meeting>(&text).ok())
        .collect();
    meetings.sort_by_key(|meeting| std::cmp::Reverse(meeting.started_at));
    meetings
}

fn delete_in(folder: &Path, id: &str) -> Result<(), String> {
    let path = path_for(folder, id)?;
    let _ = fs::remove_dir_all(folder.join("audio").join(id));
    if let Ok(entries) = fs::read_dir(folder.join("recordings")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name
                .rsplit_once('.')
                .map(|(stem, _)| stem == id)
                .unwrap_or(false)
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn clear_in(folder: &Path) -> Result<(), String> {
    let _ = fs::remove_dir_all(folder.join("audio"));
    let _ = fs::remove_dir_all(folder.join("recordings"));
    let Ok(entries) = fs::read_dir(folder) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .map(|extension| extension == "json")
            .unwrap_or(false)
        {
            fs::remove_file(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
