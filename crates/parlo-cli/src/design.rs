// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::registry;

pub const AXES: &str = "age, gender, pace and timbre";

/// The most an engine that designs a voice accepts as a description.
pub const MAX_INSTRUCTION: usize = 600;

const AGES: &[&str] = &["young", "adult", "older"];
const GENDERS: &[&str] = &["low", "middle", "high"];
const PACES: &[&str] = &["slow", "steady", "brisk"];
const TIMBRES: &[&str] = &["warm", "clear", "bright"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Words {
    pub age: String,
    pub gender: String,
    pub pace: String,
    pub timbre: String,
    #[serde(default)]
    pub accent: String,
}

impl Default for Words {
    fn default() -> Self {
        Words {
            age: "adult".to_string(),
            gender: "middle".to_string(),
            pace: "steady".to_string(),
            timbre: "clear".to_string(),
            accent: String::new(),
        }
    }
}

impl Words {
    pub fn set(&mut self, axis: &str, value: &str) -> Result<(), String> {
        let value = value.trim().to_ascii_lowercase();
        if axis == "accent" {
            if value.is_empty() {
                return Err("accent cannot be empty".to_string());
            }
            self.accent = value;
            return Ok(());
        }
        let (slot, allowed) = match axis {
            "age" => (&mut self.age, AGES),
            "gender" => (&mut self.gender, GENDERS),
            "pace" => (&mut self.pace, PACES),
            "timbre" => (&mut self.timbre, TIMBRES),
            _ => {
                return Err(format!(
                    "there is no {axis} to choose; the words are {AXES} and accent"
                ))
            }
        };
        if !allowed.contains(&value.as_str()) {
            return Err(format!(
                "{axis} is one of {}, not \"{value}\"",
                allowed.join(", ")
            ));
        }
        *slot = value;
        Ok(())
    }

    pub fn speed(&self) -> f32 {
        match self.pace.as_str() {
            "slow" => 0.85,
            "brisk" => 1.15,
            _ => 1.0,
        }
    }

    fn pitch(&self) -> &'static str {
        match self.gender.as_str() {
            "low" => "low-pitched",
            "high" => "high-pitched",
            _ => "mid-pitched",
        }
    }

    fn tempo(&self) -> &'static str {
        match self.pace.as_str() {
            "slow" => "slowly",
            "brisk" => "fairly quickly",
            _ => "at a steady pace",
        }
    }

    /// The same words as one sentence, in the form a design engine reads: an
    /// engine that builds a voice from words takes this, and one that cannot
    /// falls back to the catalogue voice beside it.
    pub fn instruction(&self, language: &str) -> String {
        let article = match self.age.as_str() {
            "adult" | "older" => "An",
            _ => "A",
        };
        let mut sentence = format!(
            "{article} {}, {}, {} voice, speaking {} {}",
            self.age,
            self.timbre,
            self.pitch(),
            language_name(language),
            self.tempo()
        );
        if !self.accent.is_empty() {
            sentence.push_str(&format!(", with a {} accent", self.accent));
        }
        sentence.push('.');
        sentence
    }
}

/// The name a design engine reads, because a model trained on English words
/// does better with `European Portuguese` than with `pt-pt`.
fn language_name(language: &str) -> &str {
    match language.to_ascii_lowercase().as_str() {
        "pt" | "pt-pt" => "European Portuguese",
        "pt-br" => "Brazilian Portuguese",
        "en" | "en-us" | "en-gb" => "English",
        "es" | "es-es" => "Spanish",
        "fr" | "fr-fr" => "French",
        "de" | "de-de" => "German",
        "it" | "it-it" => "Italian",
        "nl" => "Dutch",
        "pl" => "Polish",
        "ru" => "Russian",
        "tr" => "Turkish",
        "ar" => "Arabic",
        "hi" => "Hindi",
        "ja" => "Japanese",
        "ko" => "Korean",
        "zh" => "Chinese",
        other => Box::leak(other.to_string().into_boxed_str()),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub language: String,
    pub engine: String,
    pub voice: String,
    pub speed: f32,
    /// The same words as one sentence a design engine reads. Empty in a file
    /// written before the engines existed, and filled in when it is read.
    #[serde(default)]
    pub instruction: String,
    pub words: Words,
}

pub fn design(name: &str, language: &str, words: &Words) -> Result<Preset, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("a preset needs a name between 1 and 40 characters".to_string());
    }
    let language = language.trim().to_ascii_lowercase().replace('_', "-");
    let (engine, voice) = catalogue_voice(&language)?;
    let instruction = words.instruction(&language);
    Ok(Preset {
        name: name.to_string(),
        language,
        engine: engine.to_string(),
        voice: voice.to_string(),
        speed: words.speed(),
        instruction,
        words: words.clone(),
    })
}

pub fn note(preset: &Preset) -> String {
    note_with(preset, crate::voice::design_engine())
}

pub fn note_with(preset: &Preset, engine: Option<&registry::SynthSpec>) -> String {
    let render = match engine {
        Some(engine) => format!(
            "{} ({}) designs the voice from those words, {}",
            engine.name,
            engine.id,
            if engine.commercial {
                "commercial use ok"
            } else {
                "non commercial"
            }
        ),
        None => format!(
            "No engine here designs a voice until PARLO_TTS_DESIGN=1 turns on voxcpm (VoxCPM2) and cosyvoice (CosyVoice-2 Instruct), both Apache-2.0; until then the preset reads with {} {} at {:.2} speed",
            preset.engine, preset.voice, preset.speed
        ),
    };
    format!(
        "The words it sends are \"{}\" {}",
        preset.instruction, render
    )
}

/// A preset can carry words of its own instead of the four axes, which is what
/// the reference calls a free description.
pub fn set_instruction(preset: &mut Preset, text: &str) -> Result<(), String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("an instruction cannot be empty".to_string());
    }
    if text.chars().count() > MAX_INSTRUCTION {
        return Err(format!(
            "the instruction is longer than {MAX_INSTRUCTION} characters, which is more than a voice needs"
        ));
    }
    preset.instruction = text.to_string();
    Ok(())
}

fn installed(model: &registry::ModelSpec) -> bool {
    match model.source {
        registry::Source::Voice(file) => crate::config::data_root()
            .join("models")
            .join(file)
            .is_file(),
        _ => false,
    }
}

fn base(language: &str) -> &str {
    language.split('-').next().unwrap_or("")
}

/// The engine and voice a language reads with when nothing is designed:
/// the fallback the design page offers and a preset falls back to.
pub fn catalogue_voice(language: &str) -> Result<(&'static str, &'static str), String> {
    let code = base(language);
    let mut read: Vec<&'static str> = Vec::new();
    let mut stood_in: Option<(&'static str, &'static str)> = None;
    for engine in registry::SYNTHESIS {
        if registry::flag_for(engine.id).is_some() && !registry::enabled(engine) {
            continue;
        }
        for id in engine.voices {
            let Some(model) = registry::MODELS.iter().find(|model| model.id == *id) else {
                continue;
            };
            for tag in model.languages {
                if !read.contains(tag) {
                    read.push(tag);
                }
            }
            if model.languages.contains(&code) {
                // A voice whose weights are already here reads now; one that
                // would have to be downloaded first is only the stand in.
                if installed(model) {
                    return Ok((engine.id, id));
                }
                if stood_in.is_none() {
                    stood_in = Some((engine.id, id));
                }
            }
        }
    }
    if let Some(choice) = stood_in {
        return Ok(choice);
    }
    read.sort_unstable();
    Err(format!(
        "no voice in this build reads {language}; it reads {}",
        read.join(", ")
    ))
}

pub fn path(root: &Path) -> PathBuf {
    root.join("voice-presets.json")
}

pub fn load(root: &Path) -> Result<Vec<Preset>, String> {
    let file = path(root);
    if !file.is_file() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(&file)
        .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
    let mut presets: Vec<Preset> = serde_json::from_str(&text).map_err(|_| {
        format!(
            "{} is not a readable preset file; move it away and design again",
            file.display()
        )
    })?;
    for preset in &mut presets {
        if preset.instruction.trim().is_empty() {
            preset.instruction = preset.words.instruction(&preset.language);
        }
    }
    presets.sort_by_key(|preset| preset.name.to_lowercase());
    Ok(presets)
}

pub fn keep(root: &Path, preset: &Preset) -> Result<(), String> {
    let mut presets = load(root)?;
    if presets
        .iter()
        .any(|item| item.name.to_lowercase() == preset.name.to_lowercase())
    {
        return Err(format!(
            "\"{}\" is already a preset; remove it first or pick another name",
            preset.name
        ));
    }
    presets.push(preset.clone());
    write(root, &presets)
}

pub fn remove(root: &Path, name: &str) -> Result<(), String> {
    let name = name.trim();
    let mut presets = load(root)?;
    let before = presets.len();
    presets.retain(|item| item.name.to_lowercase() != name.to_lowercase());
    if presets.len() == before {
        return Err(format!("there is no preset called \"{name}\""));
    }
    write(root, &presets)
}

fn write(root: &Path, presets: &[Preset]) -> Result<(), String> {
    fs::create_dir_all(root)
        .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
    let file = path(root);
    let temporary = file.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(presets)
        .map_err(|error| format!("cannot write the presets: {error}"))?;
    fs::write(&temporary, text)
        .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
    fs::rename(&temporary, &file)
        .map_err(|error| format!("cannot keep {}: {error}", file.display()))
}

pub fn command(args: &[String]) -> Result<(), String> {
    let root = crate::config::data_root();
    match args.first().map(String::as_str) {
        Some("design") => create(&root, &args[1..]),
        Some("record") => record(&root, &args[1..]),
        Some("say") => say(&root, &args[1..]),
        Some("check") => {
            let path = args
                .get(1)
                .ok_or("name the recording to check, as parlo voice check ana.wav")?;
            let report = crate::profiles::check(Path::new(path))?;
            println!("{}", report.line());
            Ok(())
        }
        Some("profiles") => list_profiles(&root),
        Some("forget") => {
            let name = args
                .get(1)
                .ok_or("name the profile to forget, as parlo voice forget \"Ana\"")?;
            let profile = crate::profiles::forget(&root, name)?;
            println!(
                "forgot the voice profile \"{}\" and deleted its reference",
                profile.name
            );
            Ok(())
        }
        Some("setup") => crate::setup::command(&args[1..]),
        Some("switch") => crate::licence::command(&args[1..]),
        Some("presets") => list(&root),
        Some("remove") => {
            let name = args
                .get(1)
                .ok_or("name the preset to remove, as parlo voice remove \"Warm Ana\"")?;
            remove(&root, name.as_str())?;
            println!("removed the preset \"{}\"", name.trim());
            Ok(())
        }
        Some(other) => Err(format!(
            "there is no voice {other} command; it offers record, check, profiles, forget, say, design, setup, switch, presets and remove"
        )),
        None => Err(
            "say what to do with a voice: parlo voice record ana.wav --name Ana, parlo voice profiles, or parlo voice design \"Warm Ana\" --language pt"
                .to_string(),
        ),
    }
}

fn create(root: &Path, args: &[String]) -> Result<(), String> {
    let mut name = String::new();
    let mut language = crate::config::load().to;
    let mut words = Words::default();
    let mut instruction = None;
    let mut say = None;
    let mut out = PathBuf::from("design.wav");
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--language" | "--age" | "--gender" | "--pace" | "--timbre" | "--accent"
            | "--instruction" | "--say" | "--out" => {
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| format!("{argument} needs a value"))?;
                match argument {
                    "--language" => language = value.clone(),
                    "--instruction" => instruction = Some(value.clone()),
                    "--say" => say = Some(value.clone()),
                    "--out" => out = PathBuf::from(value),
                    axis => words.set(&axis[2..], value.as_str())?,
                }
                index += 2;
            }
            other if other.starts_with("--") => {
                return Err(format!(
                    "there is no {other} flag; design takes --language, --age, --gender, --pace, --timbre, --accent, --instruction, --say and --out"
                ))
            }
            other => {
                if !name.is_empty() {
                    return Err(format!(
                        "a preset takes one name, and it already has \"{name}\""
                    ));
                }
                name = other.to_string();
                index += 1;
            }
        }
    }
    let mut preset = design(&name, &language, &words)?;
    if let Some(words) = instruction.as_deref() {
        set_instruction(&mut preset, words)?;
    }
    keep(root, &preset)?;
    println!(
        "{} for {}, at {:.2} speed through {} {}",
        preset.name, preset.language, preset.speed, preset.engine, preset.voice
    );
    println!("{}", note(&preset));
    if let Some(body) = say.as_deref() {
        let body = body.trim();
        if body.is_empty() {
            return Err("--say needs the sentence to read".to_string());
        }
        render(&preset, body, &out)?;
    }
    Ok(())
}

fn render(preset: &Preset, text: &str, out: &Path) -> Result<(), String> {
    render_with(preset, text, out, crate::voice::design_engine())
}

/// The words go to the engine as a description, and what comes back is a wave
/// beside a record of the words, the engine and the licence they were made
/// under. An engine that designs nothing is a named refusal, never silence.
fn render_with(
    preset: &Preset,
    text: &str,
    out: &Path,
    engine: Option<&'static registry::SynthSpec>,
) -> Result<(), String> {
    let engine = engine.ok_or_else(no_design_engine)?;
    let (pcm16, rate) =
        crate::synth::speak_designed(engine.id, text, &preset.instruction, Some(preset.speed))?;
    if pcm16.is_empty() {
        return Err(format!("{} produced no audio", engine.name));
    }
    let samples: Vec<f32> = pcm16
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32_768.0)
        .collect();
    let peak = samples
        .iter()
        .fold(0.0_f32, |loudest, sample| loudest.max(sample.abs()));
    let seconds = samples.len() as f32 / rate as f32;
    let format = parlo_core::AudioFormat::mono(rate).map_err(|error| error.to_string())?;
    let wav = parlo_core::wav::write_pcm16(&parlo_core::Wav { format, samples });
    fs::write(out, &wav).map_err(|error| format!("cannot write {}: {error}", out.display()))?;
    println!(
        "{} designed the voice for \"{}\"",
        engine.name, preset.instruction
    );
    println!(
        "wrote {} ({:.2} s at {} Hz, loudest sample {:.2})",
        out.display(),
        seconds,
        rate,
        peak
    );
    let metadata = serde_json::json!({
        "preset": preset.name,
        "engine": engine.id,
        "licence": engine.licence,
        "instruction": preset.instruction,
        "language": preset.language,
        "speed": preset.speed,
        "seconds": seconds,
        "rate": rate,
        "peak": peak,
    });
    let sidecar = out.with_extension("json");
    fs::write(
        &sidecar,
        serde_json::to_string_pretty(&metadata).unwrap_or_else(|_| metadata.to_string()),
    )
    .map_err(|error| format!("cannot write {}: {error}", sidecar.display()))?;
    println!(
        "the words and the engine are written beside it in {}",
        sidecar.display()
    );
    Ok(())
}

fn no_design_engine() -> String {
    "voice design needs an engine this build can run: voxcpm (VoxCPM2) and cosyvoice (CosyVoice-2 Instruct) are Apache-2.0, and PARLO_TTS_DESIGN=1 turns them on; without one a preset is only words".to_string()
}

fn record(root: &Path, args: &[String]) -> Result<(), String> {
    let mut reference = None;
    let mut name = String::new();
    let mut language = crate::config::load().to;
    let mut transcript = String::new();
    let mut licence = String::new();
    let mut consent = String::new();
    let mut portrait = None;
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--name" | "--language" | "--transcript" | "--licence" | "--consent"
            | "--portrait" => {
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| format!("{argument} needs a value"))?;
                match argument {
                    "--name" => name = value.clone(),
                    "--language" => language = value.clone(),
                    "--transcript" => transcript = value.clone(),
                    "--licence" => licence = value.clone(),
                    "--consent" => consent = value.clone(),
                    _ => portrait = Some(value.clone()),
                }
                index += 2;
            }
            other if other.starts_with("--") => {
                return Err(format!(
                    "there is no {other} flag; record takes --name, --language, --transcript, --licence, --consent and --portrait"
                ))
            }
            other => {
                if reference.is_some() {
                    return Err("a profile takes one recording".to_string());
                }
                reference = Some(other.to_string());
                index += 1;

            }
        }
    }
    let reference = reference.ok_or(
        "name the recording, as parlo voice record ana.wav --name Ana --transcript \"what it says\" --licence \"recorded by me\" --consent \"I agree\"",
    )?;
    if name.trim().is_empty() {
        return Err("--name says what to call the profile".to_string());
    }
    let profile = crate::profiles::create(
        root,
        Path::new(&reference),
        portrait.as_deref().map(Path::new),
        &crate::profiles::Draft {
            name,
            language,
            transcript,
            licence,
            consent,
        },
    )?;
    println!(
        "saved \"{}\" for {}, {:.1} s of reference at {} Hz",
        profile.name, profile.language, profile.seconds, profile.rate
    );
    println!(
        "the reference is kept in {} and the consent is written with it",
        profile.id
    );
    Ok(())
}

fn say(root: &Path, args: &[String]) -> Result<(), String> {
    let mut text = String::new();
    let mut script = None;
    let mut profile = None;
    let mut voice = None;
    let mut language = None;
    let mut out = PathBuf::from("narration.wav");
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--script" | "--profile" | "--voice" | "--language" | "--out" => {
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| format!("{argument} needs a value"))?;
                match argument {
                    "--script" => script = Some(PathBuf::from(value)),
                    "--profile" => profile = Some(value.clone()),
                    "--voice" => voice = Some(value.clone()),
                    "--language" => language = Some(value.clone()),
                    _ => out = PathBuf::from(value),
                }
                index += 2;
            }
            other if other.starts_with("--") => {
                return Err(format!(
                    "there is no {other} flag; say takes --script, --profile, --voice, --language and --out"
                ))
            }
            other => {
                if !text.is_empty() {
                    return Err("a narration takes one piece of text, or --script FILE".to_string());
                }
                text = other.to_string();
                index += 1;
            }
        }
    }
    let body = match (script.as_deref(), text.is_empty()) {
        (Some(path), _) => fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?,
        (None, false) => text,
        (None, true) => {
            return Err(
                "say what to read, as parlo voice say \"uma frase\" or parlo voice say --script notes.txt"
                    .to_string(),
            )
        }
    };
    let held = match profile {
        Some(name) => {
            let wanted = name.trim().to_lowercase();
            let found = crate::profiles::load(root)?
                .into_iter()
                .find(|profile| profile.id == wanted || profile.name.to_lowercase() == wanted)
                .ok_or_else(|| {
                    format!(
                        "there is no voice profile called \"{name}\"; parlo voice profiles lists them"
                    )
                })?;
            Some(found)
        }
        None => None,
    };
    let language = match &held {
        Some(profile) => profile.language.clone(),
        None => language.unwrap_or_else(|| crate::config::load().from),
    };
    let profile_name = held.as_ref().map(|profile| profile.name.clone());
    let cloned = match &held {
        Some(profile) => match crate::voice::cloner(&profile.language) {
            Ok(cloner) => Some(crate::clone::Voice::from_profile(
                profile,
                &crate::profiles::folder(root, &profile.id).join(&profile.reference),
                &cloner,
            )),
            Err(reason) => {
                println!(
                    "profile \"{}\" chose the language; {reason}; this run reads the text with a catalogue voice instead",
                    profile.name
                );
                None
            }
        },
        None => None,
    };
    let request = crate::narration::Request {
        text: body,
        language: language.clone(),
        voice: voice.clone(),
        profile: profile_name.clone(),
        cloning: cloned.as_ref().map(|voice| voice.engine_name.to_string()),
        reference: None,
        licence: cloned.as_ref().and_then(|voice| voice.licence()),
    };
    use crate::narration::Engine as _;

    let engine = crate::narration::Pocket;
    let summary = match &cloned {
        Some(voice) => crate::narration::narrate(voice, &request, &out)?,
        None => crate::narration::narrate(&engine, &request, &out)?,
    };
    let through = cloned
        .as_ref()
        .map(|voice| voice.engine_name)
        .unwrap_or_else(|| engine.name());
    println!("voice {} for {language} through {through}", summary.voice);
    match &cloned {
        Some(_) => println!(
            "cloned the voice from the profile reference in {:.2} s",
            summary.timing.condition
        ),
        None => println!(
            "loaded the model in {:.2} s, conditioned the voice in {:.2} s, generated in {:.2} s",
            summary.timing.load, summary.timing.condition, summary.timing.generate
        ),
    }
    println!(
        "wrote {} ({:.2} s at {} Hz, loudest sample {:.2}, speech in {:.0}% of it)",
        out.display(),
        summary.seconds,
        summary.rate,
        summary.peak,
        summary.speech * 100.0
    );
    let cloning = match (&cloned, &profile_name) {
        (Some(cloned), Some(name)) => {
            println!(
                "profile \"{name}\" cloned through {}, and the wave says so",
                cloned.engine_name
            );
            cloned.note()
        }
        (None, Some(name)) => {
            println!(
                "profile \"{name}\" chose the language; {}",
                crate::narration::skipped_cloning()
            );
            crate::narration::skipped_cloning().to_string()
        }
        _ => String::new(),
    };
    let licence = cloned.as_ref().and_then(|voice| voice.licence());
    let metadata = serde_json::json!({
        "engine": through,
        "voice": summary.voice,
        "language": language,
        "profile": profile_name,
        "cloning": cloning,
        "licence": licence,
        "seconds": summary.seconds,
        "rate": summary.rate,
        "peak": summary.peak,
        "speech": summary.speech,
        "load": summary.timing.load,
        "condition": summary.timing.condition,
        "generate": summary.timing.generate,
    });
    let sidecar = out.with_extension("json");
    fs::write(
        &sidecar,
        serde_json::to_string_pretty(&metadata).unwrap_or_else(|_| metadata.to_string()),
    )
    .map_err(|error| format!("cannot write {}: {error}", sidecar.display()))?;
    println!(
        "the wave itself says it is synthetic narration, with the engine, the voice and the language inside it"
    );
    println!("the run is written beside it in {}", sidecar.display());
    Ok(())
}

fn list_profiles(root: &Path) -> Result<(), String> {
    let profiles = crate::profiles::load(root)?;
    if profiles.is_empty() {
        println!(
            "no voice profiles yet; parlo voice record ana.wav --name Ana --transcript \"what it says\" --licence \"recorded by me\" --consent \"I agree\" makes one"
        );
        return Ok(());
    }
    for profile in profiles {
        println!(
            "{} for {}, {:.1} s of reference at {} Hz",
            profile.name, profile.language, profile.seconds, profile.rate
        );
        let cloning = match crate::voice::cloner(&profile.language) {
            Ok(cloner) => format!(
                "cloned through {} {}, {}",
                cloner.engine.name,
                cloner.model.id,
                if cloner.engine.commercial {
                    "commercial use ok"
                } else {
                    "non commercial"
                }
            ),
            Err(reason) => format!("not cloned yet: {reason}"),
        };
        println!("           {cloning}");
    }
    Ok(())
}

fn list(root: &Path) -> Result<(), String> {
    let presets = load(root)?;
    if presets.is_empty() {
        println!("no voice presets yet; parlo voice design \"Warm Ana\" --language pt makes one");
        return Ok(());
    }
    for preset in presets {
        println!(
            "{} for {}, {:.2} speed, {} {}",
            preset.name, preset.language, preset.speed, preset.engine, preset.voice
        );
        println!("           \"{}\"", preset.instruction);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("parlo-design-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn words(pairs: &[(&str, &str)]) -> Words {
        let mut words = Words::default();
        for (axis, value) in pairs {
            words.set(axis, value).unwrap();
        }
        words
    }

    #[test]
    fn the_pace_becomes_a_speed_every_engine_can_honour() {
        assert_eq!(words(&[("pace", "slow")]).speed(), 0.85);
        assert_eq!(words(&[("pace", "brisk")]).speed(), 1.15);
        assert_eq!(Words::default().speed(), 1.0);
    }

    #[test]
    fn a_value_outside_the_words_names_the_ones_it_accepts() {
        let mut words = Words::default();
        let refused = words.set("age", "ancient").unwrap_err();
        assert!(refused.contains("young, adult, older"), "{refused}");
        let refused = words.set("volume", "loud").unwrap_err();
        assert!(
            refused.contains("age, gender, pace and timbre"),
            "{refused}"
        );
    }

    #[test]
    fn a_language_nothing_reads_names_the_languages_that_are_read() {
        let refused = design("Mine", "tlh", &Words::default()).unwrap_err();
        assert!(
            refused.contains("It reads") || refused.contains("it reads"),
            "{refused}"
        );
        assert!(refused.contains("pt"), "{refused}");
    }

    #[test]
    fn a_design_picks_a_real_voice_and_carries_the_words_it_would_send() {
        let preset = design(
            "Warm Ana",
            "pt_PT",
            &words(&[("age", "older"), ("timbre", "warm"), ("accent", "lisbon")]),
        )
        .unwrap();
        assert_eq!(preset.language, "pt-pt");
        assert_eq!(preset.engine, "piper");
        assert!(
            preset.voice == "voice-pt" || preset.voice == "voice-br",
            "{} reads Portuguese",
            preset.voice
        );
        assert_eq!(
            preset.instruction,
            "An older, warm, mid-pitched voice, speaking European Portuguese at a steady pace, with a lisbon accent."
        );
        let note = note_with(&preset, None);
        assert!(note.contains("PARLO_TTS_DESIGN=1"), "{note}");
        assert!(note.contains(&preset.instruction), "{note}");
    }

    #[test]
    fn a_design_engine_is_named_where_it_will_render_the_words() {
        let preset = design("Mine", "pt", &words(&[("pace", "brisk")])).unwrap();
        let engine = registry::engine("voxcpm").expect("VoxCPM2 is in the registry");
        let note = note_with(&preset, Some(engine));
        assert!(note.contains("VoxCPM2"), "{note}");
        assert!(note.contains("commercial use ok"), "{note}");
        assert!(note.contains("fairly quickly"), "{note}");
    }

    #[test]
    fn a_preset_can_carry_words_of_its_own() {
        let mut preset = design("Mine", "pt", &Words::default()).unwrap();
        set_instruction(
            &mut preset,
            "  a tired radio host, close to the microphone  ",
        )
        .unwrap();
        assert_eq!(
            preset.instruction,
            "a tired radio host, close to the microphone"
        );
        assert!(set_instruction(&mut preset, "   ").is_err());
        let too_long = "a".repeat(MAX_INSTRUCTION + 1);
        let refused = set_instruction(&mut preset, &too_long).unwrap_err();
        assert!(refused.contains("600"), "{refused}");
        assert_eq!(
            preset.instruction,
            "a tired radio host, close to the microphone"
        );
    }

    #[test]
    fn a_preset_written_before_the_engines_gains_the_sentence_when_read() {
        let root = scratch("upgrade");
        fs::write(
            path(&root),
            r#"[{"name":"Old","language":"pt","engine":"piper","voice":"voice-pt","speed":0.85,"words":{"age":"young","gender":"low","pace":"brisk","timbre":"bright","accent":"porto"}}]"#,
        )
        .unwrap();
        let preset = load(&root).unwrap().remove(0);
        assert_eq!(
            preset.instruction,
            "A young, bright, low-pitched voice, speaking European Portuguese fairly quickly, with a porto accent."
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_render_without_a_design_engine_names_the_switch_and_writes_nothing() {
        let preset = design("Mine", "pt", &Words::default()).unwrap();
        let out = scratch("render").join("design.wav");
        let refused = render_with(&preset, "Bom dia.", &out, None).unwrap_err();
        assert!(refused.contains("PARLO_TTS_DESIGN=1"), "{refused}");
        assert!(
            refused.contains("voxcpm") && refused.contains("cosyvoice"),
            "{refused}"
        );
        assert!(!out.is_file(), "a refused render leaves no wave");
        fs::remove_dir_all(out.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_preset_is_saved_listed_and_removed() {
        let root = scratch("keep");
        let preset = design("Warm Ana", "pt", &Words::default()).unwrap();
        keep(&root, &preset).unwrap();
        assert_eq!(load(&root).unwrap(), vec![preset.clone()]);
        remove(&root, "warm ana").unwrap();
        assert!(load(&root).unwrap().is_empty());
        assert!(remove(&root, "warm ana").is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_same_name_twice_is_refused_whatever_its_case() {
        let root = scratch("duplicate");
        let preset = design("Warm Ana", "pt", &Words::default()).unwrap();
        keep(&root, &preset).unwrap();
        let refused = keep(&root, &preset).unwrap_err();
        assert!(refused.contains("already a preset"), "{refused}");
        let mut other = preset.clone();
        other.name = "warm ana".to_string();
        assert!(keep(&root, &other).is_err());
        assert_eq!(load(&root).unwrap().len(), 1);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_corrupt_file_is_named_instead_of_overwritten() {
        let root = scratch("corrupt");
        fs::write(path(&root), b"not json").unwrap();
        let refused = load(&root).unwrap_err();
        assert!(refused.contains("not a readable preset file"), "{refused}");
        assert!(keep(&root, &design("Mine", "pt", &Words::default()).unwrap()).is_err());
        assert_eq!(fs::read_to_string(path(&root)).unwrap(), "not json");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn no_file_yet_is_no_preset_yet() {
        let root = scratch("empty");
        assert!(load(&root).unwrap().is_empty());
        fs::remove_dir_all(&root).unwrap();
    }
}
