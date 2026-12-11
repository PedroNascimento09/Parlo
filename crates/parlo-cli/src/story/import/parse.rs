use super::*;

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
    if numbered_heading(trimmed) {
        return Some(trimmed.to_string());
    }
    None
}

/// A heading the book numbers itself: `1. Introdução`, `2.1 Modelo de Dados`,
/// `10) Conclusão`. A year at the start of a sentence and a line that runs on
/// like prose are not headings, so an ordinary paragraph stays a paragraph.
fn numbered_heading(line: &str) -> bool {
    let mut end = 0usize;
    let mut digits = 0usize;
    for (index, character) in line.char_indices() {
        match character {
            '0'..='9' => digits += 1,
            '.' if digits > 0 => {}
            _ => break,
        }
        end = index + character.len_utf8();
    }
    if digits == 0 || digits > 8 {
        return false;
    }
    let number = &line[..end];
    let rest = &line[end..];
    let Some(separator) = rest.chars().next() else {
        return false;
    };
    if !matches!(separator, ' ' | ')' | '-' | '–' | '—' | ':' | ']') {
        return false;
    }
    if !number.contains('.') && digits > 3 {
        return false;
    }
    let title = rest
        .trim_start_matches([')', '-', '–', '—', ':', ']', '.', ' '])
        .trim();
    let Some(first) = title.chars().next() else {
        return false;
    };
    first.is_uppercase() && line.chars().count() <= 80 && title.split_whitespace().count() <= 10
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
