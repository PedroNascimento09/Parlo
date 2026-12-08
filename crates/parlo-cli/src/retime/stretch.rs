use super::*;

/// The sample rate and channels of a wave file, read from its own header.
pub fn wave_format(bytes: &[u8]) -> Result<(u32, u16, u16), String> {
    let format = chunk(bytes, b"fmt ").ok_or_else(|| "that file is not a wave file".to_string())?;
    if format.len() < 16 {
        return Err("that wave header is cut short".to_string());
    }
    let channels = u16::from_le_bytes([format[2], format[3]]);
    let rate = u32::from_le_bytes([format[4], format[5], format[6], format[7]]);
    let bits = u16::from_le_bytes([format[14], format[15]]);
    Ok((rate, channels, bits))
}

pub(crate) fn samples_of(bytes: &[u8]) -> Result<(u32, Vec<u8>), String> {
    let (rate, channels, bits) = wave_format(bytes)?;
    if channels != 1 || bits != 16 {
        return Err(format!(
            "the retiming stage reads mono 16 bit audio, not {channels} channels at {bits} bits"
        ));
    }
    let data =
        chunk(bytes, b"data").ok_or_else(|| "that wave file carries no samples".to_string())?;
    Ok((rate, data.to_vec()))
}

pub fn wav_seconds(path: &Path) -> Result<f64, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let (rate, data) = samples_of(&bytes)?;
    if rate == 0 {
        return Err("that wave file has no sample rate".to_string());
    }
    Ok(data.len() as f64 / 2.0 / f64::from(rate))
}

/// A wave file holding exactly these PCM16 mono samples.
pub(crate) fn write_pcm(target: &Path, rate: u32, pcm: &[u8]) -> Result<(), String> {
    let mut out = Vec::with_capacity(pcm.len() + 44);
    let data = pcm.len() as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    out.extend_from_slice(pcm);
    fs::write(target, out).map_err(|error| format!("cannot write {}: {error}", target.display()))
}

/// ffmpeg's filter for one pace change, as a chain when the factor falls outside
/// what one `atempo` reads.
pub(crate) fn atempo(factor: f64) -> String {
    let mut left = factor;
    let mut steps: Vec<String> = Vec::new();
    while left > ATEMPO_MAX {
        steps.push(format!("atempo={ATEMPO_MAX}"));
        left /= ATEMPO_MAX;
    }
    while left < ATEMPO_MIN {
        steps.push(format!("atempo={ATEMPO_MIN}"));
        left /= ATEMPO_MIN;
    }
    steps.push(format!("atempo={left:.6}"));
    steps.join(",")
}

pub(crate) fn stretched(
    source: &Path,
    factor: f64,
    target: &Path,
    rate: u32,
) -> Result<(), String> {
    let filter = atempo(factor);
    let rate = rate.to_string();
    run(&[
        "-nostdin".to_string(),
        "-y".to_string(),
        "-v".to_string(),
        "error".to_string(),
        "-f".to_string(),
        "wav".to_string(),
        "-i".to_string(),
        source.display().to_string(),
        "-filter:a".to_string(),
        filter,
        "-ac".to_string(),
        "1".to_string(),
        "-ar".to_string(),
        rate,
        "-c:a".to_string(),
        "pcm_s16le".to_string(),
        target.display().to_string(),
    ])
}
