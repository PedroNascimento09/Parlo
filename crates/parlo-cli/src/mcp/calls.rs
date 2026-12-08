use super::*;

pub(crate) fn call(params: &Value) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let text = match name {
        "list_meetings" => list_meetings(),
        "ask_meetings" => match arguments.get("question").and_then(Value::as_str) {
            Some(question) if !question.trim().is_empty() => ask_meetings(question),
            _ => return failure("ask_meetings needs a question"),
        },
        "meeting_notes" => match arguments.get("id").and_then(Value::as_str) {
            Some(id) => match crate::meeting::load(id) {
                Ok(meeting) => crate::notes::markdown(&meeting),
                Err(error) => return failure(&error),
            },
            None => return failure("meeting_notes needs a meeting id"),
        },
        "recent_dictations" => recent_dictations(&arguments),
        "list_models" => list_models(),
        "list_engines" => list_engines(),
        "capabilities" => capabilities(),
        "search_dictations" => match arguments.get("query").and_then(Value::as_str) {
            Some(query) if !query.trim().is_empty() => search_dictations(query, &arguments),
            _ => return failure("search_dictations needs a query"),
        },
        "favourite_dictations" => favourite_dictations(&arguments),
        "meeting_transcript" => match render_meeting(&arguments, name, transcript_json) {
            Ok(text) => text,
            Err(error) => return failure(&error),
        },
        "meeting_actions" => match render_meeting(&arguments, name, actions_json) {
            Ok(text) => text,
            Err(error) => return failure(&error),
        },
        "list_voices" => list_voices(&arguments),
        "meeting_decisions" => match render_meeting(&arguments, name, decisions_json) {
            Ok(text) => text,
            Err(error) => return failure(&error),
        },
        "bind_voice" => match arguments.get("voice").and_then(Value::as_str) {
            Some(voice) => match crate::agents::current() {
                Some(client) => match crate::agents::bind(&client, voice) {
                    Ok(_) => json!({ "client": client, "voice": voice.trim(), "bound": true })
                        .to_string(),
                    Err(error) => return failure(&error),
                },
                None => return failure("this client did not say its name when it connected"),
            },
            None => return failure("bind_voice needs a voice id"),
        },
        "agent_voice" => match crate::agents::current() {
            Some(client) => match crate::agents::voice_for(&client) {
                Some(voice) => {
                    json!({ "client": client, "voice": voice, "bound": true }).to_string()
                }
                None => json!({ "client": client, "voice": "", "bound": false }).to_string(),
            },
            None => json!({ "client": "", "voice": "", "bound": false }).to_string(),
        },
        "list_voice_packs" => match crate::packs::list() {
            Ok(packs) => json!({ "packs": packs }).to_string(),
            Err(error) => return failure(&error),
        },
        other => return failure(&format!("this server has no tool called {other}")),
    };
    json!({ "content": [{ "type": "text", "text": text }], "isError": false })
}

pub(crate) fn failure(message: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": message }], "isError": true })
}
