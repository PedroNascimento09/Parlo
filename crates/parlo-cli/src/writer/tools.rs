// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const NOTE_LIMIT: usize = 4000;
const COPY_LIMIT: usize = 20_000;
const QUERY_LIMIT: usize = 200;
const QUESTION_LIMIT: usize = 300;
const ENTRY_CHARS: usize = 240;
const LIST_DEFAULT: usize = 5;
const LIST_MAX: usize = 10;
const CALLS_PER_STEP: usize = 2;
const NOTES_LIMIT: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    SaveNote,
    Copy,
    SearchDictations,
    RecentDictations,
    AskMeetings,
    ReadScreen,
    ClickControl,
    TypeText,
    PressKey,
    Scroll,
    ShowControl,
}

#[derive(Debug, PartialEq)]
pub struct Call {
    pub tool: Tool,
    pub args: serde_json::Value,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Reply(String),
    Done { text: String, action: &'static str },
    Confirm(String),
}

impl Call {
    #[cfg(test)]
    pub fn parse(output: &str) -> Option<Call> {
        let body = plain_json(output);
        if !body.starts_with('{') {
            return None;
        }
        let value: serde_json::Value = serde_json::from_str(body).ok()?;
        call_from(value)
    }

    pub fn parse_many(output: &str) -> Option<Vec<Call>> {
        let body = plain_json(output);
        if !body.starts_with('{') {
            return None;
        }
        let mut rest = body;
        let mut calls = Vec::new();
        loop {
            rest = rest.trim_start_matches(|character: char| {
                character.is_whitespace() || character == ','
            });
            if rest.is_empty() {
                break;
            }
            let (value, used) = {
                let mut stream =
                    serde_json::Deserializer::from_str(rest).into_iter::<serde_json::Value>();
                let value = stream.next()?.ok()?;
                (value, stream.byte_offset())
            };
            calls.push(call_from(value)?);
            if calls.len() > CALLS_PER_STEP {
                return None;
            }
            rest = &rest[used..];
        }
        (!calls.is_empty()).then_some(calls)
    }

    pub fn label(&self) -> String {
        match self.tool {
            Tool::SaveNote => "Saving a note".to_string(),
            Tool::Copy => "Copying the text".to_string(),
            Tool::SearchDictations => "Searching your dictations".to_string(),
            Tool::RecentDictations => "Reading your last dictations".to_string(),
            Tool::AskMeetings => "Searching your meetings".to_string(),
            Tool::ReadScreen => "Reading the window".to_string(),
            Tool::ClickControl => match text_arg(&self.args, "name") {
                Some(name) => format!("Pressing \"{}\"", name.chars().take(40).collect::<String>()),
                None => "Pressing a control".to_string(),
            },
            Tool::TypeText => "Typing the text".to_string(),
            Tool::PressKey => match text_arg(&self.args, "keys") {
                Some(keys) => format!("Pressing {keys}"),
                None => "Pressing a key".to_string(),
            },
            Tool::Scroll => match text_arg(&self.args, "direction") {
                Some(direction) => format!("Scrolling {direction}"),
                None => "Scrolling".to_string(),
            },
            Tool::ShowControl => match text_arg(&self.args, "name") {
                Some(name) => format!("Showing \"{}\"", name.chars().take(40).collect::<String>()),
                None => "Showing a control".to_string(),
            },
        }
    }

    pub fn is_action(&self) -> bool {
        matches!(
            self.tool,
            Tool::ClickControl | Tool::TypeText | Tool::PressKey
        )
    }

    pub fn execute(&self, window: Option<usize>) -> Outcome {
        match self.tool {
            Tool::SaveNote => match text_arg(&self.args, "text") {
                Some(text) if text.chars().count() <= NOTE_LIMIT => {
                    match save_note_at(&notes_path(), text) {
                        Ok(()) => Outcome::Done {
                            text: "Saved to notes.".to_string(),
                            action: "note",
                        },
                        Err(error) => {
                            Outcome::Reply(format!("The note could not be saved: {error}"))
                        }
                    }
                }
                Some(_) => Outcome::Reply(format!(
                    "The note is longer than {NOTE_LIMIT} characters; shorten it."
                )),
                None => Outcome::Reply("save_note needs the text to save.".to_string()),
            },
            Tool::Copy => match text_arg(&self.args, "text") {
                Some(text) if text.chars().count() <= COPY_LIMIT => {
                    match crate::clipboard::keep(text) {
                        Ok(()) => Outcome::Done {
                            text: "Copied to clipboard.".to_string(),
                            action: "copy",
                        },
                        Err(error) => {
                            Outcome::Reply(format!("The text could not be copied: {error}"))
                        }
                    }
                }
                Some(_) => Outcome::Reply(format!(
                    "The text is longer than {COPY_LIMIT} characters; shorten it."
                )),
                None => Outcome::Reply("copy needs the text to copy.".to_string()),
            },
            Tool::SearchDictations => match text_arg(&self.args, "query") {
                Some(query) => {
                    let query: String = query.chars().take(QUERY_LIMIT).collect();
                    let hits = crate::history::search(&query, limit_arg(&self.args));
                    Outcome::Reply(entries_text(&hits))
                }
                None => Outcome::Reply("search_dictations needs a query.".to_string()),
            },
            Tool::RecentDictations => {
                let entries = crate::history::recent(limit_arg(&self.args));
                Outcome::Reply(entries_text(&entries))
            }
            Tool::AskMeetings => match text_arg(&self.args, "question") {
                Some(question) => {
                    let question: String = question.chars().take(QUESTION_LIMIT).collect();
                    let meetings = crate::meeting::list();
                    let answer = crate::ask::ask(&question, &meetings);
                    let mut text = answer.answer;
                    for citation in &answer.citations {
                        text.push_str(&format!(
                            "\n- {} at {} ({}) «{}»: {}",
                            citation.speaker,
                            clock(citation.at_ms),
                            citation.title,
                            citation.meeting,
                            citation.text
                        ));
                    }
                    Outcome::Reply(text)
                }
                None => Outcome::Reply("ask_meetings needs a question.".to_string()),
            },
            Tool::ReadScreen => match window {
                Some(window) => match crate::screen::read(window) {
                    Ok(screen) => Outcome::Reply(crate::screen::describe(&screen)),
                    Err(error) => Outcome::Reply(error),
                },
                None => Outcome::Reply(crate::screen::NO_WINDOW.to_string()),
            },
            Tool::ClickControl => match text_arg(&self.args, "name") {
                Some(name) => match window {
                    Some(window) if crate::screen::allowed() => {
                        if crate::screen::is_destructive(name) {
                            return match crate::screen::ask(window, name) {
                                Ok(text) => Outcome::Confirm(text),
                                Err(error) => Outcome::Reply(error),
                            };
                        }
                        match crate::screen::click(window, name) {
                            Ok(done) => Outcome::Reply(done),
                            Err(error) => Outcome::Reply(error),
                        }
                    }
                    Some(_) => Outcome::Reply(crate::screen::OFF.to_string()),
                    None => Outcome::Reply(crate::screen::NO_WINDOW.to_string()),
                },
                None => Outcome::Reply("click_control needs the name of a control.".to_string()),
            },
            Tool::TypeText => match text_arg(&self.args, "text") {
                Some(text) => match window {
                    Some(window) if crate::screen::allowed() => {
                        match crate::screen::type_text(window, text) {
                            Ok(done) => Outcome::Reply(done),
                            Err(error) => Outcome::Reply(error),
                        }
                    }
                    Some(_) => Outcome::Reply(crate::screen::OFF.to_string()),
                    None => Outcome::Reply(crate::screen::NO_WINDOW.to_string()),
                },
                None => Outcome::Reply("type_text needs the text to type.".to_string()),
            },
            Tool::PressKey => match text_arg(&self.args, "keys") {
                Some(keys) => match window {
                    Some(window) if crate::screen::allowed() => {
                        match crate::screen::press_key(window, keys) {
                            Ok(done) => Outcome::Reply(done),
                            Err(error) => Outcome::Reply(error),
                        }
                    }
                    Some(_) => Outcome::Reply(crate::screen::OFF.to_string()),
                    None => Outcome::Reply(crate::screen::NO_WINDOW.to_string()),
                },
                None => Outcome::Reply("press_key needs the key to press.".to_string()),
            },
            Tool::ShowControl => match text_arg(&self.args, "name") {
                Some(name) => match window {
                    Some(window) if crate::screen::allowed() => {
                        match crate::screen::mark(window, name) {
                            Ok(done) => Outcome::Done {
                                text: done,
                                action: "show",
                            },
                            Err(error) => Outcome::Reply(error),
                        }
                    }
                    Some(_) => Outcome::Reply(crate::screen::OFF.to_string()),
                    None => Outcome::Reply(crate::screen::NO_WINDOW.to_string()),
                },
                None => Outcome::Reply("show_control needs the name of a control.".to_string()),
            },
            Tool::Scroll => {
                let direction = text_arg(&self.args, "direction").unwrap_or("down");
                let amount = self
                    .args
                    .get("amount")
                    .and_then(|value| value.as_u64())
                    .map(|value| value as u32)
                    .unwrap_or(crate::screen::SCROLL_DEFAULT);
                match window {
                    Some(window) if crate::screen::allowed() => {
                        match crate::screen::scroll(window, direction, amount) {
                            Ok(done) => Outcome::Reply(done),
                            Err(error) => Outcome::Reply(error),
                        }
                    }
                    Some(_) => Outcome::Reply(crate::screen::OFF.to_string()),
                    None => Outcome::Reply(crate::screen::NO_WINDOW.to_string()),
                }
            }
        }
    }
}

fn call_from(value: serde_json::Value) -> Option<Call> {
    let object = value.as_object()?;
    let tool = match object.get("tool")?.as_str()? {
        "save_note" => Tool::SaveNote,
        "copy" => Tool::Copy,
        "search_dictations" => Tool::SearchDictations,
        "recent_dictations" => Tool::RecentDictations,
        "ask_meetings" => Tool::AskMeetings,
        "read_screen" => Tool::ReadScreen,
        "click_control" => Tool::ClickControl,
        "type_text" => Tool::TypeText,
        "press_key" => Tool::PressKey,
        "scroll" => Tool::Scroll,
        "show_control" => Tool::ShowControl,
        _ => return None,
    };
    let args = match object.get("args") {
        Some(serde_json::Value::Object(map)) => serde_json::Value::Object(map.clone()),
        Some(_) => return None,
        None => {
            let mut rest = object.clone();
            rest.remove("tool");
            serde_json::Value::Object(rest)
        }
    };
    Some(Call { tool, args })
}

fn plain_json(text: &str) -> &str {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix("```") {
        let rest = rest.split_once('\n').map(|(_, body)| body).unwrap_or(rest);
        rest.strip_suffix("```").unwrap_or(rest).trim()
    } else {
        text
    }
}

fn text_arg<'a>(args: &'a serde_json::Value, name: &str) -> Option<&'a str> {
    args.get(name)
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn limit_arg(args: &serde_json::Value) -> usize {
    args.get("limit")
        .and_then(|value| value.as_u64())
        .map(|value| (value as usize).clamp(1, LIST_MAX))
        .unwrap_or(LIST_DEFAULT)
}

pub fn notes_path() -> PathBuf {
    crate::config::data_root().join("notes.md")
}

pub fn notes() -> Vec<String> {
    let Ok(text) = fs::read_to_string(notes_path()) else {
        return Vec::new();
    };
    notes_from(&text)
}

pub fn delete_note(text: &str) -> Result<bool, String> {
    delete_note_at(&notes_path(), text)
}

fn delete_note_at(path: &Path, text: &str) -> Result<bool, String> {
    let wanted = text.trim();
    if wanted.is_empty() {
        return Ok(false);
    }
    let Ok(content) = fs::read_to_string(path) else {
        return Ok(false);
    };
    let mut removed = false;
    let kept: Vec<&str> = content
        .trim_start_matches('\u{feff}')
        .lines()
        .filter(|line| {
            let hit = line.trim().strip_prefix("- ").map(str::trim) == Some(wanted);
            if hit && !removed {
                removed = true;
                return false;
            }
            true
        })
        .collect();
    if !removed {
        return Ok(false);
    }
    if kept.iter().all(|line| line.trim().is_empty()) {
        fs::remove_file(path).map_err(|error| format!("{}: {error}", path.display()))?;
        return Ok(true);
    }
    let mut left = kept.join("\n");
    left.push('\n');
    fs::write(path, left).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(true)
}

fn notes_from(text: &str) -> Vec<String> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .rev()
        .take(NOTES_LIMIT)
        .map(str::to_string)
        .collect()
}

fn save_note_at(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("{} could not be created: {error}", parent.display()))?;
    }
    let line: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    writeln!(file, "- {line}").map_err(|error| format!("{}: {error}", path.display()))
}

fn entries_text(entries: &[crate::history::Entry]) -> String {
    if entries.is_empty() {
        return "No dictations found.".to_string();
    }
    let mut out = String::new();
    for entry in entries {
        let app = if entry.app.trim().is_empty() {
            "unknown app"
        } else {
            entry.app.trim()
        };
        let text: String = entry.text.trim().chars().take(ENTRY_CHARS).collect();
        out.push_str(&format!("- [{app}] {text}\n"));
    }
    out.trim_end().to_string()
}

fn clock(at_ms: u64) -> String {
    format!("{}:{:02}", at_ms / 60_000, (at_ms / 1_000) % 60)
}

#[cfg(test)]
mod tests {
    use super::{delete_note_at, notes_from, notes_path, save_note_at, Call, Outcome, Tool};
    use std::fs;

    fn scratch(name: &str) -> std::path::PathBuf {
        let folder =
            std::env::temp_dir().join(format!("parlo-writer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_tool_call_is_read_from_plain_or_fenced_json() {
        let call = Call::parse(r#"{"tool":"save_note","args":{"text":"Buy milk"}}"#).unwrap();
        assert_eq!(call.tool, Tool::SaveNote);
        assert_eq!(call.args["text"], "Buy milk");
        let fenced =
            Call::parse("```json\n{\"tool\":\"copy\",\"args\":{\"text\":\"hello\"}}\n```").unwrap();
        assert_eq!(fenced.tool, Tool::Copy);
        let flat = Call::parse(r#"{"tool":"recent_dictations","limit":3}"#).unwrap();
        assert_eq!(flat.args["limit"], 3);
    }

    #[test]
    fn ordinary_json_and_unknown_tools_are_not_calls() {
        assert!(Call::parse(r#"{"name":"Ana","age":4}"#).is_none());
        assert!(Call::parse(r#"{"tool":"delete_everything","args":{}}"#).is_none());
        assert!(Call::parse(r#"{"tool":"copy","args":"not an object"}"#).is_none());
        assert!(Call::parse("just a sentence").is_none());
        assert!(Call::parse("{broken").is_none());
    }

    #[test]
    fn a_note_is_appended_to_the_file_one_line_at_a_time() {
        let folder = scratch("note");
        let path = folder.join("notes.md");
        save_note_at(&path, "Buy milk").unwrap();
        save_note_at(&path, "Call\nAna  tomorrow").unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(text, "- Buy milk\n- Call Ana tomorrow\n");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_note_without_text_is_refused_without_touching_disk() {
        let call = Call::parse(r#"{"tool":"save_note","args":{"text":"   "}}"#).unwrap();
        assert!(
            matches!(call.execute(None), Outcome::Reply(reason) if reason.contains("needs the text"))
        );
        let oversized = format!(
            r#"{{"tool":"save_note","args":{{"text":"{}"}}}}"#,
            "a".repeat(4001)
        );
        let call = Call::parse(&oversized).unwrap();
        assert!(matches!(call.execute(None), Outcome::Reply(reason) if reason.contains("longer")));
    }

    #[test]
    fn the_notes_file_sits_beside_the_configuration() {
        assert!(notes_path().ends_with("notes.md"));
    }

    #[test]
    fn a_note_is_removed_by_its_text_and_others_stay() {
        let folder = scratch("drop");
        let path = folder.join("notes.md");
        save_note_at(&path, "Buy milk").unwrap();
        save_note_at(&path, "Call Ana").unwrap();
        assert!(delete_note_at(&path, "Buy milk").unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), "- Call Ana\n");
        assert!(!delete_note_at(&path, "Buy milk").unwrap());
        assert!(delete_note_at(&path, "Call Ana").unwrap());
        assert!(!path.exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn saved_notes_read_back_newest_first_and_skip_other_lines() {
        let text = "\u{feff}- Buy milk\n- Call Ana\n\nplain line\n- \n";
        assert_eq!(notes_from(text), vec!["Call Ana", "Buy milk"]);
        assert!(notes_from("").is_empty());
    }

    #[test]
    fn a_read_tool_without_its_question_says_what_is_missing() {
        for (body, wanted) in [
            (r#"{"tool":"search_dictations","args":{}}"#, "needs a query"),
            (r#"{"tool":"ask_meetings","args":{}}"#, "needs a question"),
            (r#"{"tool":"copy","args":{}}"#, "needs the text"),
        ] {
            let call = Call::parse(body).unwrap();
            assert!(
                matches!(call.execute(None), Outcome::Reply(reason) if reason.contains(wanted))
            );
        }
    }

    #[test]
    fn two_calls_in_one_answer_are_read_in_order() {
        let calls = Call::parse_many(
            r#"{"tool":"click_control","args":{"name":"Message"}},{"tool":"type_text","args":{"text":"Hello"}}"#,
        )
        .unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].tool, Tool::ClickControl);
        assert_eq!(calls[1].tool, Tool::TypeText);
        let three = r#"{"tool":"read_screen","args":{}},{"tool":"read_screen","args":{}},{"tool":"read_screen","args":{}}"#;
        assert!(Call::parse_many(three).is_none());
        assert!(Call::parse_many("just a sentence").is_none());
    }

    #[test]
    fn the_screen_tools_are_parsed_and_counted_as_actions() {
        let read = Call::parse(r#"{"tool":"read_screen","args":{}}"#).unwrap();
        assert_eq!(read.tool, Tool::ReadScreen);
        assert!(!read.is_action());
        let click = Call::parse(r#"{"tool":"click_control","args":{"name":"Reply"}}"#).unwrap();
        assert_eq!(click.tool, Tool::ClickControl);
        assert!(click.is_action());
        let typed = Call::parse(r#"{"tool":"type_text","args":{"text":"hello"}}"#).unwrap();
        assert_eq!(typed.tool, Tool::TypeText);
        assert!(typed.is_action());
    }

    #[test]
    fn every_tool_says_what_it_is_doing_in_one_line() {
        for (body, wanted) in [
            (r#"{"tool":"read_screen","args":{}}"#, "Reading the window"),
            (
                r#"{"tool":"click_control","args":{"name":"Reply"}}"#,
                "Pressing \"Reply\"",
            ),
            (
                r#"{"tool":"type_text","args":{"text":"hello"}}"#,
                "Typing the text",
            ),
            (
                r#"{"tool":"press_key","args":{"keys":"tab"}}"#,
                "Pressing tab",
            ),
            (
                r#"{"tool":"scroll","args":{"direction":"down"}}"#,
                "Scrolling down",
            ),
            (
                r#"{"tool":"save_note","args":{"text":"x"}}"#,
                "Saving a note",
            ),
        ] {
            let call = Call::parse(body).unwrap();
            assert_eq!(call.label(), wanted);
        }
        let long = format!(
            r#"{{"tool":"click_control","args":{{"name":"{}"}}}}"#,
            "a".repeat(60)
        );
        assert!(Call::parse(&long).unwrap().label().chars().count() < 60);
    }

    #[test]
    fn showing_a_control_is_read_as_a_tool_that_presses_nothing() {
        let call = Call::parse(r#"{"tool":"show_control","args":{"name":"Send"}}"#).unwrap();
        assert_eq!(call.tool, Tool::ShowControl);
        assert!(!call.is_action());
        assert_eq!(call.label(), "Showing \"Send\"");
        assert!(
            matches!(call.execute(None), Outcome::Reply(reason) if reason.contains("no window"))
        );
        let bare = Call::parse(r#"{"tool":"show_control","args":{}}"#).unwrap();
        assert!(
            matches!(bare.execute(Some(1)), Outcome::Reply(reason) if reason.contains("needs the name"))
        );
    }

    #[test]
    fn a_navigation_key_and_a_scroll_are_read_as_tools() {
        let key = Call::parse(r#"{"tool":"press_key","args":{"keys":"tab"}}"#).unwrap();
        assert_eq!(key.tool, Tool::PressKey);
        assert!(key.is_action());
        let scroll =
            Call::parse(r#"{"tool":"scroll","args":{"direction":"down","amount":2}}"#).unwrap();
        assert_eq!(scroll.tool, Tool::Scroll);
        assert!(!scroll.is_action());
    }

    #[test]
    fn a_key_outside_the_navigation_list_is_refused() {
        let call = Call::parse(r#"{"tool":"press_key","args":{"keys":"ctrl+w"}}"#).unwrap();
        assert!(
            matches!(call.execute(Some(1)), Outcome::Reply(reason) if reason.contains("does not press"))
        );
        let enter = Call::parse(r#"{"tool":"press_key","args":{"keys":"enter"}}"#).unwrap();
        assert!(
            matches!(enter.execute(Some(1)), Outcome::Reply(reason) if reason.contains("does not press"))
        );
    }

    #[test]
    fn a_scroll_without_a_direction_scrolls_down() {
        let call = Call::parse(r#"{"tool":"scroll","args":{}}"#).unwrap();
        assert!(
            matches!(call.execute(None), Outcome::Reply(reason) if reason.contains("no window"))
        );
    }

    #[test]
    fn a_screen_tool_without_a_window_says_so() {
        for body in [
            r#"{"tool":"read_screen","args":{}}"#,
            r#"{"tool":"click_control","args":{"name":"Reply"}}"#,
            r#"{"tool":"type_text","args":{"text":"hello"}}"#,
            r#"{"tool":"press_key","args":{"keys":"tab"}}"#,
            r#"{"tool":"scroll","args":{"direction":"down"}}"#,
        ] {
            let call = Call::parse(body).unwrap();
            assert!(
                matches!(call.execute(None), Outcome::Reply(reason) if reason.contains("no window"))
            );
        }
    }

    #[test]
    fn a_screen_tool_without_its_argument_says_what_is_missing() {
        for (body, wanted) in [
            (r#"{"tool":"click_control","args":{}}"#, "needs the name"),
            (r#"{"tool":"type_text","args":{}}"#, "needs the text"),
            (r#"{"tool":"press_key","args":{}}"#, "needs the key"),
        ] {
            let call = Call::parse(body).unwrap();
            assert!(
                matches!(call.execute(Some(1)), Outcome::Reply(reason) if reason.contains(wanted))
            );
        }
    }
}
