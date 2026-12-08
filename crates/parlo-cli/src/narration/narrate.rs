use super::*;

pub fn narrate(engine: &dyn Engine, request: &Request, out: &Path) -> Result<Summary, String> {
    if request.text.trim().is_empty() {
        return Err("there is no text to read".to_string());
    }
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
    }
    let part = part_path(out);
    let rendered = engine.render(request, &part)?;
    let licence = request.licence.clone().or_else(|| engine.licence());
    let summary = match mark(&part, engine, &licence, request, &rendered) {
        Ok(summary) => summary,
        Err(error) => {
            let _ = fs::remove_file(&part);
            return Err(error);
        }
    };
    fs::rename(&part, out).map_err(|error| {
        let _ = fs::remove_file(&part);
        format!("cannot keep {}: {error}", out.display())
    })?;
    Ok(summary)
}

pub(crate) fn mark(
    path: &Path,
    engine: &dyn Engine,
    licence: &Option<String>,
    request: &Request,
    rendered: &Rendered,
) -> Result<Summary, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read what the engine wrote: {error}"))?;
    let wave = wav::read_pcm16(&bytes).map_err(|error| {
        format!("the engine wrote something that is not a 16 bit wave: {error}")
    })?;
    let rate = wave.format.sample_rate();
    if rate != rendered.rate {
        return Err(format!(
            "the engine said {rate} Hz in its reply and {} Hz in the file",
            rendered.rate
        ));
    }
    let (seconds, peak, speech) = check_audio(&wave, rate)?;
    let marked = with_info(
        &wave,
        &provenance(engine.name(), request, rendered, licence),
    );
    let reread = wav::read_pcm16(&marked)
        .map_err(|error| format!("the marker left a wave no reader can open: {error}"))?;
    let (marked_seconds, _, _) = check_audio(&reread, rate)?;
    if reread.samples.len() != wave.samples.len() || (marked_seconds - seconds).abs() > 0.001 {
        return Err("the marker changed the audio it was written over".to_string());
    }
    fs::write(path, &marked).map_err(|error| format!("cannot write the marker: {error}"))?;
    Ok(Summary {
        seconds,
        rate,
        peak,
        speech,
        voice: rendered.voice.clone(),
        timing: rendered.timing,
    })
}
