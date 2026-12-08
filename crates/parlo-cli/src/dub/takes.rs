use super::*;

/// The floor the background music drops to under a line, as the render takes
/// it: 0 is silence, 1 leaves it untouched. Anything else is refused before a
/// render starts, so the command line and the API reject the same values.
pub fn floor_argument(floor: f64) -> Result<String, String> {
    if !floor.is_finite() || !(0.0..=1.0).contains(&floor) {
        return Err(format!("the duck floor is between 0 and 1, not {floor}"));
    }
    Ok(format!("{floor}"))
}

/// Reads a floor that arrived as text, in a header or a body, and refuses it the
/// way a render would.
pub fn parse_floor(value: &str) -> Result<f64, String> {
    let floor: f64 = value
        .trim()
        .parse()
        .map_err(|_| format!("the duck floor {value:?} is not a number"))?;
    floor_argument(floor)?;
    Ok(floor)
}

/// A take is one reading of a line kept beside the active one, so a person can
/// listen to both and keep the better one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Take {
    /// Zero is the reading the mix plays; the rest are kept beside it.
    pub number: u32,
    pub name: String,
    pub bytes: u64,
    pub active: bool,
}

/// `<active>` without its extension, with `-take-N` on the end.
pub fn take_name(active: &str, number: u32) -> String {
    let stem = active.strip_suffix(".wav").unwrap_or(active);
    format!("{stem}-take-{number}.wav")
}

pub(crate) fn take_number(active: &str, name: &str) -> Option<u32> {
    let stem = active.strip_suffix(".wav").unwrap_or(active);
    let rest = name.strip_prefix(stem)?.strip_prefix("-take-")?;
    let digits = rest.strip_suffix(".wav")?;
    let number: u32 = digits.parse().ok()?;
    (number > 0).then_some(number)
}

pub(crate) fn safe_audio_name(active: &str, directory: &Path) -> Result<PathBuf, String> {
    if active.is_empty()
        || active.contains('/')
        || active.contains('\\')
        || active.contains("..")
        || !active.ends_with(".wav")
    {
        return Err("the line has an unsafe audio name".to_string());
    }
    Ok(directory.join(active))
}

/// The readings of a line: the one the mix plays first, marked active, then
/// the takes kept beside it, oldest first.
pub fn takes(directory: &Path, active: &str) -> Vec<Take> {
    let mut readings: Vec<Take> = Vec::new();
    if let Ok(data) = fs::metadata(directory.join(active)) {
        readings.push(Take {
            number: 0,
            name: active.to_string(),
            bytes: data.len(),
            active: true,
        });
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return readings;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(number) = take_number(active, &name) else {
            continue;
        };
        let bytes = entry.metadata().map(|data| data.len()).unwrap_or(0);
        readings.push(Take {
            number,
            name,
            bytes,
            active: false,
        });
    }
    readings.sort_by_key(|take| take.number);
    readings
}

/// Puts the chosen take in the place the mix reads, and keeps the reading that
/// was there as the next take, so both are still there afterwards.
pub fn promote_take(directory: &Path, active: &str, chosen: u32) -> Result<Vec<Take>, String> {
    let current = safe_audio_name(active, directory)?;
    if chosen == 0 {
        return Err("that reading is already in the mix".to_string());
    }
    let kept = takes(directory, active);
    let Some(take) = kept.iter().find(|take| take.number == chosen) else {
        return Err(format!("this line has no take {chosen}"));
    };
    let source = directory.join(&take.name);
    if !source.is_file() {
        return Err(format!("take {chosen} is missing from disk"));
    }
    if current.is_file() {
        let next = (kept.iter().map(|take| take.number).max().unwrap_or(0) + 1).max(1);
        fs::rename(&current, directory.join(take_name(active, next)))
            .map_err(|error| format!("cannot keep the current take: {error}"))?;
    }
    fs::copy(&source, &current)
        .map_err(|error| format!("cannot promote take {chosen}: {error}"))?;
    Ok(takes(directory, active))
}
