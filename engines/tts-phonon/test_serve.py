# SPDX-License-Identifier: AGPL-3.0-only
import base64
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent

STUB = """
import numpy


class TTS:
    def __init__(self, model=None, device=None, quant=None, lang=None, voice_catalog=None, voice=None):
        self.lang = lang
        self.voice = voice
        self.sample_rate = 24000

    def synth(self, text, voice=None, **options):
        count = max(1, len(text))
        return numpy.full(count, 0.25, dtype=numpy.float32)
"""


class Phonon(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp(prefix="parlo-phonon-"))
        weights = self.folder / "phonon"
        (weights / "voices").mkdir(parents=True)
        (weights / "config.json").write_text("{}", encoding="utf-8")
        rows = [
            {"name": "Zoey", "filename": "voices/zoey.safetensors"},
            {"name": "Easton", "filename": "voices/easton.safetensors"},
        ]
        (weights / "voices.jsonl").write_text(
            "\n".join(json.dumps(row) for row in rows) + "\n", encoding="utf-8"
        )
        (weights / "voices" / "zoey.safetensors").write_bytes(b"z")
        (weights / "voices" / "easton.safetensors").write_bytes(b"e")
        (self.folder / "ptts.py").write_text(STUB, encoding="utf-8")
        self.environment = os.environ.copy()
        self.environment["PARLO_TTS_MODELS_DIR"] = str(self.folder)
        self.environment["PYTHONPATH"] = str(self.folder)
        self.child = subprocess.Popen(
            [sys.executable, str(HERE / "serve.py")],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            env=self.environment,
        )

    def tearDown(self):
        if self.child.poll() is None:
            self.child.kill()
        for handle in (self.child.stdin, self.child.stdout, self.child.stderr):
            try:
                handle.close()
            except OSError:
                pass
        try:
            self.child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.child.kill()
        shutil.rmtree(self.folder, ignore_errors=True)

    def ask(self, payload):
        self.child.stdin.write(json.dumps(payload) + "\n")
        self.child.stdin.flush()
        line = self.child.stdout.readline()
        self.assertTrue(line, f"no reply for {payload}")
        return json.loads(line)

    def test_hello_names_the_installed_voices(self):
        line = self.child.stdout.readline()
        self.assertTrue(line, "no hello reply")
        hello = json.loads(line)
        self.assertEqual(hello["op"], "hello")
        self.assertEqual(hello["engine"], "phonon")
        self.assertEqual(hello["protocol"], 1)
        self.assertEqual(hello["sample_rate"], 24000)
        self.assertEqual(
            [voice["id"] for voice in hello["voices"]],
            ["voice-phonon-en", "voice-phonon-easton"],
        )

    def test_speak_returns_pcm_at_the_model_rate(self):
        self.child.stdout.readline()
        answer = self.ask(
            {"op": "speak", "id": 1, "text": "Hello there", "voice": "voice-phonon-en"}
        )
        self.assertEqual(answer["op"], "speak")
        self.assertEqual(answer["id"], 1)
        self.assertEqual(answer["sample_rate"], 24000)
        pcm = base64.b64decode(answer["pcm16"])
        self.assertEqual(len(pcm), 11 * 2)
        self.assertEqual(self.ask({"op": "bye"})["op"], "bye")

    def test_a_voice_that_is_not_installed_says_so(self):
        self.child.stdout.readline()
        answer = self.ask(
            {"op": "speak", "id": 2, "text": "Hi", "voice": "voice-phonon-maeve"}
        )
        self.assertEqual(answer["op"], "error")
        self.assertEqual(answer["code"], "weights_missing")
        self.assertIn("Maeve", answer["message"])

    def test_an_unknown_voice_or_language_is_refused_by_name(self):
        self.child.stdout.readline()
        unknown = self.ask({"op": "speak", "id": 3, "text": "Hi", "voice": "voice-nope"})
        self.assertEqual(unknown["code"], "unknown_voice")
        french = self.ask(
            {"op": "speak", "id": 4, "text": "Bonjour", "voice": "voice-phonon-en", "language": "fr"}
        )
        self.assertEqual(french["code"], "bad_language")
        self.assertIn("en", french["message"])


if __name__ == "__main__":
    unittest.main()
