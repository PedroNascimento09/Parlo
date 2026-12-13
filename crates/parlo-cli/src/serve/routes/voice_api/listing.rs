use super::*;

pub(crate) fn voice_rows() -> Vec<serde_json::Value> {
    let rows: Vec<serde_json::Value> = crate::voices::catalogue()["voices"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|voice| {
            let mut labels = serde_json::Map::new();
            labels.insert("source".to_string(), "parlo".into());
            for key in ["engine", "language", "installed", "licence", "tier"] {
                if let Some(value) = voice.get(key) {
                    labels.insert(key.to_string(), value.clone());
                }
            }
            for key in ["dialect", "gender", "pitch", "age", "whisper"] {
                if let Some(value) = voice.get(key) {
                    if !value.is_null() && value.as_str() != Some("") {
                        labels.insert(key.to_string(), value.clone());
                    }
                }
            }
            if let Some(accent) = voice["accent"].as_str() {
                let accent = accent.trim_end_matches(" accent").to_lowercase();
                if !accent.is_empty() {
                    labels.insert("accent".to_string(), accent.into());
                }
            }
            labels.insert(
                "language".to_string(),
                voice
                    .get("languages")
                    .and_then(|list| list.get(0))
                    .cloned()
                    .unwrap_or_else(|| "".into()),
            );
            serde_json::json!({
                "voice_id": voice["id"],
                "name": voice["name"],
                "category": "premade",
                "labels": serde_json::Value::Object(labels),
                "tags": voice["tags"],
            })
        })
        .collect();
    let mut rows = rows;
    rows.extend(profile_rows());
    rows
}

/// The saved profiles a person cloned, so they are readable through the same
/// door as the catalogue voices: named here, listed here, and spoken here.
pub(crate) fn profile_rows() -> Vec<serde_json::Value> {
    let store = parlo_core::voice::Store::new(crate::config::data_root().join("voices"));
    let profiles = store.list().unwrap_or_default();
    profiles
        .into_iter()
        .filter(|profile| profile.usable())
        .map(|profile| {
            let mut labels = serde_json::Map::new();
            labels.insert("source".to_string(), "parlo".into());
            labels.insert("language".to_string(), profile.language.clone().into());
            labels.insert("cloned".to_string(), true.into());
            labels.insert("installed".to_string(), true.into());
            serde_json::json!({
                "voice_id": crate::clone::voice_id(&profile.id),
                "name": profile.label,
                "category": "clone",
                "labels": serde_json::Value::Object(labels),
                "tags": [],
            })
        })
        .collect()
}

pub(crate) fn voice_row(id: &str) -> Option<serde_json::Value> {
    voice_rows()
        .into_iter()
        .find(|row| row["voice_id"].as_str() == Some(id))
}

pub(crate) fn voices_here() -> String {
    let mut ids: Vec<String> = crate::voices::catalogue()["voices"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|v| v.get("id")?.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    ids.extend(
        profile_rows()
            .iter()
            .filter_map(|row| row["voice_id"].as_str().map(|id| id.to_string())),
    );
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

pub(crate) fn dialects(rows: &[serde_json::Value]) -> Vec<String> {
    let mut tags: Vec<String> = rows
        .iter()
        .filter_map(|row| row["labels"]["dialect"].as_str().map(|tag| tag.to_string()))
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
    let tags = dialects(&rows);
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
    if let Some(wanted) = query_value(ask.query, "dialect") {
        if !tags.iter().any(|tag| tag.eq_ignore_ascii_case(&wanted)) {
            return refuse(
                stream,
                "400 Bad Request",
                "dialect",
                &format!(
                    "there is no dialect named {wanted}; ask for one of {}",
                    tags.join(", ")
                ),
            );
        }
        rows.retain(|row| carries(row, "dialect", &wanted));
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
