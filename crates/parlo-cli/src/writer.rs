// SPDX-License-Identifier: AGPL-3.0-only

mod context;
pub use context::*;
mod tasks;
pub use tasks::*;
mod tools;
pub use tools::*;

pub enum Turn {
    Answer(String),
    Done { text: String, action: &'static str },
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
    mut on_token: impl FnMut(&str),
) -> Result<Turn, String> {
    let task = detect(request);
    let system = system_prompt(task, context, true);
    let mut gate = Gate::new();
    let first = {
        let emit = &mut on_token;
        crate::generate::chat(&system, &[("user", request)], &keep_going, |token| {
            gate.push(token, emit);
        })?
    };
    if !gate.looks_like_tool() {
        return Ok(Turn::Answer(first));
    }
    let Some(call) = Call::parse(&first) else {
        if !gate.held.is_empty() {
            on_token(&gate.held);
        }
        return Ok(Turn::Answer(first));
    };
    match call.execute() {
        Outcome::Done { text, action } => Ok(Turn::Done { text, action }),
        Outcome::Reply(result) => {
            let plain = system_prompt(task, context, false);
            let prompt = format!(
                "Tool result:\n{result}\n\nNow answer the person's request using this. Output only the final text."
            );
            let answer = crate::generate::chat(
                &plain,
                &[
                    ("user", request),
                    ("assistant", first.as_str()),
                    ("user", prompt.as_str()),
                ],
                keep_going,
                &mut on_token,
            )?;
            Ok(Turn::Answer(answer))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Gate;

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
}
