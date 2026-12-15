use super::*;

/// The engines that act a named emotion, best first. IndexTTS-2 takes the
/// emotion as a vector beside the reference recording, and reads English and
/// Chinese. Fish S2-Pro reads the emotion as a cue in the text, keeps the voice
/// of the reference it clones, and reads the wider list of languages. Both are
/// non commercial, so each is offered only after its licence is accepted here.
pub const TONE_ENGINES: &[&str] = &["zonos3", "indextts", "fish"];

fn code_of(language: &str) -> &str {
    language.trim().split(['-', '_']).next().unwrap_or("")
}

pub(crate) fn acts_tone(spec: &SynthSpec, language: &str) -> bool {
    let code = code_of(language);
    if code.is_empty() || !TONE_ENGINES.contains(&spec.id) {
        return false;
    }
    if spec.id == "zonos3" {
        return spec
            .voices
            .iter()
            .filter_map(|id| crate::registry::model(id))
            .any(|model| model.languages.contains(&code));
    }
    if spec.id == "indextts" {
        return matches!(code, "en" | "zh");
    }
    spec.voices
        .iter()
        .filter_map(|id| crate::registry::model(id))
        .any(|model| model.languages.contains(&code))
}

/// What a read needs before an engine may act its emotion: the language it
/// reads, the model on disk, the switch on and the licence accepted. A warm
/// start and a read go through the same gate, so nothing loads before its
/// licence is accepted.
pub(crate) fn ready(spec: &SynthSpec, language: &str, installed: bool, accepted: bool) -> bool {
    acts_tone(spec, language) && installed && accepted && crate::registry::enabled(spec)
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
            let installed = spec.voices.iter().any(|id| {
                status
                    .iter()
                    .any(|model| model.id == *id && model.installed)
            });
            ready(spec, language, installed, crate::licence::accepted(spec))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zonos3_acts_every_language_it_lists() {
        let zonos = crate::registry::engine("zonos3").expect("zonos3 is in this build");
        for language in ["en", "en-US", "pt", "pt-BR", "es", "fr", "ja", "ko", "zh"] {
            assert!(acts_tone(zonos, language), "{language}");
        }
        assert!(!acts_tone(zonos, "xx"));
        assert!(zonos.commercial);
    }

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
    fn a_warm_start_and_a_read_share_the_same_gates() {
        let index = crate::registry::engine("indextts").expect("indextts is in this build");
        assert_eq!(
            ready(index, "en", true, true),
            crate::registry::enabled(index),
            "the switch on this machine is the only gate left"
        );
        assert!(!ready(index, "en", true, false), "no licence, no load");
        assert!(!ready(index, "en", false, true), "no weights, no load");
        assert!(!ready(index, "pt", true, true), "the language is not read");
        let fish = crate::registry::engine("fish").expect("fish is in this build");
        assert!(!ready(fish, "pt", false, true), "no weights, no load");
        assert!(!ready(fish, "pt", true, false), "no licence, no load");
        assert_eq!(
            ready(fish, "pt", true, true),
            crate::registry::enabled(fish),
            "the switch on this machine is the only gate left"
        );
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
