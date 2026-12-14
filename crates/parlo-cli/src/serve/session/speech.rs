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
            return self.speak_profile_in(&profile, &text, language, speed.unwrap_or(1.0), emotion);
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
        let signature = format!(
            "{};{}",
            speed
                .map(|pace| (pace * 100.0).round() / 100.0)
                .unwrap_or(1.0),
            emotion
                .map(|level| (level * 100.0).round() / 100.0)
                .unwrap_or(1.0)
        );
        let cache = super::read_cache();
        let key = crate::serve::session::read_cache::Cache::key(
            engine.id,
            choice.model.id,
            voice,
            &language,
            &signature,
            &text,
        );
        if let Some(kept) = cache.get(&key) {
            return Ok((kept.pcm, kept.rate));
        }
        let outcome = crate::synth::speak_paced_in(
            engine.id,
            &text,
            choice.model.id,
            Some(&language),
            speed,
            emotion,
        );
        if let Ok((pcm, rate)) = &outcome {
            cache.put(
                &key,
                &crate::serve::session::read_cache::Entry {
                    pcm: pcm.clone(),
                    rate: *rate,
                },
            );
        }
        outcome
    }

    /// A listed voice reads from its tags, at the step count the settings hold,
    /// and a read that was made before comes back from the cache. A listed voice
    /// whose engine cannot run says why it cannot, instead of reading in another
    /// voice nobody asked for.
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
                let language = language.unwrap_or("");
                let steps = crate::config::load().voice_steps;
                let signature = format!("speed={speed:?};steps={steps}");
                let cache = super::read_cache();
                let key = crate::serve::session::read_cache::Cache::key(
                    engine.id, voice, voice, language, &signature, text,
                );
                if let Some(kept) = cache.get(&key) {
                    return Some(Ok((kept.pcm, kept.rate)));
                }
                let read = match language.is_empty() {
                    true => None,
                    false => Some(language),
                };
                let outcome = crate::synth::speak_designed_in(
                    engine.id,
                    text,
                    &tags,
                    read,
                    speed,
                    Some(steps),
                );
                if let Ok((pcm, rate)) = &outcome {
                    cache.put(
                        &key,
                        &crate::serve::session::read_cache::Entry {
                            pcm: pcm.clone(),
                            rate: *rate,
                        },
                    );
                }
                Some(outcome)
            }
            crate::design::Spoken::Retired => Some(Err(crate::voice::design_blocked()
                .unwrap_or_else(|| {
                    "this voice is built from words, and no engine that builds one is installed"
                        .to_string()
                }))),
            crate::design::Spoken::Voice => None,
        }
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
        narration: crate::directive::Narration,
    ) -> Result<Read, String> {
        let segments =
            crate::directive::parse_with(text, speed, emotion, narration.paragraph_gap_ms);
        if segments.is_empty() {
            return Err("there is nothing to speak".to_string());
        }
        let spoken_language = match language {
            Some(language) => language.to_string(),
            None => self.chosen().to.clone(),
        };
        let mut acted: Option<&'static str> = None;
        let mut note: Option<String> = None;
        let mut parts: Vec<(Vec<u8>, u32)> = Vec::new();
        for run in runs_of(&segments) {
            let written = match run.tone {
                Some(tone) => self.acted_run(voice, &run.segments, &spoken_language, tone)?,
                None => None,
            };
            match written {
                Some(run) => {
                    if run.acted.is_some() {
                        acted = run.acted;
                    }
                    if run.note.is_some() {
                        note = run.note;
                    }
                    parts.push((run.pcm, run.rate));
                }
                None => parts.push(self.speak_segments_in(voice, &run.segments, 120, language)?),
            }
        }
        let (mut pcm, rate) = join_runs(parts, 120);
        if narration.trim {
            trim_edges(&mut pcm, rate);
        }
        Ok(Read {
            pcm,
            rate,
            acted,
            note,
        })
    }

    /// The engine a read will hand its emotion to, so the caller can ask for
    /// the licence before the engine loads instead of after it refuses.
    pub(crate) fn tone_engine_for(
        &self,
        text: &str,
        language: Option<&str>,
    ) -> Option<&'static crate::registry::SynthSpec> {
        let segments = crate::directive::parse(text, None, None);
        crate::directive::tone_of(&segments)?;
        let spoken = match language {
            Some(language) => language.to_string(),
            None => self.chosen().to.clone(),
        };
        crate::voice::tone_engine(&spoken)
    }

    /// Only the stretch that names an emotion goes to the engine that acts one.
    /// The rest reads with the voice the page chose, in its own engine, so a
    /// paragraph with one acted sentence does not pay the emotion engine for
    /// the whole paragraph.
    fn acted_run(
        &self,
        voice: &str,
        segments: &[crate::directive::Segment],
        language: &str,
        tone: &'static str,
    ) -> Result<Option<ActedRun>, String> {
        let Some(engine) = crate::voice::tone_engine(language) else {
            return Ok(None);
        };
        let Some(sample) = self.tone_reference(voice, language)? else {
            return Ok(None);
        };
        let words = crate::directive::plain_text(segments);
        if words.trim().is_empty() {
            return Ok(None);
        }
        let cache = super::read_cache();
        let reference = crate::voices::keep_reference(voice, &sample)
            .map_err(|error| format!("cannot keep the voice for this read: {error}"))?;
        let parts: Vec<String> =
            crate::synth::parts_of_within(&words, crate::synth::text_bound(engine.id))
                .into_iter()
                .filter(|part| !part.trim().is_empty())
                .collect();
        let mut written: Vec<(Vec<u8>, u32)> = Vec::new();
        for part in &parts {
            let key = crate::serve::session::read_cache::Cache::key(
                engine.id,
                engine.name,
                voice,
                language,
                tone,
                part,
            );
            if let Some(kept) = cache.get(&key) {
                written.push((kept.pcm, kept.rate));
                continue;
            }
            let (pcm, rate) = match crate::synth::speak_toned(
                engine.id, part, voice, tone, &reference, language,
            ) {
                Ok(read) => read,
                Err(error) => {
                    let (pcm, rate) =
                        self.speak_segments_in(voice, segments, 120, Some(language))?;
                    return Ok(Some(ActedRun {
                        pcm,
                        rate,
                        acted: None,
                        note: Some(format!(
                            "{} holds about 9 GB of memory and could not load, so this part reads without the emotion. Close other apps and read again to hear it: {error}",
                            engine.name
                        )),
                    }));
                }
            };
            cache.put(
                &key,
                &crate::serve::session::read_cache::Entry {
                    pcm: pcm.clone(),
                    rate,
                },
            );
            written.push((pcm, rate));
        }
        if written.is_empty() {
            return Ok(None);
        }
        let (pcm, rate) = join_runs(written, 120);
        Ok(Some(ActedRun {
            pcm,
            rate,
            acted: Some(engine.name),
            note: None,
        }))
    }

    /// The recording of the voice an engine needs to act an emotion. A saved
    /// profile has one; every other voice this build offers reads a short sample
    /// once, in its own settings, and that sample is kept, so a catalogue voice
    /// acts an emotion too and the emotion lands on the same speaker.
    fn tone_reference(&self, voice: &str, language: &str) -> Result<Option<Vec<u8>>, String> {
        if let Some(profile) = crate::voice::profile_named(voice)? {
            let store = parlo_core::voice::Store::new(crate::config::data_root().join("voices"));
            return store.sample(&profile.id).map(Some).map_err(|error| {
                format!("cannot read the reference of {}: {error}", profile.label)
            });
        }
        if let Some(kept) = crate::voices::read_reference(voice) {
            return Ok(Some(kept));
        }
        if !crate::voice::known(voice) {
            return Ok(None);
        }
        let (pcm, rate) =
            self.speak_with_voice_reading_in(voice, LANGUAGE_SAMPLE, Some(language), None, None)?;
        let wav = crate::voices::wav(&pcm, rate);
        let _ = crate::voices::write_reference(voice, &wav);
        Ok(Some(wav))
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
            let mut text = segment.text.clone();
            if let Some(token) = segment.sound {
                let engine = crate::voice::engine_for(voice)
                    .or_else(crate::voice::default_engine)
                    .map(|engine| engine.id)
                    .unwrap_or("");
                if let Some(token) = sound_for(engine, token) {
                    text = format!("{token} {text}");
                }
            }
            let (mut pcm, part_rate) = self.speak_with_voice_reading_in(
                voice,
                &text,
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
            crate::voice::design_blocked().unwrap_or_else(|| {
                "this build has no engine that builds a voice from words".to_string()
            })
        })?;
        let steps = crate::config::load().voice_steps;
        crate::synth::speak_designed_in(engine.id, &text, description, language, speed, Some(steps))
    }

    /// The same read aloud, part by part, for a client that wants to start
    /// playing before the last sentence is made. A saved profile reads in one
    /// piece and hands that piece over, because the cloning engine has no
    /// part boundary to hand over.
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
            let (pcm, rate) =
                self.speak_with_voice_reading_in(voice, text, language, speed, emotion)?;
            on_part(&pcm, rate)?;
            return Ok(rate);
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
        speed: f32,
        emotion: Option<f32>,
    ) -> Result<(Vec<u8>, u32), String> {
        let text = crate::pronounce_store::apply(text);
        let cloner = crate::voice::cloner(&profile.language)?;
        let language = language.unwrap_or(&profile.language);
        let voice = crate::clone::voice_id(&profile.id);
        let pace = (speed * 100.0).round() / 100.0;
        let level = emotion
            .map(|value| (value * 100.0).round() / 100.0)
            .unwrap_or(1.0);
        let signature = format!("profile;{pace};{level}");
        let key = crate::serve::session::read_cache::Cache::key(
            cloner.engine.id,
            cloner.engine.name,
            &voice,
            language,
            &signature,
            &text,
        );
        let cache = super::read_cache();
        if let Some(kept) = cache.get(&key) {
            return Ok((kept.pcm, kept.rate));
        }
        let store = parlo_core::voice::Store::new(crate::config::data_root().join("voices"));
        let sample = store
            .sample(&profile.id)
            .map_err(|error| format!("cannot read the reference of {}: {error}", profile.label))?;
        let sample = trimmed_reference(&sample);
        let reference = crate::voices::keep_reference(&voice, &sample)
            .map_err(|error| format!("cannot keep the reference of {}: {error}", profile.label))?;
        let outcome = crate::synth::speak_cloned(
            cloner.engine.id,
            &text,
            &voice,
            speed,
            &reference,
            language,
        )
        .map(|(mut pcm, rate)| {
            crate::synth::even_level(&mut pcm, crate::synth::target_level(emotion));
            (pcm, rate)
        });
        if let Ok((pcm, rate)) = &outcome {
            cache.put(
                &key,
                &crate::serve::session::read_cache::Entry {
                    pcm: pcm.clone(),
                    rate: *rate,
                },
            );
        }
        outcome
    }

    pub(crate) fn with_sound(&self, voice: &str, text: &str, sound: Option<&str>) -> String {
        let Some(sound) = sound else {
            return text.to_string();
        };
        let engine = crate::voice::engine_for(voice)
            .or_else(crate::voice::default_engine)
            .map(|engine| engine.id)
            .unwrap_or("");
        match sound_for(engine, sound) {
            Some(token) => format!("{token} {text}"),
            None => text.to_string(),
        }
    }

    pub(crate) fn shape_piece(
        &self,
        pcm: &mut [u8],
        rate: u32,
        volume_db: Option<f32>,
        brightness: Option<f32>,
    ) {
        if let Some(volume_db) = volume_db {
            scale_volume(pcm, volume_db);
        }
        if let Some(amount) = brightness {
            crate::direction::shade(pcm, rate, amount);
        }
    }
}

/// Consecutive segments that share a tone, so a read hands only the acted
/// stretch to the emotion engine and keeps the rest with the chosen voice.
struct ActedRun {
    pcm: Vec<u8>,
    rate: u32,
    acted: Option<&'static str>,
    note: Option<String>,
}

struct Run {
    tone: Option<&'static str>,
    segments: Vec<crate::directive::Segment>,
}

fn runs_of(segments: &[crate::directive::Segment]) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for segment in segments {
        match runs.last_mut() {
            Some(run) if run.tone == segment.tone => run.segments.push(segment.clone()),
            _ => runs.push(Run {
                tone: segment.tone,
                segments: vec![segment.clone()],
            }),
        }
    }
    runs
}

/// An engine leads and trails with silence of its own. Left alone it makes the
/// read sound late; cut to 30 ms at each end it sounds right.
pub(crate) fn trim_edges(pcm: &mut Vec<u8>, rate: u32) {
    const THRESHOLD: u16 = 328;
    const KEEP_MS: usize = 30;
    let count = pcm.len() / 2;
    if count == 0 {
        return;
    }
    let loud = |index: usize| {
        i16::from_le_bytes([pcm[index * 2], pcm[index * 2 + 1]]).unsigned_abs() > THRESHOLD
    };
    let Some(first) = (0..count).find(|index| loud(*index)) else {
        return;
    };
    let last = (0..count).rev().find(|index| loud(*index)).unwrap_or(first);
    let margin = (rate as usize * KEEP_MS / 1000).min(count);
    let start = first.saturating_sub(margin);
    let end = (last + 1 + margin).min(count);
    *pcm = pcm[start * 2..end * 2].to_vec();
}

fn join_runs(parts: Vec<(Vec<u8>, u32)>, gap_ms: usize) -> (Vec<u8>, u32) {
    let rate = parts.iter().map(|part| part.1).max().unwrap_or(0);
    let mut audio: Vec<u8> = Vec::new();
    for (pcm, part_rate) in parts {
        let pcm = if part_rate == rate {
            pcm
        } else {
            resample(&pcm, part_rate, rate)
        };
        if !audio.is_empty() {
            audio.resize(audio.len() + (rate as usize * gap_ms / 1000) * 2, 0);
        }
        audio.extend_from_slice(&pcm);
    }
    (audio, rate)
}

/// Moves mono PCM16 between two nearby rates, which is what mixing an engine at
/// 24 kHz with one at 22.05 kHz needs. Cubic interpolation keeps the formants
/// that a straight line between samples smears.
pub(crate) fn resample(pcm: &[u8], from: u32, to: u32) -> Vec<u8> {
    if from == to || from == 0 || to == 0 {
        return pcm.to_vec();
    }
    let samples: Vec<f32> = pcm
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32)
        .collect();
    if samples.is_empty() {
        return Vec::new();
    }
    let step = from as f64 / to as f64;
    let count = (samples.len() as f64 / step) as usize;
    let at = |index: isize| -> f32 {
        let index = index.clamp(0, samples.len() as isize - 1) as usize;
        samples[index]
    };
    let mut out: Vec<u8> = Vec::with_capacity(count * 2);
    for index in 0..count {
        let position = index as f64 * step;
        let base = position.floor() as isize;
        let t = (position - base as f64) as f32;
        let (p0, p1, p2, p3) = (at(base - 1), at(base), at(base + 1), at(base + 2));
        let value = p1
            + 0.5
                * t
                * (p2 - p0
                    + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)));
        let sample = value.clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

/// What a read produced, and which engine acted the emotion in it, so the app
/// can say why the voice sounds the way it does. A note carries the reason a
/// run that asked for an emotion did not get one, and the words still play.
pub(crate) struct Read {
    pub(crate) pcm: Vec<u8>,
    pub(crate) rate: u32,
    pub(crate) acted: Option<&'static str>,
    pub(crate) note: Option<String>,
}

/// The sentence a designed voice reads once so an engine that acts an emotion
/// has a recording of it. Short, plain, and free of sounds a reader would hear.
const LANGUAGE_SAMPLE: &str = "This is my voice, and I am happy to read for you.";

fn sound_for(engine: &str, key: &str) -> Option<&'static str> {
    match engine {
        "omnivoice" => match key {
            "laughter" => Some("[laughter]"),
            "sigh" => Some("[sigh]"),
            "confirmation-en" => Some("[confirmation-en]"),
            "dissatisfaction-hnn" => Some("[dissatisfaction-hnn]"),
            "question-ah" => Some("[question-ah]"),
            "question-ei" => Some("[question-ei]"),
            "question-en" => Some("[question-en]"),
            "question-oh" => Some("[question-oh]"),
            "question-yi" => Some("[question-yi]"),
            "surprise-ah" => Some("[surprise-ah]"),
            "surprise-oh" => Some("[surprise-oh]"),
            "surprise-wa" => Some("[surprise-wa]"),
            "surprise-yo" => Some("[surprise-yo]"),
            _ => None,
        },
        "fish" => match key {
            "laughter" => Some("[laughing]"),
            "sigh" => Some("[sigh]"),
            "whisper" => Some("[whispering]"),
            _ => None,
        },
        _ => None,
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

/// A reference recording a cloning engine reads carries the silence its person
/// recorded with. The engine hears that silence as part of the voice, so the
/// wave is cut to the first and last sample that is clearly not silence. A
/// frame that is below 400 of 32768 counts as silence; a wave that cannot be
/// read, or that is all silence, comes back unchanged.
fn trimmed_reference(bytes: &[u8]) -> Vec<u8> {
    let Some((channels, start, end, riff_at, size_at)) = data_span(bytes) else {
        return bytes.to_vec();
    };
    let frame = 2_usize * channels.max(1);
    let frames = (end - start) / frame;
    if frames == 0 {
        return bytes.to_vec();
    }
    let loud = |at: usize| {
        let offset = start + at * frame;
        (0..channels.max(1)).any(|channel| {
            let sample =
                i16::from_le_bytes([bytes[offset + channel * 2], bytes[offset + channel * 2 + 1]]);
            sample.abs() >= 400
        })
    };
    let mut first = frames;
    for at in 0..frames {
        if loud(at) {
            first = at;
            break;
        }
    }
    if first == frames {
        return bytes.to_vec();
    }
    let mut last = first;
    for at in (first..frames).rev() {
        if loud(at) {
            last = at;
            break;
        }
    }
    if first == 0 && last + 1 == frames {
        return bytes.to_vec();
    }
    let kept = (last + 1 - first) * frame;
    let mut out = Vec::with_capacity(start + kept);
    out.extend_from_slice(&bytes[..start]);
    out.extend_from_slice(&bytes[start + first * frame..start + (last + 1) * frame]);
    let riff = (out.len() - 8) as u32;
    out[riff_at..riff_at + 4].copy_from_slice(&riff.to_le_bytes());
    out[size_at..size_at + 4].copy_from_slice(&(kept as u32).to_le_bytes());
    out
}

fn data_span(bytes: &[u8]) -> Option<(usize, usize, usize, usize, usize)> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut channels = 1usize;
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let name = &bytes[at..at + 4];
        let size = u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]])
            as usize;
        let body = at + 8;
        if body + size > bytes.len() {
            return None;
        }
        if name == b"fmt " && size >= 2 {
            channels = u16::from_le_bytes([bytes[body], bytes[body + 1]]).max(1) as usize;
        } else if name == b"data" {
            return Some((channels, body, body + size, 4, body - 4));
        }
        at = body + size + (size % 2);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(samples: &[i16], rate: u32) -> Vec<u8> {
        let pcm: Vec<u8> = samples
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect();
        crate::voices::wav(&pcm, rate)
    }

    #[test]
    fn silence_at_both_ends_comes_out_and_the_sizes_are_patched() {
        let mut samples = vec![0i16; 100];
        samples.extend([1_000i16; 50]);
        samples.extend([0i16; 100]);
        let cut = trimmed_reference(&wave(&samples, 16_000));
        assert!(cut.len() < wave(&samples, 16_000).len());
        let (_, start, end, riff_at, size_at) = data_span(&cut).expect("a wave");
        assert_eq!(end - start, 100);
        assert_eq!(
            u32::from_le_bytes([
                cut[riff_at],
                cut[riff_at + 1],
                cut[riff_at + 2],
                cut[riff_at + 3]
            ]),
            (cut.len() - 8) as u32
        );
        assert_eq!(
            u32::from_le_bytes([
                cut[size_at],
                cut[size_at + 1],
                cut[size_at + 2],
                cut[size_at + 3]
            ]),
            100
        );
    }

    #[test]
    fn an_all_silence_and_an_unreadable_wave_come_back_as_they_were() {
        let silence = wave(&[0i16; 50], 16_000);
        assert_eq!(trimmed_reference(&silence).len(), silence.len());
        let nothing = b"not a wave at all";
        assert_eq!(trimmed_reference(nothing).as_slice(), nothing);
    }

    #[test]
    fn a_recording_with_no_silence_is_not_rewritten() {
        let speech = wave(&[900i16; 50], 16_000);
        assert_eq!(trimmed_reference(&speech).len(), speech.len());
    }

    fn segment(text: &str, tone: Option<&'static str>) -> crate::directive::Segment {
        crate::directive::Segment {
            text: text.to_string(),
            speed: None,
            emotion: None,
            volume_db: None,
            brightness: None,
            pause_ms: 0,
            sound: None,
            tone,
        }
    }

    #[test]
    fn only_the_acted_stretches_become_a_run_of_their_own() {
        let segments = vec![
            segment("Good morning.", None),
            segment("What a day.", Some("excited")),
            segment("I am glad.", Some("excited")),
            segment("See you.", None),
        ];
        let runs = runs_of(&segments);
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].tone, None);
        assert_eq!(runs[0].segments.len(), 1);
        assert_eq!(runs[1].tone, Some("excited"));
        assert_eq!(runs[1].segments.len(), 2);
        assert_eq!(runs[2].tone, None);
    }

    #[test]
    fn a_plain_text_stays_one_run() {
        let segments = vec![segment("One.", None), segment("Two.", None)];
        let runs = runs_of(&segments);
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].segments.len(), 2);
    }

    #[test]
    fn two_rates_join_at_the_higher_one_with_a_gap() {
        let slow = vec![0u8; 2_205 * 2];
        let fast = vec![1u8; 2_400 * 2];
        let (audio, rate) = join_runs(vec![(slow, 22_050), (fast, 24_000)], 100);
        assert_eq!(rate, 24_000);
        assert_eq!(audio.len(), 2_400 * 3 * 2);
    }

    #[test]
    fn a_resampled_tone_keeps_its_length_and_its_edges() {
        let pcm: Vec<u8> = (0..2_205i16)
            .flat_map(|sample| (sample * 4).to_le_bytes())
            .collect();
        let up = resample(&pcm, 22_050, 24_000);
        assert_eq!(up.len(), 2_400 * 2);
        let same = resample(&pcm, 22_050, 22_050);
        assert_eq!(same, pcm);
    }

    #[test]
    fn the_silence_of_the_engine_loses_its_edges() {
        let mut pcm: Vec<u8> = Vec::new();
        for _ in 0..100 {
            pcm.extend_from_slice(&0i16.to_le_bytes());
        }
        for _ in 0..500 {
            pcm.extend_from_slice(&4_000i16.to_le_bytes());
        }
        for _ in 0..200 {
            pcm.extend_from_slice(&0i16.to_le_bytes());
        }
        trim_edges(&mut pcm, 1_000);
        assert_eq!(pcm.len(), 560 * 2, "30 ms at each end, nothing more");
        let quiet = vec![0u8; 400];
        let mut silence = quiet.clone();
        trim_edges(&mut silence, 1_000);
        assert_eq!(silence, quiet, "a failed take is left as it came");
    }

    #[test]
    fn only_the_engines_with_tokens_get_them() {
        assert_eq!(sound_for("omnivoice", "laughter"), Some("[laughter]"));
        assert_eq!(sound_for("omnivoice", "sigh"), Some("[sigh]"));
        assert_eq!(sound_for("omnivoice", "whisper"), None);
        assert_eq!(sound_for("omnivoice", "question-oh"), Some("[question-oh]"));
        assert_eq!(
            sound_for("omnivoice", "dissatisfaction-hnn"),
            Some("[dissatisfaction-hnn]")
        );
        assert_eq!(sound_for("fish", "laughter"), Some("[laughing]"));
        assert_eq!(sound_for("fish", "sigh"), Some("[sigh]"));
        assert_eq!(sound_for("fish", "whisper"), Some("[whispering]"));
        assert_eq!(sound_for("chatterbox", "laughter"), None);
        assert_eq!(sound_for("kokoro", "laughter"), None);
        assert_eq!(sound_for("piper", "sigh"), None);
    }
}
