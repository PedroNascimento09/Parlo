use super::*;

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

pub(crate) fn at(folder: &Path, name: &str) -> PathBuf {
    let path = Path::new(name);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        folder.join(path)
    }
}

pub(crate) fn named(input: &Path, suffix: &str) -> PathBuf {
    input.with_extension(&suffix[1..])
}

pub(crate) fn normalise(step: &Step, folder: &Path) -> Outcome {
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

pub(crate) fn transcribe(step: &Step, folder: &Path, steps: &mut dyn Steps) -> Outcome {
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

pub(crate) fn batch(step: &Step, folder: &Path, steps: &mut dyn Steps) -> Vec<Outcome> {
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
