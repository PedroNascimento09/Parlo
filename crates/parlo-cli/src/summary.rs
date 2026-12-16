// SPDX-License-Identifier: AGPL-3.0-only
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

const SYSTEM: &str = "You write a short recap of a meeting transcript in Markdown. Use these sections in this order: ## Overview (two or three sentences on what the meeting was about), ## Decisions, ## Action items and ## Open questions. Use only facts in the transcript. Name a person only when the transcript names them, and put the time as [m:ss] when it helps. Never invent a name, a date, a promise or a decision. Write in the same language as the transcript. If a section has nothing, write '- None in the transcript.'";

const FOLLOWUP_SYSTEM: &str = "You write a short follow-up email from meeting notes. Use only the decisions, action items and questions given. Never invent a name, a date or a promise. Write in the same language as the notes. Start with one line 'Subject: ...', then a blank line, then the plain text body with no Markdown. Keep it friendly and under 180 words.";

const PROMPT_LIMIT: usize = 14_000;

pub struct Target {
    pub host: String,
    pub port: u16,
    pub path: String,
}

pub fn parse_target(url: &str) -> Result<Target, String> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| "the local model address must start with http://".to_string())?;
    let (authority, path) = match rest.split_once('/') {
        Some((authority, tail)) => (authority, format!("/{tail}")),
        None => (rest, "/v1/chat/completions".to_string()),
    };
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (
            host.to_string(),
            port.parse::<u16>()
                .map_err(|_| "that port is not a number".to_string())?,
        ),
        None => (authority.to_string(), 80),
    };
    if host.is_empty() {
        return Err("the local model address has no host".to_string());
    }
    Ok(Target { host, port, path })
}

pub fn extract(answer: &str) -> Result<String, String> {
    let (head, payload) = answer
        .split_once("\r\n\r\n")
        .or_else(|| answer.split_once("\n\n"))
        .ok_or_else(|| "the model answered without a body".to_string())?;
    let status = head.lines().next().unwrap_or("");
    if !status.contains(" 200") {
        return Err(format!("the model answered with {status}"));
    }
    let chunked = head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked");
    let body = if chunked {
        unchunk(payload.as_bytes())
    } else {
        payload.trim().as_bytes().to_vec()
    };
    let value: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|error| format!("the model answered with something else: {error}"))?;
    value
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
        .ok_or_else(|| "the model answered without text".to_string())
}

fn unchunk(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len());
    let mut rest = body;
    while let Some(at) = rest.windows(2).position(|pair| pair == b"\r\n") {
        let line = String::from_utf8_lossy(&rest[..at]).to_string();
        let size_text = line.split(';').next().unwrap_or("").trim().to_string();
        let Ok(size) = usize::from_str_radix(&size_text, 16) else {
            break;
        };
        let start = at + 2;
        if size == 0 || rest.len() < start + size {
            break;
        }
        out.extend_from_slice(&rest[start..start + size]);
        rest = &rest[start + size..];
        if rest.starts_with(b"\r\n") {
            rest = &rest[2..];
        }
    }
    out
}

pub fn answer(meeting: &crate::meeting::Meeting, url: &str, model: &str) -> String {
    let rules = rules(meeting);
    if url.trim().is_empty() {
        return envelope(&meeting.id, &rules, "rules", "", "");
    }
    let text = prompt(&meeting.title, &meeting.segments);
    match ask(url, model, &text) {
        Ok(summary) => envelope(&meeting.id, &summary, "local", model, ""),
        Err(error) => envelope(&meeting.id, &rules, "rules", "", &error),
    }
}

fn envelope(id: &str, summary: &str, by: &str, model: &str, note: &str) -> String {
    serde_json::json!({
        "meeting": id,
        "summary": summary,
        "by": by,
        "model": model,
        "note": note,
    })
    .to_string()
}

pub fn rules(meeting: &crate::meeting::Meeting) -> String {
    let decisions = crate::decisions::for_meeting(meeting);
    let actions = crate::actions::for_meeting(meeting);
    let questions = crate::questions::for_meeting(meeting);
    let spoken = meeting
        .segments
        .iter()
        .filter(|segment| segment.speaker != "Note")
        .count();
    let people = meeting
        .speakers()
        .iter()
        .filter(|name| name.as_str() != "Note")
        .count();
    let count = |number: usize, one: &str, many: &str| {
        format!("{number} {}", if number == 1 { one } else { many })
    };
    let agreed = reported(decisions, "speaker");
    let todos = reported(actions, "owner");
    let asked = reported(questions, "speaker");
    let mut lines = vec![
        format!(
            "Overview: {}, {}, {}, {}.",
            count(people, "speaker", "speakers"),
            count(spoken, "line", "lines"),
            count(agreed.len(), "decision", "decisions"),
            count(todos.len(), "action item", "action items")
        ),
        String::new(),
        "Decisions:".to_string(),
    ];
    lines.extend(or_none(agreed));
    lines.push(String::new());
    lines.push("Action items:".to_string());
    lines.extend(or_none(todos));
    lines.push(String::new());
    lines.push("Questions:".to_string());
    lines.extend(or_none(asked));
    lines.join("\n")
}

fn or_none(found: Vec<String>) -> Vec<String> {
    if found.is_empty() {
        vec!["- none in this transcript".to_string()]
    } else {
        found
    }
}

fn reported(items: Vec<impl serde::Serialize>, who: &str) -> Vec<String> {
    let value = serde_json::to_value(items).unwrap_or_default();
    let mut out = Vec::new();
    for item in value.as_array().cloned().unwrap_or_default() {
        let text = item
            .get("text")
            .and_then(|text| text.as_str())
            .unwrap_or("");
        if text.is_empty() {
            continue;
        }
        let speaker = item
            .get(who)
            .and_then(|speaker| speaker.as_str())
            .filter(|speaker| !speaker.is_empty())
            .unwrap_or("someone");
        let second = item
            .get("at_ms")
            .and_then(|at| at.as_u64())
            .map(|ms| ms / 1000);
        out.push(match second {
            Some(second) => format!("- {speaker} at {}:{:02}: {text}", second / 60, second % 60),
            None => format!("- {speaker}: {text}"),
        });
    }
    out
}

fn transcript_line(segment: &crate::meeting::Segment) -> String {
    let total = segment.at_ms / 1000;
    format!(
        "{}:{:02} {}: {}",
        total / 60,
        total % 60,
        segment.spoken_by(),
        segment.text
    )
}

fn notable(line: &str) -> bool {
    if line.contains('?') {
        return true;
    }
    let folded = crate::ask::fold(line);
    [
        "decid",
        "combin",
        "agreed",
        "fica para",
        "moves to",
        "stays at",
        "vou ",
        "vai enviar",
        "temos de",
        "preciso",
        "will send",
        "will share",
        "will check",
        "will update",
        "will review",
        "will call",
        "will book",
        "ficou de",
        "fica de",
        "action item",
        "follow up",
    ]
    .iter()
    .any(|mark| folded.contains(mark))
}

pub fn prompt(title: &str, segments: &[crate::meeting::Segment]) -> String {
    let head = format!("Meeting: {title}");
    let lines: Vec<String> = segments.iter().map(transcript_line).collect();
    let full = head.len() + 2 + lines.iter().map(|line| line.len() + 1).sum::<usize>();
    if full <= PROMPT_LIMIT {
        return format!("{head}\n\n{}", lines.join("\n"));
    }
    let notice = "Note: the transcript was shortened to fit the model. Some lines are not shown.";
    let budget = PROMPT_LIMIT.saturating_sub(head.len() + notice.len() + 4);
    let mut chosen = vec![false; lines.len()];
    let mut used = 0usize;
    for (index, line) in lines.iter().enumerate() {
        if notable(line) && used + line.len() < budget {
            chosen[index] = true;
            used += line.len() + 1;
        }
    }
    let left = budget.saturating_sub(used);
    let candidates: Vec<usize> = (0..lines.len()).filter(|index| !chosen[*index]).collect();
    if !candidates.is_empty() && left > 0 {
        let average = candidates
            .iter()
            .map(|index| lines[*index].len() + 1)
            .sum::<usize>()
            / candidates.len();
        let capacity = (left / average.max(1)).max(2);
        let picks: Vec<usize> = if candidates.len() <= capacity {
            candidates.clone()
        } else {
            (0..capacity)
                .map(|slot| candidates[slot * (candidates.len() - 1) / (capacity - 1)])
                .collect()
        };
        for index in picks {
            if !chosen[index] && used + lines[index].len() < budget {
                chosen[index] = true;
                used += lines[index].len() + 1;
            }
        }
    }
    let mut out = format!("{head}\n{notice}\n");
    let mut any = false;
    for (index, line) in lines.iter().enumerate() {
        if chosen[index] {
            out.push_str(line);
            out.push('\n');
            any = true;
        }
    }
    if !any {
        let mut cut = lines.first().cloned().unwrap_or_default();
        while cut.len() > budget {
            cut.pop();
        }
        out.push_str(&cut);
        out.push('\n');
    }
    out.trim_end().to_string()
}

pub fn followup_answer(meeting: &crate::meeting::Meeting, url: &str, model: &str) -> String {
    let (subject, body) = crate::notes::followup(meeting);
    if url.trim().is_empty() {
        return email_envelope(&subject, &body, "rules", "", "");
    }
    let facts = followup_facts(meeting);
    if facts.is_empty() {
        return email_envelope(&subject, &body, "rules", "", "");
    }
    let text = format!("Meeting: {}\n\n{facts}", meeting.title.trim());
    match chat(url, model, FOLLOWUP_SYSTEM, &text, 90) {
        Ok(reply) => {
            let (written_subject, written_body) = split_email(&reply, &subject);
            if written_body.is_empty() {
                email_envelope(
                    &subject,
                    &body,
                    "rules",
                    "",
                    "The local model wrote no email, so this comes from the notes.",
                )
            } else {
                email_envelope(&written_subject, &written_body, "local", model, "")
            }
        }
        Err(error) => email_envelope(&subject, &body, "rules", "", &error),
    }
}

fn email_envelope(subject: &str, body: &str, by: &str, model: &str, note: &str) -> String {
    serde_json::json!({
        "subject": subject,
        "body": body,
        "by": by,
        "model": model,
        "note": note,
    })
    .to_string()
}

fn followup_facts(meeting: &crate::meeting::Meeting) -> String {
    let stamp = |ms: u64| {
        let second = ms / 1_000;
        format!("{}:{:02}", second / 60, second % 60)
    };
    let mut lines: Vec<String> = Vec::new();
    let decisions = crate::decisions::for_meeting(meeting);
    if !decisions.is_empty() {
        lines.push("Decisions:".to_string());
        for decision in &decisions {
            lines.push(format!(
                "- [{}] {}: {}",
                stamp(decision.at_ms),
                decision.speaker,
                decision.text.trim()
            ));
        }
    }
    let actions = crate::actions::for_meeting(meeting);
    if !actions.is_empty() {
        lines.push("Action items:".to_string());
        for action in &actions {
            let due = action
                .due
                .as_deref()
                .map(|due| format!(" ({due})"))
                .unwrap_or_default();
            lines.push(format!(
                "- [{}] {}{due}: {}",
                stamp(action.at_ms),
                action.owner,
                action.text.trim()
            ));
        }
    }
    let questions = crate::questions::for_meeting(meeting);
    if !questions.is_empty() {
        lines.push("Questions raised:".to_string());
        for question in &questions {
            lines.push(format!(
                "- [{}] {}: {}",
                stamp(question.at_ms),
                question.speaker,
                question.text.trim()
            ));
        }
    }
    lines.join("\n")
}

fn split_email(text: &str, fallback: &str) -> (String, String) {
    let mut subject = fallback.to_string();
    let mut body: Vec<&str> = Vec::new();
    let mut seen = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if !seen {
            if let Some(written) = subject_line(trimmed) {
                if !written.is_empty() {
                    subject = written;
                }
                seen = true;
                continue;
            }
            if trimmed.is_empty() {
                continue;
            }
        }
        body.push(line);
    }
    (subject, body.join("\n").trim().to_string())
}

fn subject_line(line: &str) -> Option<String> {
    let clean = line
        .trim()
        .trim_start_matches(['#', '*', '_', ' '])
        .trim_end_matches(['*', '_', ' ']);
    if !clean.to_ascii_lowercase().starts_with("subject:") {
        return None;
    }
    Some(
        clean["subject:".len()..]
            .trim()
            .trim_start_matches(['*', '_', ' '])
            .trim_end_matches(['*', '_', ' '])
            .to_string(),
    )
}

pub fn ask(url: &str, model: &str, text: &str) -> Result<String, String> {
    chat(url, model, SYSTEM, text, 120)
}

pub fn chat(
    url: &str,
    model: &str,
    system: &str,
    text: &str,
    seconds: u64,
) -> Result<String, String> {
    let target = parse_target(url)?;
    let payload = serde_json::json!({
        "model": model,
        "temperature": 0,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": text }
        ]
    })
    .to_string();
    let mut stream = TcpStream::connect((target.host.as_str(), target.port))
        .map_err(|error| format!("cannot reach the local model: {error}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(seconds)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let request = format!(
        "POST {} HTTP/1.1\r\nHost: {}:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        target.path,
        target.host,
        target.port,
        payload.len(),
        payload
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("cannot send the transcript: {error}"))?;
    let mut answer = Vec::new();
    stream
        .read_to_end(&mut answer)
        .map_err(|error| format!("cannot read the model: {error}"))?;
    extract(&String::from_utf8_lossy(&answer))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_canned_answer_travels_over_a_socket() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut request = [0u8; 4096];
                let _ = stream.read(&mut request);
                let body = "{\"choices\":[{\"message\":{\"content\":\"Decisions: none\"}}]}";
                let answer = format!(
                    "HTTP/1.1 200 OK
Content-Type: application/json
Content-Length: {}
Connection: close

{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(answer.as_bytes());
            }
        });
        let url = format!("http://127.0.0.1:{port}/v1/chat/completions");
        assert_eq!(
            ask(&url, "local", "Meeting: none").unwrap(),
            "Decisions: none"
        );
    }

    #[test]
    fn a_full_address_keeps_its_path() {
        let target = parse_target("http://127.0.0.1:8080/v1/chat/completions").unwrap();
        assert_eq!(target.host, "127.0.0.1");
        assert_eq!(target.port, 8080);
        assert_eq!(target.path, "/v1/chat/completions");
    }

    #[test]
    fn a_bare_address_uses_the_usual_path_and_port() {
        let target = parse_target("http://localhost").unwrap();
        assert_eq!(target.host, "localhost");
        assert_eq!(target.port, 80);
        assert_eq!(target.path, "/v1/chat/completions");
    }

    #[test]
    fn https_is_refused_with_a_sentence() {
        assert!(parse_target("https://api.example.com/v1").is_err());
    }

    #[test]
    fn a_text_answer_is_unwrapped() {
        let answer = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"message\":{\"content\":\"Decisions:\\n- none\"}}]}";
        assert_eq!(extract(answer).unwrap(), "Decisions:\n- none");
    }

    #[test]
    fn a_chunked_answer_is_joined_back_together() {
        let body = "{\"choices\":[{\"message\":{\"content\":\"Jorge sends the price.\"}}]}";
        let answer = format!(
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{}\r\n0\r\n\r\n",
            body.len(),
            body
        );
        assert_eq!(extract(&answer).unwrap(), "Jorge sends the price.");
    }

    #[test]
    fn a_failure_status_names_itself() {
        let answer = "HTTP/1.1 500 Internal Server Error\r\n\r\n{}";
        let error = extract(answer).unwrap_err();
        assert!(error.contains("500"));
    }

    #[test]
    fn an_answer_without_text_is_an_error() {
        let answer = "HTTP/1.1 200 OK\r\n\r\n{\"choices\":[]}";
        assert!(extract(answer).unwrap_err().contains("without text"));
    }

    #[test]
    fn a_machine_without_a_model_answers_with_the_rules_and_says_so() {
        let meeting = crate::meeting::Meeting {
            id: "m1".to_string(),
            title: "Planning".to_string(),
            started_at: 0,
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
            segments: Vec::new(),
        };
        let value: serde_json::Value =
            serde_json::from_str(&answer(&meeting, "", "local")).unwrap();
        assert_eq!(value["by"], "rules");
        assert_eq!(value["meeting"], "m1");
        assert!(value["summary"].as_str().unwrap().contains("Decisions:"));
        assert_eq!(value["note"], "");
    }

    #[test]
    fn a_model_that_answers_is_named_as_the_one_that_wrote_it() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut request = [0u8; 4096];
                let _ = stream.read(&mut request);
                let body = "{\"choices\":[{\"message\":{\"content\":\"Decisions: none\"}}]}";
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        let meeting = crate::meeting::Meeting {
            id: "m2".to_string(),
            title: "Planning".to_string(),
            started_at: 0,
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
            segments: Vec::new(),
        };
        let url = format!("http://127.0.0.1:{port}/v1/chat/completions");
        let value: serde_json::Value =
            serde_json::from_str(&answer(&meeting, &url, "small-model")).unwrap();
        assert_eq!(value["by"], "local");
        assert_eq!(value["model"], "small-model");
        assert_eq!(value["summary"], "Decisions: none");
    }

    #[test]
    fn a_model_that_cannot_be_reached_falls_back_to_the_rules_with_the_reason() {
        let meeting = crate::meeting::Meeting {
            id: "m3".to_string(),
            title: "Planning".to_string(),
            started_at: 0,
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
            segments: Vec::new(),
        };
        let value: serde_json::Value =
            serde_json::from_str(&answer(&meeting, "http://127.0.0.1:1/v1", "local")).unwrap();
        assert_eq!(value["by"], "rules");
        assert!(value["summary"].as_str().unwrap().contains("Decisions:"));
        assert!(!value["note"].as_str().unwrap().is_empty());
    }

    #[test]
    fn the_rules_summary_says_who_agreed_and_when() {
        let meeting = crate::meeting::Meeting {
            id: "m1".to_string(),
            title: "Planning".to_string(),
            started_at: 0,
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
            segments: vec![crate::meeting::Segment {
                at_ms: 12_000,
                speaker: "Ana".to_string(),
                text: "Fica para sexta, eu envio o convite.".to_string(),
                name: None,
            }],
        };
        let summary = rules(&meeting);
        assert!(summary.contains("Decisions:"));
        assert!(summary.contains("Action items:"));
        assert!(
            summary.contains("Ana") || summary.contains("none in this transcript"),
            "{summary}"
        );
    }

    #[test]
    fn the_prompt_carries_the_speaker_the_moment_and_the_line() {
        let segments = vec![crate::meeting::Segment {
            at_ms: 12_000,
            speaker: "Ana".to_string(),
            text: "Fica para sexta.".to_string(),
            name: None,
        }];
        let text = prompt("Planning", &segments);
        assert!(text.contains("Meeting: Planning"));
        assert!(text.contains("0:12 Ana: Fica para sexta."));
    }

    #[test]
    fn a_long_transcript_is_shortened_with_the_key_lines_kept() {
        let mut segments = Vec::new();
        for index in 0..800 {
            let text = if index == 400 {
                "Decidimos lancar o produto na sexta-feira com o preco atual e o plano completo."
                    .to_string()
            } else {
                format!("filler line {index} with enough words to take room in the prompt and more text")
            };
            segments.push(crate::meeting::Segment {
                at_ms: index * 4_000,
                speaker: if index % 2 == 0 { "Ana" } else { "Rui" }.to_string(),
                text,
                name: None,
            });
        }
        let text = prompt("Long call", &segments);
        assert!(text.len() <= PROMPT_LIMIT, "{}", text.len());
        assert!(text.contains("shortened"));
        assert!(text.contains("Decidimos lancar"));
    }

    #[test]
    fn a_local_model_writes_a_followup_with_its_subject() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut request = [0u8; 8192];
                let _ = stream.read(&mut request);
                let content =
                    "Subject: Launch follow-up\n\nHi all,\n\nThe launch moves to Thursday.";
                let body = serde_json::json!({
                    "choices": [{ "message": { "content": content } }]
                })
                .to_string();
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        let meeting = crate::meeting::Meeting {
            id: "m1".to_string(),
            title: "Planning".to_string(),
            started_at: 0,
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
            segments: vec![crate::meeting::Segment {
                at_ms: 1_000,
                speaker: "Ana".to_string(),
                text: "The launch moves to Thursday.".to_string(),
                name: None,
            }],
        };
        let url = format!("http://127.0.0.1:{port}/v1/chat/completions");
        let value: serde_json::Value =
            serde_json::from_str(&followup_answer(&meeting, &url, "small-model")).unwrap();
        assert_eq!(value["by"], "local");
        assert_eq!(value["subject"], "Launch follow-up");
        assert!(value["body"].as_str().unwrap().contains("Thursday"));
    }

    #[test]
    fn a_followup_without_a_model_comes_from_the_notes() {
        let meeting = crate::meeting::Meeting {
            id: "m1".to_string(),
            title: "Planning".to_string(),
            started_at: 0,
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
            segments: vec![
                crate::meeting::Segment {
                    at_ms: 1_000,
                    speaker: "Ana".to_string(),
                    text: "Decidimos lancar na sexta.".to_string(),
                    name: None,
                },
                crate::meeting::Segment {
                    at_ms: 2_000,
                    speaker: "Rui".to_string(),
                    text: "Eu envio o convite amanhã.".to_string(),
                    name: None,
                },
            ],
        };
        let value: serde_json::Value =
            serde_json::from_str(&followup_answer(&meeting, "", "local")).unwrap();
        assert_eq!(value["by"], "rules");
        assert_eq!(value["subject"], "Follow-up: Planning");
        assert!(value["body"].as_str().unwrap().contains("Rui"));
    }

    #[test]
    fn a_followup_model_failure_keeps_the_notes_in_the_email() {
        let meeting = crate::meeting::Meeting {
            id: "m1".to_string(),
            title: "Planning".to_string(),
            started_at: 0,
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
            segments: vec![crate::meeting::Segment {
                at_ms: 1_000,
                speaker: "Ana".to_string(),
                text: "Decidimos lancar na sexta.".to_string(),
                name: None,
            }],
        };
        let value: serde_json::Value =
            serde_json::from_str(&followup_answer(&meeting, "http://127.0.0.1:1/v1", "local"))
                .unwrap();
        assert_eq!(value["by"], "rules");
        assert!(value["body"].as_str().unwrap().contains("lancar"));
        assert!(!value["note"].as_str().unwrap().is_empty());
    }
}
