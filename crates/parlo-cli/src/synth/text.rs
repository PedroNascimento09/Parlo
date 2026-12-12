// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// Ends a sentence, in the scripts a voice here reads. The character that ends
pub(crate) const SENTENCE_ENDS: &[char] = &[
    '.', '!', '?', '\u{2026}', ';', '\u{3002}', '\u{ff01}', '\u{ff1f}',
];

pub(crate) const ABBREVIATIONS: &[&str] = &[
    "al", "av", "cap", "cca", "dep", "dr", "dra", "eng", "esc", "etc", "ex", "ext", "fig", "gen",
    "ing", "lei", "lit", "n", "ob", "pag", "pág", "ref", "sr", "sra", "tel", "ten", "tte", "dept",
    "est", "gov", "hon", "jr", "lb", "ms", "mr", "mrs", "no", "oz", "ph", "prof", "rep", "sen",
    "st", "vs",
];

pub(crate) fn abbreviated(text: &str, index: usize) -> bool {
    let mut word = String::new();
    for character in text[..index].chars().rev() {
        if !character.is_alphanumeric() {
            break;
        }
        word.push(character);
    }
    let word: String = word.chars().rev().collect();
    if word.chars().count() == 1 && word.chars().next().is_some_and(|c| c.is_uppercase()) {
        return true;
    }
    ABBREVIATIONS.contains(&word.to_lowercase().as_str())
}

/// The text as the engine will be asked for it: one part while it fits under
/// the per request bound, and otherwise the longest run of sentences that fits,
/// so a chapter is read instead of refused.
pub fn parts_of(text: &str) -> Vec<String> {
    parts_of_within(text, MAX_TEXT)
}

/// A sound starts after the first sentence instead of after the first block, so
/// a machine that takes half the audio's length to make it still answers quickly.
pub fn parts_for_stream(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    if rest.chars().count() > STREAM_TEXT {
        if let Some(cut) =
            sentence_cut_within(rest, STREAM_TEXT).or_else(|| word_cut_within(rest, STREAM_TEXT))
        {
            let head = rest[..cut].trim();
            if !head.is_empty() {
                parts.push(head.to_string());
            }
            rest = rest[cut..].trim_start();
        }
    }
    parts.extend(parts_of(rest));
    if parts.len() > MAX_PARTS {
        return Vec::new();
    }
    parts
}

const SHORTEST_STREAM_PART: usize = 20;

/// The text as a stream speaks it: one piece per sentence, so the first sound
/// starts after the first sentence instead of after the last one. A sentence
/// shorter than the engine can speak on its own goes with the next one.
pub fn sentences_for_stream(text: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut pending = String::new();
    for part in sentences_at_a_time(text) {
        if pending.is_empty() && part.chars().count() >= SHORTEST_STREAM_PART {
            parts.push(part);
            continue;
        }
        if !pending.is_empty() {
            pending.push(' ');
        }
        pending.push_str(&part);
        if pending.chars().count() >= SHORTEST_STREAM_PART {
            parts.push(std::mem::take(&mut pending));
        }
    }
    if !pending.is_empty() {
        match parts.last_mut() {
            Some(last) => {
                last.push(' ');
                last.push_str(&pending);
            }
            None => parts.push(pending),
        }
    }
    parts
}

fn sentences_at_a_time(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let cut = first_sentence_end(rest, STREAM_TEXT).or_else(|| {
            (rest.chars().count() > STREAM_TEXT)
                .then(|| word_cut_within(rest, STREAM_TEXT))
                .flatten()
        });
        let Some(cut) = cut else {
            parts.push(rest.to_string());
            break;
        };
        let head = rest[..cut].trim();
        if !head.is_empty() {
            parts.push(head.to_string());
        }
        rest = rest[cut..].trim_start();
    }
    parts
}

pub fn parts_of_within(text: &str, bound: usize) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    while rest.chars().count() > bound {
        let cut = sentence_cut_within(rest, bound).or_else(|| word_cut_within(rest, bound));
        let Some(cut) = cut else {
            break;
        };
        let head = rest[..cut].trim();
        if !head.is_empty() {
            parts.push(head.to_string());
        }
        rest = rest[cut..].trim_start();
        if parts.len() > MAX_PARTS {
            return Vec::new();
        }
    }
    if !rest.is_empty() {
        parts.push(rest.to_string());
    }
    parts
}

/// The byte after the last sentence that ends inside the bound, and the byte the
/// split falls on when the text carries no sentence end at all.
pub(crate) fn first_sentence_end(text: &str, bound: usize) -> Option<usize> {
    let mut count = 0;
    let mut characters = text.char_indices().peekable();
    while let Some((index, character)) = characters.next() {
        count += 1;
        if count > bound {
            break;
        }
        if SENTENCE_ENDS.contains(&character) {
            let boundary = characters.peek().map(|(_, next)| next.is_whitespace());
            if boundary.unwrap_or(true) && !(character == '.' && abbreviated(text, index)) {
                return Some(index + character.len_utf8());
            }
        }
    }
    None
}

pub(crate) fn sentence_cut_within(text: &str, bound: usize) -> Option<usize> {
    let mut count = 0;
    let mut after_end = None;
    let mut characters = text.char_indices().peekable();
    while let Some((index, character)) = characters.next() {
        count += 1;
        if count > bound {
            break;
        }
        if SENTENCE_ENDS.contains(&character) {
            let boundary = characters.peek().map(|(_, next)| next.is_whitespace());
            if boundary.unwrap_or(true) && !(character == '.' && abbreviated(text, index)) {
                after_end = Some(index + character.len_utf8());
            }
        }
    }
    after_end
}

/// A word boundary under the bound, or the bound itself when the run carries no
/// space, cut on a character boundary so no letter is torn in half.
pub(crate) fn word_cut_within(text: &str, bound: usize) -> Option<usize> {
    let mut space = None;
    let mut limit = None;
    for (count, (index, character)) in text.char_indices().enumerate() {
        if count >= bound {
            limit = Some(index);
            break;
        }
        if character.is_whitespace() {
            space = Some(index);
        }
    }
    space.filter(|space| *space > 0).or(limit)
}
