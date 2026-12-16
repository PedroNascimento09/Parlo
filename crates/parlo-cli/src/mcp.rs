// SPDX-License-Identifier: AGPL-3.0-only
use std::io::{BufRead, Write};

use serde_json::{json, Value};

const PROTOCOL: &str = "2024-11-05";

pub fn handle(request: &Value) -> Option<Value> {
    let id = request.get("id")?.clone();
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    if method == "initialize" {
        let client = request
            .pointer("/params/clientInfo/name")
            .and_then(Value::as_str)
            .unwrap_or("");
        let _ = crate::agents::remember(client);
    }
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": PROTOCOL,
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "parlo", "version": env!("CARGO_PKG_VERSION") },
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => Ok(call(request.get("params").unwrap_or(&Value::Null))),
        other => Err((-32601, format!("this server has no method {other}"))),
    };
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => {
            json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
        }
    })
}

pub fn serve() -> Result<(), String> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    serve_with(stdin.lock(), stdout.lock())
}

fn serve_with<R: BufRead, W: Write>(input: R, mut output: W) -> Result<(), String> {
    for line in input.lines() {
        let line = line.map_err(|error| error.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(request) => handle(&request),
            Err(error) => Some(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("this is not JSON: {error}") },
            })),
        };
        if let Some(reply) = reply {
            writeln!(output, "{reply}").map_err(|error| error.to_string())?;
            output.flush().map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

mod tools;
pub(crate) use tools::*;
mod calls;
pub(crate) use calls::*;
mod meetings;
pub(crate) use meetings::*;
mod catalogue;
pub(crate) use catalogue::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn call_tool(name: &str, arguments: Value) -> Value {
        handle(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": name, "arguments": arguments },
        }))
        .expect("a reply")
    }

    fn text_of(reply: &Value) -> String {
        reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or("")
            .to_string()
    }

    #[test]
    fn initialize_names_the_server_and_its_tools() {
        let reply = handle(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {},
        }))
        .expect("a reply");
        assert_eq!(reply["result"]["serverInfo"]["name"], "parlo");
        assert_eq!(reply["result"]["protocolVersion"], PROTOCOL);
        assert!(reply["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn the_tool_list_covers_the_library_and_the_meetings() {
        let reply = handle(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/list",
            "params": {},
        }))
        .expect("a reply");
        let tools = reply["result"]["tools"].as_array().expect("tools");
        let names: Vec<&str> = tools
            .iter()
            .filter_map(|tool| tool["name"].as_str())
            .collect();
        assert_eq!(tools.len(), 16);
        for name in [
            "list_meetings",
            "ask_meetings",
            "meeting_notes",
            "recent_dictations",
            "list_models",
            "list_engines",
            "capabilities",
            "search_dictations",
            "favourite_dictations",
            "meeting_transcript",
            "meeting_actions",
            "meeting_decisions",
            "bind_voice",
            "agent_voice",
            "list_voice_packs",
            "list_voices",
        ] {
            assert!(names.contains(&name), "{name} is missing");
        }
        for tool in tools {
            assert!(tool["inputSchema"]["type"] == "object");
            assert!(!tool["description"].as_str().unwrap_or("").is_empty());
        }
    }

    #[test]
    fn every_documented_tool_is_callable() {
        let calls = [
            ("list_meetings", json!({})),
            ("recent_dictations", json!({ "limit": 5 })),
            ("ask_meetings", json!({ "question": "decisions" })),
            ("list_models", json!({})),
            ("list_engines", json!({})),
            ("capabilities", json!({})),
            ("search_dictations", json!({ "query": "test" })),
            ("favourite_dictations", json!({ "limit": 5 })),
            ("list_voices", json!({ "language": "pt" })),
        ];
        for (name, arguments) in calls {
            let reply = call_tool(name, arguments);
            assert_eq!(
                reply["result"]["isError"], false,
                "{name} should not fail on a well formed call"
            );
        }
    }

    #[test]
    fn a_question_is_required_and_answered_with_citations() {
        let empty = call_tool("ask_meetings", json!({ "question": "  " }));
        assert_eq!(empty["result"]["isError"], true);
        assert!(text_of(&empty).contains("needs a question"));

        let reply = call_tool("ask_meetings", json!({ "question": "what did we decide" }));
        assert_eq!(reply["result"]["isError"], false);
        let answer: Value = serde_json::from_str(&text_of(&reply)).expect("json");
        assert!(answer["answer"].is_string());
        assert!(answer["citations"].is_array());
    }

    #[test]
    fn a_missing_meeting_is_an_error_result_not_a_crash() {
        let reply = call_tool("meeting_notes", json!({ "id": "nope" }));
        assert_eq!(reply["result"]["isError"], true);
        assert!(!text_of(&reply).is_empty());
        let missing_id = call_tool("meeting_notes", json!({}));
        assert!(text_of(&missing_id).contains("needs a meeting id"));
    }

    #[test]
    fn the_client_that_says_its_name_resolves_to_its_voice() {
        let initialized = handle(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "clientInfo": { "name": "claude-code" } },
        }))
        .expect("a reply");
        assert_eq!(initialized["result"]["serverInfo"]["name"], "parlo");
        let answer = call_tool("agent_voice", json!({}));
        assert_eq!(answer["result"]["isError"], false);
        let detail: Value = serde_json::from_str(&text_of(&answer)).expect("json");
        assert_eq!(detail["client"], "claude-code");
        assert_eq!(detail["bound"], false);
        let refused = call_tool("bind_voice", json!({ "voice": "parakeet" }));
        assert_eq!(refused["result"]["isError"], true);
        assert!(text_of(&refused).contains("not a voice"));
    }

    #[test]
    fn every_action_and_decision_names_its_speaker_and_minute() {
        use crate::meeting::{Meeting, Segment};

        let meeting = Meeting {
            id: "m1".to_string(),
            title: "Weekly".to_string(),
            started_at: 0,
            segments: vec![
                Segment {
                    at_ms: 65_000,
                    speaker: "speaker-1".to_string(),
                    text: "Vou enviar o relatorio amanha.".to_string(),
                    name: None,
                },
                Segment {
                    at_ms: 185_000,
                    speaker: "speaker-2".to_string(),
                    text: "Fica combinado que a reuniao passa para as dez.".to_string(),
                    name: None,
                },
            ],
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
        };

        let actions: Value = serde_json::from_str(&actions_json(&meeting)).unwrap();
        let actions = actions.as_array().unwrap();
        assert_eq!(actions.len(), 1, "{actions:?}");
        assert_eq!(actions[0]["speaker"], "speaker-1");
        assert_eq!(actions[0]["at_ms"], 65_000);
        assert_eq!(actions[0]["at_ms"].as_u64().unwrap() / 60_000, 1);

        let decisions: Value = serde_json::from_str(&decisions_json(&meeting)).unwrap();
        let decisions = decisions.as_array().unwrap();
        assert_eq!(decisions.len(), 1, "{decisions:?}");
        assert_eq!(decisions[0]["speaker"], "speaker-2");
        assert_eq!(decisions[0]["at_ms"], 185_000);
        assert_eq!(decisions[0]["at_ms"].as_u64().unwrap() / 60_000, 3);
    }

    #[test]
    fn an_unknown_tool_says_so() {
        let reply = call_tool("delete_everything", json!({}));
        assert_eq!(reply["result"]["isError"], true);
        assert!(text_of(&reply).contains("delete_everything"));
    }

    #[test]
    fn an_unknown_method_is_an_error() {
        let reply = handle(&json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/subscribe",
        }))
        .expect("a reply");
        assert_eq!(reply["error"]["code"], -32601);
        assert_eq!(reply["id"], 7);
    }

    #[test]
    fn a_notification_gets_no_reply() {
        assert!(handle(&json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized",
        }))
        .is_none());
    }

    #[test]
    fn stdio_answers_requests_and_ignores_notifications() {
        let input = concat!(
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}\n",
            "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
            "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n",
        );
        let mut output = Vec::new();
        serve_with(input.as_bytes(), &mut output).unwrap();
        let lines: Vec<&str> = std::str::from_utf8(&output).unwrap().lines().collect();
        assert_eq!(lines.len(), 2);
        let initialized: Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(initialized["result"]["serverInfo"]["name"], "parlo");
        let listed: Value = serde_json::from_str(lines[1]).unwrap();
        assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 16);
    }
}
