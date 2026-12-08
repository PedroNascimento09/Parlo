// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::{Path, PathBuf};

use parlo_core::gain;
use parlo_core::wav::{read_pcm16, write_pcm16};
use parlo_core::Wav;

pub const KINDS: &[&str] = &["normalise", "transcribe", "batch"];
pub const SOURCES: &[&str] = &["normalise", "transcribe"];

pub const DONE: &str = "done";
pub const NEEDS: &str = "needs setup";
pub const FAILED: &str = "failed";

#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Recipe {
    pub name: String,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
pub struct Step {
    pub kind: String,
    #[serde(default)]
    pub input: String,
    #[serde(default)]
    pub output: String,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub step: String,
    #[serde(default)]
    pub suffix: String,
    #[serde(default)]
    pub language: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub step: String,
    pub state: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub name: String,
    pub outcomes: Vec<Outcome>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RunError {
    Needs(String),
    Failed(String),
}

pub trait Steps {
    fn transcribe(&mut self, audio: &Path, language: &str) -> Result<String, RunError>;
}

impl Report {
    pub fn count(&self, state: &str) -> usize {
        self.outcomes
            .iter()
            .filter(|outcome| outcome.state == state)
            .count()
    }

    pub fn ok(&self) -> bool {
        self.outcomes.iter().all(|outcome| outcome.state == DONE)
    }

    pub fn first_problem(&self) -> Option<&Outcome> {
        self.outcomes.iter().find(|outcome| outcome.state != DONE)
    }
}

pub fn load(path: &Path) -> Result<Recipe, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let recipe: Recipe = serde_json::from_str(&text).map_err(|error| {
        format!(
            "{}: {error}; a recipe is a name and a list of steps",
            path.display()
        )
    })?;
    check(&recipe)?;
    Ok(recipe)
}

pub fn check(recipe: &Recipe) -> Result<(), String> {
    if recipe.name.trim().is_empty() {
        return Err("a recipe needs a name".to_string());
    }
    if recipe.steps.is_empty() {
        return Err(format!("recipe {} has no steps", recipe.name));
    }
    for (index, step) in recipe.steps.iter().enumerate() {
        let at = index + 1;
        if !KINDS.contains(&step.kind.as_str()) {
            return Err(format!(
                "step {at} of {} has kind {}, and a step is {}",
                recipe.name,
                step.kind,
                KINDS.join(", ")
            ));
        }
        if step.kind == "batch" {
            if step.folder.trim().is_empty() {
                return Err(format!(
                    "step {at} of {} batches a folder and names none",
                    recipe.name
                ));
            }
            if !SOURCES.contains(&step.step.as_str()) {
                return Err(format!(
                    "step {at} of {} batches {}, and a batch runs {} or {}",
                    recipe.name, step.step, SOURCES[0], SOURCES[1]
                ));
            }
            if !step.suffix.is_empty() && !step.suffix.starts_with('.') {
                return Err(format!(
                    "step {at} of {} has suffix {}, and a suffix starts with a dot",
                    recipe.name, step.suffix
                ));
            }
        } else if step.input.trim().is_empty() {
            return Err(format!(
                "step {at} of {} is {} and names no input",
                recipe.name, step.kind
            ));
        }
    }
    Ok(())
}

pub fn run(recipe: &Recipe, folder: &Path, steps: &mut dyn Steps) -> Report {
    let mut outcomes = Vec::new();
    for step in &recipe.steps {
        match step.kind.as_str() {
            "normalise" => outcomes.push(normalise(step, folder)),
            "transcribe" => outcomes.push(transcribe(step, folder, steps)),
            "batch" => outcomes.extend(batch(step, folder, steps)),
            other => outcomes.push(Outcome {
                step: other.to_string(),
                state: FAILED.to_string(),
                detail: format!("{} is not a step", other),
            }),
        }
    }
    Report {
        name: recipe.name.clone(),
        outcomes,
    }
}

fn at(folder: &Path, name: &str) -> PathBuf {
    let path = Path::new(name);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        folder.join(path)
    }
}

fn named(input: &Path, suffix: &str) -> PathBuf {
    input.with_extension(&suffix[1..])
}

fn normalise(step: &Step, folder: &Path) -> Outcome {
    let input = at(folder, &step.input);
    let output = if step.output.trim().is_empty() {
        named(&input, ".norm.wav")
    } else {
        at(folder, &step.output)
    };
    let label = format!("normalise {}", input.display());
    let wav = match fs::read(&input)
        .map_err(|error| format!("{}: {error}", input.display()))
        .and_then(|bytes| read_pcm16(&bytes).map_err(|error| error.to_string()))
    {
        Ok(wav) => wav,
        Err(error) => {
            return Outcome {
                step: label,
                state: FAILED.to_string(),
                detail: error,
            };
        }
    };
    if wav.samples.is_empty() {
        return Outcome {
            step: label,
            state: FAILED.to_string(),
            detail: "the wave has no samples".to_string(),
        };
    }
    let format = wav.format;
    let mut samples = wav.samples;
    let gain = gain::normalize(&mut samples);
    let bytes = write_pcm16(&Wav { format, samples });
    match fs::write(&output, bytes) {
        Ok(()) => Outcome {
            step: label,
            state: DONE.to_string(),
            detail: format!("{} (gain {gain:.2})", output.display()),
        },
        Err(error) => Outcome {
            step: label,
            state: FAILED.to_string(),
            detail: format!("{}: {error}", output.display()),
        },
    }
}

fn transcribe(step: &Step, folder: &Path, steps: &mut dyn Steps) -> Outcome {
    let input = at(folder, &step.input);
    let label = format!("transcribe {}", input.display());
    let language = if step.language.trim().is_empty() {
        "pt".to_string()
    } else {
        step.language.clone()
    };
    let text = match steps.transcribe(&input, &language) {
        Ok(text) => text,
        Err(RunError::Needs(reason)) => {
            return Outcome {
                step: label,
                state: NEEDS.to_string(),
                detail: reason,
            };
        }
        Err(RunError::Failed(reason)) => {
            return Outcome {
                step: label,
                state: FAILED.to_string(),
                detail: reason,
            };
        }
    };
    let output = if step.output.trim().is_empty() {
        named(&input, ".txt")
    } else {
        at(folder, &step.output)
    };
    match fs::write(&output, format!("{}\n", text.trim())) {
        Ok(()) => Outcome {
            step: label,
            state: DONE.to_string(),
            detail: format!(
                "{} ({} words)",
                output.display(),
                text.split_whitespace().count()
            ),
        },
        Err(error) => Outcome {
            step: label,
            state: FAILED.to_string(),
            detail: format!("{}: {error}", output.display()),
        },
    }
}

fn batch(step: &Step, folder: &Path, steps: &mut dyn Steps) -> Vec<Outcome> {
    let at_folder = at(folder, &step.folder);
    let suffix = if step.suffix.trim().is_empty() {
        if step.step == "transcribe" {
            ".txt".to_string()
        } else {
            ".norm.wav".to_string()
        }
    } else {
        step.suffix.clone()
    };
    let mut waves: Vec<PathBuf> = match fs::read_dir(&at_folder) {
        Ok(listing) => listing
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|extension| extension.to_str()) == Some("wav"))
            .collect(),
        Err(error) => {
            return vec![Outcome {
                step: format!("batch {}", at_folder.display()),
                state: FAILED.to_string(),
                detail: format!("{}: {error}", at_folder.display()),
            }];
        }
    };
    waves.sort();
    if waves.is_empty() {
        return vec![Outcome {
            step: format!("batch {}", at_folder.display()),
            state: FAILED.to_string(),
            detail: format!("no wave file in {}", at_folder.display()),
        }];
    }
    let mut outcomes = Vec::new();
    for wave in waves {
        let name = wave
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let inner = Step {
            kind: step.step.clone(),
            input: name.clone(),
            output: named(Path::new(&name), &suffix)
                .to_string_lossy()
                .to_string(),
            language: step.language.clone(),
            ..Step::default()
        };
        outcomes.push(if inner.kind == "transcribe" {
            transcribe(&inner, &at_folder, steps)
        } else {
            normalise(&inner, &at_folder)
        });
    }
    outcomes
}

struct Installed;

impl Steps for Installed {
    fn transcribe(&mut self, audio: &Path, language: &str) -> Result<String, RunError> {
        let stored = crate::config::load();
        std::env::set_var("PARLO_CASCADE_SOURCE", language);
        std::env::set_var("PARLO_CASCADE_TARGET", language);
        crate::inference::configure(&stored.stt).map_err(RunError::Needs)?;
        std::env::set_var("PARLO_CASCADE_DICTATE", "1");
        let engine = crate::build_engine(&stored.engine).map_err(RunError::Needs)?;
        let input = parlo_core::AudioFormat::mono(16_000)
            .map_err(|error| RunError::Failed(error.to_string()))?;
        let output = parlo_core::AudioFormat::mono(16_000)
            .map_err(|error| RunError::Failed(error.to_string()))?;
        let mut pipeline =
            parlo_core::Pipeline::new(parlo_core::PipelineConfig::new(input, output), engine)
                .map_err(|error| RunError::Needs(error.to_string()))?;
        let bytes = fs::read(audio)
            .map_err(|error| RunError::Failed(format!("{}: {error}", audio.display())))?;
        let wav = read_pcm16(&bytes).map_err(|error| RunError::Failed(error.to_string()))?;
        if wav.format.channels() != 1 || wav.format.sample_rate() != 16_000 {
            return Err(RunError::Failed(
                "a transcription needs a 16 kHz mono wave".to_string(),
            ));
        }
        let mut segments = Vec::new();
        let mut error = None;
        for piece in pipeline.push(&wav.samples) {
            if let Some(text) = piece.transcript {
                segments.push(text);
            }
            if let Some(problem) = piece.error {
                error.get_or_insert(problem);
            }
        }
        let text = crate::dictate::join(&segments);
        if text.is_empty() {
            return Err(RunError::Failed(error.unwrap_or_else(|| {
                "nothing was recognised in the wave".to_string()
            })));
        }
        Ok(text)
    }
}

pub fn command(args: &[String]) -> Result<(), String> {
    let usage = "usage: parlo workflow check|run <recipe.json>";
    let action = args.first().map(String::as_str).ok_or(usage)?;
    let path = args.get(1).ok_or(usage)?;
    if args.len() > 2 {
        return Err(usage.to_string());
    }
    let recipe = load(Path::new(path))?;
    if action == "check" {
        println!(
            "recipe {}: {} steps, all valid",
            recipe.name,
            recipe.steps.len()
        );
        return Ok(());
    }
    if action != "run" {
        return Err(format!("unknown workflow action: {action}\n{usage}"));
    }
    let folder = Path::new(path).parent().unwrap_or(Path::new("."));
    let report = run(&recipe, folder, &mut Installed);
    for outcome in &report.outcomes {
        println!(
            "  {:>11}  {}  {}",
            outcome.state, outcome.step, outcome.detail
        );
    }
    println!(
        "recipe {}: {} done, {} needs setup, {} failed",
        report.name,
        report.count(DONE),
        report.count(NEEDS),
        report.count(FAILED)
    );
    if report.ok() {
        return Ok(());
    }
    let problem = report
        .first_problem()
        .ok_or("a recipe that is not ok has a problem".to_string())?;
    Err(format!("{} did not run: {}", problem.step, problem.detail))
}

#[cfg(test)]
mod tests {
    use super::*;
    use parlo_core::audio::AudioFormat;

    struct Fake {
        text: String,
        error: Option<RunError>,
    }

    impl Fake {
        fn says(text: &str) -> Self {
            Self {
                text: text.to_string(),
                error: None,
            }
        }

        fn refuses(error: RunError) -> Self {
            Self {
                text: String::new(),
                error: Some(error),
            }
        }
    }

    impl Steps for Fake {
        fn transcribe(&mut self, _audio: &Path, _language: &str) -> Result<String, RunError> {
            match &self.error {
                Some(RunError::Needs(reason)) => Err(RunError::Needs(reason.clone())),
                Some(RunError::Failed(reason)) => Err(RunError::Failed(reason.clone())),
                None => Ok(self.text.clone()),
            }
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("parlo-workflow-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn wave(folder: &Path, name: &str, peak: f32) -> PathBuf {
        let format = AudioFormat::mono(16_000).unwrap();
        let samples: Vec<f32> = (0..1_600)
            .map(|index| (index as f32 * 0.1).sin() * peak)
            .collect();
        let path = folder.join(name);
        fs::write(&path, write_pcm16(&Wav { format, samples })).unwrap();
        path
    }

    fn recipe(steps: Vec<Step>) -> Recipe {
        Recipe {
            name: "clean".to_string(),
            steps,
        }
    }

    fn step(kind: &str, input: &str) -> Step {
        Step {
            kind: kind.to_string(),
            input: input.to_string(),
            ..Step::default()
        }
    }

    #[test]
    fn a_recipe_that_names_no_step_is_refused() {
        let refused = check(&Recipe {
            name: "empty".to_string(),
            steps: Vec::new(),
        })
        .unwrap_err();
        assert!(refused.contains("has no steps"), "{refused}");
        let unnamed = check(&Recipe {
            name: " ".to_string(),
            steps: vec![step("normalise", "a.wav")],
        })
        .unwrap_err();
        assert!(unnamed.contains("needs a name"), "{unnamed}");
    }

    #[test]
    fn a_step_that_is_not_known_names_the_ones_that_are() {
        let refused = check(&recipe(vec![step("shout", "a.wav")])).unwrap_err();
        assert!(refused.contains("kind shout"), "{refused}");
        assert!(
            refused.contains("normalise, transcribe, batch"),
            "{refused}"
        );
        assert!(check(&recipe(vec![step("transcribe", "")]))
            .unwrap_err()
            .contains("names no input"));
    }

    #[test]
    fn a_batch_needs_a_folder_and_a_source() {
        let no_folder = check(&recipe(vec![Step {
            kind: "batch".to_string(),
            step: "normalise".to_string(),
            ..Step::default()
        }]))
        .unwrap_err();
        assert!(
            no_folder.contains("batches a folder and names none"),
            "{no_folder}"
        );
        let no_source = check(&recipe(vec![Step {
            kind: "batch".to_string(),
            folder: "in".to_string(),
            step: "batch".to_string(),
            ..Step::default()
        }]))
        .unwrap_err();
        assert!(no_source.contains("batches batch"), "{no_source}");
        let suffix = check(&recipe(vec![Step {
            kind: "batch".to_string(),
            folder: "in".to_string(),
            step: "normalise".to_string(),
            suffix: "norm".to_string(),
            ..Step::default()
        }]))
        .unwrap_err();
        assert!(suffix.contains("starts with a dot"), "{suffix}");
    }

    #[test]
    fn a_normalise_step_writes_the_wave_at_full_scale() {
        let folder = scratch("normalise");
        let input = wave(&folder, "one.wav", 0.25);
        let report = run(
            &recipe(vec![step("normalise", "one.wav")]),
            &folder,
            &mut Fake::says(""),
        );
        assert!(report.ok(), "{report:?}");
        assert_eq!(report.count(DONE), 1);
        let output = folder.join("one.norm.wav");
        assert!(output.is_file());
        let renamed = read_pcm16(&fs::read(&output).unwrap()).unwrap();
        assert_eq!(renamed.samples.len(), 1_600);
        let peak = renamed
            .samples
            .iter()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        assert!((peak - 0.89).abs() < 0.01, "the peak landed at {peak}");
        assert!(
            read_pcm16(&fs::read(&input).unwrap())
                .unwrap()
                .samples
                .iter()
                .fold(0.0f32, |peak, sample| peak.max(sample.abs()))
                < 0.3
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_transcription_step_writes_the_text_or_says_what_is_missing() {
        let folder = scratch("transcribe");
        wave(&folder, "one.wav", 0.2);
        let report = run(
            &recipe(vec![step("transcribe", "one.wav")]),
            &folder,
            &mut Fake::says("ola mundo"),
        );
        assert!(report.ok(), "{report:?}");
        assert_eq!(
            fs::read_to_string(folder.join("one.txt")).unwrap(),
            "ola mundo\n"
        );
        let needs = run(
            &recipe(vec![step("transcribe", "one.wav")]),
            &folder,
            &mut Fake::refuses(RunError::Needs("the engine is not installed".to_string())),
        );
        assert!(!needs.ok());
        assert_eq!(needs.count(NEEDS), 1);
        let problem = needs.first_problem().unwrap();
        assert_eq!(problem.state, NEEDS);
        assert!(problem.detail.contains("not installed"), "{problem:?}");
        let failed = run(
            &recipe(vec![step("transcribe", "one.wav")]),
            &folder,
            &mut Fake::refuses(RunError::Failed("the wave has no speech".to_string())),
        );
        assert_eq!(failed.count(FAILED), 1);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_batch_runs_over_every_wave_in_its_folder() {
        let folder = scratch("batch");
        wave(&folder, "one.wav", 0.2);
        wave(&folder, "two.wav", 0.4);
        fs::write(folder.join("notes.txt"), "not a wave").unwrap();
        let report = run(
            &recipe(vec![Step {
                kind: "batch".to_string(),
                folder: ".".to_string(),
                step: "normalise".to_string(),
                ..Step::default()
            }]),
            &folder,
            &mut Fake::says(""),
        );
        assert_eq!(report.outcomes.len(), 2, "{report:?}");
        assert!(report.ok(), "{report:?}");
        assert!(report.outcomes[0].step.ends_with("one.wav"), "{report:?}");
        assert!(report.outcomes[1].step.ends_with("two.wav"), "{report:?}");
        assert!(folder.join("one.norm.wav").is_file());
        assert!(folder.join("two.norm.wav").is_file());
        let empty = run(
            &recipe(vec![Step {
                kind: "batch".to_string(),
                folder: "missing".to_string(),
                step: "normalise".to_string(),
                ..Step::default()
            }]),
            &folder,
            &mut Fake::says(""),
        );
        assert_eq!(empty.count(FAILED), 1);
        assert!(empty.first_problem().unwrap().detail.contains("missing"));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_recipe_runs_and_checks_from_the_command() {
        let folder = scratch("command");
        wave(&folder, "one.wav", 0.3);
        let path = folder.join("recipe.json");
        fs::write(
            &path,
            r#"{"name":"clean","steps":[{"kind":"normalise","input":"one.wav"}]}"#,
        )
        .unwrap();
        let at = path.to_string_lossy().to_string();
        command(&["check".to_string(), at.clone()]).unwrap();
        command(&["run".to_string(), at]).unwrap();
        assert!(folder.join("one.norm.wav").is_file());
        let broken = folder.join("broken.json");
        fs::write(&broken, r#"{"name":"broken","steps":[{"kind":"shout"}]}"#).unwrap();
        let refused =
            command(&["run".to_string(), broken.to_string_lossy().to_string()]).unwrap_err();
        assert!(refused.contains("kind shout"), "{refused}");
        assert!(
            command(&["dance".to_string(), path.to_string_lossy().to_string()])
                .unwrap_err()
                .contains("unknown workflow action: dance")
        );
        assert!(command(&[]).unwrap_err().contains("usage"));
        fs::remove_dir_all(&folder).unwrap();
    }
}
