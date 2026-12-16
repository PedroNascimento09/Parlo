# SPDX-License-Identifier: AGPL-3.0-only
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)
STUB = """
import os, torch

class ChatterboxTTS:
    sr = 24000
    conds = object()

    @classmethod
    def from_local(cls, folder, device="cpu"):
        return cls()

    def generate(self, text, audio_prompt_path=None, exaggeration=0.5, cfg_weight=0.5, temperature=0.8):
        note = os.environ.get("STUB_NOTE")
        level = os.environ.get("STUB_LEVEL")
        if level:
            with open(level, "a", encoding="utf-8") as handle:
                handle.write(str(exaggeration) + "\\n")
        if note:
            used = os.path.basename(audio_prompt_path) if audio_prompt_path else "none"
            with open(note, "a", encoding="utf-8") as handle:
                handle.write(("clone" if audio_prompt_path else "voice") + "=" + used + "\\n")
        return torch.zeros(1, 2400)
"""


def torch_available() -> bool:
    return subprocess.run(
        [sys.executable, "-c", "import torch"],
        capture_output=True,
        check=False,
        creationflags=HIDDEN,
    ).returncode == 0


@unittest.skipUnless(torch_available(), "torch is not installed here")
class Cloning(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp(prefix="parlo-chatterbox-"))
        self.stub = self.folder / "chatterbox"
        self.stub.mkdir()
        (self.stub / "__init__.py").write_text("", encoding="utf-8")
        (self.stub / "tts.py").write_text(STUB, encoding="utf-8")
        self.models = self.folder / "models"
        (self.models / "chatterbox").mkdir(parents=True)
        (self.models / "chatterbox" / "conds.pt").write_bytes(b"stub")
        self.reference = self.folder / "reference.wav"
        self.reference.write_bytes(b"RIFF")
        self.note = self.folder / "note.txt"

    def run_engine(self, entries, requests):
        environment = dict(os.environ)
        environment["PYTHONPATH"] = str(self.folder)
        environment["PARLO_TTS_MODELS_DIR"] = str(self.models)
        environment["PARLO_TTS_MODELS"] = json.dumps(entries)
        environment["STUB_NOTE"] = str(self.note)
        environment["STUB_LEVEL"] = str(self.folder / "level.txt")
        lines = "".join(json.dumps(request) + "\n" for request in requests)
        output = subprocess.run(
            [sys.executable, str(HERE / "serve.py")],
            input=lines,
            capture_output=True,
            text=True,
            env=environment,
            check=False,
            creationflags=HIDDEN,
        )
        return [json.loads(line) for line in output.stdout.splitlines() if line.strip()]

    def test_a_reference_reaches_the_model_and_the_hello_declares_cloning(self):
        entries = [
            {
                "id": "clone-ana",
                "file": "chatterbox/conds.pt",
                "languages": ["en"],
                "reference": str(self.reference),
                "cloned": True,
            }
        ]
        replies = self.run_engine(
            entries, [{"op": "speak", "id": 1, "text": "Hello.", "voice": "clone-ana"}]
        )
        self.assertEqual(replies[0]["op"], "hello")
        self.assertIn("clone", replies[0]["capabilities"])
        self.assertTrue(replies[0]["voices"][0]["cloned"])
        self.assertEqual(replies[1]["op"], "speak")
        self.assertEqual(replies[1]["sample_rate"], 24000)
        self.assertEqual(self.note.read_text(encoding="utf-8").strip(), "clone=reference.wav")

    def test_the_built_in_voice_keeps_speaking_without_a_reference(self):
        entries = [{"id": "voice-chatterbox-en", "file": "chatterbox/conds.pt", "languages": ["en"]}]
        replies = self.run_engine(
            entries, [{"op": "speak", "id": 1, "text": "Hello.", "voice": "voice-chatterbox-en"}]
        )
        self.assertNotIn("clone", replies[0]["capabilities"])
        self.assertEqual(replies[1]["op"], "speak")
        self.assertEqual(self.note.read_text(encoding="utf-8").strip(), "voice=none")

    def test_the_level_of_the_request_reaches_the_model(self):
        entries = [
            {"id": "voice-chatterbox-en", "file": "chatterbox/conds.pt", "languages": ["en"]}
        ]
        replies = self.run_engine(
            entries,
            [
                {
                    "op": "speak",
                    "id": 1,
                    "text": "Hello.",
                    "voice": "voice-chatterbox-en",
                    "emotion": 1.2,
                },
                {"op": "speak", "id": 2, "text": "Hello again.", "voice": "voice-chatterbox-en"},
            ],
        )
        self.assertEqual([reply["op"] for reply in replies], ["hello", "speak", "speak"])
        levels = (self.folder / "level.txt").read_text(encoding="utf-8").split()
        self.assertEqual(levels, ["1.2", "0.5"])

    def test_an_emotion_out_of_range_is_refused(self):
        entries = [
            {"id": "voice-chatterbox-en", "file": "chatterbox/conds.pt", "languages": ["en"]}
        ]
        replies = self.run_engine(
            entries,
            [
                {
                    "op": "speak",
                    "id": 1,
                    "text": "Hello.",
                    "voice": "voice-chatterbox-en",
                    "emotion": 3,
                }
            ],
        )
        self.assertEqual(replies[1]["op"], "error")
        self.assertEqual(replies[1]["code"], "bad_emotion")

    def test_a_reference_that_is_not_there_is_not_offered(self):
        entries = [
            {
                "id": "clone-ana",
                "file": "chatterbox/conds.pt",
                "languages": ["en"],
                "reference": str(self.folder / "missing.wav"),
            }
        ]
        replies = self.run_engine(entries, [])
        self.assertEqual(replies[0]["voices"], [])
        self.assertNotIn("clone", replies[0]["capabilities"])


if __name__ == "__main__":
    unittest.main()
