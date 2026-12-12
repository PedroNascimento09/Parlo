// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

impl Session {
    pub(crate) fn speak(&self, text: &str) -> Result<(Vec<u8>, u32), String> {
        let language = self.chosen().to.clone();
        self.speak_in(text, &language)
    }

    pub(crate) fn speak_in(&self, text: &str, language: &str) -> Result<(Vec<u8>, u32), String> {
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
                return crate::synth::speak_as_in(id, &text, model, language, 1.0);
            }
            let choice = crate::voice::for_language(engine.id, language)?;
            if !crate::voice::path(&choice).is_file() {
                return Err(format!(
                    "the {} is not installed; download it in Models before reading aloud",
                    choice.model.name
                ));
            }
            drop(chosen);
            return crate::synth::speak_as_in(engine.id, &text, choice.model.id, language, 1.0);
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

    pub(crate) fn speak_with_voice(
        &self,
        voice: &str,
        text: &str,
    ) -> Result<(Vec<u8>, u32), String> {
        self.speak_with_voice_reading(voice, text, None, None)
    }

    /// The same read aloud at a pace and with a level of expression, for the
    /// engines that declare one of the two.
    pub(crate) fn speak_with_voice_reading(
        &self,
        voice: &str,
        text: &str,
        speed: Option<f32>,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        self.speak_with_voice_reading_in(voice, text, None, speed, emotion)
    }

    pub(crate) fn speak_with_voice_reading_in(
        &self,
        voice: &str,
        text: &str,
        language: Option<&str>,
        speed: Option<f32>,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let _working = self.working();
        let text = crate::pronounce_store::apply(text);
        if let Some(profile) = crate::voice::profile_named(voice)? {
            return self.speak_profile_in(&profile, &text, language);
        }
        if let Some(outcome) = self.designed_in(voice, &text, language, speed) {
            return outcome;
        }
        let engine = crate::voice::engine_for(voice)
            .or_else(crate::voice::default_engine)
            .ok_or_else(|| "this build has no speech engine to read with".to_string())?;
        let choice = crate::voice::resolve(engine.id, voice)?;
        let language = match language {
            Some(language) => language.to_string(),
            None => self.chosen().to.clone(),
        };
        crate::synth::speak_paced_in(
            engine.id,
            &text,
            choice.model.id,
            Some(&language),
            speed,
            emotion,
        )
    }

    /// A listed voice reads from its tags, and a listed voice whose engine is
    /// gone reads with the best voice on disk instead of failing in the app.
    fn designed_in(
        &self,
        voice: &str,
        text: &str,
        language: Option<&str>,
        speed: Option<f32>,
    ) -> Option<Result<(Vec<u8>, u32), String>> {
        let engine = crate::voice::design_engine();
        match crate::design::spoken(voice, engine.is_some()) {
            crate::design::Spoken::Designed(tags) => {
                let engine = engine.expect("an engine was reported a moment ago");
                Some(crate::synth::speak_designed_in(
                    engine.id, text, &tags, language, speed,
                ))
            }
            crate::design::Spoken::Retired => Some(self.speak_with_fallback_in(text, language)),
            crate::design::Spoken::Voice => None,
        }
    }

    fn speak_with_fallback_in(
        &self,
        text: &str,
        language: Option<&str>,
    ) -> Result<(Vec<u8>, u32), String> {
        let language = match language {
            Some(language) => language.to_string(),
            None => self.chosen().to.clone(),
        };
        let Some(best) = crate::voice::best_for_language(&language) else {
            return Err(
                "the designing voice is not installed and no other voice can read this".to_string(),
            );
        };
        crate::synth::speak_paced_in(
            best.engine.id,
            text,
            best.model.id,
            Some(&language),
            None,
            None,
        )
    }

    /// The text read in a voice built from a description, through the engine
    /// this build ships for exactly that.
    pub(crate) fn speak_directives_in(
        &self,
        voice: &str,
        text: &str,
        language: Option<&str>,
        speed: Option<f32>,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let segments = crate::directive::parse(text, speed, emotion);
        if segments.is_empty() {
            return Err("there is nothing to speak".to_string());
        }
        self.speak_segments_in(voice, &segments, 120, language)
    }

    pub(crate) fn speak_dialogue(
        &self,
        turns: &[(String, String, Option<f32>, Option<f32>)],
        speed: Option<f32>,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let mut audio: Vec<u8> = Vec::new();
        let mut rate = 0;
        for (position, (voice, text, turn_speed, turn_emotion)) in turns.iter().enumerate() {
            let segments =
                crate::directive::parse(text, turn_speed.or(speed), turn_emotion.or(emotion));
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

    pub(crate) fn speak_segments(
        &self,
        voice: &str,
        segments: &[crate::directive::Segment],
        gap_ms: usize,
    ) -> Result<(Vec<u8>, u32), String> {
        self.speak_segments_in(voice, segments, gap_ms, None)
    }

    pub(crate) fn speak_segments_in(
        &self,
        voice: &str,
        segments: &[crate::directive::Segment],
        gap_ms: usize,
        language: Option<&str>,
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
            let (mut pcm, part_rate) = self.speak_with_voice_reading_in(
                voice,
                &segment.text,
                language,
                segment.speed,
                segment.emotion,
            )?;
            if let Some(volume_db) = segment.volume_db {
                scale_volume(&mut pcm, volume_db);
            }
            if let Some(amount) = segment.brightness {
                crate::direction::shade(&mut pcm, part_rate, amount);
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

    pub(crate) fn speak_designed(
        &self,
        description: &str,
        text: &str,
        speed: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        self.speak_designed_in(description, text, None, speed)
    }

    pub(crate) fn speak_designed_in(
        &self,
        description: &str,
        text: &str,
        language: Option<&str>,
        speed: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let _working = self.working();
        let text = crate::pronounce_store::apply(text);
        let engine = crate::voice::design_engine().ok_or_else(|| {
            "voice design needs an engine this build can run: voxcpm or cosyvoice, both Apache-2.0, switched on with PARLO_TTS_DESIGN"
                .to_string()
        })?;
        crate::synth::speak_designed_in(engine.id, &text, description, language, speed)
    }

    /// The same read aloud, part by part, for a client that wants to start
    /// playing before the last sentence is made. A saved profile reads in one
    /// piece, because the cloning engine has no part boundary to hand over.
    pub(crate) fn speak_each_with_voice_in(
        &self,
        voice: &str,
        text: &str,
        language: Option<&str>,
        speed: Option<f32>,
        emotion: Option<f32>,
        on_part: PartSink<'_>,
    ) -> Result<u32, String> {
        if crate::voice::profile_named(voice)?.is_some() {
            return Err("a saved profile reads in one piece, not in parts".to_string());
        }
        if crate::voice::design_engine().is_some() && crate::design::by_id(voice).is_some() {
            for attempt in 0..3 {
                let (pcm, rate) =
                    self.speak_with_voice_reading_in(voice, text, language, speed, emotion)?;
                if centred(&pcm) {
                    on_part(&pcm, rate)?;
                    return Ok(rate);
                }
                if attempt == 2 {
                    return Err("the voice returned a sound that is not speech".to_string());
                }
            }
        }
        let engine = crate::voice::engine_for(voice)
            .or_else(crate::voice::default_engine)
            .ok_or_else(|| "this build has no speech engine to read with".to_string())?;
        let choice = crate::voice::resolve(engine.id, voice)?;
        let text = crate::pronounce_store::apply(text);
        crate::synth::speak_each(engine.id, &text, choice.model.id, speed, emotion, on_part)
    }

    pub(crate) fn speak_profile_in(
        &self,
        profile: &parlo_core::voice::Profile,
        text: &str,
        language: Option<&str>,
    ) -> Result<(Vec<u8>, u32), String> {
        let text = crate::pronounce_store::apply(text);
        let cloner = crate::voice::cloner(&profile.language)?;
        let language = language.unwrap_or(&profile.language);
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
            language,
        );
        let _ = std::fs::remove_dir_all(&folder);
        outcome
    }
}

fn centred(pcm: &[u8]) -> bool {
    let mut sum = 0i64;
    let mut count = 0i64;
    for pair in pcm.chunks_exact(2) {
        sum += i16::from_le_bytes([pair[0], pair[1]]) as i64;
        count += 1;
    }
    count == 0 || (sum / count).abs() < 600
}
