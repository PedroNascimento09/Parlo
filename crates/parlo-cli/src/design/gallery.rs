// SPDX-License-Identifier: AGPL-3.0-only

pub const GENDERS: &[&str] = &["male", "female"];
pub const AGES: &[&str] = &["child", "teenager", "young adult", "middle-aged", "elderly"];
pub const PITCHES: &[&str] = &[
    "very low pitch",
    "low pitch",
    "moderate pitch",
    "high pitch",
    "very high pitch",
];
pub const ACCENTS: &[&str] = &[
    "american accent",
    "australian accent",
    "british accent",
    "canadian accent",
    "chinese accent",
    "indian accent",
    "japanese accent",
    "korean accent",
    "portuguese accent",
    "russian accent",
];

const IMPOSSIBLE: &[(&str, &[&str])] = &[
    ("child", &["very low pitch", "low pitch"]),
    ("teenager", &["very low pitch"]),
    ("elderly", &["very high pitch"]),
];

const WHISPER_AGES: &[&str] = &["young adult", "middle-aged", "elderly"];
const WHISPER_PITCHES: &[&str] = &["low pitch", "moderate pitch"];

fn plausible(age: &str, pitch: &str) -> bool {
    match IMPOSSIBLE.iter().find(|(name, _)| *name == age) {
        Some((_, pitches)) => !pitches.contains(&pitch),
        None => true,
    }
}

fn whispers(age: &str, pitch: &str) -> bool {
    WHISPER_AGES.contains(&age) && WHISPER_PITCHES.contains(&pitch)
}

fn slug(text: &str) -> String {
    text.chars()
        .map(|letter| if letter == ' ' { '-' } else { letter })
        .collect()
}

fn label(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
        None => String::new(),
    }
}

fn accent_name(accent: &str) -> &str {
    accent.strip_suffix(" accent").unwrap_or("Neutral")
}

fn person(gender: &str) -> &'static str {
    if gender == "male" {
        "man"
    } else {
        "woman"
    }
}

fn pitch_name(pitch: &str) -> &str {
    pitch.strip_suffix(" pitch").unwrap_or(pitch)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Designed {
    pub id: String,
    pub name: String,
    pub tags: String,
    pub gender: String,
    pub age: String,
    pub pitch: String,
    pub accent: String,
    pub whisper: bool,
}

fn build(gender: &str, age: &str, pitch: &str, accent: Option<&str>, whisper: bool) -> Designed {
    let mut tags = vec![gender.to_string(), age.to_string(), pitch.to_string()];
    if whisper {
        tags.push("whisper".to_string());
    }
    if let Some(accent) = accent {
        tags.push(accent.to_string());
    }
    let mut id = format!(
        "design-{}-{}-{}",
        gender,
        slug(age),
        slug(pitch_name(pitch))
    );
    let mut name = format!(
        "{} {}, {}, {}",
        label(accent_name(accent.unwrap_or(""))),
        person(gender),
        age,
        pitch_name(pitch)
    );
    if whisper {
        id.push_str("-whisper");
        name.push_str(", whisper");
    }
    if let Some(accent) = accent {
        id.push('-');
        id.push_str(accent_name(accent));
    }
    Designed {
        id: id.to_lowercase(),
        name,
        tags: tags.join(", "),
        gender: gender.to_string(),
        age: age.to_string(),
        pitch: pitch.to_string(),
        accent: accent.map(label).unwrap_or_default(),
        whisper,
    }
}

/// Every voice the design engine can build for English: two genders, five ages,
/// five pitches and ten accents, less the pairs no person has.
pub fn gallery() -> Vec<Designed> {
    let accents: Vec<Option<&str>> = std::iter::once(None)
        .chain(ACCENTS.iter().copied().map(Some))
        .collect();
    let mut out = Vec::new();
    for gender in GENDERS {
        for age in AGES {
            for pitch in PITCHES {
                if !plausible(age, pitch) {
                    continue;
                }
                for accent in &accents {
                    out.push(build(gender, age, pitch, *accent, false));
                    if whispers(age, pitch) {
                        out.push(build(gender, age, pitch, *accent, true));
                    }
                }
            }
        }
    }
    out
}
