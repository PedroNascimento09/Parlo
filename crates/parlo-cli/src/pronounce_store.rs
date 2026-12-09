use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const MAX_WORD: usize = 80;
const MAX_RESPELL: usize = 120;

fn path() -> PathBuf {
    crate::config::data_root().join("pronunciations.json")
}

fn normalise(word: &str) -> String {
    word.trim().to_lowercase()
}

pub fn load() -> BTreeMap<String, String> {
    fs::read_to_string(path())
        .ok()
        .and_then(|body| serde_json::from_str(&body).ok())
        .unwrap_or_default()
}

fn save(map: &BTreeMap<String, String>) -> Result<(), String> {
    let path = path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot make {}: {error}", parent.display()))?;
    }
    let body = serde_json::to_vec_pretty(map).map_err(|error| error.to_string())?;
    fs::write(&path, body).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub fn get(word: &str) -> Option<String> {
    load().get(&normalise(word)).cloned()
}

pub fn set(word: &str, respell: &str) -> Result<Option<String>, String> {
    let word = normalise(word);
    if word.is_empty() || word.chars().count() > MAX_WORD {
        return Err(format!(
            "the word needs between 1 and {MAX_WORD} characters"
        ));
    }
    let respell = respell.trim();
    if respell.chars().count() > MAX_RESPELL {
        return Err(format!(
            "the way it sounds takes at most {MAX_RESPELL} characters"
        ));
    }
    let mut map = load();
    if respell.is_empty() {
        map.remove(&word);
        save(&map)?;
        return Ok(None);
    }
    map.insert(word, respell.to_string());
    save(&map)?;
    Ok(Some(respell.to_string()))
}

pub fn apply(text: &str) -> String {
    apply_with(text, &load())
}

pub(crate) fn apply_with(text: &str, saved: &BTreeMap<String, String>) -> String {
    if saved.is_empty() {
        return text.to_string();
    }
    text.split_whitespace()
        .map(|word| {
            let core = word.trim_matches(|mark: char| !mark.is_alphanumeric() && mark != '-');
            if core.is_empty() {
                return word.to_string();
            }
            match saved.get(&normalise(core)) {
                Some(respell) => word.replacen(core, respell, 1),
                None => word.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_sounding_replaces_the_whole_word_only() {
        let mut saved = BTreeMap::new();
        saved.insert("rui".to_string(), "Roo-EE".to_string());
        assert_eq!(
            apply_with("O Rui chegou, ruivo.", &saved),
            "O Roo-EE chegou, ruivo."
        );
        assert_eq!(apply_with("sem nomes", &saved), "sem nomes");
    }

    #[test]
    fn punctuation_stays_where_it_was() {
        let mut saved = BTreeMap::new();
        saved.insert("parlo".to_string(), "PAR-loh".to_string());
        assert_eq!(apply_with("Parlo, lê.", &saved), "PAR-loh, lê.");
    }
}
