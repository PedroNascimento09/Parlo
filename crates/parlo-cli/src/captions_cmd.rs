// SPDX-License-Identifier: AGPL-3.0-only
use std::env;

use parlo_core::{AudioFormat, Pipeline, PipelineConfig};

use crate::{build_engine, config, record, set_direction};

pub(crate) fn captions(args: &[String]) -> Result<(), String> {
    let stored = config::load();
    let mut seconds = 10.0f32;
    let mut window = 1.2f32;
    let mut engine_name = stored.engine.clone();
    let mut stt = stored.stt.clone();
    let mut device = stored.device;
    let mut from = stored.from.clone();
    let mut to = stored.to.clone();
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--from" => {
                index += 1;
                from = args.get(index).cloned().ok_or("--from needs a value")?;
            }
            "--to" => {
                index += 1;
                to = args.get(index).cloned().ok_or("--to needs a value")?;
            }
            "--seconds" => {
                index += 1;
                seconds = args
                    .get(index)
                    .ok_or("--seconds needs a value")?
                    .parse()
                    .map_err(|_| "seconds must be a number".to_string())?;
            }
            "--window" => {
                index += 1;
                window = args
                    .get(index)
                    .ok_or("--window needs a value")?
                    .parse()
                    .map_err(|_| "window must be a number of seconds".to_string())?;
            }
            "--engine" => {
                index += 1;
                engine_name = args.get(index).cloned().ok_or("--engine needs a value")?;
            }
            "--stt" => {
                index += 1;
                stt = args.get(index).cloned().ok_or("--stt needs a value")?;
            }
            "--device" => {
                index += 1;
                device = Some(
                    args.get(index)
                        .ok_or("--device needs a value")?
                        .parse()
                        .map_err(|_| "device must be a number".to_string())?,
                );
            }
            other => return Err(format!("unknown option: {other}")),
        }
        index += 1;
    }

    if window < 0.5 {
        return Err("--window must be at least half a second".to_string());
    }
    set_direction(&from, &to)?;
    crate::inference::configure(&stt)?;
    for (name, value) in config::engine_variables(&stt) {
        env::set_var(name, value);
    }
    env::set_var("PARLO_CASCADE_CAPTIONS", "1");
    env::set_var("PARLO_CASCADE_SEGMENT", format!("{window}"));

    let (microphone, input) = record::open_input(device)?;
    let output = AudioFormat::mono(16_000).map_err(|error| error.to_string())?;
    let mut pipeline = Pipeline::new(
        PipelineConfig::new(input, output),
        build_engine(&engine_name)?,
    )
    .map_err(|error| error.to_string())?;

    println!("captions {from} to {to}, no audio is spoken, control c stops");
    let started = std::time::Instant::now();
    let mut captions = 0usize;
    let mut first_caption = None;
    let mut first_error = None;

    record::chunks(microphone, seconds, |block| {
        for out in pipeline.push(&block) {
            if let Some(text) = out.transcript {
                captions += 1;
                first_caption.get_or_insert_with(|| started.elapsed().as_secs_f32());
                println!("[{:>6.1}s] {text}", started.elapsed().as_secs_f32());
            }
            if let Some(error) = out.error {
                first_error.get_or_insert(error);
            }
        }
        true
    })?;

    println!("listened {:.1} s", started.elapsed().as_secs_f32());
    println!("  captions         {captions}");
    match first_caption {
        Some(at) => println!("  first caption    {at:.2} s after start"),
        None => println!("  first caption    never, nothing passed the voice gate"),
    }
    if let Some(error) = first_error {
        println!("  engine error     {error}");
    }
    Ok(())
}
