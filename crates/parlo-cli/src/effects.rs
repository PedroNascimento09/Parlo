pub fn names() -> &'static [&'static str] {
    &["phone", "radio", "hall", "distance"]
}

pub fn filter(name: &str) -> Option<&'static str> {
    match name.trim().to_ascii_lowercase().as_str() {
        "phone" => Some(
            "highpass=f=300,lowpass=f=3400,acompressor=threshold=0.4:ratio=3,alimiter=limit=0.95",
        ),
        "radio" => Some("highpass=f=450,lowpass=f=4200,volume=1.15,alimiter=limit=0.9"),
        "hall" => Some("aecho=0.8:0.7:55|110:0.45|0.3,volume=0.9"),
        "distance" => Some("lowpass=f=850,volume=0.55,aecho=0.8:0.6:75:0.3"),
        _ => None,
    }
}

pub fn apply(wav: &[u8], name: &str) -> Result<Vec<u8>, String> {
    let chain = filter(name).ok_or_else(|| {
        format!(
            "there is no {name} effect; ask for one of {}",
            names().join(", ")
        )
    })?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!("parlo-effects-{}-{stamp}", std::process::id()));
    let source = base.with_extension("wav");
    let target = base.with_extension("fx.wav");
    if let Err(error) = std::fs::write(&source, wav) {
        let _ = std::fs::remove_file(&source);
        return Err(format!("the effect could not read the audio: {error}"));
    }
    let output = std::process::Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(&source)
        .args(["-af", chain, "-f", "wav"])
        .arg(&target)
        .output();
    let _ = std::fs::remove_file(&source);
    let result = match output {
        Ok(output) if output.status.success() => std::fs::read(&target)
            .map_err(|error| format!("the effect produced no readable audio: {error}"))
            .and_then(|audio| {
                if audio.is_empty() {
                    Err("the effect produced no audio".to_string())
                } else {
                    Ok(audio)
                }
            }),
        Ok(output) => Err(format!(
            "the effect failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )),
        Err(error) => Err(format!("the effect could not start: {error}")),
    };
    let _ = std::fs::remove_file(&target);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_named_effect_has_a_filter() {
        for name in names() {
            assert!(filter(name).is_some(), "{name}");
        }
        assert!(filter("stadium").is_none());
    }
}
