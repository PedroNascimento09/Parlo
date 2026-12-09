// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub const DRAFT: &str = "draft";
pub const RENDERING: &str = "rendering";
pub const DONE: &str = "done";
pub const FAILED: &str = "failed";
pub const PENDING: &str = "pending";

#[cfg(test)]
pub(crate) const VOICES: [&str; 3] = [
    "pt_PT-tugão-medium",
    "pt_BR-faber-medium",
    "en_US-lessac-medium",
];
pub(crate) const MAX_CHARACTERS: usize = 32;
pub(crate) const MAX_CHAPTERS: usize = 200;
pub(crate) const MAX_TAKES: usize = 4;

pub(crate) const MAX_LINES: usize = 2_500;
pub(crate) const MAX_TEXT: usize = 1_000;
pub(crate) const MAX_AUTHOR: usize = 80;
pub(crate) const MAX_SERIES: usize = 80;
pub(crate) const MAX_COMMENT: usize = 500;
pub(crate) const MAX_RULES: usize = 200;
pub(crate) const MAX_RULE_WRITTEN: usize = 40;
pub(crate) const MAX_RULE_SPOKEN: usize = 80;

static NEXT: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Character {
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default = "default_voice_engine")]
    pub engine: String,
    pub voice: String,
}

pub(crate) fn default_voice_engine() -> String {
    crate::voice::default_engine()
        .map(|engine| engine.id.to_string())
        .unwrap_or_default()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Take {
    pub file: String,
    #[serde(default)]
    pub seconds: f64,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub end: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoryLine {
    #[serde(default)]
    pub id: String,
    pub speaker: String,
    /// A voice of the speaker's engine that reads this line instead of the
    /// character's own, so a cast can be set line by line.
    #[serde(default)]
    pub voice: Option<String>,
    pub text: String,
    #[serde(default = "one")]
    pub pace: f64,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub out: Option<String>,
    #[serde(default)]
    pub seconds: f64,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub end: f64,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub takes: Vec<Take>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub written: String,
    pub spoken: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chapter {
    #[serde(default)]
    pub id: String,
    pub title: String,
    pub lines: Vec<StoryLine>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Story {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub year: Option<u16>,
    #[serde(default)]
    pub series: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    pub language: String,
    pub state: String,
    #[serde(default)]
    pub batch: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub rendered: usize,
    #[serde(default)]
    pub cached: usize,
    #[serde(default)]
    pub failed: usize,
    pub created_at: u64,
    pub updated_at: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Rule>,
    pub characters: Vec<Character>,
    pub chapters: Vec<Chapter>,
}

#[derive(Deserialize)]
pub struct Draft {
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub year: Option<u16>,
    #[serde(default)]
    pub series: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    pub language: String,
    #[serde(default)]
    pub rules: Vec<Rule>,
    pub characters: Vec<Character>,
    pub chapters: Vec<Chapter>,
}

pub struct StoryRender {
    pub seconds: f64,
    pub lines: usize,
}

pub(crate) fn one() -> f64 {
    1.0
}

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub(crate) fn new_id() -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default();
    format!("s{stamp}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

pub(crate) fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
}

pub(crate) fn clean(value: &str, field: &str, max: usize) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() {
        return Err(format!("{field} cannot be empty"));
    }
    if value.chars().count() > max {
        return Err(format!("{field} is too long"));
    }
    Ok(value.to_string())
}

pub(crate) fn optional(
    value: Option<String>,
    field: &str,
    max: usize,
) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > max {
        return Err(format!("{field} is too long"));
    }
    Ok(Some(value.to_string()))
}
