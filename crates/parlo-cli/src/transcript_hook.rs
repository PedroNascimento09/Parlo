//! A user program that rewrites the text right before it is pasted.
//!
//! The hook lives at `hooks/transcription` inside Parlo's own data folder. It
//! receives the cleaned transcript on its standard input, and its standard
//! output becomes the text that is pasted, with one trailing newline removed.
//! Empty output pastes nothing. If the program is missing, fails or runs
//! longer than thirty seconds, the original text stands.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::config;

const HOOK_NAME: &str = "transcription";
const TIMEOUT: Duration = Duration::from_secs(30);

fn hook_path() -> PathBuf {
    let name = if cfg!(windows) {
        format!("{HOOK_NAME}.exe")
    } else {
        HOOK_NAME.to_string()
    };
    config::data_root().join("hooks").join(name)
}

/// The text after the hook, or the text itself when there is no hook worth
/// running. This never fails the dictation: a hook that cannot run is a
/// warning the caller does not need to hear, and the original text stands.
pub fn apply(text: &str) -> String {
    let hook = hook_path();
    if !hook.is_file() {
        return text.to_string();
    }
    match run_hook(&hook, text) {
        Some(rewritten) => rewritten,
        None => text.to_string(),
    }
}

fn run_hook(hook: &std::path::Path, text: &str) -> Option<String> {
    let mut child = Command::new(hook)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdin = child.stdin.take()?;
    let owned = text.to_owned();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut input = stdin;
        let _ = input.write_all(owned.as_bytes());
        drop(input);
        let _ = sender.send(());
    });
    let _ = receiver.recv_timeout(Duration::from_secs(5));
    let (output_sender, output_receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = output_sender.send(child.wait_with_output());
    });
    let output = output_receiver.recv_timeout(TIMEOUT).ok()?.ok()?;
    if !output.status.success() {
        return None;
    }
    Some(clean_output(&String::from_utf8_lossy(&output.stdout)))
}

fn clean_output(output: &str) -> String {
    let trimmed = output.strip_suffix("\r\n").unwrap_or(output);
    let trimmed = trimmed.strip_suffix('\n').unwrap_or(trimmed);
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_hook_means_the_text_stands() {
        let text = "meeting at nine";
        assert_eq!(
            run_hook(std::path::Path::new("/nowhere/transcription"), text),
            None
        );
    }

    #[test]
    fn one_trailing_newline_is_removed_and_the_rest_stays() {
        assert_eq!(clean_output("hello\n"), "hello");
        assert_eq!(clean_output("hello\r\n"), "hello");
        assert_eq!(clean_output("hello\n\n"), "hello\n");
        assert_eq!(clean_output("hello"), "hello");
        assert_eq!(clean_output(""), "");
    }

    #[test]
    #[cfg(unix)]
    fn a_working_hook_rewrites_the_text_and_keeps_the_rest() {
        use std::os::unix::fs::PermissionsExt;
        let directory = std::env::temp_dir().join(format!("parlo-hook-ok-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        let hook = directory.join("transcription");
        std::fs::write(&hook, b"#!/bin/sh\ncat\necho '(hook)'\n").unwrap();
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
        let rewritten = run_hook(&hook, "meeting at nine").expect("a working hook answers");
        assert_eq!(rewritten, "meeting at nine\n(hook)");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_hook_that_cannot_start_leaves_the_text_alone() {
        let directory = std::env::temp_dir().join(format!("parlo-hook-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        let broken = directory.join("transcription");
        std::fs::write(&broken, b"this is not a program").unwrap();
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&broken, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let before = "meeting at nine";
        let after = run_hook(&broken, before);
        assert!(after.is_none(), "a hook that cannot run must not rewrite");
        let _ = std::fs::remove_dir_all(&directory);
    }
}
