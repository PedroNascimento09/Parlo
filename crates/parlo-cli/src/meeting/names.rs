use super::*;

const REPLY_WINDOW_MS: u64 = 8_000;

const NOT_A_NAME: &[&str] = &[
    "a",
    "an",
    "the",
    "o",
    "os",
    "as",
    "um",
    "uma",
    "e",
    "and",
    "or",
    "but",
    "de",
    "do",
    "da",
    "dos",
    "das",
    "em",
    "no",
    "na",
    "para",
    "com",
    "sem",
    "por",
    "que",
    "this",
    "that",
    "these",
    "those",
    "it",
    "its",
    "it's",
    "is",
    "are",
    "was",
    "were",
    "be",
    "been",
    "to",
    "of",
    "in",
    "on",
    "at",
    "for",
    "with",
    "from",
    "by",
    "as",
    "there",
    "here",
    "aqui",
    "what",
    "when",
    "where",
    "who",
    "why",
    "how",
    "como",
    "quando",
    "onde",
    "quem",
    "eu",
    "tu",
    "ele",
    "ela",
    "nós",
    "nos",
    "você",
    "voce",
    "vocês",
    "voces",
    "me",
    "te",
    "se",
    "lhe",
    "sim",
    "não",
    "nao",
    "yes",
    "no",
    "ok",
    "okay",
    "yes",
    "yeah",
    "yep",
    "right",
    "sure",
    "thanks",
    "thank",
    "please",
    "well",
    "bem",
    "now",
    "agora",
    "then",
    "depois",
    "hoje",
    "amanhã",
    "amanha",
    "então",
    "entao",
    "também",
    "tambem",
    "mas",
    "porque",
    "sobre",
    "entre",
    "muito",
    "pouco",
    "mais",
    "menos",
    "já",
    "ja",
    "só",
    "so",
    "tudo",
    "todos",
    "está",
    "esta",
    "vamos",
    "let's",
    "i'll",
    "we'll",
    "you're",
    "we're",
    "don't",
    "can't",
    "won't",
    "just",
    "very",
    "really",
    "maybe",
    "like",
    "think",
    "know",
    "said",
    "say",
    "good",
    "great",
    "morning",
    "afternoon",
    "evening",
    "night",
    "bye",
    "hello",
    "hi",
    "hey",
    "everyone",
    "everybody",
    "guys",
    "team",
    "people",
    "one",
    "two",
    "first",
    "next",
    "last",
    "ótimo",
    "otimo",
    "excelente",
    "perfeito",
    "certo",
    "claro",
    "fixe",
    "top",
    "nice",
    "cool",
    "perfect",
    "fine",
    "deal",
    "ola",
    "olá",
    "oi",
    "dia",
    "tarde",
    "noite",
    "agreed",
    "concordo",
    "exactly",
    "absolutely",
    "definitely",
    "correct",
    "exato",
    "exatamente",
    "verdade",
    "combinado",
    "pronto",
];

const INTROS: &[&[&str]] = &[
    &["i'm"],
    &["i", "am"],
    &["my", "name", "is"],
    &["call", "me"],
    &["sou"],
    &["eu", "sou"],
    &["meu", "nome", "é"],
    &["meu", "nome", "e"],
    &["me", "chamo"],
    &["chamo-me"],
    &["aqui", "fala"],
    &["aqui", "é", "o"],
    &["aqui", "e", "o"],
];

fn clean_word(word: &str) -> String {
    word.trim_matches(|character: char| {
        !character.is_alphanumeric() && character != '\'' && character != '-' && character != '’'
    })
    .to_lowercase()
}

fn tidy_name(word: &str) -> Option<String> {
    if word.split_whitespace().count() != 1 {
        return None;
    }
    let trimmed = word.trim_matches(|character: char| {
        !character.is_alphanumeric() && character != '\'' && character != '-' && character != '’'
    });
    if !(2..=20).contains(&trimmed.chars().count()) {
        return None;
    }
    if !trimmed.chars().next()?.is_alphabetic() {
        return None;
    }
    if NOT_A_NAME.contains(&trimmed.to_lowercase().as_str()) {
        return None;
    }
    Some(trimmed.to_string())
}

fn introduced(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let plain: Vec<String> = words.iter().map(|word| clean_word(word)).collect();
    for phrase in INTROS {
        for start in 0..plain.len() {
            if start + phrase.len() >= plain.len() {
                break;
            }
            let matches = phrase
                .iter()
                .enumerate()
                .all(|(step, part)| plain[start + step] == *part);
            if !matches {
                continue;
            }
            let mut at = start + phrase.len();
            if at < plain.len() && matches!(plain[at].as_str(), "o" | "a" | "the") {
                at += 1;
            }
            if let Some(name) = words.get(at).and_then(|word| tidy_name(word)) {
                return Some(name);
            }
        }
    }
    None
}

fn addressed(text: &str) -> Option<String> {
    let clean = text.trim();
    if let Some((first, rest)) = clean.split_once(',') {
        let words: Vec<&str> = first.split_whitespace().collect();
        if !rest.trim().is_empty() && (1..=2).contains(&words.len()) {
            if let Some(name) = tidy_name(words[words.len() - 1]) {
                return Some(name);
            }
        }
    }
    let stopped = clean.trim_end_matches(['?', '.', '!']).trim_end();
    if let Some((before, last)) = stopped.rsplit_once(',') {
        if !before.trim().is_empty() {
            if let Some(name) = tidy_name(last) {
                return Some(name);
            }
        }
    }
    None
}

fn near(first: u64, second: u64) -> bool {
    (first == 0 && second == 0) || second.saturating_sub(first) <= REPLY_WINDOW_MS
}

pub fn infer_names(meeting: &mut Meeting) -> usize {
    let segments = meeting.segments.clone();
    let mut names: Vec<String> = segments
        .iter()
        .filter_map(|segment| segment.name.as_ref().map(|name| name.name.clone()))
        .collect();
    let mut found: Vec<(String, String, String)> = Vec::new();
    for (index, segment) in segments.iter().enumerate() {
        if segment.name.is_some() {
            continue;
        }
        if found.iter().any(|(owner, _, _)| owner == &segment.speaker) {
            continue;
        }
        let evidence = segment.text.trim().to_string();
        if let Some(name) = introduced(&segment.text) {
            if !names.contains(&name) {
                names.push(name.clone());
                found.push((segment.speaker.clone(), name, evidence));
            }
            continue;
        }
        let Some(called) = addressed(&segment.text) else {
            continue;
        };
        if names.contains(&called) {
            continue;
        }
        let answer = segments[index + 1..].iter().find(|other| {
            other.speaker != segment.speaker
                && other.name.is_none()
                && near(segment.at_ms, other.at_ms)
        });
        let Some(answer) = answer else {
            continue;
        };
        if found.iter().any(|(owner, _, _)| owner == &answer.speaker) {
            continue;
        }
        names.push(called.clone());
        found.push((answer.speaker.clone(), called, evidence));
    }
    let mut touched = 0;
    for (speaker, name, evidence) in found {
        touched += name_speaker(meeting, &speaker, Some(&name), &evidence).unwrap_or(0);
    }
    touched
}
