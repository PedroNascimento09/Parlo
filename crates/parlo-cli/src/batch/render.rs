use super::*;

pub(crate) fn render(batch: &Batch, index: usize) -> Result<Rendered, String> {
    let item = &batch.items[index];
    let directory = directory(&batch.id)?;
    let out_name = item
        .out
        .as_deref()
        .ok_or_else(|| "the render has no output name".to_string())?;
    let srt_name = item
        .srt
        .as_deref()
        .ok_or_else(|| "the render has no subtitle name".to_string())?;
    if let Some(story) = batch.story.as_deref() {
        let rendered = crate::story::render(story, &directory, out_name, srt_name)?;
        return Ok(Rendered {
            out: out_name.to_string(),
            srt: srt_name.to_string(),
            seconds: rendered.seconds,
            lines: rendered.lines,
        });
    }
    let source = relative(&directory, &item.source)?;
    if !source.is_file() {
        return Err(format!("the saved source {} is missing", item.source));
    }
    let out = relative(&directory, out_name)?;
    let srt = relative(&directory, srt_name)?;
    let work = directory.join(format!("{}-work", item.id));
    let report = directory.join(format!("{}-report.json", item.id));
    let result = dub::run(&dub::Request {
        source: &source,
        from: &batch.from,
        to: &item.to,
        out: Some(out),
        srt: Some(srt),
        cues: None,
        track: None,
        lines_dir: None,
        work: Some(work.clone()),
        report: Some(report.clone()),
        previous: None,
        retry: None,
        skip: None,
        keep_background: batch.keep_background,
        clean_voice: false,
        duck_floor: None,
        timing: &batch.timing,
        fastest: batch.fastest,
        slowest: batch.slowest,
    });
    fs::remove_dir_all(&work).ok();
    fs::remove_file(&report).ok();
    let result = result?;
    Ok(Rendered {
        out: out_name.to_string(),
        srt: srt_name.to_string(),
        seconds: result.seconds,
        lines: result.lines.len(),
    })
}

pub(crate) fn write_report(batch: &Batch) {
    let Ok(text) = report(&batch.id) else {
        return;
    };
    let Ok(directory) = directory(&batch.id) else {
        return;
    };
    let path = directory.join("report.json");
    if let Err(error) = fs::write(&path, text) {
        eprintln!("cannot write {}: {error}", path.display());
    }
}
