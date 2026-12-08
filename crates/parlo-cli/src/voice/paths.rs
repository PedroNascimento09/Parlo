use super::*;

pub fn stem(spec: &ModelSpec) -> &'static str {
    match spec.source {
        Source::Voice(file) => file.trim_end_matches(".onnx"),
        Source::Preset(_, speaker) => speaker,
        _ => spec.id,
    }
}

pub fn path(choice: &Choice<'_>) -> PathBuf {
    crate::models::models_root().join(choice.file)
}

/// The engine that offers a voice under its id, the stem of its file or the name
/// it is shown with, so a speaker reaches its engine without the caller naming
/// one.
pub fn engine_for(voice: &str) -> Option<&'static SynthSpec> {
    registry::SYNTHESIS
        .iter()
        .find(|engine| matching(engine, voice.trim()).is_some())
}

pub fn model_path(spec: &ModelSpec) -> PathBuf {
    crate::models::models_root().join(match spec.source {
        Source::Voice(file) | Source::Preset(file, _) => file,
        _ => spec.id,
    })
}

pub(crate) fn matching(engine: &SynthSpec, voice: &str) -> Option<&'static ModelSpec> {
    engine
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .find(|spec| spec.id == voice || stem(spec) == voice || spec.name == voice)
}

pub(crate) fn list(engines: &[SynthSpec]) -> String {
    engines
        .iter()
        .map(|engine| engine.id)
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn offered(engine: &SynthSpec) -> String {
    engine
        .voices
        .iter()
        .filter_map(|id| registry::model(id))
        .map(stem)
        .collect::<Vec<_>>()
        .join(", ")
}
