use super::*;

/// The cloning engine that would read a language, and which part of a
/// reference it learns from. The engine is named even while it is switched off
/// or its weights are not installed yet, because the window is decided before
/// the first install and should not move afterwards.
pub fn window_for(language: &str) -> (&'static str, registry::RefWindow) {
    let code = language.trim().split('-').next().unwrap_or("");
    let mut engines: Vec<&SynthSpec> = registry::SYNTHESIS
        .iter()
        .filter(|engine| engine.cloning())
        .collect();
    engines.sort_by_key(|engine| clone_quality(engine));
    for engine in engines {
        for id in engine.voices {
            let Some(spec) = registry::model(id) else {
                continue;
            };
            if spec.capabilities.contains(&"clone") && spec.languages.contains(&code) {
                return (engine.id, engine.window);
            }
        }
    }
    ("", registry::RefWindow::Best)
}

/// What of a longer recording an engine is handed: where the kept stretch starts
/// and how many samples it holds. Nothing is cut when the recording already fits.
pub fn keep(samples: &[f32], rate: u32, window: registry::RefWindow) -> Kept {
    let wanted = (window.seconds() * f64::from(rate)) as usize;
    if rate == 0 || samples.len() <= wanted {
        return Kept {
            start: 0,
            length: samples.len(),
        };
    }
    let start = match window {
        registry::RefWindow::Best => crate::sample::best_window(samples, rate, window.seconds()),
        registry::RefWindow::Head => 0,
    };
    Kept {
        start,
        length: wanted.min(samples.len() - start),
    }
}
