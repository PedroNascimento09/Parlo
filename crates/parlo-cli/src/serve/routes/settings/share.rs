// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Settings};

pub(crate) struct Outcome {
    pub answer: Option<Flow>,
    pub changed: bool,
}

fn empty() -> Outcome {
    Outcome {
        answer: None,
        changed: false,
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

    if let Some(channel) = requested.channel.as_deref() {
        let wanted = match crate::update::check_channel(channel) {
            Ok(value) => value,
            Err(error) => return refused(stream, "400 Bad Request", &error),
        };
        if config.update_channel != wanted {
            config.update_channel = wanted;
            changed = true;
        }
    }

    if requested.share.is_some() || requested.share_pin.is_some() || requested.share_port.is_some()
    {
        if let Some(share) = requested.share {
            if config.share != share {
                config.share = share;
                changed = true;
            }
        }
        if let Some(pin) = requested.share_pin.as_deref() {
            if pin.trim().is_empty() {
                if !config.share_pin.is_empty() {
                    config.share_pin.clear();
                    changed = true;
                }
            } else {
                match parlo_core::settings::check_pin(pin) {
                    Ok(value) => {
                        if config.share_pin != value {
                            config.share_pin = value;
                            changed = true;
                        }
                    }
                    Err(error) => return refused(stream, "400 Bad Request", &error),
                }
            }
        }
        if let Some(share_port) = requested.share_port {
            if share_port < 1024 {
                return refused(
                    stream,
                    "400 Bad Request",
                    "the share port must be 1024 or higher",
                );
            }
            if config.share_port != share_port {
                config.share_port = share_port;
                changed = true;
            }
        }
        if config.share && config.share_pin.is_empty() {
            return refused(
                stream,
                "400 Bad Request",
                "set a PIN before sharing this computer",
            );
        }
    }

    if let Some(manage) = requested.manage_memory {
        if config.manage_memory != manage {
            config.manage_memory = manage;
            changed = true;
        }
    }
    Ok(Outcome {
        answer: None,
        changed,
    })
}
