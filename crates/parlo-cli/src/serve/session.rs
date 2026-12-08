// SPDX-License-Identifier: AGPL-3.0-only
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

use parlo_core::engine::EngineError;
use parlo_core::{AudioFormat, Pipeline, PipelineConfig};

use crate::insert;
use crate::models;

use super::json_string;

type PartSink<'a> = &'a mut dyn FnMut(&[u8], u32) -> Result<(), String>;

fn scale_volume(pcm: &mut [u8], decibels: f32) {
    let gain = 10.0_f32.powf(decibels / 20.0);
    for pair in pcm.chunks_exact_mut(2) {
        let sample = i16::from_le_bytes([pair[0], pair[1]]);
        let scaled = (sample as f32 * gain).clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        pair.copy_from_slice(&scaled.to_le_bytes());
    }
}

pub(super) struct Chosen {
    pub(super) engine: String,
    pub(super) stt: String,
    pub(super) from: String,
    pub(super) to: String,
    pub(super) write: String,
    pub(super) shortcut: String,
    pub(super) hands_free: String,
    pub(super) captions: String,
    pub(super) command: String,
    pub(super) meeting: String,
    pub(super) copy_shortcut: String,
    pub(super) undo: String,
}

#[derive(Clone)]
pub(super) struct Target {
    pub(super) window: usize,
    pub(super) app: String,
}

pub(super) struct Session {
    pub(super) pipeline: Mutex<Pipeline>,
    pub(super) settings: RwLock<Chosen>,
    pub(super) target: Mutex<Option<Target>>,
    pub(super) live_text: Mutex<Option<String>>,
    pub(super) busy: AtomicBool,
    pub(super) known: Mutex<Option<Vec<parlo_core::UnitState>>>,
    pub(super) ready: AtomicBool,
}

pub(super) struct Working<'a>(&'a AtomicBool);

impl Drop for Working<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

pub(super) const SECURE_FIELD: &str =
    "The field in front is a password field, so Parlo will not write in it. Click a text field and try again.";

pub(super) fn rooms() -> &'static Mutex<std::collections::HashMap<String, crate::speakers::Room>> {
    static ROOMS: std::sync::OnceLock<
        Mutex<std::collections::HashMap<String, crate::speakers::Room>>,
    > = std::sync::OnceLock::new();
    ROOMS.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

pub(super) fn build(from: &str, to: &str, engine: &str, stt: &str) -> Result<Pipeline, String> {
    crate::config::check_pair(from, to)?;
    crate::inference::configure(stt)?;
    std::env::set_var("PARLO_CASCADE_SOURCE", from);
    std::env::set_var("PARLO_CASCADE_TARGET", to);
    let format = AudioFormat::mono(16_000).map_err(|error| error.to_string())?;
    Pipeline::new(
        PipelineConfig::new(format, format),
        crate::build_engine(engine)?,
    )
    .map_err(|error| error.to_string())
}

impl Session {
    pub(super) fn pipeline(&self) -> MutexGuard<'_, Pipeline> {
        self.pipeline
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub(super) fn working(&self) -> Working<'_> {
        self.busy.store(true, Ordering::Relaxed);
        Working(&self.busy)
    }

    pub(super) fn is_working(&self) -> bool {
        self.busy.load(Ordering::Relaxed)
    }

    pub(super) fn warm(&self) {
        static WARM: std::sync::Once = std::sync::Once::new();
        WARM.call_once(|| self.do_warm());
    }

    pub(super) fn warm_speech(&self) {
        static WARM: std::sync::Once = std::sync::Once::new();
        WARM.call_once(|| self.do_warm_speech());
    }

    fn do_warm_speech(&self) {
        let language = self.chosen().to.clone();
        warm_speech_for(&language);
    }

    fn do_warm(&self) {
        let stt = self.chosen().stt.clone();
        let format = match AudioFormat::mono(16_000) {
            Ok(format) => format,
            Err(error) => {
                println!("  warm       {stt} stays cold: {error}");
                return;
            }
        };
        let silence = parlo_core::wav::write_pcm16(&parlo_core::Wav {
            format,
            samples: vec![0.0; 48_000],
        });
        match self.dictate(&silence) {
            Ok(_) => println!(
                "  warm       {stt} answered a silent clip, so the first sentence starts at once"
            ),
            Err(error) => println!("  warm       {stt} stays cold: {error}"),
        }
        match self.clean_text("Parlo", None) {
            Ok(_) => println!("  warm       the cleanup stage is ready"),
            Err(error) => println!("  warm       the cleanup stage stays cold: {error}"),
        }
    }

    pub(super) fn lifecycle_snapshot(&self) -> models::Lifecycle {
        let manage = crate::config::load().manage_memory;
        if self.is_working() {
            let cached = self.known.lock().map(|known| known.clone()).unwrap_or(None);
            return models::Lifecycle {
                manage,
                units: cached.unwrap_or_default(),
            };
        }
        let units = self.pipeline().lifecycle().unwrap_or_default();
        if let Ok(mut known) = self.known.lock() {
            *known = Some(units.clone());
        }
        models::Lifecycle { manage, units }
    }

    pub(super) fn load_unit(&self, unit: &str) -> Result<(), String> {
        self.pipeline()
            .load_unit(unit)
            .map_err(|error| error.to_string())
    }

    pub(super) fn unload_unit(&self, unit: &str) -> Result<(), String> {
        self.pipeline()
            .unload_unit(unit)
            .map_err(|error| error.to_string())
    }

    pub(super) fn chosen(&self) -> RwLockReadGuard<'_, Chosen> {
        self.settings
            .read()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub(super) fn choose(&self) -> RwLockWriteGuard<'_, Chosen> {
        self.settings
            .write()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub(super) fn open(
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
                undo: stored.undo,
            }),
            target: Mutex::new(None),
            live_text: Mutex::new(None),
            busy: AtomicBool::new(false),
            known: Mutex::new(None),
            ready: AtomicBool::new(false),
        })
    }

    pub(super) fn mark_ready(&self) {
        self.ready.store(true, Ordering::Relaxed);
    }

    pub(super) fn is_ready(&self) -> bool {
        self.ready.load(Ordering::Relaxed)
    }

    pub(super) fn switch(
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
        let (shortcut, hands_free, captions, command, copy_shortcut, undo, meeting) = (
            chosen.shortcut.clone(),
            chosen.hands_free.clone(),
            chosen.captions.clone(),
            chosen.command.clone(),
            chosen.copy_shortcut.clone(),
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

    pub(super) fn restart(&self) -> Result<(), String> {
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

    pub(super) fn capture_target(&self) -> Result<(), String> {
        let mut stored = self
            .target
            .lock()
            .map_err(|_| "the target field is unavailable".to_string())?;
        *stored = None;
        self.clear_live();
        if crate::secure::focused_is_password() {
            return Err(SECURE_FIELD.to_string());
        }
        let (window, app) = insert::foreground()?;
        *stored = Some(Target { window, app });
        Ok(())
    }

    fn clear_live(&self) {
        if let Ok(mut live) = self.live_text.lock() {
            *live = None;
        }
    }

    pub(super) fn undo(&self) -> Result<bool, String> {
        let swapped = insert::undo_last()?;
        self.clear_live();
        Ok(swapped)
    }

    pub(super) fn target_app(&self) -> Option<String> {
        self.target
            .lock()
            .ok()
            .and_then(|slot| slot.as_ref().map(|target| target.app.clone()))
    }

    pub(super) fn captured_window(&self) -> Option<usize> {
        self.target
            .lock()
            .ok()
            .and_then(|slot| slot.as_ref().map(|target| target.window))
    }

    fn target_window(&self) -> Result<usize, String> {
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

    pub(super) fn insert_text(
        &self,
        text: &str,
        replace: &str,
        latency_ms: u64,
    ) -> Result<(), String> {
        if crate::secure::focused_is_password() {
            return Err(SECURE_FIELD.to_string());
        }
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
        if latency_ms > 0 {
            println!("the dictation landed in {latency_ms} ms after the key was released");
            if let Err(error) = crate::history::stamp_latency(latency_ms) {
                println!("could not keep the dictation timing: {error}");
            }
        }
        Ok(())
    }

    pub(super) fn press_enter(&self) -> Result<(), String> {
        if crate::secure::focused_is_password() {
            return Err(SECURE_FIELD.to_string());
        }
        let window = self.target_window()?;
        insert::press_enter(window)
    }

    pub(super) fn reinsert(&self, text: &str) -> Result<(), String> {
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

    pub(super) fn live_text(&self, text: &str, replace: &str) -> Result<(), String> {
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

    pub(super) fn clean_text(&self, text: &str, clean: Option<&str>) -> Result<String, String> {
        let _working = self.working();
        let cleaned = self
            .pipeline()
            .clean_text(text, clean)
            .map_err(|error| error.to_string())?;
        Ok(crate::transcript_hook::apply(&cleaned))
    }

    pub(super) fn dictate(&self, pcm16: &[u8]) -> Result<String, String> {
        self.dictate_timed(pcm16).map(|(text, _)| text)
    }

    pub(super) fn dictate_timed(
        &self,
        pcm16: &[u8],
    ) -> Result<(String, Vec<parlo_core::engine::TranscriptWord>), String> {
        if let Ok(text) = std::env::var("PARLO_SELFTEST_TRANSCRIPT") {
            if !text.trim().is_empty() {
                return Ok((text, Vec::new()));
            }
        }
        let _working = self.working();
        self.pipeline()
            .dictate_timed(pcm16)
            .map_err(|error| error.to_string())
    }

    pub(super) fn embed(&self, pcm16: &[u8]) -> Result<Vec<f32>, String> {
        let _working = self.working();
        self.pipeline()
            .embed(pcm16)
            .map_err(|error| error.to_string())
    }

    pub(super) fn translate_audio(&self, pcm16: &[u8]) -> Result<String, String> {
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

    pub(super) fn speak(&self, text: &str) -> Result<(Vec<u8>, u32), String> {
        let language = self.chosen().to.clone();
        self.speak_in(text, &language)
    }

    pub(super) fn speak_in(&self, text: &str, language: &str) -> Result<(Vec<u8>, u32), String> {
        let _working = self.working();
        let text = spoken_text(text, language);
        let chosen = self.chosen();
        if chosen.engine == "cascade" {
            let engine = crate::voice::default_engine()
                .ok_or_else(|| "this build has no speech engine to read with".to_string())?;
            if let Some(best) = crate::voice::best_for_language(language) {
                let id = best.engine.id;
                let model = best.model.id;
                drop(chosen);
                return crate::synth::speak_as(id, &text, model, 1.0);
            }
            let choice = crate::voice::for_language(engine.id, language)?;
            if !crate::voice::path(&choice).is_file() {
                return Err(format!(
                    "the {} is not installed; download it in Models before reading aloud",
                    choice.model.name
                ));
            }
            drop(chosen);
            return crate::synth::speak_as(engine.id, &text, choice.model.id, 1.0);
        }
        let shared = chosen.to == language;
        if shared {
            drop(chosen);
            return self
                .pipeline()
                .speak_in(&text, Some(language))
                .map_err(|error| error.to_string());
        }
        let engine = chosen.engine.clone();
        let stt = chosen.stt.clone();
        let source_language = if chosen.from == language {
            chosen.to.clone()
        } else {
            chosen.from.clone()
        };
        drop(chosen);
        let source = std::env::var("PARLO_CASCADE_SOURCE").ok();
        let target = std::env::var("PARLO_CASCADE_TARGET").ok();
        let started = build(&source_language, language, &engine, &stt);
        for (key, value) in [
            ("PARLO_CASCADE_SOURCE", source),
            ("PARLO_CASCADE_TARGET", target),
        ] {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
        let mut pipeline = started?;
        pipeline
            .speak_in(&text, Some(language))
            .map_err(|error| error.to_string())
    }

    pub(super) fn speak_with_voice(
        &self,
        voice: &str,
        text: &str,
    ) -> Result<(Vec<u8>, u32), String> {
        self.speak_with_voice_reading(voice, text, None, None)
    }

    /// The same read aloud at a pace and with a level of expression, for the
    /// engines that declare one of the two.
    pub(super) fn speak_with_voice_reading(
        &self,
        voice: &str,
        text: &str,
        speed: Option<f32>,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let _working = self.working();
        let text = crate::pronounce_store::apply(text);
        if let Some(profile) = crate::voice::profile_named(voice)? {
            return self.speak_profile(&profile, &text);
        }
        let engine = crate::voice::engine_for(voice)
            .or_else(crate::voice::default_engine)
            .ok_or_else(|| "this build has no speech engine to read with".to_string())?;
        let choice = crate::voice::resolve(engine.id, voice)?;
        crate::synth::speak_paced(engine.id, &text, choice.model.id, speed, emotion)
    }

    /// The text read in a voice built from a description, through the engine
    /// this build ships for exactly that.
    pub(super) fn speak_directives(
        &self,
        voice: &str,
        text: &str,
        speed: Option<f32>,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let segments = crate::directive::parse(text, speed, emotion);
        if segments.is_empty() {
            return Err("there is nothing to speak".to_string());
        }
        self.speak_segments(voice, &segments, 120)
    }

    pub(super) fn speak_dialogue(
        &self,
        turns: &[(String, String)],
        speed: Option<f32>,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let mut audio: Vec<u8> = Vec::new();
        let mut rate = 0;
        for (position, (voice, text)) in turns.iter().enumerate() {
            let segments = crate::directive::parse(text, speed, emotion);
            if segments.is_empty() {
                return Err(format!("turn {} has nothing to speak", position + 1));
            }
            let (part, part_rate) = self.speak_segments(voice, &segments, 120)?;
            if rate == 0 {
                rate = part_rate;
            } else if part_rate != rate {
                return Err(format!(
                    "the voices were read at different sample rates, {rate} and {part_rate}"
                ));
            }
            if position > 0 {
                audio.resize(audio.len() + (rate as usize * 220 / 1000) * 2, 0);
            }
            audio.extend_from_slice(&part);
        }
        if audio.is_empty() {
            return Err("there is nothing to speak".to_string());
        }
        Ok((audio, rate))
    }

    fn speak_segments(
        &self,
        voice: &str,
        segments: &[crate::directive::Segment],
        gap_ms: usize,
    ) -> Result<(Vec<u8>, u32), String> {
        let mut audio: Vec<u8> = Vec::new();
        let mut rate = 0;
        let mut pending_ms = 0usize;
        for segment in segments {
            if segment.pause_ms > 0 {
                pending_ms += segment.pause_ms as usize;
                continue;
            }
            if segment.text.trim().is_empty() {
                continue;
            }
            let (mut pcm, part_rate) = self.speak_with_voice_reading(
                voice,
                &segment.text,
                segment.speed,
                segment.emotion,
            )?;
            if let Some(volume_db) = segment.volume_db {
                scale_volume(&mut pcm, volume_db);
            }
            if rate == 0 {
                rate = part_rate;
            } else if part_rate != rate {
                return Err(format!(
                    "the voice changed its sample rate from {rate} to {part_rate} inside one request"
                ));
            }
            let silence = pending_ms + if audio.is_empty() { 0 } else { gap_ms };
            audio.resize(audio.len() + (rate as usize * silence / 1000) * 2, 0);
            pending_ms = 0;
            audio.extend_from_slice(&pcm);
        }
        if audio.is_empty() {
            return Err("there is nothing to speak".to_string());
        }
        Ok((audio, rate))
    }

    pub(super) fn speak_designed(
        &self,
        description: &str,
        text: &str,
        speed: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let _working = self.working();
        let text = crate::pronounce_store::apply(text);
        let engine = crate::voice::design_engine().ok_or_else(|| {
            "voice design needs an engine this build can run: voxcpm or cosyvoice, both Apache-2.0, switched on with PARLO_TTS_DESIGN"
                .to_string()
        })?;
        crate::synth::speak_designed(engine.id, &text, description, speed)
    }

    /// The same read aloud, part by part, for a client that wants to start
    /// playing before the last sentence is made. A saved profile reads in one
    /// piece, because the cloning engine has no part boundary to hand over.
    pub(super) fn speak_each_with_voice(
        &self,
        voice: &str,
        text: &str,
        speed: Option<f32>,
        emotion: Option<f32>,
        on_part: PartSink<'_>,
    ) -> Result<u32, String> {
        if crate::voice::profile_named(voice)?.is_some() {
            return Err("a saved profile reads in one piece, not in parts".to_string());
        }
        let engine = crate::voice::engine_for(voice)
            .or_else(crate::voice::default_engine)
            .ok_or_else(|| "this build has no speech engine to read with".to_string())?;
        let choice = crate::voice::resolve(engine.id, voice)?;
        let text = crate::pronounce_store::apply(text);
        crate::synth::speak_each(engine.id, &text, choice.model.id, speed, emotion, on_part)
    }

    fn speak_profile(
        &self,
        profile: &parlo_core::voice::Profile,
        text: &str,
    ) -> Result<(Vec<u8>, u32), String> {
        let text = crate::pronounce_store::apply(text);
        let cloner = crate::voice::cloner(&profile.language)?;
        let store = parlo_core::voice::Store::new(crate::config::data_root().join("voices"));
        let sample = store
            .sample(&profile.id)
            .map_err(|error| format!("cannot read the reference of {}: {error}", profile.label))?;
        let folder = std::env::temp_dir().join(format!(
            "parlo-voice-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&folder).map_err(|error| {
            format!("cannot prepare the reference of {}: {error}", profile.label)
        })?;
        let reference = folder.join("reference.wav");
        if let Err(error) = std::fs::write(&reference, &sample) {
            let _ = std::fs::remove_dir_all(&folder);
            return Err(format!(
                "cannot write the reference of {}: {error}",
                profile.label
            ));
        }
        let outcome = crate::synth::speak_cloned(
            cloner.engine.id,
            &text,
            &crate::clone::voice_id(&profile.id),
            1.0,
            &reference,
            &profile.language,
        );
        let _ = std::fs::remove_dir_all(&folder);
        outcome
    }

    pub(super) fn diarize(
        &self,
        pcm16: &[u8],
        hint: Option<usize>,
    ) -> Result<crate::diarize::Diarization, String> {
        let _working = self.working();
        let samples: Vec<f32> = pcm16
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32_768.0)
            .collect();
        const RATE: usize = 16_000;
        const WINDOW: usize = 24_000;
        const HOP: usize = 12_000;
        const FLOOR: f32 = 0.003;
        if samples.len() < RATE {
            return Err("speaker separation needs at least a second of audio".to_string());
        }
        let mut pipeline = self.pipeline();
        let mut vectors = Vec::new();
        let mut starts = Vec::new();
        let mut ends = Vec::new();
        let mut offset = 0;
        while offset + WINDOW <= samples.len() {
            let window = &samples[offset..offset + WINDOW];
            let energy = window.iter().map(|sample| sample * sample).sum::<f32>() / WINDOW as f32;
            if energy.sqrt() >= FLOOR {
                let mut bytes = Vec::with_capacity(WINDOW * 2);
                for sample in window {
                    bytes.extend_from_slice(
                        &((sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes(),
                    );
                }
                match pipeline.embed(&bytes) {
                    Ok(vector) if !vector.is_empty() => {
                        vectors.push(vector);
                        starts.push((offset as u64 * 1_000) / RATE as u64);
                        ends.push(((offset + WINDOW) as u64 * 1_000) / RATE as u64);
                    }
                    Ok(_) => {}
                    Err(EngineError::Rejected(_)) => {}
                    Err(error) => return Err(error.to_string()),
                }
            }
            offset += HOP;
        }
        drop(pipeline);
        let result = crate::diarize::group(&vectors, &starts, &ends, hint);
        if result.turns.is_empty() {
            return Err("no voice was found in that recording".to_string());
        }
        Ok(result)
    }

    pub(super) fn write(
        &self,
        pcm16: &[u8],
        target: &str,
        clean: Option<&str>,
    ) -> Result<(String, String), String> {
        if let Ok(text) = std::env::var("PARLO_SELFTEST_TRANSCRIPT") {
            if !text.trim().is_empty() {
                return Ok((text.clone(), text));
            }
        }
        let _working = self.working();
        let target = if target.is_empty() {
            None
        } else {
            Some(target)
        };
        self.pipeline()
            .write(pcm16, target, clean)
            .map_err(|error| error.to_string())
    }

    pub(super) fn stream_window(
        &self,
        samples: &[f32],
        segment: Option<f32>,
    ) -> Result<Vec<parlo_core::engine::StreamPiece>, String> {
        let _working = self.working();
        let mut pipeline = self.pipeline();
        match segment {
            Some(segment) => pipeline.stream_window(samples, segment),
            None => pipeline.stream(samples),
        }
        .map_err(|error| error.to_string())
    }

    pub(super) fn finish_stream(&self) -> Result<Vec<parlo_core::engine::StreamPiece>, String> {
        let _working = self.working();
        self.pipeline()
            .close_stream()
            .map_err(|error| error.to_string())
    }

    pub(super) fn as_json(&self) -> String {
        let chosen = self.chosen();
        let stored = crate::config::load();
        let languages = serde_json::to_string(&stored.preferred_languages())
            .unwrap_or_else(|_| "[]".to_string());
        let fillers = serde_json::to_string(&stored.fillers).unwrap_or_else(|_| "[]".to_string());
        format!(
            "{{\"engine\":\"{}\",\"stt\":\"{}\",\"from\":\"{}\",\"to\":\"{}\",\"write\":\"{}\",\"shortcut\":\"{}\",\"hands_free\":\"{}\",\"captions\":\"{}\",\"command\":\"{}\",\"copy_shortcut\":\"{}\",\"undo\":\"{}\",\"meeting\":\"{}\",\"recognisers\":[\"parakeet\",\"whisper\"],\"manage_memory\":{},\"unload\":{},\"chunk\":{},\"name\":\"{}\",\"history_days\":{},\"history_keep\":{},\"sounds\":{},\"sound_volume\":{},\"compute\":\"{}\",\"inference\":\"{}\",\"vad\":\"{}\",\"microphone\":\"{}\",\"always_on\":{},\"trailing_space\":{},\"submit\":{},\"mute_playing\":{},\"hold_threshold_ms\":{},\"tap_records\":{},\"insert_mode\":\"{}\",\"start_hidden\":{},\"fillers\":{fillers},\"autostart\":{},\"channel\":\"{}\",\"share\":{},\"share_pin\":\"{}\",\"share_port\":{},\"locale\":\"{}\",\"translation\":{},\"auto_language\":{},\"languages\":{languages}}}",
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
            json_string(&chosen.undo),
            json_string(&chosen.meeting),
            stored.manage_memory,
            stored.unload,
            stored.chunk,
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
            stored.hold_threshold_ms,
            stored.tap_records,
            json_string(&stored.insert_mode),
            stored.start_hidden,
            parlo_core::autostart::entry().is_some(),
            json_string(&stored.update_channel),
            stored.share,
            json_string(&stored.share_pin),
            stored.share_port,
            json_string(&stored.locale),
            stored.features.translation,
            stored.auto_language
        )
    }
}

pub(super) fn warm_speech_for(language: &str) {
    let Some(choice) = crate::voice::best_for_language(language) else {
        println!("  warm       no speech voice is installed for {language}, so the first sentence loads one");
        return;
    };
    match crate::synth::speak_paced(choice.engine.id, "Parlo.", choice.model.id, None, None) {
        Ok(_) => println!(
            "  warm       {} reads {language} through {}, so the first sentence starts at once",
            choice.engine.id, choice.model.id
        ),
        Err(error) => println!("  warm       {} stays cold: {error}", choice.engine.id),
    }
}

pub(super) fn spoken_text(text: &str, language: &str) -> String {
    let text = crate::pronounce_store::apply(text);
    let answer = crate::textnorm::normalise(&text, language);
    match answer {
        Ok(answer) => answer.text,
        Err(_) => text,
    }
}

#[cfg(test)]
mod tests {
    use super::{scale_volume, spoken_text};

    #[test]
    fn the_speech_path_reads_numbers_and_dates_in_the_voice_language() {
        assert_eq!(
            spoken_text("Custa 12,50 € em 12/03/2026", "pt-PT"),
            "Custa doze euros e cinquenta cêntimos em doze de março de dois mil e vinte e seis"
        );
        assert_eq!(
            spoken_text("12.03.2026", "de-DE"),
            "zwölf März zweitausendsechsundzwanzig"
        );
    }

    #[test]
    fn a_language_without_a_table_keeps_the_sentence_and_a_bad_tag_is_not_fatal() {
        assert_eq!(spoken_text("1.234,56 km/h", "it-IT"), "1.234,56 km/h");
        assert_eq!(spoken_text("12/03/2026", "xx-YY"), "12/03/2026");
    }

    fn samples(wave: &[i16]) -> Vec<u8> {
        wave.iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect()
    }

    fn back(bytes: &[u8]) -> Vec<i16> {
        bytes
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect()
    }

    #[test]
    fn volume_scaling_lifts_quieter_samples_and_lowers_louder_ones() {
        let mut quiet = samples(&[1000, -1000]);
        scale_volume(&mut quiet, 6.0);
        let lifted = back(&quiet);
        assert!(lifted[0] > 1000, "{lifted:?}");
        assert_eq!(lifted[1], -lifted[0]);
        let mut loud = samples(&[10000]);
        scale_volume(&mut loud, -6.0);
        let lowered = back(&loud);
        assert!(lowered[0] < 10000, "{lowered:?}");
    }

    #[test]
    fn volume_scaling_never_clips() {
        let mut pcm = samples(&[30000, -30000]);
        scale_volume(&mut pcm, 12.0);
        let out = back(&pcm);
        assert_eq!(out, [32767, -32768]);
    }
}
