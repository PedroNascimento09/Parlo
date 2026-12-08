use super::*;

pub(crate) fn models(
    _ask: Ask<'_>,
    stream: &mut dyn Stream,
    _headers: &[(String, String)],
    _token: &str,
    _body: &[u8],
    _session: &Session,
) -> Result<Flow, String> {
    let payload = serde_json::json!({
        "models": [{
            "model_id": "parlo_tts",
            "name": "Parlo speech",
            "can_do_text_to_speech": true,
            "languages": [],
        }]
    });
    respond_json(stream, "200 OK", &payload.to_string()).map(|()| Flow::Serve)
}

pub(crate) fn format_of(query: &str, body: &serde_json::Value) -> String {
    if let Some(value) = body.get("output_format").and_then(|value| value.as_str()) {
        return value.to_ascii_lowercase();
    }
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == "output_format")
        .map(|(_, value)| value.to_ascii_lowercase())
        .unwrap_or_else(|| "mp3_44100_128".to_string())
}
