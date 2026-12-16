use super::*;
use serde_json::json;

fn probe_sentence(from: &str) -> &'static str {
    match from {
        "pt" => "Bom dia, o comboio parte às oito.",
        _ => "Good morning, the train leaves at eight.",
    }
}

pub(super) fn test_engine(
    session: &Session,
    id: &str,
    config: &parlo_core::settings::Config,
) -> (bool, String) {
    let online = online_name(id);
    if online.is_some() {
        if !config.translation_online {
            return (
                false,
                "Turn online engines on first, because the text leaves this computer.".to_string(),
            );
        }
        if needs_key(id) && crate::models::translate::key_for(config, id).is_none() {
            return (false, "Save the key for that engine first.".to_string());
        }
        if id == "llm" && config.translation_url.trim().is_empty() {
            return (
                false,
                "Save the address for the language model first.".to_string(),
            );
        }
    } else if crate::models::translate::switch().is_none() {
        return (
            false,
            "Download or accept a translation model in Models first.".to_string(),
        );
    }
    let (from_owned, to_owned) = crate::translation_store::direction(&config.from, &config.to);
    let from = from_owned.as_str();
    let to = to_owned.as_str();
    let key = crate::models::translate::key_for(config, id).unwrap_or_default();
    let probe = parlo_core::engine::TextProbe {
        provider: online.unwrap_or(""),
        source: from,
        target: to,
        text: probe_sentence(from),
        key: &key,
        url: &config.translation_url,
        model: &config.translation_model,
    };
    match session.translate_probe(&probe) {
        Ok(text) if !text.trim().is_empty() => (true, text.trim().to_string()),
        Ok(_) => (
            false,
            "The translator gave no words back. Try again, or choose another model in Models."
                .to_string(),
        ),
        Err(sentence) => (false, sentence),
    }
}

pub(super) struct Engine {
    id: &'static str,
    pub(super) name: &'static str,
    pub(super) kind: &'static str,
    pub(super) note: &'static str,
    licence: &'static str,
}

pub(super) const ENGINES: &[Engine] = &[
    Engine {
        id: "mt-m2m100-418m",
        name: "M2M100 418M",
        kind: "local",
        note: "Local and the translator of Rich and Complete: 100 languages from one 1.8 GB model, on the processor.",
        licence: "MIT",
    },
    Engine {
        id: "mt-nllb-200",
        name: "NLLB-200",
        kind: "local",
        note: "Local and heavy: one 2.4 GB model for 24 languages, on the processor.",
        licence: "CC-BY-NC-4.0, non commercial",
    },
    Engine {
        id: "deepl",
        name: "DeepL",
        kind: "online",
        note:
            "Sends the text to DeepL. A free key ends with :fx; a paid key uses the paid address.",
        licence: "DeepL terms",
    },
    Engine {
        id: "mymemory",
        name: "MyMemory",
        kind: "online",
        note: "Sends the text to MyMemory. No key. Up to 500 characters per request.",
        licence: "MyMemory terms",
    },
    Engine {
        id: "google-translate",
        name: "Google Translate",
        kind: "online",
        note: "Sends the text to Google's free endpoint. No key, and Google publishes no terms for it.",
        licence: "Google terms",
    },
    Engine {
        id: "google-cloud",
        name: "Google Cloud Translation",
        kind: "online",
        note: "Sends the text to Google Cloud. Needs an API key.",
        licence: "Google terms",
    },
    Engine {
        id: "microsoft",
        name: "Microsoft Translator",
        kind: "online",
        note: "Sends the text to Microsoft. Needs a subscription key.",
        licence: "Microsoft terms",
    },
    Engine {
        id: "amazon",
        name: "Amazon Translate",
        kind: "online",
        note: "Sends the text to AWS. One key, written as access:secret, from the region in PARLO_AWS_REGION.",
        licence: "Amazon terms",
    },
    Engine {
        id: "llm",
        name: "Language model",
        kind: "online",
        note: "An OpenAI compatible address. The address and model come from PARLO_LLM_URL and PARLO_LLM_MODEL.",
        licence: "Your provider",
    },
];

pub(super) fn online_name(id: &str) -> Option<&'static str> {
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

pub(super) fn needs_key(id: &str) -> bool {
    matches!(
        id,
        "deepl" | "google-cloud" | "microsoft" | "amazon" | "llm"
    )
}

pub(super) fn installed(id: &str) -> bool {
    crate::models::status()
        .iter()
        .any(|model| model.id == id && model.installed)
}

pub(super) fn chosen(config: &parlo_core::settings::Config) -> String {
    let provider = config.translation_provider.trim();
    if !provider.is_empty() {
        return provider.to_string();
    }
    let model = config.translation.trim();
    if model.is_empty() {
        "mt-m2m100-418m".to_string()
    } else {
        model.to_string()
    }
}

pub(super) fn state(
    id: &str,
    config: &parlo_core::settings::Config,
) -> (&'static str, &'static str) {
    match id {
        "mymemory" | "google-translate" => ("ready", "use"),
        "deepl" | "google-cloud" | "microsoft" | "amazon" | "llm" => {
            if crate::models::translate::key_for(config, id).is_none() {
                ("needs-key", "key")
            } else {
                ("ready", "use")
            }
        }
        "mt-m2m100-418m" => {
            if installed(id) {
                ("ready", "use")
            } else {
                ("needs-download", "download")
            }
        }
        "mt-nllb-200" => {
            if !installed(id) {
                ("needs-download", "download")
            } else if !crate::licence::accepted_model(id) {
                ("needs-licence", "licence")
            } else {
                ("ready", "use")
            }
        }
        _ => ("unavailable", "none"),
    }
}

pub(super) fn body() -> String {
    let config = crate::config::load();
    let here = chosen(&config);
    let engines: Vec<Value> = ENGINES
        .iter()
        .map(|engine| {
            let (state, action) = state(engine.id, &config);
            json!({
                "id": engine.id,
                "name": engine.name,
                "kind": engine.kind,
                "note": engine.note,
                "licence": engine.licence,
                "state": state,
                "action": action,
                "chosen": here == engine.id,
            })
        })
        .collect();
    let saved_keys: Vec<&str> = ENGINES
        .iter()
        .filter(|engine| needs_key(engine.id))
        .filter(|engine| crate::models::translate::key_for(&config, engine.id).is_some())
        .map(|engine| engine.id)
        .collect();
    let (from, to) = crate::translation_store::direction(&config.from, &config.to);
    let terms = crate::translation_store::terms(&from, &to);
    json!({
        "engines": engines,
        "chosen": here,
        "online": config.translation_online,
        "saved_keys": saved_keys,
        "region": config.translation_regions.get("amazon").cloned().unwrap_or_default(),
        "url": config.translation_url,
        "model": config.translation_model,
        "from": from,
        "to": to,
        "terms": terms,
        "translate_shortcut": config.translate_shortcut,
    })
    .to_string()
}
