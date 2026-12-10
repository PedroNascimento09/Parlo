use super::*;

/// The fitted lines as one track: each line at the sample its slot starts, with
/// silence before it, and the whole track exactly as long as the timeline.
pub(crate) fn assemble(
    placed: &[(&Placed, PathBuf)],
    seconds: f64,
    target: &Path,
) -> Result<u32, String> {
    let mut rate: Option<u32> = None;
    let mut pcm: Vec<u8> = Vec::new();
    let mut cursor = 0usize;
    for (line, file) in placed {
        let bytes =
            fs::read(file).map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        let (own, data) = samples_of(&bytes)?;
        let rate = *rate.get_or_insert(own);
        if own != rate {
            return Err(format!(
                "the line {} reads at {own} Hz where the track is {rate} Hz",
                line.id
            ));
        }
        let at = (line.start.max(0.0) * f64::from(rate)).round() as usize * 2;
        if at > cursor {
            pcm.resize(at, 0);
            cursor = at;
        }
        pcm.extend_from_slice(&data);
        cursor += data.len();
    }
    let rate = rate.ok_or_else(|| "there is no line to retime".to_string())?;
    let wanted = (seconds * f64::from(rate)).round() as usize * 2;
    if pcm.len() < wanted {
        pcm.resize(wanted, 0);
    }
    pcm.truncate(wanted);
    write_pcm(target, rate, &pcm)?;
    Ok(rate)
}

pub(crate) fn probe_seconds(path: &Path) -> Result<f64, String> {
    let output = crate::quiet::command("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(path)
        .output()
        .map_err(|error| format!("cannot start ffprobe: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "ffprobe could not read {}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .map_err(|_| format!("ffprobe did not give a duration for {}", path.display()))
}

pub(crate) fn has_video(path: &Path) -> bool {
    crate::quiet::command("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=codec_type",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .output()
        .map(|output| {
            output.status.success() && String::from_utf8_lossy(&output.stdout).contains("video")
        })
        .unwrap_or(false)
}

pub(crate) fn mux(video: &Path, track: &Path, target: &Path, seconds: f64) -> Result<(), String> {
    let length = format!("{seconds:.3}");
    let picture = probe_seconds(video).unwrap_or(0.0);
    let mut args: Vec<String> = vec![
        "-nostdin".into(),
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        video.display().to_string(),
        "-f".into(),
        "wav".into(),
        "-i".into(),
        track.display().to_string(),
    ];
    // A copied picture stops at the packet it reaches, so a 2 s timeline came
    // out at 2.2 s. Re-encoding puts every frame where the timeline says, and a
    // picture shorter than the timeline holds its last frame instead of cutting
    // the speech.
    let picture = if picture + 0.05 < seconds {
        format!(
            "[0:v]tpad=stop_mode=clone:stop_duration={:.3}[v]",
            seconds - picture
        )
    } else {
        format!("[0:v]trim=duration={length},setpts=PTS-STARTPTS[v]")
    };
    args.extend(
        [
            "-filter_complex",
            &picture,
            "-map",
            "[v]",
            "-map",
            "1:a:0",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-t",
            &length,
        ]
        .map(str::to_string),
    );
    args.push(target.display().to_string());
    run(&args)
}
