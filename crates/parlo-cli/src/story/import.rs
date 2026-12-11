// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

mod parse;
pub(crate) use parse::{chapter_heading, flush_chapter, flush_paragraph, speaker_heading};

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

pub(crate) fn normalize(draft: Draft) -> Result<Story, String> {
    let title = clean(&draft.title, "the story title", 80)?;
    let author = optional(draft.author, "the author", MAX_AUTHOR)?;
    let series = optional(draft.series, "the series", MAX_SERIES)?;
    let comment = optional(draft.comment, "the comment", MAX_COMMENT)?;
    let rules = clean_rules(draft.rules)?;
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
            let speaker = line.speaker.trim().to_string();
            if !character_ids.contains(&speaker) {
                return Err("a line has an unknown speaker".to_string());
            }
            let voice = match line.voice.as_deref().map(str::trim) {
                Some(own) if !own.is_empty() => {
                    let engine = characters
                        .iter()
                        .find(|character| character.id == speaker)
                        .map(|character| character.engine.as_str())
                        .unwrap_or_default();
                    let choice = crate::voice::resolve(engine, own)
                        .map_err(|error| format!("{error}, for a line"))?;
                    Some(crate::voice::stem(choice.model).to_string())
                }
                _ => None,
            };
            if !line.pace.is_finite() || !(0.8..=1.25).contains(&line.pace) {
                return Err(format!("the line {} has an invalid pace", line.id.trim()));
            }
            let text = line.text.trim();
            if text.is_empty() {
                return Err("a line cannot be empty".to_string());
            }
            let parts = spoken_parts(text);
            for (index, part) in parts.into_iter().enumerate() {
                number += 1;
                total += 1;
                if total > MAX_LINES {
                    return Err(format!("a story takes at most {MAX_LINES} lines"));
                }
                if part.chars().count() > MAX_TEXT {
                    return Err("a line is too long".to_string());
                }
                let line_id = if index == 0 && !line.id.trim().is_empty() {
                    line.id.trim().to_string()
                } else {
                    format!("l{number}")
                };
                if !valid_id(&line_id) {
                    return Err(format!("the line id {line_id} is not valid"));
                }
                if !line_ids.insert(line_id.clone()) {
                    return Err(format!("the line id {line_id} appears twice"));
                }
                lines.push(StoryLine {
                    id: line_id,
                    speaker: speaker.clone(),
                    voice: voice.clone(),
                    text: part,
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
        rules,
        characters,
        chapters,
    })
}

/// A paragraph longer than one line is read in the order it was written: the
/// end of a sentence is where one line stops and the next starts, and a
/// sentence that still does not fit is cut between two words. Nothing is
/// dropped, so the book reads exactly the text the author wrote.
fn spoken_parts(text: &str) -> Vec<String> {
    if text.chars().count() <= MAX_TEXT {
        return vec![text.to_string()];
    }
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    for sentence in text.split_inclusive(['.', '!', '?', '…', ';']) {
        let sentence = sentence.trim();
        if sentence.is_empty() {
            continue;
        }
        for word in sentence.split_whitespace() {
            let length = current.chars().count() + word.chars().count();
            if !current.is_empty() && length + 1 > MAX_TEXT {
                parts.push(current.trim().to_string());
                current.clear();
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    parts
}

/// The rules that decide how a written word sounds. A rule with no written
/// word or no sounding is skipped, because the row is still being typed, and a
/// word repeated in the list keeps its first rule only.
fn clean_rules(rules: Vec<Rule>) -> Result<Vec<Rule>, String> {
    if rules.len() > MAX_RULES {
        return Err(format!(
            "a book takes at most {MAX_RULES} pronunciation rules"
        ));
    }
    let mut kept = Vec::new();
    let mut seen = HashSet::new();
    for rule in rules {
        let written = rule.written.trim();
        let spoken = rule.spoken.trim();
        if written.is_empty() || spoken.is_empty() {
            continue;
        }
        if written.chars().count() > MAX_RULE_WRITTEN {
            return Err(format!("the pronunciation rule {written} is too long"));
        }
        if spoken.chars().count() > MAX_RULE_SPOKEN {
            return Err(format!("how {written} sounds is too long"));
        }
        if !seen.insert(written.to_lowercase()) {
            continue;
        }
        kept.push(Rule {
            written: written.to_string(),
            spoken: spoken.to_string(),
        });
    }
    Ok(kept)
}

/// The text the engine reads: the line as written, with every rule of the book
/// put in place of the whole word it names. The line itself never changes, so
/// the audiobook, the EPUB and the takes keep the words the author wrote.
pub(crate) fn speakable(rules: &[Rule], text: &str) -> String {
    if rules.is_empty() {
        return text.to_string();
    }
    let saved: std::collections::BTreeMap<String, String> = rules
        .iter()
        .map(|rule| (rule.written.trim().to_lowercase(), rule.spoken.clone()))
        .collect();
    crate::pronounce_store::apply_with(text, &saved)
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
pub(crate) fn assign(chapters: &mut [Chapter], language: &str) -> Result<Vec<Character>, String> {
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

fn manuscript(
    body: &str,
    stem: &str,
    title: Option<&str>,
    author: Option<&str>,
    language: &str,
    comment: Option<String>,
) -> Result<Story, String> {
    let language = language.trim().to_ascii_lowercase();
    let mut chapters = parse(body);
    if chapters.is_empty() {
        return Err("there is no text in that manuscript".to_string());
    }
    let characters = assign(&mut chapters, &language)?;
    normalize(Draft {
        title: title
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .unwrap_or(stem)
            .to_string(),
        author: author.map(str::to_string),
        year: None,
        series: None,
        comment,
        language,
        rules: Vec::new(),
        characters,
        chapters,
    })
}

/// The book a manuscript becomes, judged and never written, so the app can show
/// the chapters and the cast before anything is kept. Text and Markdown are read
/// as they are, an EPUB in the order its package lists its pages, and a PDF as
/// the text its pages draw; a Word file is refused by name.
pub fn preview(
    path: Option<&Path>,
    text: Option<&str>,
    title: Option<&str>,
    author: Option<&str>,
    language: &str,
) -> Result<Story, String> {
    let body = match (path, text) {
        (Some(path), _) => crate::manuscript::read(path)?,
        (None, Some(text)) if !text.trim().is_empty() => text.to_string(),
        _ => return Err("an import needs a file or some text".to_string()),
    };
    let stem = path
        .and_then(Path::file_stem)
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "Untitled".to_string());
    let comment = path.map(|path| format!("imported from {}", path.display()));
    let (named_title, named_author) = path.map(crate::manuscript::names).unwrap_or_default();
    let title = title
        .filter(|title| !title.trim().is_empty())
        .or(named_title.as_deref());
    let author = author.or(named_author.as_deref());
    manuscript(&body, &stem, title, author, language, comment)
}

pub fn import(
    path: &std::path::Path,
    title: Option<&str>,
    author: Option<&str>,
    language: &str,
) -> Result<Story, String> {
    save_new(preview(Some(path), None, title, author, language)?)
}
