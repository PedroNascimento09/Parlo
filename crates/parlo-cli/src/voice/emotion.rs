use super::*;

/// The engines that act a named emotion, best first. IndexTTS-2 takes the
/// reference recording and an emotion separately, so a read keeps the voice it
/// came with and only the delivery moves. Its weights are non commercial, so it
/// is offered only after the licence is accepted here.
pub const TONE_ENGINES: &[&str] = &["indextts"];

pub(crate) fn acts_tone(spec: &SynthSpec, language: &str) -> bool {
    if !TONE_ENGINES.contains(&spec.id) || !spec.emotion {
        return false;
    }
    let code = language.trim().split(['-', '_']).next().unwrap_or("");
    if code.is_empty() {
        return false;
    }
    spec.voices
        .iter()
        .filter_map(|id| crate::registry::model(id))
        .any(|model| model.languages.contains(&code))
}

/// The engine that acts an emotion in this language and can run here now: on
/// disk, switched on and licensed. `None` means the read keeps the delivery it
/// always had, and nothing is promised that the model cannot do.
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
    fn only_the_engine_that_separates_emotion_from_the_voice_acts_a_tone() {
        let ind = crate::registry::engine("indextts").expect("indextts is in this build");
        assert!(acts_tone(ind, "en"));
        assert!(acts_tone(ind, "zh-CN"));
        assert!(!acts_tone(ind, "pt"));
        assert!(!acts_tone(ind, ""));
        for id in ["kokoro", "piper", "chatterbox", "omnivoice", "cosyvoice"] {
            let spec = crate::registry::engine(id).expect(id);
            assert!(!acts_tone(spec, "en"), "{id}");
        }
    }
}
