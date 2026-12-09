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

pub const DIALECTS: &[(&str, &str)] = &[
    ("Henan", "河南话"),
    ("Shaanxi", "陕西话"),
    ("Sichuan", "四川话"),
    ("Guizhou", "贵州话"),
    ("Yunnan", "云南话"),
    ("Guilin", "桂林话"),
    ("Jinan", "济南话"),
    ("Shijiazhuang", "石家庄话"),
    ("Gansu", "甘肃话"),
    ("Ningxia", "宁夏话"),
    ("Qingdao", "青岛话"),
    ("Northeastern", "东北话"),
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
    accent.strip_suffix(" accent").unwrap_or("")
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

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Designed {
    pub id: String,
    pub name: String,
    pub tags: String,
    pub language: &'static str,
    pub gender: String,
    pub age: String,
    pub pitch: String,
    pub accent: String,
    pub dialect: String,
    pub whisper: bool,
}

struct Parts<'a> {
    gender: &'a str,
    age: &'a str,
    pitch: &'a str,
    accent: Option<&'a str>,
    dialect: Option<(&'a str, &'a str)>,
    whisper: bool,
}

fn build(parts: Parts<'_>) -> Designed {
    let Parts {
        gender,
        age,
        pitch,
        accent,
        dialect,
        whisper,
    } = parts;
    let mut tags = vec![gender.to_string(), age.to_string(), pitch.to_string()];
    if whisper {
        tags.push("whisper".to_string());
    }
    let mut id = format!(
        "design-{}-{}-{}",
        gender,
        slug(age),
        slug(pitch_name(pitch))
    );
    if whisper {
        id.push_str("-whisper");
    }
    let place = match dialect {
        Some((name, tag)) => {
            tags.push(tag.to_string());
            id.push('-');
            id.push_str(&name.to_lowercase());
            name.to_string()
        }
        None => {
            if let Some(accent) = accent {
                tags.push(accent.to_string());
            }
            let name = accent_name(accent.unwrap_or(""));
            if !name.is_empty() {
                id.push('-');
                id.push_str(&name.to_lowercase());
            }
            name.to_string()
        }
    };
    let mut name = if place.is_empty() {
        format!("Neutral {}, {}, {}", person(gender), age, pitch_name(pitch))
    } else {
        format!(
            "{} {}, {}, {}",
            label(&place),
            person(gender),
            age,
            pitch_name(pitch)
        )
    };
    if whisper {
        name.push_str(", whisper");
    }
    Designed {
        id: id.to_lowercase(),
        name,
        tags: tags.join(", "),
        language: if dialect.is_some() { "zh" } else { "en" },
        gender: gender.to_string(),
        age: age.to_string(),
        pitch: pitch.to_string(),
        accent: accent.map(label).unwrap_or_default(),
        dialect: dialect
            .map(|(name, _)| name.to_string())
            .unwrap_or_default(),
        whisper,
    }
}

/// What reading a voice id means: words the engine builds a voice from, a voice
/// from the catalogue that is no longer offered, or a voice offered today.
pub enum Spoken {
    Designed(String),
    Retired,
    Voice,
}

/// A listed voice is designed when the engine can build it. A designed voice
/// with no engine behind it is retired, and the caller reads with a fallback.
pub fn spoken(voice: &str, engine_ready: bool) -> Spoken {
    match (by_id(voice), engine_ready) {
        (Some(listed), true) => Spoken::Designed(listed.tags.clone()),
        (Some(_), false) => Spoken::Retired,
        (None, _) => Spoken::Voice,
    }
}

/// Every voice the design engine can build: the English accents and the Chinese
/// dialects, less the pairs no person has.
pub fn all() -> &'static [Designed] {
    static LISTED: std::sync::OnceLock<Vec<Designed>> = std::sync::OnceLock::new();
    LISTED.get_or_init(gallery)
}

pub fn by_id(voice: &str) -> Option<&'static Designed> {
    all().iter().find(|listed| listed.id == voice)
}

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
                    out.push(build(Parts {
                        gender,
                        age,
                        pitch,
                        accent: *accent,
                        dialect: None,
                        whisper: false,
                    }));
                    if whispers(age, pitch) {
                        out.push(build(Parts {
                            gender,
                            age,
                            pitch,
                            accent: *accent,
                            dialect: None,
                            whisper: true,
                        }));
                    }
                }
                for dialect in DIALECTS {
                    out.push(build(Parts {
                        gender,
                        age,
                        pitch,
                        accent: None,
                        dialect: Some(*dialect),
                        whisper: false,
                    }));
                }
            }
        }
    }
    out
}
