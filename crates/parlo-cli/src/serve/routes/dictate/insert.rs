use super::*;

pub(crate) fn insert(
    stream: &mut dyn Stream,
    headers: &[(String, String)],
    token: &str,
    body: &[u8],
    session: &Session,
) -> Result<Flow, String> {
    if !authorised(headers, token) {
        return respond_json(stream, "401 Unauthorized", "{\"error\":\"wrong token\"}")
            .map(|()| Flow::Serve);
    }
    let request: InsertRequest = match serde_json::from_slice(body) {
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
    if request.text.trim().is_empty() {
        return respond_json(
            stream,
            "400 Bad Request",
            "{\"error\":\"nothing to write\"}",
        )
        .map(|()| Flow::Serve);
    }
    let latency = request.latency_ms.min(60_000);
    let stored = crate::config::load();
    let (text, send) = if request.live {
        (request.text.clone(), false)
    } else {
        crate::finish::compose(&request.text, stored.trailing_space, stored.submit)
    };
    let outcome = if request.live {
        session.live_text(&request.text, &request.replace)
    } else {
        session.insert_text(&text, &request.replace, latency)
    };
    match outcome {
        Ok(()) => {
            let mut polished = String::new();
            let mut polish_ms = 0u64;
            if request.polish && !request.live {
                let began = Instant::now();
                if let Ok(cleaned) = session.clean_text(request.text.trim(), None) {
                    polish_ms = began.elapsed().as_millis() as u64;
                    let cleaned =
                        crate::finish::compose(cleaned.trim(), stored.trailing_space, false).0;
                    if within_grace(polish_ms)
                        && !cleaned.trim().is_empty()
                        && cleaned.trim() != request.text.trim()
                        && session.insert_text(&cleaned, &text, 0).is_ok()
                    {
                        polished = cleaned.trim().to_string();
                    }
                }
            }
            let mut sent = false;
            let mut send_note = String::new();
            if send {
                match session.press_enter() {
                    Ok(()) => sent = true,
                    Err(error) => {
                        println!("the dictation landed but Enter was not pressed: {error}");
                        send_note = error;
                    }
                }
            }
            if request.double_enter && sent {
                let _ = session.press_enter();
            }
            respond_json(
            stream,
            "200 OK",
            &format!(
                "{{\"inserted\":true,\"polished\":\"{}\",\"polish_ms\":{polish_ms},\"sent\":{sent},\"send_note\":\"{}\"}}",
                json_string(&polished),
                json_string(&send_note)
            ),
        )
        .map(|()| Flow::Serve)
        }
        Err(error) => respond_json(
            stream,
            "409 Conflict",
            &format!("{{\"error\":\"{}\"}}", json_string(&error)),
        )
        .map(|()| Flow::Serve),
    }
}
