// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Settings};

pub(crate) fn apply(stream: &mut dyn Stream, requested: &Settings) -> Result<Option<Flow>, String> {
    if let Some(minutes) = requested.unload {
        if minutes > 1_440 {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"Models can stay in memory for a day at most. Choose a shorter time.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.unload = minutes;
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

    if let Some(chunk) = requested.chunk {
        let wanted = match crate::chunk::check(chunk) {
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
        config.chunk = wanted;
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

    if let Some(db) = requested.silence_db {
        if !(-60.0..=-20.0).contains(&db) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"The silence level goes between -60 and -20 dB. Choose a value in that range.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.silence_db = db;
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

    if let Some(device) = requested.writer_device.as_deref() {
        let wanted = device.trim();
        if wanted.chars().count() > 80 || wanted.chars().any(char::is_control) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"That device name is longer than Parlo can store.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.writer_device = wanted.to_string();
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        crate::generate::stop();
    }

    if let Some(actions) = requested.writer_actions {
        let mut config = crate::config::load();
        config.writer_actions = actions;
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

    if let Some(writer) = requested.writer {
        let mut config = crate::config::load();
        config.writer = writer;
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

    if let Some(review) = requested.writer_review {
        let mut config = crate::config::load();
        config.writer_review = review;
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

    if let Some(steps) = requested.voice_steps {
        if !(4..=64).contains(&steps) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"A cloned voice is read at 4 to 64 steps. Choose a count in that range.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.voice_steps = steps;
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

    if let Some(guidance) = requested.voice_guidance {
        if !(0.0..=3.0).contains(&guidance) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"A cloned voice follows its reference at a guidance from 0 to 3. Choose a value in that range.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.voice_guidance = guidance;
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

    if let Some(temperature) = requested.voice_class_temperature {
        if !(0.0..=1.0).contains(&temperature) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"A cloned voice departs from its likeliest sound at a temperature from 0 to 1. Choose a value in that range.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.voice_class_temperature = temperature;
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

    if let Some(chunk) = requested.voice_chunk {
        if !(0.0..=60.0).contains(&chunk) {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"A long cloned read is cut into blocks of at most 60 seconds, or kept in one piece with 0. Choose a value in that range.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.voice_chunk = chunk;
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

    if let Some(days) = requested.history_days {
        if days > 3_650 {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"History can stay for ten years at most. Choose a shorter time.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.history_days = days;
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let _ = crate::history::prune(days);
    }

    if let Some(keep) = requested.history_keep {
        if keep > 10_000 {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"the history keeps at most ten thousand dictations\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.history_keep = keep;
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let _ = crate::history::keep(keep);
    }

    if requested.sounds.is_some() || requested.sound_volume.is_some() {
        let mut config = crate::config::load();
        if let Some(sounds) = requested.sounds {
            config.sounds = sounds;
        }
        if let Some(volume) = requested.sound_volume {
            if !(0.0..=1.0).contains(&volume) {
                return respond_json(
                    stream,
                    "400 Bad Request",
                    "{\"error\":\"the volume goes between 0 and 1\"}",
                )
                .map(|()| Flow::Serve)
                .map(Some);
            }
            config.sound_volume = volume;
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

    if requested.auto_language.is_some() || requested.languages.is_some() {
        let mut config = crate::config::load();
        if let Some(auto) = requested.auto_language {
            config.auto_language = auto;
        }
        if let Some(list) = requested.languages.as_ref() {
            match crate::language::check_list(list) {
                Ok(kept) => config.languages = kept,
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

    if requested.microphone.is_some() || requested.always_on.is_some() {
        let mut config = crate::config::load();
        if let Some(name) = requested.microphone.as_deref() {
            match crate::config::check_microphone(name) {
                Ok(kept) => config.microphone = kept,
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
        if let Some(on) = requested.always_on {
            config.always_on = on;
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

    if let Some(on) = requested.hold_threshold_ms {
        if on > 5_000 {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"a tap is at most five seconds\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
    }

    if let Some(mode) = requested.insert_mode.as_deref() {
        let wanted = match crate::insert::check_mode(mode) {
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
        config.insert_mode = wanted;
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

    if let Some(list) = requested.fillers.as_ref() {
        let mut kept: Vec<String> = Vec::new();
        for filler in list {
            match crate::cleanup::check_filler(filler) {
                Ok(word) if !kept.contains(&word) => kept.push(word),
                Ok(_) => {}
                Err(error) => {
                    return respond_json(
                        stream,
                        "400 Bad Request",
                        &format!("{{\"error\":\"{}\"}}", json_string(&error)),
                    )
                    .map(|()| Flow::Serve)
                    .map(Some);
                }
            }
        }
        if kept.len() > 50 {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"Parlo keeps fifty filler words. Remove one to add another.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.fillers = kept;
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

    if requested.trailing_space.is_some()
        || requested.submit.is_some()
        || requested.mute_playing.is_some()
        || requested.dictation_enabled.is_some()
        || requested.remove_fillers.is_some()
        || requested.apply_corrections.is_some()
        || requested.preserve_technical.is_some()
        || requested.echo_cancel.is_some()
        || requested.compact_island.is_some()
        || requested.voice_previews.is_some()
        || requested.hold_threshold_ms.is_some()
        || requested.tap_records.is_some()
        || requested.live_type.is_some()
        || requested.start_hidden.is_some()
    {
        let mut config = crate::config::load();
        if let Some(on) = requested.voice_previews {
            config.voice_previews = on;
        }
        if let Some(on) = requested.trailing_space {
            config.trailing_space = on;
        }
        if let Some(on) = requested.submit {
            config.submit = on;
        }
        if let Some(on) = requested.mute_playing {
            config.mute_playing = on;
        }
        if let Some(on) = requested.dictation_enabled {
            config.dictation_enabled = on;
        }
        if let Some(on) = requested.remove_fillers {
            config.remove_fillers = on;
        }
        if let Some(on) = requested.apply_corrections {
            config.apply_corrections = on;
        }
        if let Some(on) = requested.preserve_technical {
            config.preserve_technical = on;
        }
        if let Some(on) = requested.echo_cancel {
            config.echo_cancel = on;
        }
        if let Some(on) = requested.compact_island {
            config.compact_island = on;
        }
        if let Some(ms) = requested.hold_threshold_ms {
            config.hold_threshold_ms = ms;
        }
        if let Some(on) = requested.tap_records {
            config.tap_records = on;
        }
        if let Some(on) = requested.live_type {
            config.live_type = on;
        }
        if let Some(on) = requested.start_hidden {
            config.start_hidden = on;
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

    if let Some(name) = requested.name.as_deref() {
        let cleaned = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if cleaned.chars().count() > 40 {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"The name is longer than 40 characters. Shorten it and save again.\"}",
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        let mut config = crate::config::load();
        config.name = cleaned;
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

    if let Some(compute) = requested.compute.as_deref() {
        let wanted = match parlo_core::settings::check_compute(compute) {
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
        config.compute = wanted;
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
