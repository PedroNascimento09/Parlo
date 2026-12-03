#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub rule: &'static str,
    pub before: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleaned {
    pub text: String,
    pub changes: Vec<Change>,
}

const SHORT: &[&str] = &[
    "a", "an", "and", "at", "but", "for", "he", "i", "in", "it", "my", "of", "on", "or", "she",
    "the", "they", "to", "we", "with", "you",
];

impl Change {
    fn new(rule: &'static str, before: &str, after: &str) -> Self {
        Self {
            rule,
            before: before.to_string(),
            after: after.to_string(),
        }
    }
}

pub fn clean(text: &str, language: &str) -> Cleaned {
    let base = language.split(['-', '_']).next().unwrap_or("");
    let english = base == "en";
    let mut changes = Vec::new();
    let mut out = drop_hesitations(text, english, &mut changes);
    if english {
        out = collapse_stutters(&out, &mut changes);
        out = fix_pronoun(&out, &mut changes);
    }
    out = unshout(&out, english, &mut changes);
    out = tidy_spaces(&out);
    out = tidy_punctuation(&out, base == "fr", &mut changes);
    let closed = crate::dictate::sentence(out.clone());
    if closed != out {
        changes.push(Change::new("sentence", &out, &closed));
        out = closed;
    }
    Cleaned { text: out, changes }
}

pub fn as_json(changes: &[Change]) -> String {
    let rows: Vec<serde_json::Value> = changes
        .iter()
        .take(8)
        .map(|change| {
            serde_json::json!({
                "rule": change.rule,
                "before": clip(&change.before),
                "after": clip(&change.after),
            })
        })
        .collect();
    serde_json::Value::Array(rows).to_string()
}

fn clip(text: &str) -> String {
    if text.chars().count() <= 80 {
        return text.to_string();
    }
    text.chars().take(77).collect::<String>() + "..."
}

fn words(text: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start: Option<usize> = None;
    for (at, character) in text.char_indices() {
        let part = character.is_alphanumeric() || matches!(character, '\'' | '’');
        match (part, start) {
            (true, None) => start = Some(at),
            (false, Some(begin)) => {
                ranges.push((begin, at));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(begin) = start {
        ranges.push((begin, text.len()));
    }
    ranges
}

fn remove(text: &str, spans: &[(usize, usize)]) -> String {
    if spans.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (start, end) in spans {
        if *start < at {
            continue;
        }
        out.push_str(&text[at..*start]);
        at = *end;
    }
    out.push_str(&text[at..]);
    out
}

fn drop_hesitations(text: &str, english: bool, changes: &mut Vec<Change>) -> String {
    let mut spans = Vec::new();
    for (start, end) in words(text) {
        let word = text[start..end].to_lowercase();
        let filler = matches!(word.as_str(), "uh" | "uhm" | "umm" | "erm" | "hmm")
            || (english && matches!(word.as_str(), "um" | "er"));
        if !filler {
            continue;
        }
        let mut stop = end;
        let rest = &text[end..];
        if let Some(first) = rest.chars().next() {
            if matches!(first, ',' | ';') {
                let after = end + first.len_utf8();
                let next = text[after..].chars().next();
                if next.map(char::is_whitespace).unwrap_or(true) {
                    stop = after;
                }
            }
        }
        changes.push(Change::new("hesitation", &text[start..stop], ""));
        spans.push((start, stop));
    }
    remove(text, &spans)
}

fn collapse_stutters(text: &str, changes: &mut Vec<Change>) -> String {
    let ranges = words(text);
    let mut spans = Vec::new();
    let mut index = 0;
    while index + 1 < ranges.len() {
        let (first_start, first_end) = ranges[index];
        let (second_start, second_end) = ranges[index + 1];
        let first = text[first_start..first_end].to_lowercase();
        let second = text[second_start..second_end].to_lowercase();
        let between = text[first_end..second_start].trim();
        if first == second && SHORT.contains(&first.as_str()) && matches!(between, "" | "," | "-") {
            changes.push(Change::new(
                "stutter",
                &text[first_start..second_end],
                text[first_end..second_end].trim(),
            ));
            spans.push((first_start, second_start));
            index += 2;
            continue;
        }
        index += 1;
    }
    remove(text, &spans)
}

fn fix_pronoun(text: &str, changes: &mut Vec<Change>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    let mut recorded = false;
    for (start, end) in words(text) {
        let word = &text[start..end];
        let lower = word.to_lowercase();
        let pronoun = lower == "i" || lower.starts_with("i'");
        if !pronoun || !word.starts_with('i') {
            continue;
        }
        let fixed = format!("I{}", &word[1..]);
        out.push_str(&text[at..start]);
        out.push_str(&fixed);
        at = end;
        if !recorded {
            changes.push(Change::new("pronoun", word, &fixed));
            recorded = true;
        }
    }
    out.push_str(&text[at..]);
    out
}

fn unshout(text: &str, english: bool, changes: &mut Vec<Change>) -> String {
    let letters: Vec<char> = text
        .chars()
        .filter(|character| character.is_alphabetic())
        .collect();
    if letters.len() < 2 || letters.iter().any(|character| character.is_lowercase()) {
        return text.to_string();
    }
    let _ = english;
    let lowered = fix_pronoun(&text.to_lowercase(), &mut Vec::new());
    let fixed = crate::dictate::sentence(lowered);
    changes.push(Change::new("shouting", text, &fixed));
    fixed
}

fn tidy_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut spaced = false;
    for character in text.chars() {
        match character {
            ' ' | '\t' => {
                if spaced {
                    continue;
                }
                spaced = true;
                out.push(' ');
            }
            '\n' => {
                while out.ends_with(' ') {
                    out.pop();
                }
                spaced = false;
                out.push('\n');
            }
            other => {
                spaced = false;
                out.push(other);
            }
        }
    }
    while out.ends_with(' ') {
        out.pop();
    }
    out.trim_start().to_string()
}

fn tidy_punctuation(text: &str, french: bool, changes: &mut Vec<Change>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut tightened = false;
    for character in text.chars() {
        let keeps_space = french && matches!(character, '?' | '!' | ';' | ':');
        if matches!(character, ',' | '.' | ';' | ':' | '!' | '?') && !keeps_space {
            while out.ends_with(' ') {
                out.pop();
                tightened = true;
            }
        }
        out.push(character);
    }
    if tightened {
        changes.push(Change::new("spacing", text, &out));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hesitation_goes_and_the_sentence_is_recorded() {
        let cleaned = clean("good uh morning", "en");
        assert_eq!(cleaned.text, "Good morning.");
        assert_eq!(
            cleaned
                .changes
                .iter()
                .map(|change| change.rule)
                .collect::<Vec<_>>(),
            vec!["hesitation", "sentence"]
        );
        assert_eq!(cleaned.changes[0].before, "uh");
    }

    #[test]
    fn um_is_a_word_in_portuguese_and_a_hesitation_in_english() {
        assert_eq!(clean("um cafe por favor", "pt").text, "Um cafe por favor.");
        assert_eq!(clean("um cafe", "en").text, "Cafe.");
    }

    #[test]
    fn a_stutter_on_a_short_word_collapses_but_emphasis_stays() {
        assert_eq!(clean("the the meeting", "en").text, "The meeting.");
        assert_eq!(
            clean("it was very very good", "en").text,
            "It was very very good."
        );
        assert_eq!(clean("that that is fine", "en").text, "That that is fine.");
    }

    #[test]
    fn a_lowercase_pronoun_becomes_capital_i() {
        let cleaned = clean("i think i'm late", "en");
        assert_eq!(cleaned.text, "I think I'm late.");
        assert!(cleaned
            .changes
            .iter()
            .any(|change| change.rule == "pronoun"));
        assert_eq!(clean("i think", "pt").text, "I think.");
    }

    #[test]
    fn shouting_becomes_a_sentence() {
        assert_eq!(clean("HELLO WORLD", "en").text, "Hello world.");
        assert_eq!(clean("OI TUDO BEM", "pt").text, "Oi tudo bem.");
        assert_eq!(clean("Hello World", "en").text, "Hello World.");
    }

    #[test]
    fn a_space_before_punctuation_goes() {
        let cleaned = clean("hello , world !", "en");
        assert_eq!(cleaned.text, "Hello, world!");
        assert!(cleaned
            .changes
            .iter()
            .any(|change| change.rule == "spacing"));
    }

    #[test]
    fn french_keeps_its_space_before_a_question_mark() {
        assert_eq!(clean("quoi ?", "fr").text, "Quoi ?");
        assert_eq!(clean("oui , bien", "fr").text, "Oui, bien.");
    }

    #[test]
    fn doubled_and_trailing_spaces_go() {
        assert_eq!(
            clean("hello   world ", "en"),
            Cleaned {
                text: "Hello world.".to_string(),
                changes: vec![Change::new("sentence", "hello world", "Hello world.")],
            }
        );
    }

    #[test]
    fn a_clean_sentence_is_left_alone_and_the_second_pass_changes_nothing() {
        let once = clean("Hello world.", "en");
        assert_eq!(once.text, "Hello world.");
        assert!(once.changes.is_empty(), "{:?}", once.changes);
        let twice = clean(&once.text, "en");
        assert_eq!(twice.text, once.text);
        assert!(twice.changes.is_empty(), "{:?}", twice.changes);
    }

    #[test]
    fn the_reply_carries_at_most_eight_changes_and_clips_them() {
        let long = "hello ".to_string() + &"a a ".repeat(30);
        let cleaned = clean(&long, "en");
        let json = as_json(&cleaned.changes);
        let rows: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
        assert!(rows.len() <= 8, "{json}");
        assert!(rows.is_empty() || rows[0]["before"].as_str().unwrap().chars().count() <= 80);
    }
}
