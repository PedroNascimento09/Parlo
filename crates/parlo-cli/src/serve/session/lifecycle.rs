// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, RwLock};

impl Session {
    pub(crate) fn open(
        engine: String,
        stt: String,
        from: String,
        to: String,
    ) -> Result<Self, String> {
        let pipeline = build(&from, &to, &engine, &stt)?;
        let stored = crate::config::load();
        Ok(Self {
            pipeline: Mutex::new(pipeline),
            settings: RwLock::new(Chosen {
                engine,
                stt,
                from,
                to,
                write: stored.write,
                shortcut: stored.shortcut,
                hands_free: stored.hands_free,
                captions: stored.captions,
                meeting: stored.meeting,
                command: stored.command,
                copy_shortcut: stored.copy_shortcut,
                translate_shortcut: stored.translate_shortcut,
                undo: stored.undo,
            }),
            target: Mutex::new(None),
            live_text: Mutex::new(None),
            busy: AtomicBool::new(false),
            known: Mutex::new(None),
            ready: AtomicBool::new(false),
        })
    }

    pub(crate) fn switch(
        &self,
        engine: String,
        stt: String,
        from: String,
        to: String,
        write: String,
    ) -> Result<(), String> {
        crate::config::check_pair(&from, &to)?;
        crate::config::check_stt(&stt)?;
        let mut pipeline = self.pipeline();
        let chosen = self.chosen();
        let same_backend = chosen.engine == engine && chosen.stt == stt;
        let same_pair = chosen.from == from && chosen.to == to;
        let (
            shortcut,
            hands_free,
            captions,
            command,
            copy_shortcut,
            translate_shortcut,
            undo,
            meeting,
        ) = (
            chosen.shortcut.clone(),
            chosen.hands_free.clone(),
            chosen.captions.clone(),
            chosen.command.clone(),
            chosen.copy_shortcut.clone(),
            chosen.translate_shortcut.clone(),
            chosen.undo.clone(),
            chosen.meeting.clone(),
        );
        let mut kept = same_backend;
        if same_backend && !same_pair {
            match pipeline.set_languages(&from, &to) {
                Ok(()) => {
                    std::env::set_var("PARLO_CASCADE_SOURCE", &from);
                    std::env::set_var("PARLO_CASCADE_TARGET", &to);
                }
                Err(error) => {
                    eprintln!(
                        "changing the language pair in place failed, restarting the engine: {error}"
                    );
                    kept = false;
                }
            }
        }
        drop(chosen);
        if !kept {
            *pipeline = build(&from, &to, &engine, &stt)?;
        }
        {
            let mut chosen = self.choose();
            *chosen = Chosen {
                engine,
                stt,
                from,
                to,
                write,
                shortcut,
                hands_free,
                captions,
                command,
                meeting,
                copy_shortcut,
                translate_shortcut,
                undo,
            };
        }
        drop(pipeline);
        if !kept {
            if let Ok(mut target) = self.target.lock() {
                *target = None;
            }
        }
        Ok(())
    }

    pub(crate) fn restart(&self) -> Result<(), String> {
        let chosen = self.chosen();
        let engine = chosen.engine.clone();
        let stt = chosen.stt.clone();
        let from = chosen.from.clone();
        let to = chosen.to.clone();
        drop(chosen);
        let mut pipeline = self.pipeline();
        *pipeline = build(&from, &to, &engine, &stt)?;
        drop(pipeline);
        if let Ok(mut target) = self.target.lock() {
            *target = None;
        }
        Ok(())
    }
}
