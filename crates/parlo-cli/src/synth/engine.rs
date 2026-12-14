// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

mod status;
pub use status::status_of;

pub fn script_for(engine: &SynthSpec) -> PathBuf {
    if engine.id == "piper" {
        if let Ok(directory) = std::env::var("PARLO_PIPER_DIR") {
            return PathBuf::from(directory).join("serve.py");
        }
    }
    project_root().join(engine.sidecar).join("serve.py")
}

pub(crate) fn missing_adapter(engine: &SynthSpec, script: &Path) -> String {
    if engine.tune.is_some() {
        format!(
            "{} has no published checkpoint; its weights are private and the recipe is in docs/FINETUNE.md",
            engine.name
        )
    } else {
        format!(
            "the {} adapter is missing at {}",
            engine.id,
            script.display()
        )
    }
}

pub(crate) fn project_root() -> PathBuf {
    match std::env::var("PARLO_TTS_ROOT") {
        Ok(directory) => PathBuf::from(directory),
        Err(_) => Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
    }
}

pub(crate) fn voices_directory() -> PathBuf {
    crate::models::models_root()
}

pub struct Reference<'a> {
    pub file: &'a Path,
    pub language: &'a str,
}

pub(crate) fn models_with(engine: &SynthSpec, cloned: Option<(&str, &Reference<'_>)>) -> String {
    let mut rows: Vec<Value> = engine
        .voices
        .iter()
        .filter_map(|id| crate::registry::model(id))
        .filter_map(|spec| match spec.source {
            Source::Voice(file) => Some(json!({
                "id": spec.id,
                "file": file,
                "languages": spec.languages,
            })),
            Source::Preset(file, speaker) => Some(json!({
                "id": spec.id,
                "file": file,
                "languages": spec.languages,
                "speaker": speaker,
            })),
            _ => None,
        })
        .collect();
    if let (Some(id), Some(reference)) = (
        cloned.map(|(id, _)| id),
        cloned.map(|(_, reference)| reference),
    ) {
        let file = engine
            .voices
            .iter()
            .filter_map(|voice| crate::registry::model(voice))
            .find_map(|spec| match spec.source {
                Source::Voice(file) => Some(file),
                _ => None,
            })
            .unwrap_or(id);
        rows.push(json!({
            "id": id,
            "file": file,
            "languages": [reference.language],
            "reference": reference.file.display().to_string(),
            "cloned": true,
            "steps": crate::config::load().voice_steps,
            "guidance": crate::config::load().voice_guidance,
            "class_temperature": crate::config::load().voice_class_temperature,
            "audio_chunk": crate::config::load().voice_chunk,
        }));
    }
    Value::Array(rows).to_string()
}

pub(crate) fn engine_spec(id: &str) -> Result<&'static SynthSpec, String> {
    let engine = crate::registry::engine(id).ok_or_else(|| {
        let offered: Vec<&str> = crate::registry::SYNTHESIS
            .iter()
            .map(|engine| engine.id)
            .collect();
        format!(
            "there is no {id} speech engine in this build; it offers {}",
            offered.join(", ")
        )
    })?;
    if let Some(flag) = crate::registry::flag_for(engine.id) {
        if !crate::registry::enabled(engine) {
            return Err(format!(
                "the {} speech engine stays off until {flag}=1 is set",
                engine.id
            ));
        }
    }
    Ok(engine)
}

#[derive(Default)]
pub(crate) struct Slot {
    synth: Option<Arc<Synth>>,
    backoff: Backoff,
    used: Option<Instant>,
    declared: Option<String>,
}

pub(crate) fn needs_restart(running: Option<&str>, wanted: &str) -> bool {
    running.is_some_and(|declared| declared != wanted)
}

pub(crate) struct Resident {
    pub(crate) id: &'static str,
    pub(crate) bytes: u64,
    pub(crate) used: Instant,
}

pub(crate) static ENGINES: OnceLock<Mutex<HashMap<&'static str, Slot>>> = OnceLock::new();

pub(crate) fn engines() -> &'static Mutex<HashMap<&'static str, Slot>> {
    ENGINES.get_or_init(|| Mutex::new(HashMap::new()))
}

#[derive(Debug, Default)]
pub struct Backoff {
    failed: u32,
}

impl Backoff {
    pub fn attempt(&self) -> u32 {
        self.failed + 1
    }

    pub fn wait(&self) -> Option<Duration> {
        if self.failed >= MAX_ATTEMPTS {
            return None;
        }
        Some(delay(self.failed))
    }

    pub fn record(&mut self) {
        self.failed = (self.failed + 1).min(MAX_ATTEMPTS);
    }

    pub fn reset(&mut self) {
        self.failed = 0;
    }
}

pub(crate) fn delay(failed: u32) -> Duration {
    if failed == 0 {
        return Duration::ZERO;
    }
    let steps = 1u32 << (failed - 1).min(5);
    (FIRST_WAIT * steps).min(LAST_WAIT)
}

pub(crate) fn weight_of(engine: &SynthSpec, models: &[crate::models::Model]) -> u64 {
    models
        .iter()
        .filter(|model| model.installed && engine.voices.contains(&model.id))
        .map(|model| model.bytes)
        .sum()
}

pub(crate) fn reclaim_plan(
    residents: &[Resident],
    incoming: u64,
    budget: u64,
    now: Instant,
) -> Vec<&'static str> {
    let (idle, mut keep): (Vec<&Resident>, Vec<&Resident>) = residents
        .iter()
        .partition(|resident| now.duration_since(resident.used) >= IDLE);
    let mut released: Vec<&'static str> = idle.iter().map(|resident| resident.id).collect();
    if budget == 0 {
        return released;
    }
    keep.sort_by_key(|resident| resident.used);
    let mut total: u64 = keep.iter().map(|resident| resident.bytes).sum();
    for resident in keep {
        if total + incoming <= budget {
            break;
        }
        total = total.saturating_sub(resident.bytes);
        released.push(resident.id);
    }
    released
}

pub(crate) fn release_for(
    slots: &mut HashMap<&'static str, Slot>,
    incoming: &SynthSpec,
) -> Result<(), String> {
    if slots.values().all(|slot| slot.synth.is_none()) {
        return Ok(());
    }
    let models = crate::models::status();
    let residents: Vec<Resident> = slots
        .iter()
        .filter_map(|(id, slot)| {
            slot.synth.as_ref()?;
            if id == &incoming.id {
                return None;
            }
            let engine = crate::registry::engine(id)?;
            Some(Resident {
                id,
                bytes: weight_of(engine, &models),
                used: slot.used?,
            })
        })
        .collect();
    if residents.is_empty() {
        return Ok(());
    }
    let settings = crate::config::load();
    let report = crate::devices::detect();
    let preference = settings.engine_devices.get(incoming.id).map(String::as_str);
    let device = crate::devices::pick(incoming, &report, &settings.compute, preference);
    let budget = report.available(device.family);
    let wanted = weight_of(incoming, &models);
    for id in reclaim_plan(&residents, wanted, budget, Instant::now()) {
        let Some(slot) = slots.get_mut(id) else {
            continue;
        };
        slot.synth = None;
        slot.used = None;
        slot.declared = None;
        eprintln!(
            "released the {id} speech engine so {} fits in the {} of the {}",
            incoming.id,
            crate::devices::memory_label(budget),
            device.family.id()
        );
    }
    Ok(())
}

/// Releases every speech engine unused for `limit` and names the ones it let
/// go. A read aloud holds the slot lock while it runs, so this waits for it and
/// never stops an engine mid-sentence.
pub fn release_older_than(limit: Duration) -> Vec<String> {
    let Ok(mut slots) = engines().lock() else {
        return Vec::new();
    };
    let now = Instant::now();
    let mut released = Vec::new();
    for (id, slot) in slots.iter_mut() {
        if slot.synth.is_none() {
            continue;
        }
        let idle = slot.used.map(|used| now.duration_since(used));
        let past = idle.is_none_or(|idle| idle >= limit);
        if !past {
            continue;
        }
        slot.synth = None;
        slot.used = None;
        slot.declared = None;
        released.push(id.to_string());
    }
    released
}

pub fn release_except(keep: &str) -> Vec<String> {
    let Ok(mut slots) = engines().lock() else {
        return Vec::new();
    };
    let mut released = Vec::new();
    for (id, slot) in slots.iter_mut() {
        if *id == keep || slot.synth.is_none() {
            continue;
        }
        slot.synth = None;
        slot.used = None;
        slot.declared = None;
        released.push(id.to_string());
    }
    released
}

/// Keeps the `keep` most recently used speech engines and lets the rest go.
pub fn release_beyond(keep: usize) -> Vec<String> {
    let Ok(mut slots) = engines().lock() else {
        return Vec::new();
    };
    let mut residents: Vec<(Instant, &'static str)> = slots
        .iter()
        .filter(|(_, slot)| slot.synth.is_some())
        .map(|(id, slot)| (slot.used.unwrap_or_else(Instant::now), *id))
        .collect();
    residents.sort_by_key(|resident| std::cmp::Reverse(resident.0));
    let mut released = Vec::new();
    for (_, id) in residents.into_iter().skip(keep) {
        if let Some(slot) = slots.get_mut(id) {
            slot.synth = None;
            slot.used = None;
            slot.declared = None;
        }
        released.push(id.to_string());
    }
    released
}

/// The speech engines that sit in memory now, oldest first.
pub fn resident_report() -> Vec<String> {
    let Ok(slots) = engines().lock() else {
        return Vec::new();
    };
    let mut rows: Vec<(Instant, String)> = slots
        .iter()
        .filter(|(_, slot)| slot.synth.is_some())
        .map(|(id, slot)| (slot.used.unwrap_or_else(Instant::now), id.to_string()))
        .collect();
    rows.sort_by_key(|row| row.0);
    rows.into_iter().map(|row| row.1).collect()
}

/// The bytes the resident speech engines hold, as their installed weights.
pub fn resident_bytes() -> u64 {
    let Ok(slots) = engines().lock() else {
        return 0;
    };
    let models = crate::models::status();
    slots
        .iter()
        .filter_map(|(id, slot)| {
            slot.synth.as_ref()?;
            let engine = crate::registry::engine(id)?;
            Some(weight_of(engine, &models))
        })
        .sum()
}

/// The same read aloud, told which language to read in.
pub fn speak_as_in(
    engine: &str,
    text: &str,
    voice: &str,
    language: &str,
    speed: f32,
) -> Result<(Vec<u8>, u32), String> {
    speak_with(engine, text, voice, Some(speed), None, None, Some(language))
}

/// Reads at a pace and, when one is given, at a level of expression. A `None`
/// pace leaves it to the engine's own base instead of forcing 1.0 on it.
pub fn speak_paced(
    engine: &str,
    text: &str,
    voice: &str,
    speed: Option<f32>,
    emotion: Option<f32>,
) -> Result<(Vec<u8>, u32), String> {
    speak_with(engine, text, voice, speed, None, emotion, None)
}

/// The same paced read aloud, told which language to read in.
pub fn speak_paced_in(
    engine: &str,
    text: &str,
    voice: &str,
    language: Option<&str>,
    speed: Option<f32>,
    emotion: Option<f32>,
) -> Result<(Vec<u8>, u32), String> {
    speak_with(engine, text, voice, speed, None, emotion, language)
}

/// Reads a text in a voice described by words, through the engine that builds
/// one. A build with no design engine answers by naming the engines that would.
pub fn speak_designed(
    engine: &str,
    text: &str,
    design: &str,
    speed: Option<f32>,
) -> Result<(Vec<u8>, u32), String> {
    speak_designed_in(engine, text, design, None, speed, None)
}

pub fn speak_designed_in(
    engine: &str,
    text: &str,
    design: &str,
    language: Option<&str>,
    speed: Option<f32>,
    steps: Option<u32>,
) -> Result<(Vec<u8>, u32), String> {
    let spec = engine_spec(engine)?;
    if !spec.design {
        let offers: Vec<&str> = crate::registry::SYNTHESIS
            .iter()
            .filter(|engine| engine.design)
            .map(|engine| engine.id)
            .collect();
        return Err(format!(
            "the {} speech engine builds no voice from words; {} does",
            spec.id,
            offers.join(", ")
        ));
    }
    let design = design.trim();
    if design.is_empty() {
        return Err("a designed voice needs a description".to_string());
    }
    pool_run(engine, None, speed, None, |synth, wire, _, _, stretch| {
        synth.speak_designed_in(text, design, language, wire, stretch, steps)
    })
}

pub fn speak_cloned(
    engine: &str,
    text: &str,
    voice: &str,
    speed: f32,
    reference: &Path,
    language: &str,
) -> Result<(Vec<u8>, u32), String> {
    speak_with(
        engine,
        text,
        voice,
        Some(speed),
        Some((
            voice,
            &Reference {
                file: reference,
                language,
            },
        )),
        None,
        Some(language),
    )
}

/// The same read in a cloned voice, at a step count an engine that makes a
/// voice in steps can follow. Other engines ignore the field.
#[allow(clippy::too_many_arguments)]
pub fn speak_cloned_at(
    engine: &str,
    text: &str,
    voice: &str,
    speed: f32,
    reference: &Path,
    language: &str,
    steps: Option<u32>,
) -> Result<(Vec<u8>, u32), String> {
    let held = Reference {
        file: reference,
        language,
    };
    pool_run(
        engine,
        Some((voice, &held)),
        Some(speed),
        None,
        |synth, wire, _, _, _| {
            synth.speak_with_id_in_at(
                synth.next_request_id(),
                text,
                voice,
                Some(language),
                wire,
                None,
                steps,
            )
        },
    )
}

/// A text read in the emotion an engine acts, in the voice of a reference
/// recording, so the same speaker comes back with another delivery.
pub fn speak_toned(
    engine: &str,
    text: &str,
    voice: &str,
    tone: &str,
    reference: &Path,
    language: &str,
) -> Result<(Vec<u8>, u32), String> {
    let held = Reference {
        file: reference,
        language,
    };
    pool_run(
        engine,
        Some((voice, &held)),
        None,
        None,
        |synth, _, _, _, _| {
            synth.speak_toned_in(synth.next_request_id(), text, voice, Some(language), tone)
        },
    )
}

/// Loads the engine an acted read will use, in the voice of a reference
/// recording it will hold, so the first read finds the model already warm.
pub fn warm_toned(
    engine: &str,
    voice: &str,
    reference: &Path,
    language: &str,
) -> Result<(), String> {
    let held = Reference {
        file: reference,
        language,
    };
    pool_run(
        engine,
        Some((voice, &held)),
        None,
        None,
        |synth, _, _, _, _| synth.load_in(synth.next_request_id(), Some(voice)),
    )
}

pub(crate) fn speak_with(
    engine: &str,
    text: &str,
    voice: &str,
    speed: Option<f32>,
    cloned: Option<(&str, &Reference<'_>)>,
    emotion: Option<f32>,
    language: Option<&str>,
) -> Result<(Vec<u8>, u32), String> {
    pool_run(
        engine,
        cloned,
        speed,
        emotion,
        |synth, wire, expression, walk, stretch| {
            synth.speak_all_in(text, voice, language, wire, expression, walk, stretch)
        },
    )
}

/// The same read aloud, handed over one part at a time, for a client that starts
/// playing before the last sentence is made.
pub fn speak_each(
    engine: &str,
    text: &str,
    voice: &str,
    speed: Option<f32>,
    emotion: Option<f32>,
    on_part: PartSink<'_>,
) -> Result<u32, String> {
    pool_run(
        engine,
        None,
        speed,
        emotion,
        |synth, wire, expression, walk, stretch| {
            synth.speak_each(text, voice, wire, expression, walk, stretch, on_part)
        },
    )
}

/// Starts the engine a voice needs, keeps it warm, and runs one reading on it.
pub(crate) fn pool_run<T>(
    engine: &str,
    cloned: Option<(&str, &Reference<'_>)>,
    speed: Option<f32>,
    emotion: Option<f32>,
    run: impl FnOnce(&Synth, Option<f32>, Expression, bool, Option<f32>) -> Result<T, String>,
) -> Result<T, String> {
    let spec = engine_spec(engine)?;
    if let Some(pace) = speed {
        speed_policy(spec, pace)?;
    }
    let (wire_speed, stretch) = match (spec.speed, speed) {
        (crate::registry::Speed::Stretched, Some(pace)) => (None, Some(pace)),
        (_, pace) => (pace, None),
    };
    if let Some(level) = emotion {
        if !(0.0..=2.0).contains(&level) {
            return Err("the emotion must be between 0.0 and 2.0".to_string());
        }
    }
    let expression = match emotion {
        None => Expression::None,
        Some(level) if spec.emotion => Expression::Level(level),
        Some(level) => Expression::Shape(level),
    };
    let declared = models_with(spec, cloned);
    let synth = {
        let mut slots = engines()
            .lock()
            .map_err(|_| "the speech engines are unavailable".to_string())?;
        release_for(&mut slots, spec)?;
        let slot = slots.entry(spec.id).or_default();
        if needs_restart(slot.declared.as_deref(), &declared) {
            slot.synth = None;
            slot.declared = None;
            eprintln!(
                "the {} speech engine restarts so it can declare the voice that was asked for",
                spec.id
            );
        }
        if slot.synth.is_none() {
            let Some(wait) = slot.backoff.wait() else {
                return Err(format!(
                    "the {} speech engine stopped {MAX_ATTEMPTS} times in a row; check that {} starts, then try again",
                    spec.id, spec.name
                ));
            };
            let attempt = slot.backoff.attempt();
            if !wait.is_zero() {
                eprintln!(
                    "the {} speech engine stopped; attempt {attempt} of {MAX_ATTEMPTS} in {} ms",
                    spec.id,
                    wait.as_millis()
                );
                thread::sleep(wait);
            }
            let extra = [
                ("PARLO_TTS_MODELS", declared.clone()),
                ("PARLO_TTS_ENGINE", spec.id.to_string()),
            ];
            let script = script_for(spec);
            if !script.is_file() {
                return Err(missing_adapter(spec, &script));
            }
            match Synth::start_with(&script, &voices_directory(), &extra) {
                Ok(synth) => {
                    slot.synth = Some(Arc::new(synth));
                    slot.used = Some(Instant::now());
                    slot.declared = Some(declared.clone());
                }
                Err(error) => {
                    slot.backoff.record();
                    return Err(error);
                }
            }
        }
        let Some(synth) = slot.synth.as_ref().cloned() else {
            return Err("the speech engine did not start".to_string());
        };
        slot.used = Some(Instant::now());
        synth
    };
    let outcome = run(
        synth.as_ref(),
        wire_speed,
        expression,
        spec.speed.accepts(),
        stretch,
    );
    {
        let mut slots = engines().lock().ok();
        if let Some(slots) = slots.as_mut() {
            if let Some(slot) = slots.get_mut(spec.id) {
                if slot
                    .synth
                    .as_ref()
                    .is_some_and(|current| Arc::ptr_eq(current, &synth))
                {
                    if outcome.is_err() && synth.is_dead() {
                        slot.synth = None;
                        slot.declared = None;
                        slot.backoff.record();
                    } else if outcome.is_ok() {
                        slot.backoff.reset();
                        slot.used = Some(Instant::now());
                    }
                }
            }
        }
    }
    outcome
}
