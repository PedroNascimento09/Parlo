// SPDX-License-Identifier: AGPL-3.0-only
use crate::serve::auth::authorised;
use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Session};
use serde_json::{json, Value};

fn probe_sentence(from: &str) -> &'static str {
    match from {
        "pt" => "Bom dia, o comboio parte às oito.",
        _ => "Good morning, the train leaves at eight.",
    }
}

fn test_engine(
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
    let from = config.from.trim();
    let to = config.to.trim();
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

struct Engine {
    id: &'static str,
    name: &'static str,
    kind: &'static str,
    note: &'static str,
    licence: &'static str,
}

const ENGINES: &[Engine] = &[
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

fn online_name(id: &str) -> Option<&'static str> {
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

fn needs_key(id: &str) -> bool {
    matches!(
        id,
        "deepl" | "google-cloud" | "microsoft" | "amazon" | "llm"
    )
}

fn installed(id: &str) -> bool {
    crate::models::status()
        .iter()
        .any(|model| model.id == id && model.installed)
}

fn chosen(config: &parlo_core::settings::Config) -> String {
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

fn state(id: &str, config: &parlo_core::settings::Config) -> (&'static str, &'static str) {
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

fn body() -> String {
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
    json!({
        "engines": engines,
        "chosen": here,
        "online": config.translation_online,
        "saved_keys": saved_keys,
        "region": config.translation_regions.get("amazon").cloned().unwrap_or_default(),
        "url": config.translation_url,
        "model": config.translation_model,
        "from": config.from,
        "to": config.to,
    })
    .to_string()
}

pub(crate) fn get(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    respond_json(stream, "200 OK", &body()).map(|()| Flow::Serve)
}

pub(crate) fn post(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body_bytes: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let request: Value = match serde_json::from_slice(body_bytes) {
        Ok(request) => request,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
            )
            .map(|()| Flow::Serve)
        }
    };
    let testing = request
        .get("test")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut config = crate::config::load();
    let mut refusal = None;
    if !testing {
        if let Some(engine) = request.get("engine").and_then(Value::as_str) {
            refusal = pick(&mut config, engine.trim());
        }
    }
    if refusal.is_none() {
        if let Some(keys) = request.get("keys").and_then(Value::as_object) {
            for (id, key) in keys {
                if let Some(key) = key.as_str() {
                    if key.trim().is_empty() {
                        config.translation_keys.remove(id);
                    } else {
                        config
                            .translation_keys
                            .insert(id.to_string(), key.trim().to_string());
                    }
                }
            }
        }
        if let Some(regions) = request.get("regions").and_then(Value::as_object) {
            for (id, region) in regions {
                if let Some(region) = region.as_str() {
                    if region.trim().is_empty() {
                        config.translation_regions.remove(id);
                    } else {
                        config
                            .translation_regions
                            .insert(id.to_string(), region.trim().to_string());
                    }
                }
            }
        }
        if let Some(url) = request.get("url").and_then(Value::as_str) {
            config.translation_url = url.trim().to_string();
        }
        if let Some(model) = request.get("model").and_then(Value::as_str) {
            config.translation_model = model.trim().to_string();
        }
        if let Some(online) = request.get("online").and_then(Value::as_bool) {
            config.translation_online = online;
            if !online {
                config.translation_provider.clear();
            }
        }
    }
    if let Some(sentence) = refusal {
        return respond_json(
            stream,
            "400 Bad Request",
            &format!("{{\"error\":\"{}\"}}", json_string(sentence)),
        )
        .map(|()| Flow::Serve);
    }
    if let Err(error) = crate::config::save(&config) {
        return respond_json(
            stream,
            "500 Internal Server Error",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve);
    }
    let mut rendered = body();
    if testing {
        let id = request
            .get("engine")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let (ok, text) = test_engine(session, id, &config);
        let mut parsed: Value = serde_json::from_str(&rendered).unwrap_or(Value::Null);
        parsed["test"] = json!({ "ok": ok, "text": text });
        rendered = parsed.to_string();
    }
    respond_json(stream, "200 OK", &rendered).map(|()| Flow::Serve)
}

pub(crate) fn text(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body_bytes: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let request: Value = match serde_json::from_slice(body_bytes) {
        Ok(request) => request,
        Err(error) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(&error.to_string())),
            )
            .map(|()| Flow::Serve)
        }
    };
    let text = request
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if text.is_empty() {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"Type a sentence first.\"}",
        )
        .map(|()| Flow::Serve);
    }
    if text.chars().count() > 2000 {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"Keep the sentence under 2000 characters.\"}",
        )
        .map(|()| Flow::Serve);
    }
    let config = crate::config::load();
    let id = chosen(&config);
    let from = config.from.trim().to_string();
    let to = config.to.trim().to_string();
    if from == to {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"Pick two different languages in Settings.\"}",
        )
        .map(|()| Flow::Serve);
    }
    let online = online_name(&id);
    let key = crate::models::translate::key_for(&config, &id).unwrap_or_default();
    if online.is_some() {
        if !config.translation_online {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"Turn online engines on first, because the text leaves this computer.\"}",
            )
            .map(|()| Flow::Serve);
        }
        if needs_key(&id) && key.is_empty() {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"Save the key for that engine first.\"}",
            )
            .map(|()| Flow::Serve);
        }
        if id == "llm" && config.translation_url.trim().is_empty() {
            return respond_json(
                stream,
                "400 Bad Request",
                "{\"error\":\"Save the address for the language model first.\"}",
            )
            .map(|()| Flow::Serve);
        }
    } else if crate::models::translate::switch().is_none() {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"Download or accept a translation model in Models first.\"}",
        )
        .map(|()| Flow::Serve);
    }
    let probe = parlo_core::engine::TextProbe {
        provider: online.unwrap_or(""),
        source: &from,
        target: &to,
        text,
        key: &key,
        url: &config.translation_url,
        model: &config.translation_model,
    };
    let translation = match session.translate_probe(&probe) {
        Ok(value) if !value.trim().is_empty() => value.trim().to_string(),
        Ok(_) => {
            return respond_json(
                stream,
                "502 Bad Gateway",
                "{\"error\":\"The translator gave no words back. Try again, or choose another model in Models.\"}",
            )
            .map(|()| Flow::Serve)
        }
        Err(sentence) => {
            return respond_json(
                stream,
                "400 Bad Request",
                &format!("{{\"error\":\"{}\"}}", json_string(&sentence)),
            )
            .map(|()| Flow::Serve)
        }
    };
    let body = json!({
        "text": text,
        "translation": translation,
        "from": from,
        "to": to,
        "engine": id,
    })
    .to_string();
    respond_json(stream, "200 OK", &body).map(|()| Flow::Serve)
}

fn pick(config: &mut parlo_core::settings::Config, engine: &str) -> Option<&'static str> {
    if engine == "mt-m2m100-418m" {
        if !installed(engine) {
            return Some("Download M2M100 418M first.");
        }
        config.translation = engine.to_string();
        config.translation_provider.clear();
        return None;
    }
    if engine == "mt-nllb-200" {
        if !installed(engine) {
            return Some("Download NLLB-200 first.");
        }
        if !crate::licence::accepted_model(engine) {
            return Some("Read and accept the NLLB-200 terms first.");
        }
        config.translation = engine.to_string();
        config.translation_provider.clear();
        return None;
    }
    if online_name(engine).is_some() {
        if !config.translation_online {
            return Some("Turn online engines on first, because the text leaves this computer.");
        }
        if needs_key(engine) && crate::models::translate::key_for(config, engine).is_none() {
            return Some("Save the key for that engine first.");
        }
        config.translation.clear();
        config.translation_provider = engine.to_string();
        return None;
    }
    Some("That engine is not in this build yet. Choose another one.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_engine_has_a_name_and_a_note() {
        assert_eq!(ENGINES.len(), 9);
        for engine in ENGINES {
            assert!(!engine.name.is_empty());
            assert!(!engine.note.is_empty());
            assert!(engine.kind == "local" || engine.kind == "online");
        }
    }

    #[test]
    fn every_online_row_names_the_engine_behind_it() {
        assert_eq!(online_name("deepl"), Some("deepl"));
        assert_eq!(online_name("mymemory"), Some("mymemory"));
        assert_eq!(online_name("google-translate"), Some("google-free"));
        assert_eq!(online_name("google-cloud"), Some("google-cloud"));
        assert_eq!(online_name("microsoft"), Some("microsoft"));
        assert_eq!(online_name("amazon"), Some("amazon"));
        assert_eq!(online_name("llm"), Some("llm"));
        assert!(!needs_key("google-translate"));
        assert!(needs_key("google-cloud"));
        assert!(crate::models::translate::languages("deepl")
            .unwrap()
            .contains(&"pt"));
        assert!(!crate::models::translate::languages("deepl")
            .unwrap()
            .contains(&"hi"));
        assert!(crate::models::translate::languages("mymemory")
            .unwrap()
            .contains(&"hi"));
    }

    #[test]
    fn the_chosen_engine_is_the_one_the_person_picked() {
        let mut config = parlo_core::settings::Config::default();
        assert_eq!(chosen(&config), "mt-m2m100-418m");
        config.translation = "mt-m2m100-418m".to_string();
        assert_eq!(chosen(&config), "mt-m2m100-418m");
        config.translation = "mt-nllb-200".to_string();
        assert_eq!(chosen(&config), "mt-nllb-200");
        config.translation_provider = "deepl".to_string();
        assert_eq!(chosen(&config), "deepl");
    }

    #[test]
    fn an_online_engine_needs_a_key_and_a_consent() {
        let mut config = parlo_core::settings::Config::default();
        assert_eq!(state("deepl", &config), ("needs-key", "key"));
        assert_eq!(
            pick(&mut config, "deepl"),
            Some("Turn online engines on first, because the text leaves this computer.")
        );
        config.translation_online = true;
        assert_eq!(
            pick(&mut config, "deepl"),
            Some("Save the key for that engine first.")
        );
        config.translation_key = "abc".to_string();
        assert_eq!(pick(&mut config, "deepl"), None);
        assert_eq!(config.translation_provider, "deepl");
    }

    #[test]
    fn an_engine_this_build_does_not_run_is_refused_in_a_sentence() {
        let mut config = parlo_core::settings::Config::default();
        config.translation_online = true;
        config.translation_key = "abc:def".to_string();
        assert_eq!(
            pick(&mut config, "something-else"),
            Some("That engine is not in this build yet. Choose another one.")
        );
    }

    #[test]
    fn the_free_google_endpoint_needs_no_key_but_does_need_consent() {
        let mut config = parlo_core::settings::Config::default();
        assert_eq!(state("google-translate", &config), ("ready", "use"));
        config.translation_online = true;
        assert_eq!(pick(&mut config, "google-translate"), None);
        assert_eq!(config.translation_provider, "google-translate");
        assert_eq!(state("microsoft", &config), ("needs-key", "key"));
    }

    #[test]
    fn a_keyed_engine_becomes_ready_once_a_key_is_saved() {
        let mut config = parlo_core::settings::Config::default();
        config.translation_key = "abc".to_string();
        assert_eq!(state("amazon", &config), ("ready", "use"));
        assert_eq!(state("llm", &config), ("ready", "use"));
    }
}
