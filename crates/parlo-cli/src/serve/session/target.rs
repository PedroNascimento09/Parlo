// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::insert;

impl Session {
    pub(crate) fn capture_target(&self) -> Result<(), String> {
        let mut stored = self
            .target
            .lock()
            .map_err(|_| "the target field is unavailable".to_string())?;
        *stored = None;
        self.clear_live();
        let _ = self.finish_stream();
        if crate::secure::focused_is_password() {
            return Err(SECURE_FIELD.to_string());
        }
        let (window, app) = insert::foreground()?;
        *stored = Some(Target { window, app });
        Ok(())
    }

    pub(crate) fn clear_live(&self) {
        if let Ok(mut live) = self.live_text.lock() {
            *live = None;
        }
    }

    pub(crate) fn undo(&self) -> Result<bool, String> {
        let swapped = insert::undo_last()?;
        self.clear_live();
        Ok(swapped)
    }

    pub(crate) fn target_app(&self) -> Option<String> {
        self.target
            .lock()
            .ok()
            .and_then(|slot| slot.as_ref().map(|target| target.app.clone()))
    }

    pub(crate) fn captured_window(&self) -> Option<usize> {
        self.target
            .lock()
            .ok()
            .and_then(|slot| slot.as_ref().map(|target| target.window))
    }

    pub(crate) fn target_window(&self) -> Result<usize, String> {
        match self.target.lock() {
            Ok(target) => match target.as_ref() {
                Some(target) => Ok(target.window),
                None => Err(
                    "Parlo has no window to write in. Copy the text and paste it yourself."
                        .to_string(),
                ),
            },
            Err(_) => Err(
                "Parlo cannot read the window it captured. Copy the text and paste it yourself."
                    .to_string(),
            ),
        }
    }

    pub(crate) fn insert_text(
        &self,
        text: &str,
        replace: &str,
        latency_ms: u64,
    ) -> Result<(), String> {
        if crate::secure::focused_is_password() {
            return Err(SECURE_FIELD.to_string());
        }
        if crate::config::load().insert_mode == "clipboard" {
            crate::clipboard::set(text)?;
        } else {
            let window = self.target_window()?;
            let mut live = self
                .live_text
                .lock()
                .map_err(|_| "the live text is unavailable".to_string())?;
            if replace.is_empty() && live.is_some() {
                return Err(
                    "Parlo already inserted live text in the field and did not add a second copy."
                        .to_string(),
                );
            }
            if replace.is_empty() {
                if crate::config::load().insert_mode == "paste" {
                    insert::paste(window, text)?;
                } else {
                    let field = insert::field();
                    insert::replace_span(&*field, window, replace, text)?;
                }
            } else {
                insert::replace_recorded(window, replace, text)?;
            }
            if live.as_deref() == Some(replace) {
                *live = None;
            }
            drop(live);
        }
        if latency_ms > 0 {
            println!("the dictation landed in {latency_ms} ms after the key was released");
            if let Err(error) = crate::history::stamp_latency(latency_ms) {
                println!("could not keep the dictation timing: {error}");
            }
        }
        Ok(())
    }

    pub(crate) fn press_enter(&self) -> Result<(), String> {
        if crate::secure::focused_is_password() {
            return Err(SECURE_FIELD.to_string());
        }
        let window = self.target_window()?;
        insert::press_enter(window)
    }

    pub(crate) fn reinsert(&self, text: &str) -> Result<(), String> {
        if text.trim().is_empty() {
            return Err("Parlo will not insert an empty dictation.".to_string());
        }
        if crate::secure::focused_is_password() {
            return Err(SECURE_FIELD.to_string());
        }
        let window = self.target_window()?;
        let field = insert::field();
        insert::replace_span(&*field, window, "", text)
    }
}
