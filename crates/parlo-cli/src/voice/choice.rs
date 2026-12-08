use super::*;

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

pub struct Kept {
    pub start: usize,
    pub length: usize,
}
