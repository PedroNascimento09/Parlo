// SPDX-License-Identifier: AGPL-3.0-only

use serde::{Deserialize, Serialize};

pub const AXES: &str = "age, gender, pace, timbre, pitch and whisper";

/// The most an engine that designs a voice accepts as a description.
pub const MAX_INSTRUCTION: usize = 600;

const AGES: &[&str] = &["young", "adult", "older"];
const GENDERS: &[&str] = &["low", "middle", "high"];
const PACES: &[&str] = &["slow", "steady", "brisk"];
const TIMBRES: &[&str] = &["warm", "clear", "bright"];
const PITCHES: &[&str] = &["very low", "low", "middle", "high", "very high"];
const WHISPERS: &[&str] = &["no", "soft", "yes"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Words {
    pub age: String,
    pub gender: String,
    pub pace: String,
    pub timbre: String,
    #[serde(default)]
    pub accent: String,
    #[serde(default)]
    pub pitch: String,
    #[serde(default)]
    pub whisper: String,
}

impl Default for Words {
    fn default() -> Self {
        Words {
            age: "adult".to_string(),
            gender: "middle".to_string(),
            pace: "steady".to_string(),
            timbre: "clear".to_string(),
            accent: String::new(),
            pitch: String::new(),
            whisper: String::new(),
        }
    }
}

impl Words {
    pub fn set(&mut self, axis: &str, value: &str) -> Result<(), String> {
        let value = value.trim().to_ascii_lowercase();
        if axis == "accent" {
            if value.is_empty() {
                return Err("accent cannot be empty".to_string());
            }
            self.accent = value;
            return Ok(());
        }
        let (slot, allowed) = match axis {
            "age" => (&mut self.age, AGES),
            "gender" => (&mut self.gender, GENDERS),
            "pace" => (&mut self.pace, PACES),
            "timbre" => (&mut self.timbre, TIMBRES),
            "pitch" => (&mut self.pitch, PITCHES),
            "whisper" => (&mut self.whisper, WHISPERS),
            _ => {
                return Err(format!(
                    "there is no {axis} to choose; the words are {AXES}, and accent"
                ))
            }
        };
        if !allowed.contains(&value.as_str()) {
            return Err(format!(
                "{axis} is one of {}, not \"{value}\"",
                allowed.join(", ")
            ));
        }
        *slot = value;
        Ok(())
    }

    pub fn speed(&self) -> f32 {
        match self.pace.as_str() {
            "slow" => 0.85,
            "brisk" => 1.15,
            _ => 1.0,
        }
    }

    fn pitch(&self) -> &'static str {
        match self.gender.as_str() {
            "low" => "low-pitched",
            "high" => "high-pitched",
            _ => "mid-pitched",
        }
    }

    fn tempo(&self) -> &'static str {
        match self.pace.as_str() {
            "slow" => "slowly",
            "brisk" => "fairly quickly",
            _ => "at a steady pace",
        }
    }

    /// The same words as one sentence, in the form a design engine reads: an
    /// engine that builds a voice from words takes this, and one that cannot
    /// falls back to the catalogue voice beside it.
    pub fn instruction(&self, language: &str) -> String {
        let article = match self.age.as_str() {
            "adult" | "older" => "An",
            _ => "A",
        };
        let mut sentence = format!(
            "{article} {}, {}, {} voice, speaking {} {}",
            self.age,
            self.timbre,
            self.pitch(),
            language_name(language),
            self.tempo()
        );
        if !self.accent.is_empty() {
            sentence.push_str(&format!(", with a {} accent", self.accent));
        }
        if !self.pitch.is_empty() {
            sentence.push_str(&format!(", with a {} pitch", self.pitch));
        }
        match self.whisper.as_str() {
            "yes" => sentence.push_str(", whispering"),
            "soft" => sentence.push_str(", in a soft whisper"),
            _ => {}
        }
        sentence.push('.');
        sentence
    }
}

/// The name a design engine reads, because a model trained on English words
/// does better with `European Portuguese` than with `pt-pt`.
fn language_name(language: &str) -> &str {
    match language.to_ascii_lowercase().as_str() {
        "pt" | "pt-pt" => "European Portuguese",
        "pt-br" => "Brazilian Portuguese",
        "en" | "en-us" | "en-gb" => "English",
        "es" | "es-es" => "Spanish",
        "fr" | "fr-fr" => "French",
        "de" | "de-de" => "German",
        "it" | "it-it" => "Italian",
        "nl" => "Dutch",
        "pl" => "Polish",
        "ru" => "Russian",
        "tr" => "Turkish",
        "ar" => "Arabic",
        "hi" => "Hindi",
        "ja" => "Japanese",
        "ko" => "Korean",
        "zh" => "Chinese",
        other => Box::leak(other.to_string().into_boxed_str()),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub language: String,
    pub engine: String,
    pub voice: String,
    pub speed: f32,
    /// The same words as one sentence a design engine reads. Empty in a file
    /// written before the engines existed, and filled in when it is read.
    #[serde(default)]
    pub instruction: String,
    pub words: Words,
}

mod catalogue;
mod command;
mod gallery;
mod listing;
mod record;
mod render;
mod store;

#[cfg(test)]
mod tests;

pub(crate) use catalogue::*;
pub(crate) use command::*;
pub(crate) use gallery::*;
pub(crate) use listing::*;
pub(crate) use record::*;
pub(crate) use render::*;
pub(crate) use store::*;
