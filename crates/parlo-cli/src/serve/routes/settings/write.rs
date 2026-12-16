// SPDX-License-Identifier: AGPL-3.0-only

use super::{engine, keys, preferences, share};

use crate::serve::auth::authorised;
use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Session, Settings, DUB_TIMEOUT};
use std::time::Duration;

pub(crate) fn post_settings(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let requested: Settings = match serde_json::from_slice(body) {
        Ok(settings) => settings,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
            )
            .map(|()| Flow::Serve)
        }
    };

    if let Some(flow) = keys::apply(stream, &requested, session)? {
        return Ok(flow);
    }

    if let Some(flow) = preferences::apply(stream, &requested)? {
        return Ok(flow);
    }

    let (answered, engine_settings_changed) = engine::apply(stream, &requested)?;
    if let Some(flow) = answered {
        return Ok(flow);
    }

    if let Some(flow) = share::apply(stream, &requested)? {
        return Ok(flow);
    }

    let only_settings = requested.engine.is_none()
        && requested.auto_language.is_none()
        && requested.languages.is_none()
        && requested.chunk.is_none()
        && requested.silence_db.is_none()
        && requested.writer_device.is_none()
        && requested.writer_actions.is_none()
        && requested.writer.is_none()
        && requested.writer_review.is_none()
        && requested.voice_steps.is_none()
        && requested.voice_guidance.is_none()
        && requested.voice_class_temperature.is_none()
        && requested.voice_chunk.is_none()
        && requested.stt.is_none()
        && requested.from.is_none()
        && requested.to.is_none()
        && requested.write.is_none()
        && requested.unload.is_none()
        && requested.manage_memory.is_none()
        && requested.compute.is_none()
        && requested.inference.is_none()
        && requested.vad.is_none()
        && requested.engine_devices.is_none()
        && requested.channel.is_none()
        && requested.share.is_none()
        && requested.share_pin.is_none()
        && requested.share_port.is_none()
        && requested.trailing_space.is_none()
        && requested.submit.is_none()
        && requested.mute_playing.is_none()
        && requested.dictation_enabled.is_none()
        && requested.remove_fillers.is_none()
        && requested.apply_corrections.is_none()
        && requested.preserve_technical.is_none()
        && requested.echo_cancel.is_none()
        && requested.compact_island.is_none()
        && requested.voice_previews.is_none()
        && requested.hold_threshold_ms.is_none()
        && requested.tap_records.is_none()
        && requested.insert_mode.is_none()
        && requested.live_type.is_none()
        && requested.start_hidden.is_none()
        && requested.fillers.is_none()
        && requested.autostart.is_none()
        && requested.locale.is_none()
        && requested.translate_shortcut.is_none();
    if only_settings {
        return respond_json(stream, "200 OK", &session.as_json()).map(|()| Flow::Serve);
    }

    let engine = requested
        .engine
        .unwrap_or_else(|| session.chosen().engine.clone());
    let stt = requested
        .stt
        .unwrap_or_else(|| session.chosen().stt.clone());
    let from = requested
        .from
        .unwrap_or_else(|| session.chosen().from.clone())
        .to_ascii_lowercase();
    let to = requested
        .to
        .unwrap_or_else(|| session.chosen().to.clone())
        .to_ascii_lowercase();

    let write = requested
        .write
        .unwrap_or_else(|| session.chosen().write.clone())
        .to_ascii_lowercase();
    if !write.is_empty() && !crate::config::check_language(&write) {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"the language for dictation needs a two letter code\"}",
        )
        .map(|()| Flow::Serve);
    }

    println!("switching to {engine} on {stt}, {from} to {to}");
    let _ = stream.set_write_timeout(Some(DUB_TIMEOUT));
    let stored = (
        engine.clone(),
        stt.clone(),
        from.clone(),
        to.clone(),
        write.clone(),
    );
    let outcome = session.switch(engine, stt, from, to, write);
    if outcome.is_ok() {
        let mut config = crate::config::load();
        config.engine = stored.0;
        config.stt = stored.1;
        config.from = stored.2;
        config.to = stored.3;
        config.write = stored.4;
        if let Err(error) = crate::config::save(&config) {
            println!("could not store the settings: {error}");
        }
    }
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    if let Err(error) = outcome {
        return respond_json(
            stream,
            "400 Bad Request",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve);
    }

    if engine_settings_changed {
        if let Err(error) = session.restart() {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve);
        }
    }
    {
        let engine_id = session.pipeline().engine_id().to_string();
        let chosen = session.chosen();
        println!(
            "  ready       {engine_id} on {}, {} to {}",
            chosen.stt, chosen.from, chosen.to
        );
    }
    respond_json(stream, "200 OK", &session.as_json()).map(|()| Flow::Serve)
}
