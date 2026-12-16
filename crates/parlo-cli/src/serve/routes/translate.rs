// SPDX-License-Identifier: AGPL-3.0-only
use crate::serve::auth::authorised;
use crate::serve::http::{respond_json, Stream};
use crate::serve::{json_string, Flow, Session};
#[cfg(test)]
use catalog::{state, ENGINES};
use serde_json::{json, Value};

mod catalog;
mod extras;
use catalog::{body, chosen, installed, needs_key, online_name, test_engine};

pub(super) fn ready(config: &parlo_core::settings::Config, id: &str) -> Result<(), String> {
    let online = online_name(id);
    let key = crate::models::translate::key_for(config, id).unwrap_or_default();
    if online.is_some() {
        if !config.translation_online {
            return Err(
                "Turn online engines on first, because the text leaves this computer.".to_string(),
            );
        }
        if needs_key(id) && key.is_empty() {
            return Err("Save the key for that engine first.".to_string());
        }
        if id == "llm" && config.translation_url.trim().is_empty() {
            return Err("Save the address for the language model first.".to_string());
        }
    } else if crate::models::translate::switch().is_none() {
        return Err("Download or accept a translation model in Models first.".to_string());
    }
    Ok(())
}

pub(super) fn probe(
    session: &Session,
    config: &parlo_core::settings::Config,
    id: &str,
    from: &str,
    to: &str,
    text: &str,
) -> Result<String, String> {
    let online = online_name(id);
    let key = crate::models::translate::key_for(config, id).unwrap_or_default();
    let probe = parlo_core::engine::TextProbe {
        provider: online.unwrap_or(""),
        source: from,
        target: to,
        text,
        key: &key,
        url: &config.translation_url,
        model: &config.translation_model,
    };
    session.translate_probe(&probe)
}

pub(crate) fn extras(
    method: &str,
    path: &str,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Option<Result<Flow, String>> {
    extras::route(method, path, stream, headers, token, body, session)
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
    let mut direction_refusal = None;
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
        let mut wanted_direction: Option<(String, String)> = None;
        if request
            .get("swap")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            let (from, to) = crate::translation_store::direction(&config.from, &config.to);
            wanted_direction = Some((to, from));
        }
        if request.get("from").is_some() || request.get("to").is_some() {
            let (mut from, mut to) = wanted_direction
                .clone()
                .unwrap_or_else(|| crate::translation_store::direction(&config.from, &config.to));
            if let Some(value) = request.get("from").and_then(Value::as_str) {
                from = value.trim().to_string();
            }
            if let Some(value) = request.get("to").and_then(Value::as_str) {
                to = value.trim().to_string();
            }
            wanted_direction = Some((from, to));
        }
        if let Some((from, to)) = wanted_direction {
            if let Err(error) = crate::translation_store::set_direction(&from, &to) {
                direction_refusal = Some(error);
            }
        }
    }
    if let Some(sentence) = direction_refusal {
        return respond_json(
            stream,
            "400 Bad Request",
            &format!("{{\"error\":\"{}\"}}", json_string(&sentence)),
        )
        .map(|()| Flow::Serve);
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
    let (mut from, mut to) = crate::translation_store::direction(&config.from, &config.to);
    if let Some(value) = request.get("from").and_then(Value::as_str) {
        from = value.trim().to_ascii_lowercase();
    }
    if let Some(value) = request.get("to").and_then(Value::as_str) {
        to = value.trim().to_ascii_lowercase();
    }
    if !crate::config::check_language(&from) || !crate::config::check_language(&to) || from == to {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"Pick two different languages in Settings.\"}",
        )
        .map(|()| Flow::Serve);
    }
    if let Err(error) = ready(&config, &id) {
        return respond_json(
            stream,
            "400 Bad Request",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve);
    }
    let terms = crate::translation_store::terms(&from, &to);
    let pieces = if id == "mymemory" {
        crate::translation_store::segments_with_limit(text, 400)
    } else {
        vec![crate::translation_store::Segment {
            text: text.to_string(),
            joiner: "",
        }]
    };
    let mut translation = String::new();
    for piece in pieces {
        let part = match crate::translation_store::translate_chunk(
            &piece.text,
            &terms,
            |protected| probe(session, &config, &id, &from, &to, protected),
        ) {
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
        if !translation.is_empty() {
            translation.push_str(piece.joiner);
        }
        translation.push_str(&part);
    }
    let remember = request
        .get("remember")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let entry = if remember {
        crate::translation_store::record(&from, &to, &id, text, &translation).ok()
    } else {
        None
    };
    let mut body = json!({
        "text": text,
        "translation": translation,
        "from": from,
        "to": to,
        "engine": id,
    });
    if let Some(entry) = entry {
        body["id"] = json!(entry.id);
        body["entry"] = json!(entry);
    }
    respond_json(stream, "200 OK", &body.to_string()).map(|()| Flow::Serve)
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
        let mut config = parlo_core::settings::Config {
            translation_online: true,
            translation_key: "abc:def".to_string(),
            ..parlo_core::settings::Config::default()
        };
        assert_eq!(
            pick(&mut config, "something-else"),
            Some("That engine is not in this build yet. Choose another one.")
        );
    }

    #[test]
    fn the_free_google_endpoint_needs_no_key_but_does_need_consent() {
        assert_eq!(
            state("google-translate", &parlo_core::settings::Config::default()),
            ("ready", "use")
        );
        let mut config = parlo_core::settings::Config {
            translation_online: true,
            ..parlo_core::settings::Config::default()
        };
        assert_eq!(pick(&mut config, "google-translate"), None);
        assert_eq!(config.translation_provider, "google-translate");
        assert_eq!(state("microsoft", &config), ("needs-key", "key"));
    }

    #[test]
    fn a_keyed_engine_becomes_ready_once_a_key_is_saved() {
        let config = parlo_core::settings::Config {
            translation_key: "abc".to_string(),
            ..parlo_core::settings::Config::default()
        };
        assert_eq!(state("amazon", &config), ("ready", "use"));
        assert_eq!(state("llm", &config), ("ready", "use"));
    }
}
