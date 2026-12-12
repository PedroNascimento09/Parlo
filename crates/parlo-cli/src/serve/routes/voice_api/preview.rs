use super::*;

pub(crate) fn preview(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    _headers: &[(String, String)],
    _token: &str,
    _body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    let id = ask
        .path
        .trim_start_matches("/v1/voices/")
        .trim_end_matches("/preview")
        .trim_matches('/');
    let Some(row) = voice_row(id) else {
        return respond_json(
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
        .map(|()| Flow::Serve);
    };
    let language = row["labels"]["language"]
        .as_str()
        .unwrap_or("")
        .to_ascii_lowercase();
    let sentence = crate::voices::preview_sentence(&language);
    if crate::config::load().voice_previews {
        if let Some(cached) = crate::voices::read_preview(id, &language) {
            return respond(stream, "200 OK", "audio/wav", &cached).map(|()| Flow::Serve);
        }
    }
    let (pcm16, rate) = match session.speak_with_voice_reading(id, sentence, None, None) {
        Ok(speech) => speech,
        Err(error) => {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &serde_json::json!({ "detail": { "status": "error", "message": error } })
                    .to_string(),
            )
            .map(|()| Flow::Serve)
        }
    };
    let wav = match encode_wav(&pcm16, rate) {
        Ok(wav) => wav,
        Err(error) => {
            return respond_json(
                stream,
                "500 Internal Server Error",
                &serde_json::json!({ "detail": { "status": "error", "message": error } })
                    .to_string(),
            )
            .map(|()| Flow::Serve)
        }
    };
    if crate::config::load().voice_previews {
        let _ = crate::voices::write_preview(id, &language, &wav);
    }
    respond(stream, "200 OK", "audio/wav", &wav).map(|()| Flow::Serve)
}

pub(crate) fn preview_stats(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    _body: &[u8],
    _session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let _ = ask;
    let (files, bytes) = crate::voices::preview_stats();
    respond_json(
        stream,
        "200 OK",
        &serde_json::json!({ "files": files, "bytes": bytes }).to_string(),
    )
    .map(|()| Flow::Serve)
}

pub(crate) fn preview_clear(
    ask: Ask<'_>,
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    _body: &[u8],
    _session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let _ = ask;
    let (files, bytes) = crate::voices::clear_previews();
    respond_json(
        stream,
        "200 OK",
        &serde_json::json!({ "files": files, "bytes": bytes }).to_string(),
    )
    .map(|()| Flow::Serve)
}
