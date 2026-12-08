use super::*;

pub fn as_json() -> String {
    let rows: Vec<serde_json::Value> = readings().iter().map(Reading::as_json).collect();
    serde_json::json!({
        "schema": 1,
        "audio_seconds": 2.5,
        "rows": rows,
    })
    .to_string()
}

pub fn as_markdown() -> String {
    let rows: Vec<serde_json::Value> = readings().iter().map(Reading::as_json).collect();
    table(&rows)
}

pub(crate) fn table(rows: &[serde_json::Value]) -> String {
    let mut text = String::from(
        "| Engine | Device | Result | RTF | Frames | Hardware | Commit |\n|---|---|---|---|---|---|---|\n",
    );
    for row in rows {
        let rtf = match row["rtf"].as_f64() {
            Some(value) => format!("{value:.3}"),
            None => "-".to_string(),
        };
        text.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            row["engine"].as_str().unwrap_or("-"),
            row["device"].as_str().unwrap_or("-"),
            row["state"].as_str().unwrap_or("-"),
            rtf,
            row["frames"].as_u64().unwrap_or_default(),
            row["hardware"].as_str().unwrap_or("-"),
            row["commit"].as_str().unwrap_or("-"),
        ));
    }
    text
}
