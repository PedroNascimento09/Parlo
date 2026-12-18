// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Settings};

pub(crate) struct Outcome {
    pub answer: Option<Flow>,
    pub changed: bool,
    pub engine_settings_changed: bool,
}

fn empty() -> Outcome {
    Outcome {
        answer: None,
        changed: false,
        engine_settings_changed: false,
    }
}

fn refused(stream: &mut dyn Stream, status: &str, message: &str) -> Result<Outcome, String> {
    respond_json(
        stream,
        status,
        &format!("{{\"error\":\"{}\"}}", json_string(message)),
    )
    .map(|()| Flow::Serve)
    .map(|flow| Outcome {
        answer: Some(flow),
        ..empty()
    })
}

pub(crate) fn apply(
    stream: &mut dyn Stream,
    requested: &Settings,
    config: &mut parlo_core::settings::Config,
) -> Result<Outcome, String> {
    let mut changed = false;
    let mut engine_settings_changed = false;

    if let Some(inference) = requested.inference.as_deref() {
        let wanted = match crate::inference::check(inference) {
            Ok(value) => value,
            Err(error) => return refused(stream, "400 Bad Request", &error),
        };
        if config.inference != wanted {
            config.inference = wanted;
            changed = true;
            engine_settings_changed = true;
        }
    }

    if let Some(vad) = requested.vad.as_deref() {
        let wanted = match crate::vad::check(vad) {
            Ok(value) => value,
            Err(error) => return refused(stream, "400 Bad Request", &error),
        };
        if config.vad != wanted {
            config.vad = wanted;
            changed = true;
            engine_settings_changed = true;
        }
    }

    if let Some(devices) = requested.engine_devices.as_ref() {
        for (engine, device) in devices {
            if !crate::registry::SYNTHESIS
                .iter()
                .any(|spec| spec.id == engine)
            {
                return refused(
                    stream,
                    "400 Bad Request",
                    &format!("{engine} is not a speech engine"),
                );
            }
            let wanted = match parlo_core::settings::check_device(device) {
                Ok(value) => value,
                Err(error) => return refused(stream, "400 Bad Request", &error),
            };
            if wanted == "auto" {
                if config.engine_devices.remove(engine).is_some() {
                    changed = true;
                }
            } else if config.engine_devices.get(engine) != Some(&wanted) {
                config.engine_devices.insert(engine.clone(), wanted);
                changed = true;
            }
        }
    }
    Ok(Outcome {
        answer: None,
        changed,
        engine_settings_changed,
    })
}
