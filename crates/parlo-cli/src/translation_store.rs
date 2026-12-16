// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub(crate) const MAX_HISTORY: usize = 500;
pub(crate) const MAX_TERMS: usize = 200;
pub(crate) const MAX_TERM: usize = 80;
pub(crate) const MAX_TERM_TRANSLATION: usize = 120;
pub(crate) const MAX_DOCUMENT: usize = 20_000;
pub(crate) const MAX_SEGMENT: usize = 1_500;

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Entry {
    pub id: String,
    pub created_at: u64,
    pub from: String,
    pub to: String,
    pub engine: String,
    pub text: String,
    pub translation: String,
    #[serde(default)]
    pub favorite: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Term {
    pub term: String,
    pub translation: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Direction {
    #[serde(default)]
    from: String,
    #[serde(default)]
    to: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Segment {
    pub(crate) text: String,
    pub(crate) joiner: &'static str,
}

fn root() -> PathBuf {
    crate::config::data_root()
}

fn history_path(root: &Path) -> PathBuf {
    root.join("translations.json")
}

fn glossary_path(root: &Path) -> PathBuf {
    root.join("translation_glossary.json")
}

fn direction_path(root: &Path) -> PathBuf {
    root.join("translation_direction.json")
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot make {}: {error}", parent.display()))?;
    }
    let body = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, body).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    fs::read_to_string(path)
        .ok()
        .and_then(|body| serde_json::from_str(&body).ok())
        .unwrap_or_default()
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub(crate) fn history() -> Vec<Entry> {
    history_in(&root())
}

fn history_in(root: &Path) -> Vec<Entry> {
    read_json::<Vec<Entry>>(&history_path(root))
}

fn save_history_in(root: &Path, entries: &[Entry]) -> Result<(), String> {
    write_json(&history_path(root), &entries)
}

pub(crate) fn record(
    from: &str,
    to: &str,
    engine: &str,
    text: &str,
    translation: &str,
) -> Result<Entry, String> {
    record_in(&root(), from, to, engine, text, translation)
}

fn record_in(
    root: &Path,
    from: &str,
    to: &str,
    engine: &str,
    text: &str,
    translation: &str,
) -> Result<Entry, String> {
    let mut entries = history_in(root);
    let count = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let entry = Entry {
        id: format!("t{}-{count}", now_seconds()),
        created_at: now_seconds(),
        from: from.to_string(),
        to: to.to_string(),
        engine: engine.to_string(),
        text: text.to_string(),
        translation: translation.to_string(),
        favorite: false,
    };
    entries.insert(0, entry.clone());
    entries.truncate(MAX_HISTORY);
    save_history_in(root, &entries)?;
    Ok(entry)
}

pub(crate) fn favorite(id: &str, value: bool) -> Result<Vec<Entry>, String> {
    favorite_in(&root(), id, value)
}

fn favorite_in(root: &Path, id: &str, value: bool) -> Result<Vec<Entry>, String> {
    let mut entries = history_in(root);
    let Some(entry) = entries.iter_mut().find(|entry| entry.id == id) else {
        return Err("That translation is no longer in the history.".to_string());
    };
    entry.favorite = value;
    save_history_in(root, &entries)?;
    Ok(entries)
}

pub(crate) fn remove(id: &str) -> Result<Vec<Entry>, String> {
    remove_in(&root(), id)
}

fn remove_in(root: &Path, id: &str) -> Result<Vec<Entry>, String> {
    let mut entries = history_in(root);
    let before = entries.len();
    entries.retain(|entry| entry.id != id);
    if entries.len() == before {
        return Err("That translation is no longer in the history.".to_string());
    }
    save_history_in(root, &entries)?;
    Ok(entries)
}

pub(crate) fn clear_history() -> Result<Vec<Entry>, String> {
    clear_history_in(&root())
}

fn clear_history_in(root: &Path) -> Result<Vec<Entry>, String> {
    let entries = Vec::new();
    save_history_in(root, &entries)?;
    Ok(entries)
}

pub(crate) fn direction(config_from: &str, config_to: &str) -> (String, String) {
    direction_in(&root(), config_from, config_to)
}

fn valid_pair(from: &str, to: &str) -> bool {
    crate::config::check_language(from)
        && crate::config::check_language(to)
        && !from.eq_ignore_ascii_case(to)
}

fn direction_in(root: &Path, config_from: &str, config_to: &str) -> (String, String) {
    let saved = read_json::<Direction>(&direction_path(root));
    let from = saved.from.trim().to_ascii_lowercase();
    let to = saved.to.trim().to_ascii_lowercase();
    if valid_pair(&from, &to) {
        return (from, to);
    }
    (config_from.to_string(), config_to.to_string())
}

pub(crate) fn set_direction(from: &str, to: &str) -> Result<(String, String), String> {
    set_direction_in(&root(), from, to)
}

fn set_direction_in(root: &Path, from: &str, to: &str) -> Result<(String, String), String> {
    let from = from.trim().to_ascii_lowercase();
    let to = to.trim().to_ascii_lowercase();
    if !crate::config::check_language(&from) || !crate::config::check_language(&to) {
        return Err("Pick two languages with two-letter codes.".to_string());
    }
    if from == to {
        return Err("Pick two different languages.".to_string());
    }
    write_json(
        &direction_path(root),
        &Direction {
            from: from.clone(),
            to: to.clone(),
        },
    )?;
    Ok((from, to))
}

fn pair_key(from: &str, to: &str) -> String {
    format!("{}:{}", from.to_ascii_lowercase(), to.to_ascii_lowercase())
}

fn glossary_in(root: &Path) -> BTreeMap<String, Vec<Term>> {
    read_json::<BTreeMap<String, Vec<Term>>>(&glossary_path(root))
}

fn save_glossary_in(root: &Path, glossary: &BTreeMap<String, Vec<Term>>) -> Result<(), String> {
    write_json(&glossary_path(root), glossary)
}

pub(crate) fn terms(from: &str, to: &str) -> Vec<Term> {
    terms_in(&root(), from, to)
}

fn terms_in(root: &Path, from: &str, to: &str) -> Vec<Term> {
    glossary_in(root)
        .get(&pair_key(from, to))
        .cloned()
        .unwrap_or_default()
}

pub(crate) fn add_term(
    from: &str,
    to: &str,
    term: &str,
    translation: &str,
) -> Result<Vec<Term>, String> {
    add_term_in(&root(), from, to, term, translation)
}

fn add_term_in(
    root: &Path,
    from: &str,
    to: &str,
    term: &str,
    translation: &str,
) -> Result<Vec<Term>, String> {
    let term = term.trim();
    let translation = translation.trim();
    if term.is_empty() || term.chars().count() > MAX_TERM {
        return Err(format!(
            "The term needs between 1 and {MAX_TERM} characters."
        ));
    }
    if translation.is_empty() || translation.chars().count() > MAX_TERM_TRANSLATION {
        return Err(format!(
            "The fixed translation needs between 1 and {MAX_TERM_TRANSLATION} characters."
        ));
    }
    if term.chars().any(char::is_control) || translation.chars().any(char::is_control) {
        return Err("Terms cannot contain control characters.".to_string());
    }
    let mut glossary = glossary_in(root);
    let key = pair_key(from, to);
    let list = glossary.entry(key.clone()).or_default();
    let folded = crate::ask::fold(term);
    if let Some(existing) = list
        .iter_mut()
        .find(|entry| crate::ask::fold(&entry.term) == folded)
    {
        existing.translation = translation.to_string();
    } else {
        if list.len() >= MAX_TERMS {
            return Err(format!(
                "This language pair already has {MAX_TERMS} fixed terms. Remove one first."
            ));
        }
        list.push(Term {
            term: term.to_string(),
            translation: translation.to_string(),
        });
    }
    let result = list.clone();
    save_glossary_in(root, &glossary)?;
    Ok(result)
}

pub(crate) fn remove_term(from: &str, to: &str, term: &str) -> Result<Vec<Term>, String> {
    remove_term_in(&root(), from, to, term)
}

fn remove_term_in(root: &Path, from: &str, to: &str, term: &str) -> Result<Vec<Term>, String> {
    let mut glossary = glossary_in(root);
    let key = pair_key(from, to);
    let Some(list) = glossary.get_mut(&key) else {
        return Err("That term is not in the glossary.".to_string());
    };
    let folded = crate::ask::fold(term.trim());
    let before = list.len();
    list.retain(|entry| crate::ask::fold(&entry.term) != folded);
    if list.len() == before {
        return Err("That term is not in the glossary.".to_string());
    }
    let result = list.clone();
    if result.is_empty() {
        glossary.remove(&key);
    }
    save_glossary_in(root, &glossary)?;
    Ok(result)
}

fn folded_char(character: char) -> String {
    crate::ask::fold(&character.to_string())
}

fn matches_at(haystack: &[char], start: usize, needle: &[char]) -> bool {
    if start + needle.len() > haystack.len() {
        return false;
    }
    haystack[start..start + needle.len()]
        .iter()
        .zip(needle)
        .all(|(left, right)| folded_char(*left) == folded_char(*right))
}

fn boundary_before(haystack: &[char], start: usize) -> bool {
    start == 0 || !haystack[start - 1].is_alphanumeric()
}

fn boundary_after(haystack: &[char], end: usize) -> bool {
    end >= haystack.len() || !haystack[end].is_alphanumeric()
}

pub(crate) fn protect(text: &str, terms: &[Term]) -> (String, Vec<(String, String, String)>) {
    let chars: Vec<char> = text.chars().collect();
    let table: Vec<(Vec<char>, String, String)> = terms
        .iter()
        .filter(|term| !term.term.trim().is_empty() && !term.translation.trim().is_empty())
        .map(|term| {
            (
                term.term.trim().chars().collect(),
                term.term.trim().to_string(),
                term.translation.trim().to_string(),
            )
        })
        .collect();
    let mut output = String::new();
    let mut replacements: Vec<(String, String, String)> = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let mut best: Option<(usize, &str, &str)> = None;
        for (needle, term, translation) in &table {
            if best.is_none_or(|(length, _, _)| needle.len() > length)
                && boundary_before(&chars, index)
                && matches_at(&chars, index, needle)
                && boundary_after(&chars, index + needle.len())
            {
                best = Some((needle.len(), term, translation));
            }
        }
        if let Some((length, term, translation)) = best {
            let sentinel = format!("QzxToken{}Z", replacements.len());
            output.push_str(&sentinel);
            replacements.push((sentinel, translation.to_string(), term.to_string()));
            index += length;
        } else {
            output.push(chars[index]);
            index += 1;
        }
    }
    (output, replacements)
}

fn replace_ascii_ci(text: &str, needle: &str, replacement: &str) -> String {
    let wanted: Vec<char> = needle
        .chars()
        .map(|character| character.to_ascii_lowercase())
        .collect();
    if wanted.is_empty() {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut output = String::new();
    let mut index = 0;
    while index < chars.len() {
        let hit = index + wanted.len() <= chars.len()
            && chars[index..index + wanted.len()]
                .iter()
                .zip(&wanted)
                .all(|(left, right)| left.to_ascii_lowercase() == *right);
        if hit {
            output.push_str(replacement);
            index += wanted.len();
        } else {
            output.push(chars[index]);
            index += 1;
        }
    }
    output
}

fn contains_ascii_ci(text: &str, needle: &str) -> bool {
    let wanted: Vec<char> = needle
        .chars()
        .map(|character| character.to_ascii_lowercase())
        .collect();
    if wanted.is_empty() {
        return true;
    }
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len()).any(|index| {
        index + wanted.len() <= chars.len()
            && chars[index..index + wanted.len()]
                .iter()
                .zip(&wanted)
                .all(|(left, right)| left.to_ascii_lowercase() == *right)
    })
}

fn replace_term_ci(text: &str, term: &str, replacement: &str) -> String {
    let needle: Vec<char> = term.chars().collect();
    if needle.is_empty() {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut output = String::new();
    let mut index = 0;
    while index < chars.len() {
        if boundary_before(&chars, index)
            && matches_at(&chars, index, &needle)
            && boundary_after(&chars, index + needle.len())
        {
            output.push_str(replacement);
            index += needle.len();
        } else {
            output.push(chars[index]);
            index += 1;
        }
    }
    output
}

pub(crate) fn restore(translated: &str, replacements: &[(String, String, String)]) -> String {
    let mut output = translated.to_string();
    for (sentinel, target, term) in replacements {
        output = replace_ascii_ci(&output, sentinel, target);
        if !contains_ascii_ci(&output, target) {
            let output_chars: Vec<char> = output.chars().collect();
            let term_chars: Vec<char> = term.chars().collect();
            let has_term = (0..output_chars.len()).any(|index| {
                boundary_before(&output_chars, index)
                    && matches_at(&output_chars, index, &term_chars)
                    && boundary_after(&output_chars, index + term_chars.len())
            });
            if has_term {
                output = replace_term_ci(&output, term, target);
            }
        }
    }
    output
}

pub(crate) fn translate_chunk(
    text: &str,
    terms: &[Term],
    run: impl FnOnce(&str) -> Result<String, String>,
) -> Result<String, String> {
    let (protected, replacements) = protect(text, terms);
    let answer = run(&protected)?;
    Ok(restore(answer.trim(), &replacements))
}

fn split_paragraphs(text: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let normalised = text.replace("\r\n", "\n").replace('\r', "\n");
    for line in normalised.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                paragraphs.push(current.join("\n").trim().to_string());
                current.clear();
            }
        } else {
            current.push(line.trim_end());
        }
    }
    if !current.is_empty() {
        paragraphs.push(current.join("\n").trim().to_string());
    }
    paragraphs
        .into_iter()
        .filter(|paragraph| !paragraph.is_empty())
        .collect()
}

fn split_long(text: &str, max: usize) -> Vec<String> {
    let mut remaining: Vec<char> = text.trim().chars().collect();
    let mut pieces = Vec::new();
    while remaining.len() > max {
        let mut cut = max;
        for index in (max / 2..max).rev() {
            if matches!(remaining[index], '.' | '?' | '!' | ';' | ':' | '\n') {
                cut = index + 1;
                break;
            }
        }
        if cut == max {
            for index in (max / 2..max).rev() {
                if remaining[index].is_whitespace() {
                    cut = index + 1;
                    break;
                }
            }
        }
        let piece: String = remaining[..cut].iter().collect();
        let trimmed = piece.trim();
        if !trimmed.is_empty() {
            pieces.push(trimmed.to_string());
        }
        remaining = remaining[cut..]
            .iter()
            .copied()
            .skip_while(|character| character.is_whitespace())
            .collect();
    }
    let tail: String = remaining.iter().collect();
    let trimmed = tail.trim();
    if !trimmed.is_empty() {
        pieces.push(trimmed.to_string());
    }
    pieces
}

pub(crate) fn segments(text: &str) -> Vec<Segment> {
    segments_with_limit(text, MAX_SEGMENT)
}

pub(crate) fn segments_with_limit(text: &str, max: usize) -> Vec<Segment> {
    let mut output = Vec::new();
    for (paragraph_index, paragraph) in split_paragraphs(text).iter().enumerate() {
        for (piece_index, piece) in split_long(paragraph, max).iter().enumerate() {
            let joiner = if paragraph_index == 0 && piece_index == 0 {
                ""
            } else if piece_index == 0 {
                "\n\n"
            } else {
                " "
            };
            output.push(Segment {
                text: piece.clone(),
                joiner,
            });
        }
    }
    output
}

fn pending_cell() -> &'static Mutex<Option<String>> {
    static PENDING: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(None))
}

pub(crate) fn set_pending(text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("Select some text first, then press the translation shortcut.".to_string());
    }
    if text.chars().count() > MAX_DOCUMENT {
        return Err("The selected text is longer than Parlo translates at once.".to_string());
    }
    let mut slot = pending_cell()
        .lock()
        .map_err(|_| "The selected text could not be kept.".to_string())?;
    *slot = Some(text.to_string());
    Ok(text.to_string())
}

pub(crate) fn take_pending() -> String {
    pending_cell()
        .lock()
        .ok()
        .and_then(|mut slot| slot.take())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let count = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "parlo-translation-{name}-{}-{count}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn a_term_is_protected_and_restored_in_the_translation() {
        let terms = vec![Term {
            term: "Parlo".to_string(),
            translation: "Parlo".to_string(),
        }];
        let (protected, replacements) = protect("Parlo is here, parlo.", &terms);
        assert!(!protected.to_lowercase().contains("parlo"));
        assert!(protected.contains("QzxToken0Z"));
        let restored = restore("The QzxToken0Z is here.", &replacements);
        assert!(restored.contains("Parlo"));
        assert!(!restored.contains("QzxToken"));
    }

    #[test]
    fn glossary_terms_respect_whole_words_and_case() {
        let terms = vec![Term {
            term: "rato".to_string(),
            translation: "mouse".to_string(),
        }];
        let (protected, replacements) = protect("O rato roeu; ratoeira fica.", &terms);
        assert_eq!(protected.matches("QzxToken").count(), 1);
        let restored = restore("The QzxToken0Z ate; the rat stayed.", &replacements);
        assert_eq!(restored, "The mouse ate; the rat stayed.");
    }

    #[test]
    fn multi_word_terms_win_over_shorter_terms() {
        let terms = vec![
            Term {
                term: "Parlo".to_string(),
                translation: "Parlo".to_string(),
            },
            Term {
                term: "Parlo Cloud".to_string(),
                translation: "Parlo Cloud".to_string(),
            },
        ];
        let (protected, _) = protect("Parlo Cloud and Parlo", &terms);
        assert_eq!(protected.matches("QzxToken").count(), 2);
        assert!(!protected.contains("Parlo"));
    }

    #[test]
    fn a_translator_that_changes_case_still_gets_the_fixed_term() {
        let terms = vec![Term {
            term: "comboio".to_string(),
            translation: "train".to_string(),
        }];
        let (protected, replacements) = protect("O comboio parte.", &terms);
        let changed = protected.replace("QzxToken0Z", "qzxToken0z");
        assert_eq!(restore(&changed, &replacements), "O train parte.");
    }

    #[test]
    fn history_records_favorites_searches_and_removes() {
        let root = scratch("history");
        let entry = record_in(&root, "pt", "en", "deepl", "Bom dia", "Good morning").unwrap();
        assert_eq!(history_in(&root).len(), 1);
        assert!(!entry.favorite);
        let updated = favorite_in(&root, &entry.id, true).unwrap();
        assert!(updated[0].favorite);
        assert_eq!(history_in(&root)[0].text, "Bom dia");
        let left = remove_in(&root, &entry.id).unwrap();
        assert!(left.is_empty());
        assert!(remove_in(&root, &entry.id).is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn history_keeps_at_most_the_limit() {
        let root = scratch("limit");
        for index in 0..MAX_HISTORY + 3 {
            record_in(
                &root,
                "pt",
                "en",
                "local",
                &format!("text {index}"),
                &format!("translation {index}"),
            )
            .unwrap();
        }
        assert_eq!(history_in(&root).len(), MAX_HISTORY);
        assert_eq!(
            history_in(&root)[0].text,
            format!("text {}", MAX_HISTORY + 2)
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn direction_saves_per_pair_and_falls_back_to_config() {
        let root = scratch("direction");
        assert_eq!(
            direction_in(&root, "en", "pt"),
            ("en".to_string(), "pt".to_string())
        );
        assert_eq!(
            set_direction_in(&root, "PT", "EN").unwrap(),
            ("pt".to_string(), "en".to_string())
        );
        assert_eq!(
            direction_in(&root, "en", "fr"),
            ("pt".to_string(), "en".to_string())
        );
        assert!(set_direction_in(&root, "pt", "pt").is_err());
        assert!(set_direction_in(&root, "pt", "eng").is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn glossary_is_per_pair_and_replaces_duplicates() {
        let root = scratch("glossary");
        add_term_in(&root, "pt", "en", "comboio", "train").unwrap();
        let list = add_term_in(&root, "pt", "en", "Comboio", "rail car").unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].translation, "rail car");
        assert!(terms_in(&root, "en", "pt").is_empty());
        assert!(add_term_in(&root, "pt", "en", "", "train").is_err());
        let list = remove_term_in(&root, "pt", "en", "comboio").unwrap();
        assert!(list.is_empty());
        assert!(remove_term_in(&root, "pt", "en", "comboio").is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn long_text_is_split_by_paragraph_and_by_size() {
        let chunks = segments("First paragraph.\n\nSecond paragraph.");
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].joiner, "");
        assert_eq!(chunks[1].joiner, "\n\n");
        assert_eq!(chunks[1].text, "Second paragraph.");
        let long = format!("{} {}", "word".repeat(400), "tail");
        let chunks = segments(&long);
        assert!(chunks.len() > 1);
        for chunk in &chunks {
            assert!(chunk.text.chars().count() <= MAX_SEGMENT);
        }
    }

    #[test]
    fn pending_selection_is_consumed_once() {
        set_pending("  Hello world  ").unwrap();
        assert_eq!(take_pending(), "Hello world");
        assert_eq!(take_pending(), "");
        assert!(set_pending("   ").is_err());
    }
}
