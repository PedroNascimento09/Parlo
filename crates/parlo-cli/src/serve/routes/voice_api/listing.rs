use super::*;

pub(crate) fn voice_rows() -> Vec<serde_json::Value> {
    let installed: std::collections::HashMap<&str, bool> = crate::models::status()
        .into_iter()
        .map(|model| (model.id, model.installed))
        .collect();
    let mut rows: Vec<serde_json::Value> = Vec::new();
    for engine in crate::registry::SYNTHESIS {
        for id in engine.voices {
            let Some(spec) = crate::registry::model(id) else {
                continue;
            };
            let meta = crate::voice_meta::of(id, spec);
            let mut labels = serde_json::Map::new();
            labels.insert("source".to_string(), "parlo".into());
            labels.insert("engine".to_string(), engine.id.into());
            labels.insert(
                "language".to_string(),
                spec.languages.first().copied().unwrap_or("").into(),
            );
            labels.insert(
                "installed".to_string(),
                installed.get(id).copied().unwrap_or(false).into(),
            );
            labels.insert("licence".to_string(), spec.licence.into());
            labels.insert("tier".to_string(), crate::registry::tier(engine).into());
            labels.insert("size_mb".to_string(), (spec.bytes / 1_000_000).into());
            let mut sources = serde_json::Map::new();
            if let Some(accent) = meta.accent {
                labels.insert("accent".to_string(), accent.into());
                sources.insert(
                    "accent".to_string(),
                    "kokoro speaker id: a_ American, b_ British".into(),
                );
            }
            if let Some(gender) = meta.gender {
                labels.insert("gender".to_string(), gender.into());
                sources.insert(
                    "gender".to_string(),
                    "kokoro speaker id: _f_ female, _m_ male".into(),
                );
            }
            if let Some(variant) = meta.variant {
                labels.insert("variant".to_string(), variant.into());
                sources.insert("variant".to_string(), "catalogue language tag".into());
            }
            let mut row = serde_json::json!({
                "voice_id": id,
                "name": spec.name,
                "category": "premade",
                "labels": serde_json::Value::Object(labels),
            });
            if !sources.is_empty() {
                row["metadata_sources"] = serde_json::Value::Object(sources);
            }
            rows.push(row);
        }
    }
    rows.sort_by(|left, right| left["voice_id"].as_str().cmp(&right["voice_id"].as_str()));
    rows
}

pub(crate) fn voice_row(id: &str) -> Option<serde_json::Value> {
    voice_rows()
        .into_iter()
        .find(|row| row["voice_id"].as_str() == Some(id))
}

pub(crate) fn voices_here() -> String {
    let mut ids: Vec<&str> = crate::registry::SYNTHESIS
        .iter()
        .flat_map(|engine| engine.voices.iter().copied())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.join(", ")
}

pub(crate) fn query_value(query: &str, key: &str) -> Option<String> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value.replace('+', " ").replace("%20", " ").to_string())
}

pub(crate) fn carries(row: &serde_json::Value, key: &str, wanted: &str) -> bool {
    row["labels"][key]
        .as_str()
        .map(|value| value.eq_ignore_ascii_case(wanted))
        .unwrap_or(false)
}

pub(crate) fn variants(rows: &[serde_json::Value]) -> Vec<String> {
    let mut tags: Vec<String> = rows
        .iter()
        .filter_map(|row| row["labels"]["variant"].as_str().map(|tag| tag.to_string()))
        .collect();
    tags.sort_unstable();
    tags.dedup();
    tags
}

pub(crate) fn voices_page(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    _headers: &[(String, String)],
    _token: &str,
    _body: &[u8],
    _session: &Session,
) -> Result<Flow, String> {
    let mut rows = voice_rows();
    let tags = variants(&rows);
    for (key, allowed) in [
        ("gender", &["female", "male"][..]),
        ("accent", &["american", "british"][..]),
    ] {
        if let Some(wanted) = query_value(ask.query, key) {
            let wanted = wanted.trim().to_ascii_lowercase();
            if !allowed.contains(&wanted.as_str()) {
                return refuse(
                    stream,
                    "400 Bad Request",
                    key,
                    &format!(
                        "there is no {key} named {wanted}; ask for one of {}",
                        allowed.join(", ")
                    ),
                );
            }
            rows.retain(|row| carries(row, key, &wanted));
        }
    }
    if let Some(wanted) = query_value(ask.query, "variant") {
        if !tags.iter().any(|tag| tag.eq_ignore_ascii_case(&wanted)) {
            return refuse(
                stream,
                "400 Bad Request",
                "variant",
                &format!(
                    "there is no variant named {wanted}; ask for one of {}",
                    tags.join(", ")
                ),
            );
        }
        rows.retain(|row| carries(row, "variant", &wanted));
    }
    if let Some(search) = query_value(ask.query, "search") {
        let needle = search.trim().to_ascii_lowercase();
        if !needle.is_empty() {
            rows.retain(|row| {
                row["voice_id"]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase()
                    .contains(&needle)
                    || row["name"]
                        .as_str()
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                        .contains(&needle)
                    || row["labels"]["language"]
                        .as_str()
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                        .contains(&needle)
            });
        }
    }
    let payload = serde_json::json!({ "voices": rows });
    respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve)
}

pub(crate) fn voice_detail(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    _headers: &[(String, String)],
    _token: &str,
    _body: &[u8],
    _session: &Session,
) -> Result<Flow, String> {
    let id = ask.path.trim_start_matches("/v1/voices/").trim_matches('/');
    match voice_row(id) {
        Some(row) => respond_json(stream, "200 OK", &row.to_string()).map(|()| Flow::Serve),
        None => respond_json(
            stream,
            "404 Not Found",
            &serde_json::json!({
                "detail": {
                    "status": "not_found",
                    "message": format!("there is no voice named {id}; ask for one of {}", voices_here()),
                    "param": "voice_id",
                }
            })
            .to_string(),
        )
        .map(|()| Flow::Serve),
    }
}
