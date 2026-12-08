use super::*;

pub(crate) struct Installed;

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
