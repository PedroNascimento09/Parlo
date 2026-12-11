use super::*;

pub(crate) fn missing(
    spec: &crate::registry::PipelineSpec,
    models: &[crate::models::Model],
) -> String {
    let absent = absent_models(models);
    if absent.is_empty() {
        return format!("no number: {} has no benchmark in this command", spec.name);
    }
    format!(
        "no number: {} needs {} on disk, and the python stack that reads them",
        spec.name,
        absent.join(" and ")
    )
}

pub(crate) fn throughput() -> (u64, f64, f64) {
    let input = AudioFormat::mono(48_000).expect("48 kHz mono is a valid format");
    let output = AudioFormat::mono(16_000).expect("16 kHz mono is a valid format");
    let mut pipeline = Pipeline::new(
        PipelineConfig::new(input, output),
        Box::new(EchoEngine::new("echo", 1_500, 0.8)),
    )
    .expect("the echo pipeline starts");
    let speech = crate::synthetic_speech(input.sample_rate(), 2_500);
    let mut frames = 0;
    let started = Instant::now();
    for chunk in speech.chunks(480) {
        for _ in pipeline.push(chunk) {
            frames += 1;
        }
    }
    let seconds = started.elapsed().as_secs_f64();
    let audio = speech.len() as f64 / input.sample_rate() as f64;
    (frames, seconds, seconds / audio)
}

pub(crate) fn hardware(cores: usize, gpu: Option<u32>) -> String {
    let memory = crate::hardware::detect().memory_mb / 1024;
    match gpu {
        Some(gigabytes) => format!(
            "{cores} cores, {memory} GB of memory, a gpu with {} MB",
            gigabytes
        ),
        None => format!("{cores} cores, {memory} GB of memory, no gpu"),
    }
}

pub(crate) fn commit() -> String {
    let mut command = std::process::Command::new("git");
    command.args(["rev-parse", "--short", "HEAD"]);
    crate::quiet::hide(&mut command);
    command
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|commit| !commit.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}
