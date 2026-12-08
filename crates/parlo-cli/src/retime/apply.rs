use super::*;

/// Fits every line, joins them into one track of the timeline's length, and
/// keeps the picture with it. An audio only source still gets the fitted track.
pub fn apply(
    placed: &[Placed],
    source: &Path,
    target: &Path,
    scratch: &Path,
) -> Result<Retime, String> {
    check_tools()?;
    if placed.is_empty() {
        return Err("there is no rendered line to retime".to_string());
    }
    fs::create_dir_all(scratch)
        .map_err(|error| format!("cannot create {}: {error}", scratch.display()))?;
    let seconds = placed
        .iter()
        .map(|line| line.start + line.slot)
        .fold(0.0_f64, f64::max);
    if !seconds.is_finite() || seconds <= 0.0 {
        return Err("the timeline has no length".to_string());
    }
    let mut fits: Vec<Fit> = Vec::new();
    let mut files: Vec<(&Placed, PathBuf)> = Vec::new();
    for line in placed {
        let fitted = scratch.join(format!("{}.fit.wav", crate::dub::safe_name(&line.id)));
        fits.push(fit(&line.id, &line.file, line.slot, &fitted)?);
        files.push((line, fitted));
    }
    let track = scratch.join("timeline.wav");
    assemble(&files, seconds, &track)?;
    let video = has_video(source);
    if video {
        mux(source, &track, target, seconds)?;
    } else {
        fs::copy(&track, target)
            .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    }
    Ok(Retime {
        seconds,
        video,
        lines: fits,
    })
}
