pub(crate) struct SettingsError {
    pub(crate) param: &'static str,
    pub(crate) message: String,
}

pub(crate) fn invalid(param: &'static str, message: impl Into<String>) -> SettingsError {
    SettingsError {
        param,
        message: message.into(),
    }
}

pub(crate) fn setting(request: &serde_json::Value, key: &str) -> Option<f64> {
    request
        .get("voice_settings")
        .and_then(|settings| settings.get(key))
        .and_then(|value| value.as_f64())
}

pub(crate) fn setting_any(request: &serde_json::Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|key| setting(request, key))
}

pub(crate) fn voice_settings(
    request: &serde_json::Value,
) -> Result<(Option<f32>, Option<f32>), SettingsError> {
    let speed = setting(request, "speed").map(|value| value as f32);
    if let Some(pace) = speed {
        if !(0.5..=2.0).contains(&pace) {
            return Err(invalid("voice_settings", "speed must be between 0.5 and 2"));
        }
    }
    let style = setting_any(request, &["style_exaggeration", "style"]).map(|value| value as f32);
    if let Some(level) = style {
        if !(0.0..=2.0).contains(&level) {
            return Err(invalid(
                "voice_settings",
                "style must be between 0.0 and 2.0",
            ));
        }
    }
    for key in ["stability", "similarity", "similarity_boost"] {
        if let Some(value) = setting(request, key) {
            if !(0.0..=1.0).contains(&value) {
                return Err(invalid(
                    "voice_settings",
                    format!("{key} must be between 0.0 and 1.0"),
                ));
            }
        }
    }
    if let Some(value) = request
        .get("voice_settings")
        .and_then(|settings| settings.get("use_speaker_boost"))
    {
        if !value.is_boolean() {
            return Err(invalid(
                "voice_settings",
                "use_speaker_boost must be true or false",
            ));
        }
    }
    if let Some(value) = request.get("seed") {
        let valid = value
            .as_u64()
            .map(|seed| seed <= u32::MAX as u64)
            .unwrap_or(false);
        if !valid {
            return Err(invalid(
                "seed",
                "seed must be an integer between 0 and 4294967295",
            ));
        }
    }
    Ok((speed, style))
}
