// SPDX-License-Identifier: AGPL-3.0-only
//! Which translator the app hands to the sidecar. One multilingual model can
//! answer every pair, so it wins over the packs when its files are there and
//! its terms allow the use. M2M100 comes first because it allows commercial
//! use and covers every language the app lists. NLLB-200 follows, and Opus-MT
//! many to English last, because it only reaches English. An online engine the
//! person switched on wins over all of them.

const ORDER: &[(&str, &str)] = &[
    ("mt-m2m100-418m", "m2m100"),
    ("mt-nllb-200", "nllb"),
    ("mt-opus-mul-en", "opus-mul-en"),
];

const DEEPL: &[&str] = &[
    "ar", "cs", "da", "de", "el", "en", "es", "fi", "fr", "hu", "it", "ja", "ko", "nl", "pl", "pt",
    "ro", "ru", "sv", "tr", "uk", "zh",
];
const MYMEMORY: &[&str] = &[
    "ar", "ca", "cs", "da", "de", "el", "en", "es", "fi", "fr", "hi", "hu", "it", "ja", "ko", "nl",
    "pl", "pt", "ro", "ru", "sv", "tr", "uk", "zh",
];

/// The languages an online engine answers, or none when this build does not
/// carry that engine.
pub fn languages(id: &str) -> Option<&'static [&'static str]> {
    match id {
        "deepl" => Some(DEEPL),
        "mymemory" | "google-free" | "google-cloud" | "microsoft" | "amazon" | "llm" => {
            Some(MYMEMORY)
        }
        _ => None,
    }
}

fn engine_name(id: &str) -> Option<&'static str> {
    match id {
        "deepl" => Some("deepl"),
        "mymemory" => Some("mymemory"),
        "google-translate" => Some("google-free"),
        "google-cloud" => Some("google-cloud"),
        "microsoft" => Some("microsoft"),
        "amazon" => Some("amazon"),
        "llm" => Some("llm"),
        _ => None,
    }
}

/// The online engine the person chose and turned on, if any.
pub fn provider() -> Option<&'static str> {
    let config = crate::config::load();
    if !config.translation_online {
        return None;
    }
    engine_name(config.translation_provider.trim())
}

/// The key an online engine needs, handed to the engine and to nobody else.
pub fn key() -> Option<String> {
    let key = crate::config::load().translation_key.trim().to_string();
    (!key.is_empty()).then_some(key)
}

/// The address an OpenAI compatible translator asks, when the person saved
/// one in settings; the environment variable, set by hand, still wins.
pub fn url() -> Option<String> {
    if std::env::var("PARLO_LLM_URL")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false)
    {
        return None;
    }
    let url = crate::config::load().translation_url.trim().to_string();
    (!url.is_empty()).then_some(url)
}

/// The model an OpenAI compatible translator names, when the person saved
/// one in settings.
pub fn model() -> Option<String> {
    if std::env::var("PARLO_LLM_MODEL")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false)
    {
        return None;
    }
    let model = crate::config::load().translation_model.trim().to_string();
    (!model.is_empty()).then_some(model)
}

fn answers(id: &str, target: &str) -> bool {
    id != "mt-opus-mul-en" || target == "en"
}

/// Whether Parlo carries a translator for this pair, so a request outside the
/// languages of every translator is refused before any audio is written.
pub fn covers(source: &str, target: &str) -> bool {
    if let Some(name) = provider() {
        return languages(name).is_some_and(|all| all.contains(&source) && all.contains(&target));
    }
    ORDER.iter().any(|(id, _)| {
        answers(id, target)
            && crate::registry::model(id).is_some_and(|spec| {
                spec.languages.contains(&source) && spec.languages.contains(&target)
            })
    })
}

/// Names the translator the engine should run and hands it the key an online
/// engine needs, if the person saved one.
pub fn apply(command: &mut std::process::Command) {
    if let Some(name) = switch() {
        command.env("PARLO_CASCADE_MT", name);
    }
    if let Some(key) = key() {
        command.env("PARLO_MT_KEY", key);
    }
    if let Some(url) = url() {
        command.env("PARLO_LLM_URL", url);
    }
    if let Some(model) = model() {
        command.env("PARLO_LLM_MODEL", model);
    }
}

pub fn switch() -> Option<&'static str> {
    if let Some(name) = provider() {
        return Some(name);
    }
    let status = crate::models::status();
    let installed = |id: &str| {
        status.iter().any(|model| model.id == id && model.installed)
            && crate::licence::accepted_model(id)
    };
    let chosen = crate::config::load().translation;
    if !chosen.is_empty() && installed(&chosen) {
        if let Some((_, name)) = ORDER.iter().find(|(id, _)| *id == chosen) {
            return Some(*name);
        }
    }
    ORDER
        .iter()
        .find_map(|(id, name)| installed(id).then_some(*name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_switch_names_a_model_the_registry_carries() {
        for (id, name) in ORDER {
            let spec = crate::registry::model(id).expect("the translator is in the registry");
            assert_eq!(spec.kind, "translation");
            assert!(!name.is_empty());
        }
    }

    #[test]
    fn the_english_only_model_answers_only_into_english() {
        assert!(answers("mt-opus-mul-en", "en"));
        assert!(!answers("mt-opus-mul-en", "pt"));
        assert!(answers("mt-m2m100-418m", "fr"));
    }

    #[test]
    fn the_order_puts_the_commercial_model_first() {
        assert_eq!(ORDER[0].1, "m2m100");
        assert!(!crate::registry::non_commercial(ORDER[0].0));
    }

    #[test]
    fn every_row_names_its_engine() {
        for (row, engine) in [
            ("deepl", "deepl"),
            ("mymemory", "mymemory"),
            ("google-translate", "google-free"),
            ("google-cloud", "google-cloud"),
            ("microsoft", "microsoft"),
            ("amazon", "amazon"),
            ("llm", "llm"),
        ] {
            assert_eq!(engine_name(row), Some(engine));
            assert!(languages(engine).is_some(), "{row}");
        }
        assert_eq!(engine_name("nllb"), None);
    }

    #[test]
    fn an_unknown_provider_carries_no_languages() {
        assert!(languages("nllb").is_none());
        assert!(languages("deepl").unwrap().contains(&"pt"));
        assert!(!languages("deepl").unwrap().contains(&"hi"));
        assert!(languages("mymemory").unwrap().contains(&"hi"));
    }
}
