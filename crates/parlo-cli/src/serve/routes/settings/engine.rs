// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Settings};

pub(crate) fn apply(
    stream: &mut dyn Stream,
    requested: &Settings,
) -> Result<(Option<Flow>, bool), String> {
    let mut engine_settings_changed = false;

    if let Some(inference) = requested.inference.as_deref() {
        let wanted = match crate::inference::check(inference) {
            Ok(value) => value,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                )
                .map(|()| Flow::Serve)
                .map(|flow| (Some(flow), false))
            }
        };
        let mut config = crate::config::load();
        engine_settings_changed = config.inference != wanted;
        config.inference = wanted;
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(|flow| (Some(flow), false));
        }
    }

    if let Some(vad) = requested.vad.as_deref() {
        let wanted = match crate::vad::check(vad) {
            Ok(value) => value,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                )
                .map(|()| Flow::Serve)
                .map(|flow| (Some(flow), false))
            }
        };
        let mut config = crate::config::load();
        engine_settings_changed |= config.vad != wanted;
        config.vad = wanted;
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(|flow| (Some(flow), false));
        }
    }

    if let Some(devices) = requested.engine_devices.as_ref() {
        let mut config = crate::config::load();
        for (engine, device) in devices {
            if !crate::registry::SYNTHESIS
                .iter()
                .any(|spec| spec.id == engine)
            {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!(
                        "{{\"error\":\"{}\"}}",
                        json_string(&format!("{engine} is not a speech engine"))
                    ),
                )
                .map(|()| Flow::Serve)
                .map(|flow| (Some(flow), false));
            }
            let wanted = match parlo_core::settings::check_device(device) {
                Ok(value) => value,
                Err(error) => {
                    return respond_json(
                        stream,
                        "400 Bad Request",
                        &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                    )
                    .map(|()| Flow::Serve)
                    .map(|flow| (Some(flow), false))
                }
            };
            if wanted == "auto" {
                config.engine_devices.remove(engine);
            } else {
                config.engine_devices.insert(engine.clone(), wanted);
            }
        }
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(|flow| (Some(flow), false));
        }
    }
    Ok((None, engine_settings_changed))
}
