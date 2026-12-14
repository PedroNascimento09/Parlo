// SPDX-License-Identifier: AGPL-3.0-only

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::super::*;

pub(super) const FAKE: &str = r#"
import base64, json, os, sys, threading, time

mode = os.environ.get("FAKE_MODE", "ok")
pid_file = os.environ.get("FAKE_PID_FILE")
started_file = os.environ.get("FAKE_STARTED_FILE")
bye_file = os.environ.get("FAKE_BYE_FILE")
text_file = os.environ.get("FAKE_TEXT_FILE")
emotion_file = os.environ.get("FAKE_EMOTION_FILE")
speed_file = os.environ.get("FAKE_SPEED_FILE")
design_file = os.environ.get("FAKE_DESIGN_FILE")
voice_file = os.environ.get("FAKE_VOICE_FILE")
steps_file = os.environ.get("FAKE_STEPS_FILE")

def write(payload):
    sys.stdout.write(json.dumps(payload) + "\n")
    sys.stdout.flush()

def note(path, value):
    if path:
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(value + "\n")

write({"op": "hello", "protocol": 1, "engine": "fake",
       "voices": [{"id": "a", "language": "pt"}, {"id": "b", "language": "en"}],
       "capabilities": ["speak", "cancel"] + (["design"] if os.environ.get("FAKE_DESIGN") else [])})

cancelled = set()

def slow(rid):
    while rid not in cancelled:
        time.sleep(0.02)
    write({"op": "cancelled", "id": rid})

served = 0

for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    request = json.loads(line)
    op = request.get("op")
    if op == "bye":
        note(bye_file, "bye")
        write({"op": "bye"})
        break
    if op == "cancel":
        cancelled.add(request.get("id"))
        write({"op": "cancelled", "id": request.get("id")})
        continue
    if op == "speak":
        rid = request["id"]
        note(pid_file, str(os.getpid()))
        note(started_file, str(rid))
        note(text_file, json.dumps(request.get("text", "")))
        note(emotion_file, json.dumps(request.get("emotion")))
        note(speed_file, json.dumps(request.get("speed")))
        note(design_file, json.dumps(request.get("design")))
        note(voice_file, json.dumps(request.get("voice")))
        note(steps_file, json.dumps(request.get("steps")))
        served += 1
        rate = 22050 if mode == "flip" and served > 1 else 16000
        if mode == "die":
            os._exit(3)
        if mode == "garbage":
            sys.stdout.write("not json\n")
            sys.stdout.flush()
            continue
        if mode == "slow" and request.get("text", "").startswith("slow"):
            threading.Thread(target=slow, args=(rid,), daemon=True).start()
            continue
        write({"op": "speak", "id": rid, "voice": request.get("voice"),
               "pcm16": base64.b64encode(b"\x00\x00" * 8).decode("ascii"),
               "sample_rate": rate})
"#;

pub(super) fn python_available() -> bool {
    let candidate = std::env::var("PARLO_PYTHON").unwrap_or_else(|_| "python".to_string());
    let mut command = Command::new(candidate);
    command.arg("--version");
    crate::quiet::hide(&mut command);
    command
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub(super) struct Fixture {
    pub(super) dir: PathBuf,
}

impl Fixture {
    pub(super) fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("parlo-synth-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a temporary directory");
        Self { dir }
    }

    pub(super) fn script(&self) -> PathBuf {
        let path = self.dir.join("fake_engine.py");
        fs::write(&path, FAKE).expect("the fake engine");
        path
    }

    pub(super) fn voices(&self) -> PathBuf {
        self.dir.join("voices")
    }

    pub(super) fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub(super) fn wait_for(path: &Path, expected: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if let Ok(text) = fs::read_to_string(path) {
            if text.lines().any(|line| line.trim() == expected) {
                return;
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("{} never received {expected}", path.display());
}

pub(super) fn piper() -> &'static SynthSpec {
    crate::registry::engine("piper").expect("the piper engine is in the registry")
}

pub(super) fn extra(values: &[(&'static str, &Path)]) -> Vec<(&'static str, String)> {
    values
        .iter()
        .map(|(key, value)| (*key, value.display().to_string()))
        .collect()
}

pub(super) fn text_of(length: usize) -> String {
    "palavra ".repeat(length / 8 + 1)[..length].to_string()
}
