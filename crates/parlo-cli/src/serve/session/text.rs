// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::insert;

impl Session {
    pub(crate) fn live_text(&self, text: &str, replace: &str) -> Result<(), String> {
        if text.is_empty() {
            return Err("Parlo did not insert an empty live update.".to_string());
        }
        if crate::secure::focused_is_password() {
            return Err(SECURE_FIELD.to_string());
        }
        let window = self.target_window()?;
        let mut live = self
            .live_text
            .lock()
            .map_err(|_| "the live text is unavailable".to_string())?;
        match live.as_deref() {
            Some(current) if current != replace => {
                return Err(
                    "Parlo could not verify the live text in the field, so it did not replace it."
                        .to_string(),
                );
            }
            None if !replace.is_empty() => {
                return Err(
                    "Parlo could not verify the live text in the field, so it did not replace it."
                        .to_string(),
                );
            }
            _ => {}
        }
        if replace.is_empty() {
            let field = insert::field();
            insert::replace_span(&*field, window, replace, text)?;
        } else {
            insert::replace_recorded(window, replace, text)?;
        }
        *live = Some(text.to_string());
        Ok(())
    }

    pub(crate) fn translate_probe(
        &self,
        probe: &parlo_core::engine::TextProbe,
    ) -> Result<String, String> {
        let _working = self.working();
        self.pipeline()
            .translate_text(probe)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn clean_text(&self, text: &str, clean: Option<&str>) -> Result<String, String> {
        crate::serve::power::touch();
        let _working = self.working();
        let cleaned = self
            .pipeline()
            .clean_text(text, clean)
            .map_err(|error| error.to_string())?;
        Ok(crate::transcript_hook::apply(&cleaned))
    }

    pub(crate) fn dictate(&self, pcm16: &[u8]) -> Result<String, String> {
        self.dictate_timed(pcm16).map(|(text, _)| text)
    }

    pub(crate) fn dictate_timed(
        &self,
        pcm16: &[u8],
    ) -> Result<(String, Vec<parlo_core::engine::TranscriptWord>), String> {
        if let Ok(text) = std::env::var("PARLO_SELFTEST_TRANSCRIPT") {
            if !text.trim().is_empty() {
                return Ok((text, Vec::new()));
            }
        }
        crate::serve::power::touch();
        let _working = self.working();
        self.pipeline()
            .dictate_timed(pcm16)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn embed(&self, pcm16: &[u8]) -> Result<Vec<f32>, String> {
        crate::serve::power::touch();
        let _working = self.working();
        self.pipeline()
            .embed(pcm16)
            .map_err(|error| error.to_string())
    }

    pub(crate) fn translate_audio(&self, pcm16: &[u8]) -> Result<String, String> {
        crate::serve::power::touch();
        let _working = self.working();
        let (_, translation) = self
            .pipeline()
            .write(pcm16, None, None)
            .map_err(|error| error.to_string())?;
        let translation = translation.trim().to_string();
        if translation.is_empty() {
            return Err("no translation model is installed for this language pair".to_string());
        }
        Ok(translation)
    }
}
