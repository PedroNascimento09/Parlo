use std::path::PathBuf;

use crate::registry::{self, ModelSpec, Source, SynthSpec};

pub struct Choice<'a> {
    pub engine: &'a SynthSpec,
    pub model: &'static ModelSpec,
    pub file: &'static str,
}

impl std::fmt::Debug for Choice<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Choice")
            .field("engine", &self.engine.id)
            .field("model", &self.model.id)
            .field("file", &self.file)
            .finish()
    }
}

pub fn default_engine() -> Option<&'static SynthSpec> {
    registry::SYNTHESIS.iter().find(|engine| engine.default)
}

pub fn resolve(engine: &str, voice: &str) -> Result<Choice<'static>, String> {
    switched_on(engine)?;
    resolve_in(registry::SYNTHESIS, engine, voice)
}

fn switched_on(engine: &str) -> Result<(), String> {
    let Some(flag) = registry::flag_for(engine) else {
        return Ok(());
    };
    let Some(spec) = registry::engine(engine) else {
        return Ok(());
    };
    if registry::enabled(spec) {
        Ok(())
    } else {
        Err(format!(
            "the {engine} speech engine stays off until {flag}=1 is set"
        ))
    }
}

pub fn resolve_in<'a>(
    engines: &'a [SynthSpec],
    engine: &str,
    voice: &str,
) -> Result<Choice<'a>, String> {
    let Some(chosen) = engines.iter().find(|spec| spec.id == engine) else {
        return Err(format!(
            "there is no {engine} speech engine in this build; it offers {}",
            list(engines)
        ));
    };
    let offered = offered(chosen);
    let Some(model) = matching(chosen, voice) else {
        let elsewhere = engines
            .iter()
            .filter(|spec| spec.id != chosen.id)
            .find(|spec| matching(spec, voice).is_some());
        return Err(match elsewhere {
            Some(other) => format!(
                "{voice} is a {} voice, not a {engine} one; {engine} offers {offered}",
                other.id
            ),
            None => format!(
                "the {engine} speech engine has no voice named {voice}; it offers {offered}"
            ),
        });
    };
    let Source::Voice(file) = model.source else {
        return Err(format!("{} is not a voice model", model.id));
    };
    Ok(Choice {
        engine: chosen,
        model,
        file,
    })
}

pub fn for_language(engine: &str, language: &str) -> Result<Choice<'static>, String> {
    switched_on(engine)?;
    for_language_in(registry::SYNTHESIS, engine, language)
}

pub fn for_language_in<'a>(
    engines: &'a [SynthSpec],
    engine: &str,
    language: &str,
) -> Result<Choice<'a>, String> {
    let Some(chosen) = engines.iter().find(|spec| spec.id == engine) else {
        return Err(format!(
            "there is no {engine} speech engine in this build; it offers {}",
            list(engines)
        ));
    };
    let Some(model) = chosen
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .find(|spec| spec.languages.contains(&language))
    else {
        return Err(format!(
            "the {engine} speech engine has no voice that reads {language}; it reads {}",
            chosen.languages().join(", ")
        ));
    };
    let Source::Voice(file) = model.source else {
        return Err(format!("{} is not a voice model", model.id));
    };
    Ok(Choice {
        engine: chosen,
        model,
        file,
    })
}

pub fn stem(spec: &ModelSpec) -> &'static str {
    match spec.source {
        Source::Voice(file) => file.trim_end_matches(".onnx"),
        _ => spec.id,
    }
}

pub fn path(choice: &Choice<'_>) -> PathBuf {
    crate::models::models_root().join(choice.file)
}

pub fn model_path(spec: &ModelSpec) -> PathBuf {
    crate::models::models_root().join(match spec.source {
        Source::Voice(file) => file,
        _ => spec.id,
    })
}

fn matching(engine: &SynthSpec, voice: &str) -> Option<&'static ModelSpec> {
    engine
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .find(|spec| spec.id == voice || stem(spec) == voice || spec.name == voice)
}

fn list(engines: &[SynthSpec]) -> String {
    engines
        .iter()
        .map(|engine| engine.id)
        .collect::<Vec<_>>()
        .join(", ")
}

fn offered(engine: &SynthSpec) -> String {
    engine
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .map(stem)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAKE: &[SynthSpec] = &[
        SynthSpec {
            id: "one",
            name: "One",
            licence: "MIT",
            commercial: true,
            devices: &["cpu"],
            sidecar: "engines/tts-piper",
            protocol: 1,
            voices: &["voice-pt"],
            default: true,
        },
        SynthSpec {
            id: "two",
            name: "Two",
            licence: "MIT",
            commercial: true,
            devices: &["cpu"],
            sidecar: "engines/tts-piper",
            protocol: 1,
            voices: &["voice-br"],
            default: false,
        },
    ];

    #[test]
    fn the_same_language_in_two_engines_picks_two_files() {
        let one = for_language_in(FAKE, "one", "pt").expect("the first engine reads Portuguese");
        let two = for_language_in(FAKE, "two", "pt").expect("the second engine reads Portuguese");
        assert_eq!(one.file, "pt_PT-tugão-medium.onnx");
        assert_eq!(two.file, "pt_BR-faber-medium.onnx");
        assert_ne!(one.file, two.file);
        assert_eq!(two.engine.id, "two");
    }

    #[test]
    fn a_voice_from_another_engine_names_both_engines() {
        let refused = resolve_in(FAKE, "two", "voice-pt").unwrap_err();
        assert!(refused.contains("voice-pt"), "{refused}");
        assert!(
            refused.contains("one") && refused.contains("two"),
            "{refused}"
        );
    }

    #[test]
    fn an_unknown_engine_names_the_ones_in_the_build() {
        let refused = resolve_in(FAKE, "three", "voice-pt").unwrap_err();
        assert!(refused.contains("three"), "{refused}");
        assert!(refused.contains("one, two"), "{refused}");
    }

    #[test]
    fn an_unknown_voice_names_the_engine_and_what_it_offers() {
        let refused = resolve_in(FAKE, "one", "voice-zz").unwrap_err();
        assert!(refused.contains("one"), "{refused}");
        assert!(refused.contains("voice-zz"), "{refused}");
        assert!(refused.contains("pt_PT-tugão-medium"), "{refused}");
    }

    #[test]
    fn a_installed_voice_is_resolved_through_its_engine() {
        let choice = resolve("piper", "pt_PT-tugão-medium").expect("the Portuguese voice");
        assert_eq!(choice.model.id, "voice-pt");
        assert_eq!(choice.engine.id, "piper");
        assert!(path(&choice).ends_with("pt_PT-tugão-medium.onnx"));
    }

    #[test]
    fn the_brazilian_voice_is_declared_under_the_runtime_it_needs() {
        let choice = resolve("piper", "voice-br").expect("the Brazilian voice");
        assert_eq!(stem(choice.model), "pt_BR-faber-medium");
        assert!(choice.model.licence.contains("MIT"));
    }

    #[test]
    fn a_language_no_voice_reads_names_the_engine() {
        let refused = for_language("piper", "ja").unwrap_err();
        assert!(refused.contains("piper"), "{refused}");
        assert!(refused.contains("ja"), "{refused}");
    }

    #[test]
    fn a_second_engine_refuses_a_language_with_the_ones_it_reads() {
        let refused = for_language("kokoro", "pt").unwrap_err();
        assert!(refused.contains("kokoro"), "{refused}");
        assert!(refused.contains("pt"), "{refused}");
        assert!(refused.contains("it reads en"), "{refused}");
    }

    #[test]
    fn an_engine_behind_a_switch_says_which_one() {
        let refused = resolve("chatterbox", "voice-chatterbox-en").unwrap_err();
        assert!(refused.contains("chatterbox"), "{refused}");
        assert!(refused.contains("PARLO_TTS_EXPRESSIVE"), "{refused}");
    }

    #[test]
    fn the_english_kokoro_voice_is_its_own_engine() {
        let choice = resolve("kokoro", "voice-kokoro-en").expect("the Kokoro English voice");
        assert_eq!(choice.engine.id, "kokoro");
        assert_eq!(choice.file, "kokoro-v1.0.onnx");
        assert_eq!(choice.model.languages, ["en"]);
    }
}
