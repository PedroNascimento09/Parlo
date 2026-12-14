use super::*;

pub(crate) fn transcribe(
    session: &Session,
    pcm16: &[u8],
    target: &str,
    seconds: u32,
    clean: Option<&str>,
) -> Result<(String, String, Vec<f32>), String> {
    let windows = crate::chunk::windows(pcm16, seconds);
    if windows.len() < 2 {
        let (text, translation) = session.write(pcm16, target, clean)?;
        let length = (pcm16.len() / 2) as f32 / 16_000.0;
        return Ok((text, translation, vec![(length * 10.0).round() / 10.0]));
    }
    let mut texts = Vec::with_capacity(windows.len());
    let mut translations = Vec::with_capacity(windows.len());
    let mut blocks = Vec::with_capacity(windows.len());
    for window in &windows {
        let (text, translation) =
            session.write(&pcm16[window.start * 2..window.end * 2], target, clean)?;
        texts.push(text);
        translations.push(translation);
        let length = (window.end - window.start) as f32 / 16_000.0;
        blocks.push((length * 10.0).round() / 10.0);
    }
    Ok((
        crate::chunk::join(&texts),
        crate::chunk::join(&translations),
        blocks,
    ))
}

pub(crate) fn detect(
    session: &Session,
    pcm16: &[u8],
    preferred: &[String],
) -> Option<crate::language::Guess> {
    if pcm16.len() < 32_000 {
        return None;
    }
    let mut end = (DETECT_SECONDS * 32_000).min(pcm16.len());
    end -= end % 2;
    let (heard, _) = session.write(&pcm16[..end], "", None).ok()?;
    crate::language::guess(&heard, preferred)
}
/// A recording is written down in one request up to this much audio; past the
/// chunk length it is read in blocks cut at pauses.
pub(crate) const MAX_RECORDING_SECONDS: f32 = 1_800.0;

pub(crate) fn within_grace(polish_ms: u64) -> bool {
    polish_ms <= POLISH_GRACE_MS
}

pub(crate) fn requested_clean(header: &str, configured: &str) -> String {
    match (header, configured) {
        ("off", _) => "original".to_string(),
        ("on", "original") => "light".to_string(),
        _ => configured.to_string(),
    }
}

pub(crate) fn style_for(app: &str, stored: &parlo_core::settings::Config) -> String {
    if let Some(profile) = stored.profiles.get(&app.to_ascii_lowercase()) {
        if crate::style::is_known(&profile.style) {
            return profile.style.clone();
        }
    }
    if crate::style::is_known(&stored.style) {
        stored.style.clone()
    } else {
        String::new()
    }
}

pub(crate) fn punctuation_for(app: &str, stored: &parlo_core::settings::Config) -> String {
    stored
        .profiles
        .get(&app.to_ascii_lowercase())
        .map(|profile| profile.punctuation_or_auto().to_string())
        .unwrap_or_else(|| "auto".to_string())
}

pub(crate) fn finish(
    text: &str,
    from: &str,
    snippets: &std::collections::BTreeMap<String, String>,
    style: &str,
    punctuation: &str,
) -> crate::cleanup::Cleaned {
    let text = crate::commands::apply(text, from);
    let text = crate::snippets::apply(&text, snippets);
    let text = crate::style::shape(&text, style);
    let text = crate::refine::text(&text);
    let fillers = crate::config::load().fillers;
    let cleaned = crate::cleanup::clean_more(&text, from, punctuation, &fillers);
    crate::cleanup::with_hook(
        cleaned,
        crate::cleanup::configured().as_deref(),
        crate::cleanup::HOOK_TIMEOUT,
    )
}
