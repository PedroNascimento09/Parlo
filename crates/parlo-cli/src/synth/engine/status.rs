use super::*;

pub struct Status {
    pub protocol: u8,
    pub declared: usize,
    pub installed: usize,
    pub running: bool,
    pub detail: Option<String>,
}

pub fn status_of(engine: &SynthSpec) -> Status {
    let script = script_for(engine);
    let models = crate::models::status();
    let installed = engine
        .voices
        .iter()
        .filter(|id| {
            models
                .iter()
                .any(|model| model.id == **id && model.installed)
        })
        .count();
    let slots = engines().lock().ok();
    let live = slots.as_ref().and_then(|slots| {
        slots
            .get(engine.id)
            .and_then(|slot| slot.synth.as_ref())
            .map(|synth| (synth.hello().detail.clone(), synth.hello().voices.len()))
    });
    let running = live.is_some();
    let mut detail = live.as_ref().and_then(|(detail, _)| detail.clone());
    if detail.is_none() && live.as_ref().map(|(_, voices)| *voices) == Some(0) {
        detail = Some(format!("the running {} engine has no voices", engine.id));
    }
    if detail.is_none() {
        detail = if !script.is_file() {
            Some(missing_adapter(engine, &script))
        } else if installed == 0 {
            Some(format!("no voice model is installed for {}", engine.name))
        } else {
            None
        };
    }
    Status {
        protocol: PROTOCOL,
        declared: engine.voices.len(),
        installed,
        running,
        detail,
    }
}
