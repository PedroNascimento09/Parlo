// SPDX-License-Identifier: AGPL-3.0-only
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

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

#[cfg(test)]
pub fn clean(text: &str, language: &str) -> Cleaned {
    clean_more(text, language, "auto", &[])
}

pub fn check_filler(value: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("a filler word cannot be empty".to_string());
    }
    if trimmed.chars().count() > 40 {
        return Err("a filler phrase is at most forty characters".to_string());
    }
    if trimmed.chars().any(char::is_control) {
        return Err("a filler phrase has characters Parlo cannot use".to_string());
    }
    Ok(trimmed.to_lowercase())
}

pub fn clean_more(text: &str, language: &str, punctuation: &str, fillers: &[String]) -> Cleaned {
    let base = language.split(['-', '_']).next().unwrap_or("");
    let english = base == "en";
    let mut changes = Vec::new();
    let mut out = drop_hesitations(text, english, &mut changes);
    out = drop_fillers(&out, fillers, &mut changes);
    if english {
        out = collapse_stutters(&out, &mut changes);
        out = fix_pronoun(&out, &mut changes);
    }
    out = unshout(&out, english, &mut changes);
    out = tidy_spaces(&out);
    if punctuation != "off" {
        out = tidy_punctuation(&out, base == "fr", &mut changes);
        let closed = crate::dictate::sentence(out.clone());
        if closed != out {
            changes.push(Change::new("sentence", &out, &closed));
            out = closed;
        }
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

pub const HOOK_TIMEOUT: Duration = Duration::from_secs(30);

pub fn configured() -> Option<String> {
    if let Ok(configured) = std::env::var("PARLO_CLEAN_HOOK") {
        let trimmed = configured.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    let path: PathBuf = crate::config::data_root()
        .join("hooks")
        .join("transcription");
    if path.is_file() {
        return Some(path.to_string_lossy().to_string());
    }
    None
}

pub fn run(text: &str, command: &str, timeout: Duration) -> Option<String> {
    let mut parts = command.split_whitespace();
    let program = parts.next()?;
    let mut child = Command::new(program)
        .args(parts)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(mut input) = child.stdin.take() {
        let _ = input.write_all(text.as_bytes());
    }
    let mut output = child.stdout.take()?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut read = String::new();
        let _ = output.read_to_string(&mut read);
        let _ = sender.send(read);
    });
    let written = match receiver.recv_timeout(timeout) {
        Ok(written) => written,
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
    };
    let status = child.wait().ok()?;
    if !status.success() {
        return None;
    }
    let trimmed = written.strip_suffix('\n').unwrap_or(&written);
    if trimmed.trim().is_empty() {
        return None;
    }
    Some(trimmed.to_string())
}

pub fn with_hook(cleaned: Cleaned, hook: Option<&str>, timeout: Duration) -> Cleaned {
    let Some(command) = hook else {
        return cleaned;
    };
    let Some(text) = run(&cleaned.text, command, timeout) else {
        return cleaned;
    };
    if text == cleaned.text {
        return cleaned;
    }
    let mut changes = cleaned.changes;
    changes.push(Change::new("hook", &cleaned.text, &text));
    Cleaned { text, changes }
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

fn drop_fillers(text: &str, fillers: &[String], changes: &mut Vec<Change>) -> String {
    let mut cues: Vec<Vec<String>> = fillers
        .iter()
        .map(|filler| {
            filler
                .split_whitespace()
                .map(|word| {
                    word.trim_matches(|mark: char| ".,!?;:".contains(mark))
                        .to_lowercase()
                })
                .filter(|word| !word.is_empty())
                .collect::<Vec<String>>()
        })
        .filter(|cue| !cue.is_empty())
        .collect();
    if cues.is_empty() {
        return text.to_string();
    }
    cues.sort_by_key(|cue| std::cmp::Reverse(cue.len()));
    let ranges = words(text);
    let folded: Vec<String> = ranges
        .iter()
        .map(|(start, end)| {
            text[*start..*end]
                .trim_matches(|mark: char| ".,!?;:".contains(mark))
                .to_lowercase()
        })
        .collect();
    let mut spans = Vec::new();
    let mut index = 0;
    while index < ranges.len() {
        let hit = cues.iter().find(|cue| {
            index + cue.len() <= ranges.len() && folded[index..index + cue.len()] == cue[..]
        });
        match hit {
            Some(cue) => {
                let start = ranges[index].0;
                let stop = ranges[index + cue.len() - 1].1;
                changes.push(Change::new("filler", &text[start..stop], ""));
                spans.push((start, stop));
                index += cue.len();
            }
            None => index += 1,
        }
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
    use std::fs;
    use std::path::Path;

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("parlo-cleanup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn python() -> Option<String> {
        let program = std::env::var("PARLO_PYTHON").unwrap_or_else(|_| "python".to_string());
        let ready = Command::new(&program).arg("--version").output().is_ok();
        if ready {
            Some(program)
        } else {
            None
        }
    }

    fn script(folder: &Path, name: &str, body: &str) -> String {
        let path = folder.join(name);
        fs::write(&path, body).unwrap();
        path.to_string_lossy().to_string()
    }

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
    fn a_profile_that_keeps_the_punctuation_leaves_the_end_alone() {
        let cleaned = clean_more("good morning", "en", "off", &[]);
        assert_eq!(cleaned.text, "good morning");
        assert!(cleaned.changes.is_empty());
        assert_eq!(
            clean_more("good , morning", "en", "off", &[]).text,
            "good , morning"
        );
        assert_eq!(
            clean_more("good , morning", "en", "auto", &[]).text,
            "Good, morning."
        );
        assert_eq!(clean("good morning", "en").text, "Good morning.");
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
    fn a_word_the_person_named_is_dropped() {
        let fillers = vec!["basically".to_string()];
        let cleaned = clean_more("It is basically the same file.", "en", "auto", &fillers);
        assert_eq!(cleaned.text, "It is the same file.");
        assert!(cleaned.changes.iter().any(|change| change.rule == "filler"));
    }

    #[test]
    fn a_phrase_the_person_named_is_dropped_whole() {
        let fillers = vec!["you know".to_string()];
        let cleaned = clean_more("Send it you know today.", "en", "auto", &fillers);
        assert_eq!(cleaned.text, "Send it today.");
    }

    #[test]
    fn an_empty_filler_list_changes_nothing() {
        assert_eq!(
            clean_more("Same words.", "en", "auto", &[]).text,
            "Same words."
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

    #[test]
    fn a_hook_rewrites_the_text_and_the_change_is_recorded() {
        let Some(python) = python() else {
            return;
        };
        let folder = scratch("rewrite");
        let path = script(
            &folder,
            "hook.py",
            "import sys\ntext = sys.stdin.read()\nsys.stdout.write(text.replace('pallo', 'Parlo'))\n",
        );
        let command = format!("{python} {path}");
        assert_eq!(
            run("hello pallo", &command, Duration::from_secs(10)),
            Some("hello Parlo".to_string())
        );
        let cleaned = with_hook(
            clean("hello pallo", "en"),
            Some(&command),
            Duration::from_secs(10),
        );
        assert_eq!(cleaned.text, "Hello Parlo.");
        assert_eq!(cleaned.changes.last().unwrap().rule, "hook");
        assert_eq!(cleaned.changes.last().unwrap().before, "Hello pallo.");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_failing_hook_leaves_the_text_the_rules_left() {
        let Some(python) = python() else {
            return;
        };
        let folder = scratch("failing");
        let path = script(&folder, "fail.py", "import sys\nsys.exit(1)\n");
        let command = format!("{python} {path}");
        let cleaned = with_hook(
            clean("good morning", "en"),
            Some(&command),
            Duration::from_secs(10),
        );
        assert_eq!(cleaned.text, "Good morning.");
        assert!(cleaned.changes.iter().all(|change| change.rule != "hook"));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_hook_that_writes_nothing_pastes_nothing() {
        let Some(python) = python() else {
            return;
        };
        let folder = scratch("empty");
        let path = script(&folder, "empty.py", "import sys\nsys.stdin.read()\n");
        let command = format!("{python} {path}");
        assert_eq!(run("hello", &command, Duration::from_secs(10)), None);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_hook_past_the_limit_is_killed_and_the_text_stays() {
        let Some(python) = python() else {
            return;
        };
        let folder = scratch("slow");
        let path = script(
            &folder,
            "slow.py",
            "import sys, time\nsys.stdin.read()\ntime.sleep(30)\n",
        );
        let command = format!("{python} {path}");
        let started = std::time::Instant::now();
        let cleaned = with_hook(
            clean("good morning", "en"),
            Some(&command),
            Duration::from_millis(200),
        );
        assert!(started.elapsed() < Duration::from_secs(10));
        assert_eq!(cleaned.text, "Good morning.");
        assert!(cleaned.changes.iter().all(|change| change.rule != "hook"));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn no_hook_changes_nothing() {
        let cleaned = clean("good morning", "en");
        assert_eq!(with_hook(cleaned.clone(), None, HOOK_TIMEOUT), cleaned);
    }
}
