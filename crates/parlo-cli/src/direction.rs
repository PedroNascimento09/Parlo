// SPDX-License-Identifier: AGPL-3.0-only

use serde::Deserialize;

pub const TONES: &[&str] = &["neutral", "warm", "bright", "serious", "playful"];
pub const PACINGS: &[&str] = &["slow", "steady", "brisk"];
pub const EMOTIONS: &[&str] = &["soft", "steady", "strong"];
pub const CHARACTERS: &[&str] = &[
    "narrator",
    "announcer",
    "storyteller",
    "teacher",
    "friend",
    "presenter",
    "guide",
    "interviewer",
];
pub const CONTEXTS: &[&str] = &[
    "audiobook",
    "announcement",
    "tutorial",
    "conversation",
    "phone",
    "podcast",
    "meditation",
    "theatre",
];

/// How a voice reads, in words a person recognises. Every voice in this build
/// takes one, because the five answers are carried out by the client on the
/// audio every engine makes, not by a model that was trained for them.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Direction {
    #[serde(default)]
    pub tone: Option<String>,
    #[serde(default)]
    pub pacing: Option<String>,
    #[serde(default)]
    pub emotion: Option<String>,
    #[serde(default)]
    pub character: Option<String>,
    #[serde(default)]
    pub context: Option<String>,
}

/// What the words turn into: a pace for the engine, a level of expression for
/// it or for the levelling, a length for the pauses, and a colour for the
/// audio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    pub speed: f32,
    pub emotion: Option<f32>,
    pub pause: f32,
    pub brightness: f32,
}

impl Direction {
    pub fn plan(&self) -> Result<Plan, String> {
        let tone = pick("tone", self.tone.as_deref(), TONES)?;
        let pacing = pick("pacing", self.pacing.as_deref(), PACINGS)?;
        let emotion = pick("emotion", self.emotion.as_deref(), EMOTIONS)?;
        let character = pick("character", self.character.as_deref(), CHARACTERS)?;
        let context = pick("context", self.context.as_deref(), CONTEXTS)?;
        let mut speed: f32 = 1.0;
        let mut pause: f32 = 1.0;
        let mut brightness: f32 = 0.0;
        let mut level: Option<f32> = None;
        match pacing.as_deref() {
            Some("slow") => {
                speed *= 0.9;
                pause *= 1.25;
            }
            Some("brisk") => {
                speed *= 1.1;
                pause *= 0.8;
            }
            _ => {}
        }
        match tone.as_deref() {
            Some("warm") => {
                brightness -= 0.35;
                level = Some(0.9);
            }
            Some("bright") => {
                brightness += 0.35;
                level = Some(1.1);
            }
            Some("serious") => {
                brightness -= 0.15;
                level = Some(0.7);
            }
            Some("playful") => {
                brightness += 0.2;
                level = Some(1.3);
            }
            _ => {}
        }
        match emotion.as_deref() {
            Some("soft") => level = Some(0.35),
            Some("strong") => level = Some(1.6),
            Some("steady") => level = None,
            _ => {}
        }
        match context.as_deref() {
            Some("audiobook") => {
                speed -= 0.05;
                pause *= 1.15;
                brightness -= 0.05;
            }
            Some("announcement") => {
                pause *= 0.9;
                brightness += 0.1;
            }
            Some("tutorial") => {
                speed -= 0.03;
                pause *= 1.1;
            }
            Some("conversation") => pause *= 0.9,
            Some("phone") => {
                pause *= 0.95;
                brightness -= 0.15;
            }
            Some("podcast") => {
                pause *= 0.95;
                brightness += 0.05;
            }
            Some("meditation") => {
                speed -= 0.08;
                pause *= 1.4;
                brightness -= 0.15;
            }
            Some("theatre") => {
                speed -= 0.04;
                pause *= 1.2;
                brightness += 0.1;
            }
            _ => {}
        }
        match character.as_deref() {
            Some("narrator") => pause *= 1.05,
            Some("announcer") => {
                pause *= 0.85;
                speed += 0.02;
                brightness += 0.1;
            }
            Some("storyteller") => {
                pause *= 1.2;
                speed -= 0.03;
                brightness -= 0.05;
            }
            Some("teacher") => {
                pause *= 1.1;
                speed -= 0.02;
            }
            Some("friend") => {
                pause *= 0.95;
                brightness += 0.05;
            }
            Some("presenter") => {
                pause *= 0.95;
                speed += 0.02;
                brightness += 0.08;
            }
            Some("guide") => {
                pause *= 1.1;
                speed -= 0.02;
            }
            Some("interviewer") => {
                pause *= 1.05;
                brightness += 0.05;
            }
            _ => {}
        }
        Ok(Plan {
            speed: speed.clamp(0.8, 1.25),
            emotion: level.map(|level| level.clamp(0.0, 2.0)),
            pause: pause.clamp(0.7, 1.4),
            brightness: brightness.clamp(-0.5, 0.5),
        })
    }
}

fn pick(axis: &str, value: Option<&str>, allowed: &[&str]) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let name = value.trim().to_ascii_lowercase();
    if name.is_empty() {
        return Err(format!(
            "{axis} needs a word; it is one of {}",
            allowed.join(", ")
        ));
    }
    if !allowed.contains(&name.as_str()) {
        return Err(format!(
            "there is no {axis} called \"{name}\"; it is one of {}",
            allowed.join(", ")
        ));
    }
    Ok(Some(name))
}

/// The plan carried out on the audio every engine made: the pauses between
/// sentences take the length the pacing asks for, and the tone moves the
/// balance between the low and the high part of the voice. The sample rate and
/// the length of the speech itself stay the same.
pub fn shape(pcm: Vec<u8>, rate: u32, plan: Plan) -> (Vec<u8>, u32) {
    let mut pcm = pcm;
    shade(&mut pcm, rate, plan.brightness);
    (pace_pauses(&pcm, rate, plan.pause), rate)
}

pub fn shade(pcm: &mut [u8], rate: u32, amount: f32) {
    if amount.abs() < 0.01 || rate == 0 || pcm.len() < 4 {
        return;
    }
    let shelf = 10f32.powf(amount * 12.0 / 20.0);
    let alpha = 1.0 - (-2.0 * std::f32::consts::PI * 320.0 / rate as f32).exp();
    let mut low = 0.0f32;
    for pair in pcm.chunks_exact_mut(2) {
        let sample = f32::from(i16::from_le_bytes([pair[0], pair[1]]));
        low += alpha * (sample - low);
        let shaped = (low + (sample - low) * shelf).clamp(-32_768.0, 32_767.0) as i16;
        pair.copy_from_slice(&shaped.to_le_bytes());
    }
}

fn pace_pauses(pcm: &[u8], rate: u32, factor: f32) -> Vec<u8> {
    if (factor - 1.0).abs() < 0.01 || rate == 0 || pcm.len() < 4 {
        return pcm.to_vec();
    }
    const QUIET: i16 = 48;
    let minimum = (rate as usize / 20).max(1);
    let samples: Vec<i16> = pcm
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let mut out: Vec<u8> = Vec::with_capacity(pcm.len());
    let mut index = 0;
    while index < samples.len() {
        if samples[index].abs() > QUIET {
            out.extend_from_slice(&samples[index].to_le_bytes());
            index += 1;
            continue;
        }
        let start = index;
        while index < samples.len() && samples[index].abs() <= QUIET {
            index += 1;
        }
        let run = index - start;
        if run < minimum {
            for sample in &samples[start..index] {
                out.extend_from_slice(&sample.to_le_bytes());
            }
        } else {
            out.resize(out.len() + (run as f32 * factor).round() as usize * 2, 0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone_of(rate: usize) -> Vec<u8> {
        let mut pcm = Vec::new();
        for index in 0..rate / 10 {
            let sample = if index % 2 == 0 { 8_000i16 } else { -8_000i16 };
            pcm.extend_from_slice(&sample.to_le_bytes());
        }
        pcm
    }

    #[test]
    fn no_words_changes_nothing() {
        let plan = Direction::default().plan().unwrap();
        assert_eq!(
            plan,
            Plan {
                speed: 1.0,
                emotion: None,
                pause: 1.0,
                brightness: 0.0,
            }
        );
    }

    #[test]
    fn a_slow_storyteller_in_an_audiobook_reads_slower_and_waits_longer() {
        let direction = Direction {
            pacing: Some("slow".into()),
            character: Some("storyteller".into()),
            context: Some("audiobook".into()),
            ..Direction::default()
        };
        let plan = direction.plan().unwrap();
        assert!(plan.speed < 0.85, "{}", plan.speed);
        assert!(plan.pause > 1.3, "{}", plan.pause);
    }

    #[test]
    fn a_playful_tone_lifts_the_level_and_the_highs() {
        let direction = Direction {
            tone: Some("playful".into()),
            ..Direction::default()
        };
        let plan = direction.plan().unwrap();
        assert!(plan.brightness > 0.0);
        assert_eq!(plan.emotion, Some(1.3));
    }

    #[test]
    fn steady_emotion_leaves_the_level_to_the_engine() {
        let direction = Direction {
            tone: Some("warm".into()),
            emotion: Some("steady".into()),
            ..Direction::default()
        };
        assert_eq!(direction.plan().unwrap().emotion, None);
    }

    #[test]
    fn the_words_arrive_as_json() {
        let direction: Direction = serde_json::from_str(
            r#"{"tone":"warm","pacing":"slow","emotion":"soft","character":"storyteller","context":"audiobook"}"#,
        )
        .unwrap();
        let plan = direction.plan().unwrap();
        assert_eq!(plan.emotion, Some(0.35));
        assert!(plan.speed < 1.0);
    }

    #[test]
    fn every_word_the_page_offers_has_a_plan() {
        type Axis<'a> = (fn(&str) -> Direction, &'a [&'a str]);
        let axes: [Axis<'_>; 5] = [
            (
                |word| Direction {
                    tone: Some(word.into()),
                    ..Direction::default()
                },
                TONES,
            ),
            (
                |word| Direction {
                    pacing: Some(word.into()),
                    ..Direction::default()
                },
                PACINGS,
            ),
            (
                |word| Direction {
                    emotion: Some(word.into()),
                    ..Direction::default()
                },
                EMOTIONS,
            ),
            (
                |word| Direction {
                    character: Some(word.into()),
                    ..Direction::default()
                },
                CHARACTERS,
            ),
            (
                |word| Direction {
                    context: Some(word.into()),
                    ..Direction::default()
                },
                CONTEXTS,
            ),
        ];
        for (direction, words) in axes {
            for word in words {
                assert!(direction(word).plan().is_ok(), "{word}");
            }
        }
    }

    #[test]
    fn an_unknown_word_names_the_choices() {
        let direction = Direction {
            tone: Some("cheerful".into()),
            ..Direction::default()
        };
        let error = direction.plan().unwrap_err();
        assert!(error.contains("cheerful"), "{error}");
        assert!(error.contains("warm"), "{error}");
    }

    #[test]
    fn a_longer_pause_keeps_the_speech_and_the_rate() {
        let rate = 8_000u32;
        let mut pcm = tone_of(rate as usize);
        pcm.resize(pcm.len() + rate as usize / 5 * 2, 0);
        pcm.extend_from_slice(&tone_of(rate as usize));
        let plan = Plan {
            speed: 1.0,
            emotion: None,
            pause: 1.25,
            brightness: 0.0,
        };
        let (shaped, shaped_rate) = shape(pcm.clone(), rate, plan);
        assert_eq!(shaped_rate, rate);
        assert_eq!(shaped.len(), pcm.len() + rate as usize / 5 / 4 * 2);
        assert_eq!(&shaped[..40], &pcm[..40]);
    }

    #[test]
    fn brightness_keeps_the_length_and_the_rate() {
        let rate = 8_000u32;
        let mut pcm = tone_of(rate as usize);
        pcm.resize(pcm.len() + rate as usize / 5 * 2, 0);
        let plan = Plan {
            speed: 1.0,
            emotion: None,
            pause: 1.0,
            brightness: 0.4,
        };
        let (shaped, _) = shape(pcm.clone(), rate, plan);
        assert_eq!(shaped.len(), pcm.len());
        assert!(shaped.iter().any(|byte| *byte != 0));
        assert!(shaped != pcm);
    }
}
