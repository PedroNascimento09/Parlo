// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Settings};

pub(crate) fn apply(stream: &mut dyn Stream, requested: &Settings) -> Result<Option<Flow>, String> {
    if let Some(channel) = requested.channel.as_deref() {
        let wanted = match crate::update::check_channel(channel) {
            Ok(value) => value,
            Err(error) => {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                )
                .map(|()| Flow::Serve)
                .map(Some)
            }
        };
        let mut config = crate::config::load();
        config.update_channel = wanted;
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
    }

    if requested.share.is_some() || requested.share_pin.is_some() || requested.share_port.is_some()
    {
        let mut config = crate::config::load();
        if let Some(share) = requested.share {
            config.share = share;
        }
        if let Some(pin) = requested.share_pin.as_deref() {
            if pin.trim().is_empty() {
                config.share_pin.clear();
            } else {
                match parlo_core::settings::check_pin(pin) {
                    Ok(value) => config.share_pin = value,
                    Err(error) => {
                        return respond_json(
                            stream,
                            "400 Bad Request",
                            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                        )
                        .map(|()| Flow::Serve)
                        .map(Some)
                    }
                }
            }
        }
        if let Some(share_port) = requested.share_port {
            if share_port < 1024 {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    "{\"error\":\"the share port must be 1024 or higher\"}",
                )
                .map(|()| Flow::Serve)
                .map(Some);
            }
            config.share_port = share_port;
        }
        if config.share && config.share_pin.is_empty() {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"set a PIN before sharing this computer\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
    }

    if let Some(manage) = requested.manage_memory {
        let mut config = crate::config::load();
        config.manage_memory = manage;
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
    }
    Ok(None)
}
