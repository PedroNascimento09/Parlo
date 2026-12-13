use super::*;

/// The engines that act a named emotion, best first. IndexTTS-2 takes the
/// emotion as a vector beside the reference recording, and reads English and
/// Chinese. Fish S2-Pro reads the emotion as a cue in the text, keeps the voice
/// of the reference it clones, and reads the wider list of languages. Both are
/// non commercial, so each is offered only after its licence is accepted here.
pub const TONE_ENGINES: &[&str] = &["indextts", "fish"];

fn code_of(language: &str) -> &str {
    language.trim().split(['-', '_']).next().unwrap_or("")
}

pub(crate) fn acts_tone(spec: &SynthSpec, language: &str) -> bool {
    let code = code_of(language);
    if code.is_empty() || !TONE_ENGINES.contains(&spec.id) {
        return false;
    }
    if spec.id == "indextts" {
        return matches!(code, "en" | "zh");
    }
    spec.voices
        .iter()
        .filter_map(|id| crate::registry::model(id))
        .any(|model| model.languages.contains(&code))
}

/// The engine that acts an emotion in this language and can run here now: on
/// disk, switched on and licensed. `None` means the read keeps the delivery it
/// always had, and the app says that no engine acts an emotion in the language.
pub fn tone_engine(language: &str) -> Option<&'static SynthSpec> {
    let status = crate::models::status();
    TONE_ENGINES
        .iter()
        .filter_map(|id| crate::registry::engine(id))
        .find(|spec| {
            acts_tone(spec, language)
                && crate::registry::enabled(spec)
                && crate::licence::accepted(spec)
                && spec.voices.iter().any(|id| {
                    status
                        .iter()
                        .any(|model| model.id == *id && model.installed)
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engine_that_reads_the_emotion_as_a_vector_covers_english_and_chinese() {
        let index = crate::registry::engine("indextts").expect("indextts is in this build");
        assert!(acts_tone(index, "en"));
        assert!(acts_tone(index, "en-US"));
        assert!(acts_tone(index, "zh-CN"));
        assert!(!acts_tone(index, "pt"));
        assert!(!acts_tone(index, ""));
    }

    #[test]
    fn the_engine_that_reads_the_emotion_as_a_cue_covers_the_wider_list() {
        let fish = crate::registry::engine("fish").expect("fish is in this build");
        for language in [
            "pt", "pt-BR", "es", "fr", "de", "it", "ja", "ko", "ru", "nl",
        ] {
            assert!(acts_tone(fish, language), "{language}");
        }
        assert!(!acts_tone(fish, "xx"));
    }

    #[test]
    fn no_other_engine_claims_a_tone() {
        for id in ["kokoro", "piper", "chatterbox", "omnivoice", "cosyvoice"] {
            let spec = crate::registry::engine(id).expect(id);
            assert!(!acts_tone(spec, "en"), "{id}");
            assert!(!acts_tone(spec, "pt"), "{id}");
        }
    }
}
