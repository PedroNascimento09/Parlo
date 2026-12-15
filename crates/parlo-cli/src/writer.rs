// SPDX-License-Identifier: AGPL-3.0-only

mod context;
pub use context::*;
mod tasks;
pub use tasks::*;
mod tools;
pub use tools::*;

const MAX_STEPS: usize = 3;
const MAX_ACTIONS: usize = 2;

pub enum Turn {
    Answer(String),
    Done { text: String, action: &'static str },
    Confirm(String),
}

struct Gate {
    held: String,
    open: bool,
}

impl Gate {
    fn new() -> Self {
        Self {
            held: String::new(),
            open: false,
        }
    }

    fn push(&mut self, token: &str, emit: &mut dyn FnMut(&str)) {
        if self.open {
            emit(token);
            return;
        }
        self.held.push_str(token);
        let trimmed = self.held.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('{') {
            return;
        }
        self.open = true;
        emit(&self.held);
    }

    fn looks_like_tool(&self) -> bool {
        !self.open && self.held.trim_start().starts_with('{')
    }
}

pub fn write(
    request: &str,
    context: &Context,
    keep_going: impl Fn() -> bool,
    on_token: impl FnMut(&str),
    on_step: impl FnMut(&str),
) -> Result<Turn, String> {
    write_with(
        request,
        context,
        on_token,
        on_step,
        |system, turns, emit| crate::generate::chat(system, turns, &keep_going, emit),
    )
}

fn write_with(
    request: &str,
    context: &Context,
    mut on_token: impl FnMut(&str),
    mut on_step: impl FnMut(&str),
    mut chat: impl FnMut(&str, &[(&str, &str)], &mut dyn FnMut(&str)) -> Result<String, String>,
) -> Result<Turn, String> {
    let task = detect(request);
    let system = system_prompt(task, context, true);
    let mut turns: Vec<(String, String)> = vec![("user".to_string(), request.to_string())];
    let mut actions = 0usize;
    for _ in 0..MAX_STEPS {
        let output = {
            let refs = refs(&turns);
            let mut gate = Gate::new();
            let emit = &mut on_token;
            let output = chat(&system, &refs, &mut |token| gate.push(token, emit))?;
            if !gate.looks_like_tool() {
                return Ok(Turn::Answer(output));
            }
            match Call::parse_many(&output) {
                Some(calls) => (output, calls),
                None => {
                    if !gate.held.is_empty() {
                        on_token(&gate.held);
                    }
                    return Ok(Turn::Answer(output));
                }
            }
        };
        let (output, calls) = output;
        let asked = calls.iter().filter(|call| call.is_action()).count();
        if actions + asked > MAX_ACTIONS {
            turns.push(("assistant".to_string(), output));
            turns.push((
                "user".to_string(),
                format!(
                    "Tool result:\nParlo did {MAX_ACTIONS} actions in this request, which is the limit. Do not act again. Answer the person's request with what you have."
                ),
            ));
            break;
        }
        let mut results: Vec<String> = Vec::new();
        for call in calls {
            if call.is_action() {
                actions += 1;
            }
            on_step(&call.label());
            match call.execute(context.window) {
                Outcome::Done { text, action } => return Ok(Turn::Done { text, action }),
                Outcome::Confirm(text) => return Ok(Turn::Confirm(text)),
                Outcome::Reply(result) => results.push(result),
            }
        }
        turns.push(("assistant".to_string(), output));
        turns.push((
            "user".to_string(),
            format!(
                "Tool result:\n{}\n\nUse another tool only if the task still needs it. Otherwise answer the person's request. Output only the final text.",
                results.join("\n")
            ),
        ));
    }
    let plain = system_prompt(task, context, false);
    let refs = refs(&turns);
    let answer = chat(&plain, &refs, &mut on_token)?;
    Ok(Turn::Answer(answer))
}

fn refs(turns: &[(String, String)]) -> Vec<(&str, &str)> {
    turns
        .iter()
        .map(|(role, text)| (role.as_str(), text.as_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{write_with, Gate, Turn, MAX_ACTIONS, MAX_STEPS};
    use crate::writer::Context;

    fn feed(gate: &mut Gate, emissions: &mut Vec<String>, token: &str) {
        let mut emit = |text: &str| emissions.push(text.to_string());
        gate.push(token, &mut emit);
    }

    #[test]
    fn plain_words_stream_as_soon_as_they_are_not_a_tool() {
        let mut gate = Gate::new();
        let mut emitted: Vec<String> = Vec::new();
        feed(&mut gate, &mut emitted, "Ol");
        assert_eq!(emitted.concat(), "Ol");
        feed(&mut gate, &mut emitted, "a");
        assert_eq!(emitted.concat(), "Ola");
        feed(&mut gate, &mut emitted, " mundo");
        assert_eq!(emitted.concat(), "Ola mundo");
        assert!(!gate.looks_like_tool());
    }

    #[test]
    fn a_leading_brace_is_held_until_the_call_is_known() {
        let mut gate = Gate::new();
        let mut emitted: Vec<String> = Vec::new();
        feed(&mut gate, &mut emitted, "  ");
        feed(&mut gate, &mut emitted, "{\"tool\":\"copy\",");
        feed(&mut gate, &mut emitted, "\"args\":{\"text\":\"hi\"}}");
        assert!(emitted.is_empty());
        assert!(gate.looks_like_tool());
        assert_eq!(gate.held.trim(), r#"{"tool":"copy","args":{"text":"hi"}}"#);
    }

    #[test]
    fn a_tool_result_goes_back_to_the_model_and_the_final_text_streams() {
        let mut calls = 0;
        let mut emitted = String::new();
        let turn = write_with(
            "what is on the screen?",
            &Context::default(),
            |text| emitted.push_str(text),
            |_| {},
            |_system, turns, emit| {
                calls += 1;
                if calls == 1 {
                    emit(r#"{"tool":"read_screen","args":{}}"#);
                    Ok(r#"{"tool":"read_screen","args":{}}"#.to_string())
                } else {
                    assert!(turns
                        .iter()
                        .any(|(role, text)| *role == "user" && text.contains("Tool result")));
                    emit("The window is empty.");
                    Ok("The window is empty.".to_string())
                }
            },
        )
        .unwrap();
        assert!(matches!(turn, Turn::Answer(text) if text == "The window is empty."));
        assert_eq!(emitted, "The window is empty.");
        assert_eq!(calls, 2);
    }

    #[test]
    fn the_tool_loop_stops_after_three_steps_and_asks_for_a_plain_answer() {
        let mut calls = 0;
        let turn = write_with(
            "look at the screen",
            &Context::default(),
            |_| {},
            |_| {},
            |_system, _turns, emit| {
                calls += 1;
                if calls <= MAX_STEPS {
                    emit(r#"{"tool":"read_screen","args":{}}"#);
                    Ok(r#"{"tool":"read_screen","args":{}}"#.to_string())
                } else {
                    emit("I could not read the screen.");
                    Ok("I could not read the screen.".to_string())
                }
            },
        )
        .unwrap();
        assert_eq!(calls, MAX_STEPS + 1);
        assert!(matches!(turn, Turn::Answer(text) if text.contains("could not")));
    }

    #[test]
    fn two_calls_in_one_answer_run_in_order_and_report_together() {
        let mut calls = 0;
        let mut seen = String::new();
        let turn = write_with(
            "look twice",
            &Context::default(),
            |_| {},
            |_| {},
            |_system, turns, emit| {
                calls += 1;
                if calls == 1 {
                    emit(r#"{"tool":"read_screen","args":{}},{"tool":"read_screen","args":{}}"#);
                    Ok(
                        r#"{"tool":"read_screen","args":{}},{"tool":"read_screen","args":{}}"#
                            .to_string(),
                    )
                } else {
                    seen = turns
                        .iter()
                        .filter(|(role, _)| *role == "user")
                        .map(|(_, text)| *text)
                        .collect::<Vec<_>>()
                        .join("\n");
                    emit("Done.");
                    Ok("Done.".to_string())
                }
            },
        )
        .unwrap();
        assert_eq!(calls, 2);
        assert_eq!(seen.matches("no window").count(), 2);
        assert!(matches!(turn, Turn::Answer(text) if text == "Done."));
    }

    #[test]
    fn the_action_budget_stops_a_third_action_and_asks_for_the_answer() {
        let mut calls = 0;
        let mut seen: Vec<String> = Vec::new();
        let turn = write_with(
            "press things",
            &Context::default(),
            |_| {},
            |_| {},
            |_system, turns, emit| {
                calls += 1;
                if calls <= MAX_ACTIONS + 1 {
                    emit(r#"{"tool":"click_control","args":{"name":"Reply"}}"#);
                    Ok(r#"{"tool":"click_control","args":{"name":"Reply"}}"#.to_string())
                } else {
                    seen = turns.iter().map(|(_, text)| text.to_string()).collect();
                    emit("Stopped.");
                    Ok("Stopped.".to_string())
                }
            },
        )
        .unwrap();
        assert_eq!(calls, MAX_ACTIONS + 2);
        assert!(seen.iter().any(|text| text.contains("limit")));
        assert!(matches!(turn, Turn::Answer(text) if text == "Stopped."));
    }
}
