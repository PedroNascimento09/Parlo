// SPDX-License-Identifier: AGPL-3.0-only
use crate::registry::{ModelSpec, Source};

pub struct VoiceMeta {
    pub accent: Option<&'static str>,
    pub gender: Option<&'static str>,
    pub tone: Option<&'static str>,
    pub variant: Option<String>,
}

pub fn of(voice: &str, spec: &ModelSpec) -> VoiceMeta {
    let speaker = voice.strip_prefix("voice-kokoro-");
    let (accent, gender) = match speaker {
        Some(speaker) => kokoro(speaker),
        None => (None, None),
    };
    VoiceMeta {
        accent,
        gender,
        tone: speaker.and_then(tone),
        variant: match spec.source {
            Source::Voice(file) => region(file),
            _ => None,
        },
    }
}

fn kokoro(speaker: &str) -> (Option<&'static str>, Option<&'static str>) {
    let mut letters = speaker.chars();
    let accent = match letters.next() {
        Some('a') => Some("american"),
        Some('b') => Some("british"),
        _ => None,
    };
    let gender = match letters.next() {
        Some('f') => Some("female"),
        Some('m') => Some("male"),
        _ => None,
    };
    (accent, gender)
}

fn tone(speaker: &str) -> Option<&'static str> {
    Some(match speaker {
        "af-heart" | "af-bella" | "am-liam" | "am-santa" | "bf-alice" | "ef-dora" | "em-santa"
        | "if-sara" | "pf-dora" | "pm-santa" | "zm-yunyang" => "warm",
        "af-alloy" | "bm-lewis" => "bright",
        "af-aoede" => "airy",
        "af-jessica" => "crisp",
        "af-kore" | "af-river" | "bf-isabella" | "hm-psi" | "jf-tebukuro" | "jm-kumo"
        | "zf-xiaoyi" | "zm-yunxi" => "calm",
        "af-nicole" | "hf-beta" | "jf-gongitsune" | "zf-xiaoni" => "soft",
        "af-nova" | "bf-emma" | "hf-alpha" | "jf-alpha" | "zf-xiaoxiao" | "zm-yunxia" => "clear",
        "af-sarah" => "friendly",
        "af-sky" | "bf-lily" | "ff-siwis" | "jf-nezumi" | "zf-xiaobei" => "light",
        "am-adam" | "am-onyx" | "hm-omega" => "deep",
        "am-echo" => "dry",
        "am-eric" | "am-michael" | "bm-daniel" | "em-alex" | "im-nicola" | "pm-alex"
        | "zm-yunjian" => "steady",
        "am-fenrir" => "bold",
        "am-puck" => "playful",
        "bm-fable" => "rich",
        "bm-george" => "formal",
        _ => return None,
    })
}

fn region(file: &str) -> Option<String> {
    let stem = file.rsplit(['/', '\\']).next()?.split('.').next()?;
    let mut parts = stem.split('_');
    let language = parts.next()?;
    let region = parts.next()?.split('-').next()?;
    let letters = |text: &str| text.len() == 2 && text.chars().all(|ch| ch.is_ascii_alphabetic());
    if !letters(language) || !letters(region) {
        return None;
    }
    Some(format!(
        "{}-{}",
        language.to_ascii_lowercase(),
        region.to_ascii_uppercase()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::SYNTHESIS;

    fn voices() -> impl Iterator<Item = (&'static str, &'static ModelSpec)> {
        SYNTHESIS
            .iter()
            .flat_map(|engine| engine.voices.iter())
            .filter_map(|id| crate::registry::model(id).map(|spec| (*id, spec)))
    }

    fn meta(id: &str) -> VoiceMeta {
        let (_, spec) = voices()
            .find(|(candidate, _)| *candidate == id)
            .unwrap_or_else(|| panic!("{id} is in the catalogue"));
        of(id, spec)
    }

    #[test]
    fn a_kokoro_speaker_reads_its_accent_and_gender_from_its_id() {
        let ava = meta("voice-kokoro-af-heart");
        assert_eq!(ava.accent, Some("american"));
        assert_eq!(ava.gender, Some("female"));
        let george = meta("voice-kokoro-bm-george");
        assert_eq!(george.accent, Some("british"));
        assert_eq!(george.gender, Some("male"));
        let aoi = meta("voice-kokoro-jf-alpha");
        assert_eq!(aoi.accent, None);
        assert_eq!(aoi.gender, Some("female"));
        let ming = meta("voice-kokoro-zm-yunxi");
        assert_eq!(ming.accent, None);
        assert_eq!(ming.gender, Some("male"));
    }

    #[test]
    fn every_kokoro_speaker_carries_only_what_its_id_states() {
        let mut seen = 0;
        let mut gendered = 0;
        let mut accented = 0;
        for (id, spec) in voices().filter(|(id, _)| id.starts_with("voice-kokoro-")) {
            let meta = of(id, spec);
            let speaker = id.strip_prefix("voice-kokoro-").unwrap_or_default();
            let mut letters = speaker.chars();
            let first = letters.next();
            let second = letters.next();
            assert_eq!(
                meta.accent,
                match first {
                    Some('a') => Some("american"),
                    Some('b') => Some("british"),
                    _ => None,
                },
                "{id} carries the accent its first letter states"
            );
            assert_eq!(
                meta.gender,
                match second {
                    Some('f') => Some("female"),
                    Some('m') => Some("male"),
                    _ => None,
                },
                "{id} carries the gender its second letter states"
            );
            if meta.gender.is_some() {
                gendered += 1;
            }
            if meta.accent.is_some() {
                accented += 1;
            }
            seen += 1;
        }
        assert!(seen >= 50, "the catalogue carries {seen} Kokoro voices");
        assert!(gendered >= 50, "{gendered} Kokoro voices carry a gender");
        assert!(accented >= 20, "{accented} Kokoro voices carry an accent");
    }

    #[test]
    fn a_composite_kokoro_voice_carries_nothing_it_cannot_prove() {
        for id in ["voice-kokoro-en", "voice-kokoro-cli-en"] {
            let meta = meta(id);
            assert_eq!(meta.accent, None, "{id}");
            assert_eq!(meta.gender, None, "{id}");
        }
    }

    #[test]
    fn a_piper_voice_carries_the_region_of_the_file_it_ships() {
        assert_eq!(meta("voice-br").variant.as_deref(), Some("pt-BR"));
        assert_eq!(meta("voice-pt").variant.as_deref(), Some("pt-PT"));
        assert_eq!(meta("voice-en").variant.as_deref(), Some("en-US"));
    }

    #[test]
    fn a_voice_with_nothing_derivable_carries_nothing() {
        let coqui = meta("voice-coqui-en");
        assert_eq!(coqui.accent, None);
        assert_eq!(coqui.gender, None);
        assert_eq!(coqui.variant, None);
    }
}
