// SPDX-License-Identifier: AGPL-3.0-only

use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Session, Settings};

pub(crate) fn apply(
    stream: &mut dyn Stream,
    requested: &Settings,
    session: &Session,
) -> Result<Option<Flow>, String> {
    let wanted_keys = [
        ("dictation", requested.shortcut.as_deref()),
        ("hands free", requested.hands_free.as_deref()),
        ("captions", requested.captions.as_deref()),
        ("undo", requested.undo.as_deref()),
        ("copy", requested.copy_shortcut.as_deref()),
        ("translate", requested.translate_shortcut.as_deref()),
        ("command", requested.command.as_deref()),
        ("meeting pad", requested.meeting.as_deref()),
    ];
    if wanted_keys.iter().any(|(_, text)| text.is_some()) {
        let mut config = crate::config::load();
        let before = [
            config.shortcut.clone(),
            config.hands_free.clone(),
            config.captions.clone(),
            config.undo.clone(),
            config.copy_shortcut.clone(),
            config.translate_shortcut.clone(),
            config.command.clone(),
            config.meeting.clone(),
        ];
        let mut after = before.clone();
        for (index, (label, text)) in wanted_keys.iter().enumerate() {
            let Some(text) = *text else {
                continue;
            };
            if index == 4 && text.trim().is_empty() {
                after[index].clear();
                continue;
            }
            let parsed = match parlo_core::Shortcut::parse(text) {
                Ok(shortcut) => shortcut,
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
            let canonical = parsed.text();
            if let Some(other) = (0..after.len()).find(|other| {
                *other != index
                    && parlo_core::Shortcut::parse(&after[*other])
                        .is_ok_and(|shortcut| shortcut == parsed)
            }) {
                let message = format!(
                    "{} is already the {} shortcut, so {label} needs another one.",
                    canonical,
                    [
                        "dictation",
                        "hands free",
                        "captions",
                        "undo",
                        "copy",
                        "translate",
                        "command",
                        "meeting pad"
                    ][other]
                );
                return respond_json(
                    stream,
                    "409 Conflict",
                    &format!("{{\"error\":\"{}\"}}", json_string(&message)),
                )
                .map(|()| Flow::Serve)
                .map(Some);
            }
            if canonical != before[index] && parlo_core::shortcut::taken_by_another_program(&parsed)
            {
                let message = format!("{canonical} is already used by another program.");
                return respond_json(
                    stream,
                    "409 Conflict",
                    &format!("{{\"error\":\"{}\"}}", json_string(&message)),
                )
                .map(|()| Flow::Serve)
                .map(Some);
            }
            after[index] = canonical;
        }
        config.shortcut = after[0].clone();
        config.hands_free = after[1].clone();
        config.captions = after[2].clone();
        config.undo = after[3].clone();
        config.copy_shortcut = after[4].clone();
        config.translate_shortcut = after[5].clone();
        config.command = after[6].clone();
        config.meeting = after[7].clone();
        if let Err(error) = crate::config::save(&config) {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &format!("{{\"error\":\"{}\"}}", json_string(&error)),
            )
            .map(|()| Flow::Serve)
            .map(Some);
        }
        {
            let mut chosen = session.choose();
            chosen.shortcut = after[0].clone();
            chosen.hands_free = after[1].clone();
            chosen.captions = after[2].clone();
            chosen.undo = after[3].clone();
            chosen.copy_shortcut = after[4].clone();
            chosen.translate_shortcut = after[5].clone();
            chosen.command = after[6].clone();
            chosen.meeting = after[7].clone();
        }
        let only_shortcut = requested.engine.is_none()
            && requested.auto_language.is_none()
            && requested.languages.is_none()
            && requested.stt.is_none()
            && requested.from.is_none()
            && requested.to.is_none()
            && requested.write.is_none()
            && requested.unload.is_none()
            && requested.chunk.is_none()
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
            && requested.hold_threshold_ms.is_none()
            && requested.tap_records.is_none()
            && requested.insert_mode.is_none()
            && requested.live_type.is_none()
            && requested.start_hidden.is_none()
            && requested.fillers.is_none()
            && requested.autostart.is_none()
            && requested.locale.is_none()
            && requested.translate_shortcut.is_none();
        if only_shortcut {
            return respond_json(stream, "200 OK", &session.as_json())
                .map(|()| Flow::Serve)
                .map(Some);
        }
    }
    Ok(None)
}
