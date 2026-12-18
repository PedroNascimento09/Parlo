// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Settings};

pub(crate) struct Outcome {
    pub answer: Option<Flow>,
    pub changed: bool,
    pub prune_days: Option<u32>,
    pub keep: Option<u32>,
    pub stop_generate: bool,
}

fn refuse(stream: &mut dyn Stream, status: &str, message: &str) -> Result<Outcome, String> {
    respond_json(
        stream,
        status,
        &format!("{{\"error\":\"{}\"}}", json_string(message)),
    )
    .map(|()| Flow::Serve)
    .map(|flow| Outcome {
        answer: Some(flow),
        changed: false,
        prune_days: None,
        keep: None,
        stop_generate: false,
    })
}

pub(crate) fn apply(
    stream: &mut dyn Stream,
    requested: &Settings,
    config: &mut parlo_core::settings::Config,
) -> Result<Outcome, String> {
    let mut changed = false;

    if let Some(locale) = requested.locale.as_deref() {
        let wanted = locale.trim();
        if wanted.is_empty()
            || wanted.len() > 35
            || !wanted.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            })
        {
            return refuse(
                stream,
                "400 Bad Request",
                "the language locale needs letters, digits, dashes or underscores",
            );
        }
        config.locale = wanted.to_string();
        changed = true;
    }

    if let Some(minutes) = requested.unload {
        if minutes > 1_440 {
            return refuse(
                stream,
                "400 Bad Request",
                "Models can stay in memory for a day at most. Choose a shorter time.",
            );
        }
        config.unload = minutes;
        changed = true;
    }

    if let Some(chunk) = requested.chunk {
        match crate::chunk::check(chunk) {
            Ok(value) => {
                config.chunk = value;
                changed = true;
            }
            Err(error) => return refuse(stream, "400 Bad Request", &error),
        }
    }

    if let Some(db) = requested.silence_db {
        if !(-60.0..=-20.0).contains(&db) {
            return refuse(
                stream,
                "400 Bad Request",
                "The silence level goes between -60 and -20 dB. Choose a value in that range.",
            );
        }
        config.silence_db = db;
        changed = true;
    }

    if let Some(device) = requested.writer_device.as_deref() {
        let wanted = device.trim();
        if wanted.chars().count() > 80 || wanted.chars().any(char::is_control) {
            return refuse(
                stream,
                "400 Bad Request",
                "That device name is longer than Parlo can store.",
            );
        }
        config.writer_device = wanted.to_string();
        changed = true;
    }

    if let Some(actions) = requested.writer_actions {
        config.writer_actions = actions;
        changed = true;
    }

    if let Some(writer) = requested.writer {
        config.writer = writer;
        changed = true;
    }

    if let Some(review) = requested.writer_review {
        config.writer_review = review;
        changed = true;
    }

    if let Some(steps) = requested.voice_steps {
        if !(4..=64).contains(&steps) {
            return refuse(
                stream,
                "400 Bad Request",
                "A cloned voice is read at 4 to 64 steps. Choose a count in that range.",
            );
        }
        config.voice_steps = steps;
        changed = true;
    }

    if let Some(guidance) = requested.voice_guidance {
        if !(0.0..=3.0).contains(&guidance) {
            return refuse(
                stream,
                "400 Bad Request",
                "A cloned voice follows its reference at a guidance from 0 to 3. Choose a value in that range.",
            );
        }
        config.voice_guidance = guidance;
        changed = true;
    }

    if let Some(temperature) = requested.voice_class_temperature {
        if !(0.0..=1.0).contains(&temperature) {
            return refuse(
                stream,
                "400 Bad Request",
                "A cloned voice departs from its likeliest sound at a temperature from 0 to 1. Choose a value in that range.",
            );
        }
        config.voice_class_temperature = temperature;
        changed = true;
    }

    if let Some(chunk) = requested.voice_chunk {
        if !(0.0..=60.0).contains(&chunk) {
            return refuse(
                stream,
                "400 Bad Request",
                "A long cloned read is cut into blocks of at most 60 seconds, or kept in one piece with 0. Choose a value in that range.",
            );
        }
        config.voice_chunk = chunk;
        changed = true;
    }

    if let Some(days) = requested.history_days {
        if days > 3_650 {
            return refuse(
                stream,
                "400 Bad Request",
                "History can stay for ten years at most. Choose a shorter time.",
            );
        }
        config.history_days = days;
        changed = true;
    }

    if let Some(keep) = requested.history_keep {
        if keep > 10_000 {
            return refuse(
                stream,
                "400 Bad Request",
                "the history keeps at most ten thousand dictations",
            );
        }
        config.history_keep = keep;
        changed = true;
    }

    if let Some(sounds) = requested.sounds {
        config.sounds = sounds;
        changed = true;
    }

    if let Some(volume) = requested.sound_volume {
        if !(0.0..=1.0).contains(&volume) {
            return refuse(stream, "400 Bad Request", "the volume goes between 0 and 1");
        }
        config.sound_volume = volume;
        changed = true;
    }

    if let Some(auto) = requested.auto_language {
        config.auto_language = auto;
        changed = true;
    }

    if let Some(list) = requested.languages.as_ref() {
        match crate::language::check_list(list) {
            Ok(kept) => {
                config.languages = kept;
                changed = true;
            }
            Err(error) => return refuse(stream, "400 Bad Request", &error),
        }
    }

    if let Some(name) = requested.microphone.as_deref() {
        match crate::config::check_microphone(name) {
            Ok(kept) => {
                config.microphone = kept;
                changed = true;
            }
            Err(error) => return refuse(stream, "400 Bad Request", &error),
        }
    }

    if let Some(on) = requested.always_on {
        config.always_on = on;
        changed = true;
    }

    if let Some(on) = requested.hold_threshold_ms {
        if on > 5_000 {
            return refuse(stream, "400 Bad Request", "a tap is at most five seconds");
        }
        config.hold_threshold_ms = on;
        changed = true;
    }

    if let Some(mode) = requested.insert_mode.as_deref() {
        match crate::insert::check_mode(mode) {
            Ok(value) => {
                config.insert_mode = value;
                changed = true;
            }
            Err(error) => return refuse(stream, "400 Bad Request", &error),
        }
    }

    if let Some(list) = requested.fillers.as_ref() {
        let mut kept: Vec<String> = Vec::new();
        for filler in list {
            match crate::cleanup::check_filler(filler) {
                Ok(word) if !kept.contains(&word) => kept.push(word),
                Ok(_) => {}
                Err(error) => return refuse(stream, "400 Bad Request", &error),
            }
        }
        if kept.len() > 50 {
            return refuse(
                stream,
                "400 Bad Request",
                "Parlo keeps fifty filler words. Remove one to add another.",
            );
        }
        config.fillers = kept;
        changed = true;
    }

    if let Some(on) = requested.voice_previews {
        config.voice_previews = on;
        changed = true;
    }
    if let Some(on) = requested.trailing_space {
        config.trailing_space = on;
        changed = true;
    }
    if let Some(on) = requested.submit {
        config.submit = on;
        changed = true;
    }
    if let Some(on) = requested.mute_playing {
        config.mute_playing = on;
        changed = true;
    }
    if let Some(on) = requested.dictation_enabled {
        config.dictation_enabled = on;
        changed = true;
    }
    if let Some(on) = requested.remove_fillers {
        config.remove_fillers = on;
        changed = true;
    }
    if let Some(on) = requested.apply_corrections {
        config.apply_corrections = on;
        changed = true;
    }
    if let Some(on) = requested.preserve_technical {
        config.preserve_technical = on;
        changed = true;
    }
    if let Some(on) = requested.echo_cancel {
        config.echo_cancel = on;
        changed = true;
    }
    if let Some(on) = requested.compact_island {
        config.compact_island = on;
        changed = true;
    }
    if let Some(on) = requested.tap_records {
        config.tap_records = on;
        changed = true;
    }
    if let Some(on) = requested.live_type {
        config.live_type = on;
        changed = true;
    }
    if let Some(on) = requested.start_hidden {
        config.start_hidden = on;
        changed = true;
    }

    if let Some(name) = requested.name.as_deref() {
        let cleaned = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if cleaned.chars().count() > 40 {
            return refuse(
                stream,
                "400 Bad Request",
                "The name is longer than 40 characters. Shorten it and save again.",
            );
        }
        config.name = cleaned;
        changed = true;
    }

    if let Some(compute) = requested.compute.as_deref() {
        match parlo_core::settings::check_compute(compute) {
            Ok(value) => {
                config.compute = value;
                changed = true;
            }
            Err(error) => return refuse(stream, "400 Bad Request", &error),
        }
    }

    Ok(Outcome {
        answer: None,
        changed,
        prune_days: requested.history_days,
        keep: requested.history_keep,
        stop_generate: requested.writer_device.is_some(),
    })
}
