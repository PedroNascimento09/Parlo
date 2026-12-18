// SPDX-License-Identifier: AGPL-3.0-only

use super::json_string;
use super::*;
use parlo_core::Pipeline;
use std::sync::atomic::Ordering;
use std::sync::{MutexGuard, RwLockReadGuard, RwLockWriteGuard};

impl Session {
    pub(crate) fn pipeline(&self) -> MutexGuard<'_, Pipeline> {
        self.pipeline
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub(crate) fn working(&self) -> Working<'_> {
        self.busy.store(true, Ordering::Relaxed);
        Working(&self.busy)
    }

    pub(crate) fn is_working(&self) -> bool {
        self.busy.load(Ordering::Relaxed)
    }

    pub(crate) fn chosen(&self) -> RwLockReadGuard<'_, Chosen> {
        self.settings
            .read()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub(crate) fn choose(&self) -> RwLockWriteGuard<'_, Chosen> {
        self.settings
            .write()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub(crate) fn mark_ready(&self) {
        self.ready.store(true, Ordering::Relaxed);
    }

    pub(crate) fn is_ready(&self) -> bool {
        self.ready.load(Ordering::Relaxed)
    }

    pub(crate) fn as_json(&self) -> String {
        let chosen = self.chosen();
        let stored = crate::config::load();
        let languages = serde_json::to_string(&stored.preferred_languages())
            .unwrap_or_else(|_| "[]".to_string());
        let fillers = serde_json::to_string(&stored.fillers).unwrap_or_else(|_| "[]".to_string());
        let recognisers =
            serde_json::to_string(&crate::config::RECOGNISERS).unwrap_or_else(|_| "[]".to_string());
        format!(
            "{{\"engine\":\"{}\",\"stt\":\"{}\",\"from\":\"{}\",\"to\":\"{}\",\"write\":\"{}\",\"shortcut\":\"{}\",\"hands_free\":\"{}\",\"captions\":\"{}\",\"command\":\"{}\",\"copy_shortcut\":\"{}\",\"translate_shortcut\":\"{}\",\"undo\":\"{}\",\"meeting\":\"{}\",\"recognisers\":{recognisers},\"manage_memory\":{},\"unload\":{},\"chunk\":{},\"silence_db\":{},\"writer_device\":\"{}\",\"writer_actions\":{},\"writer\":{},\"writer_review\":{},\"name\":\"{}\",\"history_days\":{},\"history_keep\":{},\"sounds\":{},\"sound_volume\":{},\"compute\":\"{}\",\"inference\":\"{}\",\"vad\":\"{}\",\"microphone\":\"{}\",\"always_on\":{},\"trailing_space\":{},\"submit\":{},\"mute_playing\":{},\"dictation_enabled\":{},\"remove_fillers\":{},\"apply_corrections\":{},\"preserve_technical\":{},\"echo_cancel\":{},\"compact_island\":{},\"voice_previews\":{},\"voice_steps\":{},\"voice_guidance\":{},\"voice_class_temperature\":{},\"voice_chunk\":{},\"hold_threshold_ms\":{},\"tap_records\":{},\"insert_mode\":\"{}\",\"live_type\":{},\"start_hidden\":{},\"fillers\":{fillers},\"autostart\":{},\"channel\":\"{}\",\"share\":{},\"share_pin\":\"{}\",\"share_port\":{},\"locale\":\"{}\",\"translation\":{},\"auto_language\":{},\"languages\":{languages},\"mode\":\"{}\",\"local_model_url\":\"{}\"}}",
            json_string(&chosen.engine),
            json_string(&chosen.stt),
            json_string(&chosen.from),
            json_string(&chosen.to),
            json_string(&chosen.write),
            json_string(&chosen.shortcut),
            json_string(&chosen.hands_free),
            json_string(&chosen.captions),
            json_string(&chosen.command),
            json_string(&chosen.copy_shortcut),
            json_string(&chosen.translate_shortcut),
            json_string(&chosen.undo),
            json_string(&chosen.meeting),
            stored.manage_memory,
            stored.unload,
            stored.chunk,
            stored.silence_db,
            json_string(&stored.writer_device),
            stored.writer_actions,
            stored.writer,
            stored.writer_review,
            json_string(&stored.name),
            stored.history_days,
            stored.history_keep,
            stored.sounds,
            stored.sound_volume,
            json_string(&stored.compute),
            json_string(&stored.inference),
            json_string(&stored.vad),
            json_string(&stored.microphone),
            stored.always_on,
            stored.trailing_space,
            stored.submit,
            stored.mute_playing,
            stored.dictation_enabled,
            stored.remove_fillers,
            stored.apply_corrections,
            stored.preserve_technical,
            stored.echo_cancel,
            stored.compact_island,
            stored.voice_previews,
            stored.voice_steps,
            stored.voice_guidance,
            stored.voice_class_temperature,
            stored.voice_chunk,
            stored.hold_threshold_ms,
            stored.tap_records,
            json_string(&stored.insert_mode),
            stored.live_type,
            stored.start_hidden,
            parlo_core::autostart::entry().is_some(),
            json_string(&stored.update_channel),
            stored.share,
            json_string(&stored.share_pin),
            stored.share_port,
            json_string(&stored.locale),
            stored.features.translation,
            stored.auto_language,
            json_string(&stored.mode),
            json_string(&stored.intelligence.local_url),
            recognisers = recognisers
        )
    }
}
