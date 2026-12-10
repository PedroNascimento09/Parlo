// SPDX-License-Identifier: AGPL-3.0-only
use crate::serve::auth::authorised;
use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow};
use serde_json::{json, Value};

struct Engine {
    id: &'static str,
    name: &'static str,
    kind: &'static str,
    note: &'static str,
    licence: &'static str,
}

const ENGINES: &[Engine] = &[
    Engine {
        id: "argos",
        name: "Argos",
        kind: "local",
        note: "Local and fast. Downloads one small pack per direction and runs offline after that.",
        licence: "CC-BY-4.0 and Apache-2.0 packs",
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
        id: "amazon",
        name: "Amazon Translate",
        kind: "online",
        note: "Not in this build yet. Pick a local engine or DeepL.",
        licence: "Amazon terms",
    },
    Engine {
        id: "google-translate",
        name: "Google Translate",
        kind: "online",
        note: "Not in this build yet. Its free endpoint has no terms Parlo can stand behind.",
        licence: "Google terms",
    },
    Engine {
        id: "google-cloud",
        name: "Google Cloud Translation",
        kind: "online",
        note: "Not in this build yet. Pick a local engine or DeepL.",
        licence: "Google terms",
    },
    Engine {
        id: "microsoft",
        name: "Microsoft Translator",
        kind: "online",
        note: "Not in this build yet. Pick a local engine or DeepL.",
        licence: "Microsoft terms",
    },
    Engine {
        id: "llm",
        name: "Language model",
        kind: "online",
        note: "Not in this build yet. The Intelligence endpoint will serve it.",
        licence: "Your provider",
    },
];

fn online_name(id: &str) -> Option<&'static str> {
    match id {
        "deepl" => Some("deepl"),
        "mymemory" => Some("mymemory"),
        _ => None,
    }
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
        "argos".to_string()
    } else {
        model.to_string()
    }
}

fn state(id: &str, config: &parlo_core::settings::Config) -> (&'static str, &'static str) {
    match id {
        "argos" | "mymemory" => ("ready", "use"),
        "deepl" => {
            if config.translation_key.trim().is_empty() {
                ("needs-key", "key")
            } else {
                ("ready", "use")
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
    json!({
        "engines": engines,
        "chosen": here,
        "online": config.translation_online,
        "key_saved": !config.translation_key.trim().is_empty(),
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
    let mut config = crate::config::load();
    let mut refusal = None;
    if let Some(engine) = request.get("engine").and_then(Value::as_str) {
        refusal = pick(&mut config, engine.trim());
    }
    if refusal.is_none() {
        if let Some(key) = request.get("key").and_then(Value::as_str) {
            config.translation_key = key.trim().to_string();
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
    respond_json(stream, "200 OK", &body()).map(|()| Flow::Serve)
}

fn pick(config: &mut parlo_core::settings::Config, engine: &str) -> Option<&'static str> {
    if engine == "argos" {
        config.translation.clear();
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
    if let Some(name) = online_name(engine) {
        if !config.translation_online {
            return Some("Turn online engines on first, because the text leaves this computer.");
        }
        if name == "deepl" && config.translation_key.trim().is_empty() {
            return Some("Save a DeepL key first.");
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
    fn the_two_online_engines_this_build_has_are_named() {
        assert_eq!(online_name("deepl"), Some("deepl"));
        assert_eq!(online_name("mymemory"), Some("mymemory"));
        assert_eq!(online_name("amazon"), None);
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
        assert_eq!(chosen(&config), "argos");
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
        assert_eq!(pick(&mut config, "deepl"), Some("Save a DeepL key first."));
        config.translation_key = "abc".to_string();
        assert_eq!(pick(&mut config, "deepl"), None);
        assert_eq!(config.translation_provider, "deepl");
    }

    #[test]
    fn an_engine_this_build_does_not_run_is_refused_in_a_sentence() {
        let mut config = parlo_core::settings::Config::default();
        assert_eq!(
            pick(&mut config, "amazon"),
            Some("That engine is not in this build yet. Choose another one.")
        );
    }
}
