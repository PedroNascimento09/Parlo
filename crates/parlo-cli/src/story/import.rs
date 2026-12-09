// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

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
        rules,
        characters,
        chapters,
    })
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

/// The words a chapter starts with, so a manuscript becomes chapters without a
/// human cutting it by hand: a markdown heading, the word chapter or chapter in
/// Portuguese followed by something, or a line that is only a number.
pub(crate) fn chapter_heading(line: &str) -> Option<String> {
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

pub(crate) fn flush_paragraph(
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

pub(crate) fn flush_chapter(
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
pub(crate) fn speaker_heading(line: &str) -> Option<(String, String)> {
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
pub(crate) fn title_case(name: &str) -> String {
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
        rules: Vec::new(),
        characters,
        chapters,
    };
    create(draft)
}
