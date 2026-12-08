use super::*;

pub(crate) fn list_meetings() -> String {
    let meetings: Vec<Value> = crate::meeting::list()
        .iter()
        .map(|meeting| {
            json!({
                "id": meeting.id,
                "title": meeting.title,
                "started_at": meeting.started_at,
                "lines": meeting.segments.len(),
                "speakers": meeting.speakers(),
            })
        })
        .collect();
    json!(meetings).to_string()
}

pub(crate) fn ask_meetings(question: &str) -> String {
    let answer = crate::ask::ask(question, &crate::meeting::list());
    json!({
        "found": answer.found,
        "answer": answer.answer,
        "citations": answer.citations,
    })
    .to_string()
}

pub(crate) fn recent_dictations(arguments: &Value) -> String {
    let entries: Vec<Value> = crate::history::recent(limit_of(arguments))
        .iter()
        .map(entry_json)
        .collect();
    json!(entries).to_string()
}

pub(crate) fn search_dictations(query: &str, arguments: &Value) -> String {
    let entries: Vec<Value> = crate::history::search(query, limit_of(arguments))
        .iter()
        .map(entry_json)
        .collect();
    json!(entries).to_string()
}

pub(crate) fn favourite_dictations(arguments: &Value) -> String {
    let entries: Vec<Value> = crate::history::favourites(limit_of(arguments))
        .iter()
        .map(entry_json)
        .collect();
    json!(entries).to_string()
}

pub(crate) fn limit_of(arguments: &Value) -> usize {
    arguments
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(10)
        .clamp(1, 50) as usize
}

pub(crate) fn entry_json(entry: &crate::history::Entry) -> Value {
    json!({
        "id": entry.id,
        "at": entry.at,
        "text": entry.text,
        "translation": entry.translation,
        "from": entry.from,
        "to": entry.to,
        "app": entry.app,
        "mode": entry.mode,
        "favourite": entry.favourite,
        "seconds": entry.seconds,
    })
}
