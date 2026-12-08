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

mod loading;
pub(crate) use loading::*;
mod running;
pub(crate) use running::*;
mod installed;
pub(crate) use installed::*;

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
