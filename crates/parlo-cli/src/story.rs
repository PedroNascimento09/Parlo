// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::dub;

pub const DRAFT: &str = "draft";
pub const RENDERING: &str = "rendering";
pub const DONE: &str = "done";
pub const FAILED: &str = "failed";
pub const PENDING: &str = "pending";

#[cfg(test)]
const VOICES: [&str; 3] = [
    "pt_PT-tugão-medium",
    "pt_BR-faber-medium",
    "en_US-lessac-medium",
];
const MAX_CHARACTERS: usize = 12;
const MAX_CHAPTERS: usize = 50;
const MAX_TAKES: usize = 4;

const MAX_LINES: usize = 500;
const MAX_TEXT: usize = 1_000;
const MAX_AUTHOR: usize = 80;
const MAX_SERIES: usize = 80;
const MAX_COMMENT: usize = 500;

static NEXT: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Character {
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default = "default_voice_engine")]
    pub engine: String,
    pub voice: String,
}

fn default_voice_engine() -> String {
    crate::voice::default_engine()
        .map(|engine| engine.id.to_string())
        .unwrap_or_default()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Take {
    pub file: String,
    #[serde(default)]
    pub seconds: f64,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub end: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoryLine {
    #[serde(default)]
    pub id: String,
    pub speaker: String,
    /// A voice of the speaker's engine that reads this line instead of the
    /// character's own, so a cast can be set line by line.
    #[serde(default)]
    pub voice: Option<String>,
    pub text: String,
    #[serde(default = "one")]
    pub pace: f64,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub out: Option<String>,
    #[serde(default)]
    pub seconds: f64,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub end: f64,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub takes: Vec<Take>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chapter {
    #[serde(default)]
    pub id: String,
    pub title: String,
    pub lines: Vec<StoryLine>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Story {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub year: Option<u16>,
    #[serde(default)]
    pub series: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    pub language: String,
    pub state: String,
    #[serde(default)]
    pub batch: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub rendered: usize,
    #[serde(default)]
    pub cached: usize,
    #[serde(default)]
    pub failed: usize,
    pub created_at: u64,
    pub updated_at: u64,
    pub characters: Vec<Character>,
    pub chapters: Vec<Chapter>,
}

#[derive(Deserialize)]
pub struct Draft {
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub year: Option<u16>,
    #[serde(default)]
    pub series: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    pub language: String,
    pub characters: Vec<Character>,
    pub chapters: Vec<Chapter>,
}

pub struct StoryRender {
    pub seconds: f64,
    pub lines: usize,
}

fn one() -> f64 {
    1.0
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

fn new_id() -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default();
    format!("s{stamp}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
}

fn clean(value: &str, field: &str, max: usize) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() {
        return Err(format!("{field} cannot be empty"));
    }
    if value.chars().count() > max {
        return Err(format!("{field} is too long"));
    }
    Ok(value.to_string())
}

fn optional(value: Option<String>, field: &str, max: usize) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > max {
        return Err(format!("{field} is too long"));
    }
    Ok(Some(value.to_string()))
}

pub fn voices() -> Vec<serde_json::Value> {
    let Some(engine) = crate::voice::default_engine() else {
        return Vec::new();
    };
    engine
        .voices
        .iter()
        .filter_map(|id| crate::registry::model(id))
        .map(|spec| {
            serde_json::json!({
                "id": crate::voice::stem(spec),
                "engine": engine.id,
                "installed": crate::voice::model_path(spec).is_file(),
                "label": spec.name,
                "languages": spec.languages,
            })
        })
        .collect()
}

fn normalize(draft: Draft) -> Result<Story, String> {
    let title = clean(&draft.title, "the story title", 80)?;
    let author = optional(draft.author, "the author", MAX_AUTHOR)?;
    let series = optional(draft.series, "the series", MAX_SERIES)?;
    let comment = optional(draft.comment, "the comment", MAX_COMMENT)?;
    let year = match draft.year {
        Some(0) | Some(10_000..) => {
            return Err("the story year must be between 1 and 9999".to_string())
        }
        year => year,
    };
    let language = draft.language.trim().to_ascii_lowercase();
    if language.len() != 2
        || !language
            .chars()
            .all(|character| character.is_ascii_alphabetic())
    {
        return Err("choose a two-letter language".to_string());
    }
    if draft.characters.is_empty() {
        return Err("a story needs at least one character".to_string());
    }
    if draft.characters.len() > MAX_CHARACTERS {
        return Err(format!("a story takes at most {MAX_CHARACTERS} characters"));
    }
    let mut character_ids = HashSet::new();
    let mut names = HashSet::new();
    let mut characters = Vec::new();
    for (index, character) in draft.characters.into_iter().enumerate() {
        let id = if character.id.trim().is_empty() {
            format!("c{}", index + 1)
        } else {
            character.id.trim().to_string()
        };
        if !valid_id(&id) {
            return Err(format!("the character id {id} is not valid"));
        }
        if !character_ids.insert(id.clone()) {
            return Err(format!("the character id {id} appears twice"));
        }
        let name = clean(&character.name, "a character name", 40)?;
        if !names.insert(name.to_lowercase()) {
            return Err(format!("the character name {name} appears twice"));
        }
        let engine = match character.engine.trim() {
            "" => crate::voice::default_engine()
                .map(|engine| engine.id.to_string())
                .ok_or_else(|| "no speech engine is in this build".to_string())?,
            chosen => chosen.to_string(),
        };
        let choice = crate::voice::resolve(&engine, &character.voice)
            .map_err(|error| format!("{error}, for the character {name}"))?;
        characters.push(Character {
            id,
            name,
            engine,
            voice: crate::voice::stem(choice.model).to_string(),
        });
    }
    if draft.chapters.is_empty() {
        return Err("a story needs at least one chapter".to_string());
    }
    if draft.chapters.len() > MAX_CHAPTERS {
        return Err(format!("a story takes at most {MAX_CHAPTERS} chapters"));
    }
    let mut line_ids = HashSet::new();
    let mut chapters = Vec::new();
    let mut total = 0;
    let mut number = 0;
    for (index, chapter) in draft.chapters.into_iter().enumerate() {
        let id = if chapter.id.trim().is_empty() {
            format!("ch{}", index + 1)
        } else {
            chapter.id.trim().to_string()
        };
        if !valid_id(&id) {
            return Err(format!("the chapter id {id} is not valid"));
        }
        let title = clean(&chapter.title, "a chapter title", 80)?;
        if chapter.lines.is_empty() {
            return Err(format!("the chapter {title} has no lines"));
        }
        let mut lines = Vec::new();
        for line in chapter.lines {
            number += 1;
            total += 1;
            if total > MAX_LINES {
                return Err(format!("a story takes at most {MAX_LINES} lines"));
            }
            let line_id = if line.id.trim().is_empty() {
                format!("l{number}")
            } else {
                line.id.trim().to_string()
            };
            if !valid_id(&line_id) {
                return Err(format!("the line id {line_id} is not valid"));
            }
            if !line_ids.insert(line_id.clone()) {
                return Err(format!("the line id {line_id} appears twice"));
            }
            let speaker = line.speaker.trim().to_string();
            if !character_ids.contains(&speaker) {
                return Err(format!("the line {line_id} has an unknown speaker"));
            }
            let voice = match line.voice.as_deref().map(str::trim) {
                Some(own) if !own.is_empty() => {
                    let engine = characters
                        .iter()
                        .find(|character| character.id == speaker)
                        .map(|character| character.engine.as_str())
                        .unwrap_or_default();
                    let choice = crate::voice::resolve(engine, own)
                        .map_err(|error| format!("{error}, for the line {line_id}"))?;
                    Some(crate::voice::stem(choice.model).to_string())
                }
                _ => None,
            };
            let text = clean(&line.text, "a line", MAX_TEXT)?;
            if !line.pace.is_finite() || !(0.8..=1.25).contains(&line.pace) {
                return Err(format!("the line {line_id} has an invalid pace"));
            }
            lines.push(StoryLine {
                id: line_id,
                speaker,
                voice,
                text,
                pace: line.pace,
                state: PENDING.to_string(),
                out: None,
                seconds: 0.0,
                start: 0.0,
                end: 0.0,
                error: None,
                takes: Vec::new(),
            });
        }
        chapters.push(Chapter { id, title, lines });
    }
    let stamp = now();
    Ok(Story {
        id: new_id(),
        title,
        author,
        year,
        series,
        comment,
        language,
        state: DRAFT.to_string(),
        batch: None,
        error: None,
        rendered: 0,
        cached: 0,
        failed: 0,
        created_at: stamp,
        updated_at: stamp,
        characters,
        chapters,
    })
}

/// The words a chapter starts with, so a manuscript becomes chapters without a
/// human cutting it by hand: a markdown heading, the word chapter or chapter in
/// Portuguese followed by something, or a line that is only a number.
fn chapter_heading(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix('#') {
        let title = rest.trim_start_matches('#').trim();
        if !title.is_empty() && title.chars().count() <= 80 {
            return Some(title.to_string());
        }
        return None;
    }
    let lower = trimmed.to_lowercase();
    for word in ["chapter", "capítulo", "capitulo", "parte"] {
        if let Some(rest) = lower.strip_prefix(word) {
            let rest = rest.trim_start();
            let rest = rest.trim_start_matches(':').trim_start();
            if !rest.is_empty() && trimmed.chars().count() <= 80 {
                return Some(trimmed.to_string());
            }
        }
    }
    if !trimmed.is_empty()
        && trimmed.chars().count() <= 4
        && trimmed.chars().all(|character| character.is_ascii_digit())
    {
        return Some(format!("Chapter {trimmed}"));
    }
    None
}

fn flush_paragraph(
    paragraph: &mut Vec<String>,
    lines: &mut Vec<StoryLine>,
    number: &mut u32,
    speaker: &mut Option<String>,
) {
    let text = paragraph.join(" ");
    paragraph.clear();
    let text = text.trim();
    if text.is_empty() {
        speaker.take();
        return;
    }
    *number += 1;
    lines.push(StoryLine {
        id: format!("l{number}"),
        speaker: speaker.take().unwrap_or_else(|| "narrator".to_string()),
        voice: None,
        text: text.to_string(),
        pace: 1.0,
        state: PENDING.to_string(),
        out: None,
        seconds: 0.0,
        start: 0.0,
        end: 0.0,
        error: None,
        takes: Vec::new(),
    });
}

fn flush_chapter(
    chapters: &mut Vec<Chapter>,
    heading: &mut Option<String>,
    lines: &mut Vec<StoryLine>,
) {
    if lines.is_empty() {
        return;
    }
    let title = heading
        .take()
        .unwrap_or_else(|| format!("Chapter {}", chapters.len() + 1));
    chapters.push(Chapter {
        id: format!("ch{}", chapters.len() + 1),
        title,
        lines: std::mem::take(lines),
    });
}

/// The person a paragraph announces, when the manuscript writes it: `ANA: ...`
/// or `**Ana:** ...`. A name is short, has no digits, starts with a capital and
/// stops at the colon; a lowercase sentence that happens to have a colon is
/// prose, not a speaker.
fn speaker_heading(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    let (name, rest) = match trimmed
        .strip_prefix("**")
        .or_else(|| trimmed.strip_prefix("__"))
    {
        Some(bold) => {
            let (name, rest) = bold.split_once(":**").or_else(|| bold.split_once(":__"))?;
            (name.trim(), rest.trim_start())
        }
        None => {
            let (name, rest) = trimmed.split_once(':')?;
            (name.trim(), rest.trim_start())
        }
    };
    if name.is_empty() || rest.is_empty() || name.chars().count() > 40 {
        return None;
    }
    if !name
        .chars()
        .all(|character| character.is_alphabetic() || " .'-".contains(character))
    {
        return None;
    }
    let first = name.chars().next()?;
    if !first.is_uppercase() {
        return None;
    }
    let lower = name.to_lowercase();
    const PROSE: [&str; 8] = [
        "note",
        "nb",
        "ps",
        "chapter",
        "capitulo",
        "capítulo",
        "part",
        "parte",
    ];
    if PROSE.contains(&lower.as_str()) || lower.starts_with("chapter ") || lower.starts_with("cap ")
    {
        return None;
    }
    Some((title_case(name), rest.to_string()))
}

/// `ANA` reads as `Ana` in the cast list, and an already mixed name is kept.
fn title_case(name: &str) -> String {
    name.split(' ')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => {
                    let mut word = first.to_uppercase().collect::<String>();
                    word.push_str(&characters.as_str().to_lowercase());
                    word
                }
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// Reads a manuscript into chapters and lines, keeping the speaker each
/// paragraph announced as the name the text used. Nothing touches the disk, so
/// the shape of a manuscript can be checked on its own.
pub fn parse(body: &str) -> Vec<Chapter> {
    let mut chapters: Vec<Chapter> = Vec::new();
    let mut heading: Option<String> = None;
    let mut lines: Vec<StoryLine> = Vec::new();
    let mut paragraph: Vec<String> = Vec::new();
    let mut speaker: Option<String> = None;
    let mut number = 0u32;
    for raw in body.lines() {
        if let Some(next) = chapter_heading(raw) {
            flush_paragraph(&mut paragraph, &mut lines, &mut number, &mut speaker);
            flush_chapter(&mut chapters, &mut heading, &mut lines);
            heading = Some(next);
            continue;
        }
        if raw.trim().is_empty() {
            flush_paragraph(&mut paragraph, &mut lines, &mut number, &mut speaker);
            continue;
        }
        if paragraph.is_empty() {
            if let Some((name, rest)) = speaker_heading(raw) {
                speaker = Some(name);
                paragraph.push(rest);
                continue;
            }
        }
        paragraph.push(raw.trim().to_string());
    }
    flush_paragraph(&mut paragraph, &mut lines, &mut number, &mut speaker);
    flush_chapter(&mut chapters, &mut heading, &mut lines);
    chapters
}

/// Gives every name the manuscript used a character of its own: the narrator
/// first on the language default, then one voice per speaker from the ones the
/// engine declares for that language. A language with fewer voices than names
/// reuses them, because every speaker still needs an id to be edited and paced
/// on its own; past the cast limit a name reads as the narrator.
fn assign(chapters: &mut [Chapter], language: &str) -> Result<Vec<Character>, String> {
    let engine = crate::voice::default_engine()
        .ok_or_else(|| "no speech engine is in this build".to_string())?;
    let narrator = crate::voice::for_language(engine.id, language)?;
    let narrator_voice = crate::voice::stem(narrator.model).to_string();
    let mut pool: Vec<&'static str> = Vec::new();
    for id in engine.voices {
        let Some(spec) = crate::registry::model(id) else {
            continue;
        };
        if !spec
            .languages
            .iter()
            .any(|code| code == &language || code.starts_with(language))
        {
            continue;
        }
        let stem = crate::voice::stem(spec);
        if stem != narrator_voice && !pool.contains(&stem) {
            pool.push(stem);
        }
    }
    let mut order: Vec<String> = Vec::new();
    for chapter in chapters.iter() {
        for line in &chapter.lines {
            if !line.speaker.eq_ignore_ascii_case("narrator")
                && !order
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(&line.speaker))
            {
                order.push(line.speaker.clone());
            }
        }
    }
    let mut characters = vec![Character {
        id: "narrator".to_string(),
        name: "Narrator".to_string(),
        engine: engine.id.to_string(),
        voice: narrator_voice,
    }];
    let mut named: Vec<(String, String)> = Vec::new();
    for (index, name) in order.iter().enumerate() {
        if characters.len() >= MAX_CHARACTERS || pool.is_empty() {
            break;
        }
        let id = format!("c{}", index + 1);
        characters.push(Character {
            id: id.clone(),
            name: name.clone(),
            engine: engine.id.to_string(),
            voice: pool[index % pool.len()].to_string(),
        });
        named.push((name.clone(), id));
    }
    for chapter in chapters.iter_mut() {
        for line in &mut chapter.lines {
            let chosen = named
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(&line.speaker))
                .map(|(_, id)| id.clone())
                .unwrap_or_else(|| "narrator".to_string());
            line.speaker = chosen;
        }
    }
    Ok(characters)
}

/// Reads a manuscript into a story: headings become chapters, blank lines
/// separate paragraphs, `NAME:` opens a paragraph that person says, and
/// everything keeps the order it was written in. Text and Markdown are read as
/// they are, an EPUB in the order its package lists its pages, and a PDF as the
/// text its pages draw; a Word file is refused by name.
pub fn import(
    path: &std::path::Path,
    title: Option<&str>,
    author: Option<&str>,
    language: &str,
) -> Result<Story, String> {
    let body = crate::manuscript::read(path)?;
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "Untitled".to_string());
    let language = language.trim().to_ascii_lowercase();
    let mut chapters = parse(&body);
    if chapters.is_empty() {
        return Err("there is no text in that manuscript".to_string());
    }
    let characters = assign(&mut chapters, &language)?;
    let draft = Draft {
        title: title
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .unwrap_or(&stem)
            .to_string(),
        author: author.map(str::to_string),
        year: None,
        series: None,
        comment: Some(format!("imported from {}", path.display())),
        language,
        characters,
        chapters,
    };
    create(draft)
}

pub fn create(draft: Draft) -> Result<Story, String> {
    let mut story = normalize(draft)?;
    write(&mut story)?;
    Ok(story)
}

pub fn update(id: &str, draft: Draft) -> Result<Story, String> {
    let existing = read(id)?;
    let mut story = normalize(draft)?;
    story.id = existing.id;
    story.created_at = existing.created_at;
    write(&mut story)?;
    Ok(story)
}

pub fn get(id: &str) -> Result<Story, String> {
    let mut story = read(id)?;
    sync(&mut story);
    Ok(story)
}

pub fn list() -> Result<Vec<Story>, String> {
    let root = root()?;
    let mut stories = Vec::new();
    for entry in
        fs::read_dir(&root).map_err(|error| format!("cannot read {}: {error}", root.display()))?
    {
        let entry = entry.map_err(|error| error.to_string())?;
        if !entry.path().is_dir() {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        if let Ok(mut story) = read(&id) {
            sync(&mut story);
            stories.push(story);
        }
    }
    stories.sort_by_key(|story| std::cmp::Reverse(story.created_at));
    Ok(stories)
}

fn cast(characters: &[Character]) -> Result<std::collections::HashMap<&str, &'static str>, String> {
    let mut voices = std::collections::HashMap::new();
    for character in characters {
        let choice = crate::voice::resolve(&character.engine, &character.voice)
            .map_err(|error| format!("{error}, for the character {}", character.name))?;
        if !crate::voice::path(&choice).is_file() {
            return Err(format!(
                "the voice {} is not installed for {}",
                choice.model.name, character.name
            ));
        }
        voices.insert(character.id.as_str(), crate::voice::stem(choice.model));
    }
    Ok(voices)
}

pub fn start(id: &str) -> Result<Story, String> {
    let mut story = read(id)?;
    if story.state == RENDERING {
        return Err("this story is already rendering".to_string());
    }
    cast(&story.characters)?;
    let batch = crate::batch::create_story(&story.id, &story.title, &story.language)?;
    story.batch = Some(batch.id.clone());
    story.state = RENDERING.to_string();
    story.error = None;
    story.rendered = 0;
    story.cached = 0;
    story.failed = 0;
    write(&mut story)?;
    if let Err(error) = crate::batch::start(&batch.id) {
        story.state = FAILED.to_string();
        story.error = Some(error);
        write(&mut story)?;
        return Err("the story could not be queued".to_string());
    }
    Ok(story)
}

pub fn render(
    id: &str,
    batch_dir: &Path,
    out_name: &str,
    srt_name: &str,
) -> Result<StoryRender, String> {
    let mut story = read(id)?;
    let story_dir = directory(id)?;
    let lines_dir = story_dir.join("lines");
    fs::create_dir_all(&lines_dir)
        .map_err(|error| format!("cannot create {}: {error}", lines_dir.display()))?;
    let voices = cast(&story.characters)?;
    let mut lines = Vec::new();
    for chapter in &story.chapters {
        for line in &chapter.lines {
            let voice = match line.voice.as_deref() {
                Some(own) => own,
                None => voices
                    .get(line.speaker.as_str())
                    .ok_or_else(|| format!("the line {} has an unknown speaker", line.id))?,
            };
            lines.push(serde_json::json!({
                "id": line.id,
                "text": line.text,
                "voice": voice,
                "pace": line.pace,
            }));
        }
    }
    let input = story_dir.join("render-request.json");
    let request = serde_json::json!({ "language": story.language, "lines": lines });
    fs::write(&input, request.to_string())
        .map_err(|error| format!("cannot write {}: {error}", input.display()))?;
    let report_path = batch_dir.join("story-report.json");
    let result = dub::run_lines(&dub::LinesRequest {
        input: input.clone(),
        out: batch_dir.join(out_name),
        srt: batch_dir.join(srt_name),
        report: report_path,
        lines_dir: lines_dir.clone(),
    });
    let report = match result {
        Ok(report) => report,
        Err(error) => {
            story.state = FAILED.to_string();
            story.error = Some(error.clone());
            write(&mut story)?;
            fs::remove_file(&input).ok();
            return Err(error);
        }
    };
    let rendered: std::collections::HashMap<&str, &dub::Line> = report
        .lines
        .iter()
        .filter_map(|line| line.id.as_deref().map(|id| (id, line)))
        .collect();
    for chapter in &mut story.chapters {
        for line in &mut chapter.lines {
            if let Some(message) = rendered.get(line.id.as_str()) {
                let file = message.file.clone();
                if line.out != file {
                    if let Some(previous) = line.out.clone() {
                        line.takes.push(Take {
                            file: previous,
                            seconds: line.seconds,
                            start: line.start,
                            end: line.end,
                        });
                        while line.takes.len() > MAX_TAKES {
                            let dropped = line.takes.remove(0);
                            remove_line_file(&story.id, &dropped.file);
                        }
                    }
                }
                line.out = file;
                line.seconds = (message.end - message.start).max(0.0);
                line.start = message.start;
                line.end = message.end;
                line.state = if message.failed { FAILED } else { DONE }.to_string();
                line.error = message.failure.clone();
            } else {
                line.state = FAILED.to_string();
                line.error = Some("the render did not return this line".to_string());
            }
        }
    }
    story.rendered = report.rendered;
    story.cached = report.cached;
    story.failed = report.failed;
    story.state = if report.failed == 0 {
        DONE.to_string()
    } else {
        FAILED.to_string()
    };
    story.error = None;
    write(&mut story)?;
    fs::remove_file(&input).ok();
    Ok(StoryRender {
        seconds: report.seconds,
        lines: report.lines.len(),
    })
}

/// The story as an EPUB, written beside its other files. The text is the
/// manuscript the story already holds, so the book and the reading agree.
pub fn reorder_chapters(id: &str, order: &[usize]) -> Result<Story, String> {
    let mut story = read(id)?;
    reorder_chapters_in(&mut story, order)?;
    write(&mut story)?;
    Ok(story)
}

fn reorder_chapters_in(story: &mut Story, order: &[usize]) -> Result<(), String> {
    if order.len() != story.chapters.len() {
        return Err("send every chapter exactly once".to_string());
    }
    let mut seen = std::collections::HashSet::new();
    for index in order {
        if *index >= story.chapters.len() || !seen.insert(*index) {
            return Err("send every chapter exactly once".to_string());
        }
    }
    let mut chapters: Vec<Option<Chapter>> = story.chapters.drain(..).map(Some).collect();
    story.chapters = order
        .iter()
        .filter_map(|index| chapters[*index].take())
        .collect();
    Ok(())
}

pub fn render_line(id: &str, line_id: &str) -> Result<StoryRender, String> {
    let mut story = read(id)?;
    let story_dir = directory(id)?;
    let lines_dir = story_dir.join("lines");
    fs::create_dir_all(&lines_dir)
        .map_err(|error| format!("cannot create {}: {error}", lines_dir.display()))?;
    let voices = cast(&story.characters)?;
    let (text, pace, voice) = {
        let line = find_line(&story, line_id)?;
        let voice = match line.voice.as_deref() {
            Some(own) => own.to_string(),
            None => voices
                .get(line.speaker.as_str())
                .map(|voice| voice.to_string())
                .ok_or_else(|| format!("the line {line_id} has an unknown speaker"))?,
        };
        (line.text.clone(), line.pace, voice)
    };
    let folder = story_dir.join("line-render").join(line_id);
    if folder.is_dir() {
        fs::remove_dir_all(&folder).ok();
    }
    fs::create_dir_all(&folder)
        .map_err(|error| format!("cannot create {}: {error}", folder.display()))?;
    let input = folder.join("request.json");
    let request = serde_json::json!({
        "language": story.language,
        "lines": [{ "id": line_id, "text": text, "voice": voice, "pace": pace }],
    });
    if let Err(error) = fs::write(&input, request.to_string()) {
        fs::remove_dir_all(&folder).ok();
        return Err(format!("cannot write {}: {error}", input.display()));
    }
    let report_path = folder.join("report.json");
    let result = dub::run_lines(&dub::LinesRequest {
        input: input.clone(),
        out: folder.join("line.wav"),
        srt: folder.join("line.srt"),
        report: report_path,
        lines_dir: lines_dir.clone(),
    });
    let report = match result {
        Ok(report) => report,
        Err(error) => {
            fs::remove_dir_all(&folder).ok();
            return Err(error);
        }
    };
    let message = report
        .lines
        .iter()
        .find(|line| line.id.as_deref() == Some(line_id))
        .ok_or_else(|| "the render did not return this line".to_string())?;
    if message.failed {
        fs::remove_dir_all(&folder).ok();
        return Err(message
            .failure
            .clone()
            .unwrap_or_else(|| "the line could not be read".to_string()));
    }
    let file = message.file.clone();
    let seconds = (message.end - message.start).max(0.0);
    let start = message.start;
    let end = message.end;
    let story_id = story.id.clone();
    let line = find_line_mut(&mut story, line_id)?;
    if line.out != file {
        if let Some(previous) = line.out.clone() {
            line.takes.push(Take {
                file: previous,
                seconds: line.seconds,
                start: line.start,
                end: line.end,
            });
            while line.takes.len() > MAX_TAKES {
                let dropped = line.takes.remove(0);
                remove_line_file(&story_id, &dropped.file);
            }
        }
    }
    line.out = file;
    line.seconds = seconds;
    line.start = start;
    line.end = end;
    line.state = DONE.to_string();
    line.error = None;
    write(&mut story)?;
    fs::remove_dir_all(&folder).ok();
    Ok(StoryRender { seconds, lines: 1 })
}

pub fn epub(id: &str) -> Result<(PathBuf, String), String> {
    let story = read(id)?;
    let name = format!("{}.epub", crate::dub::safe_name(&story.title));
    let target = directory(id)?.join(&name);
    crate::epub::write(&story, &target)?;
    Ok((target, name))
}

pub fn audiobook(id: &str) -> Result<(PathBuf, String), String> {
    let story = read(id)?;
    cast(&story.characters)?;
    if story.state != DONE {
        return Err("render the story before packaging the audiobook".to_string());
    }
    let batch = story
        .batch
        .as_deref()
        .ok_or_else(|| "the story has no render to package".to_string())?;
    let (source, _) = crate::batch::download(batch, "story")?;
    let directory = directory(id)?;
    let target = directory.join("story.m4b");
    let metadata = directory.join("story.ffmeta");
    crate::audiobook::package(&story, &source, &metadata, &target)?;
    fs::remove_file(&metadata).ok();
    Ok((target, "story.m4b".to_string()))
}

pub fn take_audio(id: &str, line_id: &str, index: usize) -> Result<(PathBuf, String), String> {
    let story = read(id)?;
    let line = find_line(&story, line_id)?;
    let take = line
        .takes
        .get(index)
        .ok_or_else(|| "this line has no take there".to_string())?;
    audio_file(id, &take.file)
}

pub fn pick_take(id: &str, line_id: &str, index: usize) -> Result<(), String> {
    let mut story = read(id)?;
    pick_take_in(&mut story, line_id, index)?;
    write(&mut story)
}

fn pick_take_in(story: &mut Story, line_id: &str, index: usize) -> Result<(), String> {
    let line = find_line_mut(story, line_id)?;
    if index >= line.takes.len() {
        return Err("this line has no take there".to_string());
    }
    let take = line.takes.remove(index);
    if let Some(file) = line.out.clone() {
        line.takes.push(Take {
            file,
            seconds: line.seconds,
            start: line.start,
            end: line.end,
        });
    }
    line.out = Some(take.file);
    line.seconds = take.seconds;
    line.start = take.start;
    line.end = take.end;
    line.state = DONE.to_string();
    line.error = None;
    Ok(())
}

pub fn drop_take(id: &str, line_id: &str, index: usize) -> Result<(), String> {
    let mut story = read(id)?;
    let take = drop_take_in(&mut story, line_id, index)?;
    write(&mut story)?;
    remove_line_file(id, &take.file);
    Ok(())
}

fn drop_take_in(story: &mut Story, line_id: &str, index: usize) -> Result<Take, String> {
    let line = find_line_mut(story, line_id)?;
    if index >= line.takes.len() {
        return Err("this line has no take there".to_string());
    }
    Ok(line.takes.remove(index))
}

fn find_line<'a>(story: &'a Story, line_id: &str) -> Result<&'a StoryLine, String> {
    story
        .chapters
        .iter()
        .flat_map(|chapter| &chapter.lines)
        .find(|line| line.id == line_id)
        .ok_or_else(|| "this line is not in the story".to_string())
}

fn find_line_mut<'a>(story: &'a mut Story, line_id: &str) -> Result<&'a mut StoryLine, String> {
    story
        .chapters
        .iter_mut()
        .flat_map(|chapter| &mut chapter.lines)
        .find(|line| line.id == line_id)
        .ok_or_else(|| "this line is not in the story".to_string())
}

fn audio_file(id: &str, name: &str) -> Result<(PathBuf, String), String> {
    if !valid_id(name) && !name.ends_with(".wav") {
        return Err("the story contains an unsafe audio name".to_string());
    }
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err("the story contains an unsafe audio name".to_string());
    }
    let path = directory(id)?.join("lines").join(name);
    if !path.is_file() {
        return Err("the audio for this line is missing".to_string());
    }
    Ok((path, format!("{id}-{name}")))
}

fn remove_line_file(id: &str, name: &str) {
    let Ok(folder) = directory(id) else {
        return;
    };
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return;
    }
    fs::remove_file(folder.join("lines").join(name)).ok();
}

pub fn line_audio(id: &str, line_id: &str) -> Result<(PathBuf, String), String> {
    let story = read(id)?;
    let line = story
        .chapters
        .iter()
        .flat_map(|chapter| &chapter.lines)
        .find(|line| line.id == line_id)
        .ok_or_else(|| "this line is not in the story".to_string())?;
    let name = line
        .out
        .as_deref()
        .ok_or_else(|| "this line has no audio yet".to_string())?;
    audio_file(id, name)
}

fn sync(story: &mut Story) {
    let Some(batch_id) = story.batch.clone() else {
        return;
    };
    let Ok(batch) = crate::batch::get(&batch_id) else {
        return;
    };
    let state = match batch.state.as_str() {
        crate::batch::DONE => DONE,
        crate::batch::FAILED => FAILED,
        _ => RENDERING,
    };
    if story.state != state {
        story.state = state.to_string();
        if state != FAILED {
            story.error = None;
        }
        write(story).ok();
    }
}

fn root() -> Result<PathBuf, String> {
    let root = crate::config::data_root().join("stories");
    fs::create_dir_all(&root)
        .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
    Ok(root)
}

fn directory(id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err("the story id is not valid".to_string());
    }
    let directory = root()?.join(id);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    Ok(directory)
}

fn read(id: &str) -> Result<Story, String> {
    let path = directory(id)?.join("story.json");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

fn write(story: &mut Story) -> Result<(), String> {
    story.updated_at = now();
    let directory = directory(&story.id)?;
    let text = serde_json::to_string_pretty(story)
        .map_err(|error| format!("cannot encode the story: {error}"))?;
    let path = directory.join("story.json");
    fs::write(&path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> Draft {
        Draft {
            title: "A story".to_string(),
            author: None,
            year: None,
            series: None,
            comment: None,
            language: "pt".to_string(),
            characters: vec![
                Character {
                    id: String::new(),
                    name: "Ana".to_string(),
                    engine: "piper".to_string(),
                    voice: VOICES[0].to_string(),
                },
                Character {
                    id: String::new(),
                    name: "Beto".to_string(),
                    engine: "piper".to_string(),
                    voice: VOICES[1].to_string(),
                },
                Character {
                    id: String::new(),
                    name: "Carla".to_string(),
                    engine: "piper".to_string(),
                    voice: VOICES[2].to_string(),
                },
            ],
            chapters: vec![Chapter {
                id: String::new(),
                title: "One".to_string(),
                lines: vec![
                    StoryLine {
                        id: String::new(),
                        speaker: "c1".to_string(),
                        voice: None,
                        text: "Olá.".to_string(),
                        pace: 1.0,
                        state: String::new(),
                        out: None,
                        seconds: 0.0,
                        start: 0.0,
                        end: 0.0,
                        error: None,
                        takes: Vec::new(),
                    },
                    StoryLine {
                        id: String::new(),
                        speaker: "c2".to_string(),
                        voice: None,
                        text: "Olá.".to_string(),
                        pace: 1.0,
                        state: String::new(),
                        out: None,
                        seconds: 0.0,
                        start: 0.0,
                        end: 0.0,
                        error: None,
                        takes: Vec::new(),
                    },
                ],
            }],
        }
    }

    #[test]
    fn chapters_move_without_losing_one() {
        let mut story = normalize(draft()).unwrap();
        let mut extra = story.chapters[0].clone();
        extra.title = "Two".to_string();
        story.chapters.push(extra);
        let first = story.chapters[0].title.clone();
        let second = story.chapters[1].title.clone();
        reorder_chapters_in(&mut story, &[1, 0]).unwrap();
        assert_eq!(story.chapters[0].title, second);
        assert_eq!(story.chapters[1].title, first);
        assert!(reorder_chapters_in(&mut story, &[0]).is_err());
        assert!(reorder_chapters_in(&mut story, &[0, 0]).is_err());
    }

    #[test]
    fn choosing_a_take_keeps_the_one_it_replaces() {
        let mut story = normalize(draft()).unwrap();
        let line = &mut story.chapters[0].lines[0];
        line.out = Some("new.wav".to_string());
        line.seconds = 2.0;
        line.takes.push(Take {
            file: "old.wav".to_string(),
            seconds: 1.0,
            start: 0.0,
            end: 1.0,
        });
        pick_take_in(&mut story, "l1", 0).unwrap();
        let line = &story.chapters[0].lines[0];
        assert_eq!(line.out.as_deref(), Some("old.wav"));
        assert_eq!(line.seconds, 1.0);
        assert_eq!(line.takes.len(), 1);
        assert_eq!(line.takes[0].file, "new.wav");
        let dropped = drop_take_in(&mut story, "l1", 0).unwrap();
        assert_eq!(dropped.file, "new.wav");
        assert!(story.chapters[0].lines[0].takes.is_empty());
    }

    #[test]
    fn cast_ids_and_speakers_are_resolved() {
        let story = normalize(draft()).unwrap();
        assert_eq!(story.characters[0].id, "c1");
        assert_eq!(story.chapters[0].lines[1].speaker, "c2");
        assert_eq!(story.chapters[0].lines[1].id, "l2");
    }

    #[test]
    fn an_unknown_speaker_is_rejected() {
        let mut request = draft();
        request.chapters[0].lines[0].speaker = "c9".to_string();
        assert!(normalize(request).is_err());
    }

    #[test]
    fn a_line_can_name_the_voice_that_reads_it() {
        let mut request = draft();
        request.chapters[0].lines[0].voice = Some(VOICES[1].to_string());
        let story = normalize(request).unwrap();
        let own = crate::voice::resolve("piper", VOICES[1]).unwrap();
        let speaker = crate::voice::resolve("piper", VOICES[0]).unwrap();
        assert_eq!(
            story.chapters[0].lines[0].voice.as_deref(),
            Some(crate::voice::stem(own.model))
        );
        assert_ne!(
            story.chapters[0].lines[0].voice.as_deref(),
            Some(crate::voice::stem(speaker.model))
        );
        assert_eq!(story.chapters[0].lines[1].voice, None);
    }

    #[test]
    fn a_line_voice_its_engine_lacks_is_refused_naming_both() {
        let mut request = draft();
        request.chapters[0].lines[0].voice = Some("pt_BR-cadu-medium".to_string());
        let refused = normalize(request).unwrap_err();
        assert!(refused.contains("piper"), "{refused}");
        assert!(refused.contains("pt_BR-cadu-medium"), "{refused}");
        assert!(refused.contains("line"), "{refused}");
    }

    #[test]
    fn a_repeated_line_id_is_rejected() {
        let mut request = draft();
        request.chapters[0].lines[1].id = "l1".to_string();
        assert!(normalize(request).is_err());
    }

    #[test]
    fn a_voice_no_engine_declares_is_refused_with_the_engine_name() {
        let mut request = draft();
        request.characters[0].voice = "pt_BR-cadu-medium".to_string();
        let refused = normalize(request).unwrap_err();
        assert!(refused.contains("piper"), "{refused}");
        assert!(refused.contains("pt_BR-cadu-medium"), "{refused}");
    }

    #[test]
    fn a_voice_outside_the_cast_list_is_rejected() {
        let mut request = draft();
        request.characters[0].voice = "missing".to_string();
        assert!(normalize(request).is_err());
    }

    #[test]
    fn a_character_on_an_unknown_engine_is_refused_with_both_names() {
        let mut request = draft();
        request.characters[1].engine = "sherpa".to_string();
        request.characters[1].voice = "voice-pt".to_string();
        let refused = normalize(request).unwrap_err();
        assert!(refused.contains("sherpa"), "{refused}");
        assert!(refused.contains("Beto"), "{refused}");
    }

    #[test]
    fn the_audiobook_packages_only_a_cast_the_engine_can_speak() {
        let characters = vec![Character {
            id: "c1".to_string(),
            name: "Ana".to_string(),
            engine: "piper".to_string(),
            voice: "pt_BR-cadu-medium".to_string(),
        }];
        let refused = cast(&characters).unwrap_err();
        assert!(refused.contains("piper"), "{refused}");
        assert!(refused.contains("pt_BR-cadu-medium"), "{refused}");
        assert!(refused.contains("Ana"), "{refused}");
    }

    #[test]
    fn a_voice_is_stored_under_the_engine_that_speaks_it() {
        let mut request = draft();
        request.characters[0].engine.clear();
        request.characters[0].voice = "voice-pt".to_string();
        let story = normalize(request).unwrap();
        assert_eq!(story.characters[0].engine, "piper");
        assert_eq!(story.characters[0].voice, "pt_PT-tugão-medium");
    }
    #[test]
    fn a_name_before_a_colon_becomes_the_speaker_of_that_paragraph() {
        let chapters = parse("ANA: Bom dia.\nAinda a mesma fala.\n\nEla saiu.\n");
        let lines = &chapters[0].lines;
        assert_eq!(lines[0].speaker, "Ana");
        assert_eq!(lines[0].text, "Bom dia. Ainda a mesma fala.");
        assert_eq!(lines[1].speaker, "narrator");
        assert_eq!(lines[1].text, "Ela saiu.");
    }

    #[test]
    fn a_bold_name_is_a_speaker_and_a_sentence_is_not() {
        let chapters = parse("**Beto:** Já vou.\n\nNote: this is prose.\n\nela disse: nada\n");
        let lines = &chapters[0].lines;
        assert_eq!(lines[0].speaker, "Beto");
        assert_eq!(lines[0].text, "Já vou.");
        assert_eq!(lines[1].speaker, "narrator");
        assert_eq!(lines[1].text, "Note: this is prose.");
        assert_eq!(lines[2].speaker, "narrator");
        assert_eq!(lines[2].text, "ela disse: nada");
    }

    #[test]
    fn an_imported_cast_gets_a_character_and_a_voice_each() {
        let mut chapters = parse("ANA: a\n\nBETO: b\n\nc\n");
        let characters = assign(&mut chapters, "pt").expect("a cast");
        let names: Vec<&str> = characters
            .iter()
            .map(|character| character.name.as_str())
            .collect();
        assert_eq!(names, ["Narrator", "Ana", "Beto"]);
        assert_eq!(characters[0].id, "narrator");
        assert_eq!(chapters[0].lines[0].speaker, "c1");
        assert_eq!(chapters[0].lines[1].speaker, "c2");
        assert_eq!(chapters[0].lines[2].speaker, "narrator");
        // Portuguese has two voices here, so the second speaker reuses one but
        // still keeps a character of its own.
        assert_ne!(characters[0].voice, characters[1].voice);
    }
}
