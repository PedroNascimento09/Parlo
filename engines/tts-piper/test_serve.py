# SPDX-License-Identifier: AGPL-3.0-only
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)

STUB = """
import os


class SynthesisConfig:
    def __init__(self, length_scale=1.0):
        self.length_scale = length_scale


class Chunk:
    def __init__(self, rate):
        self.sample_rate = rate
        self.audio_int16_bytes = b"\\x00\\x00" * 16


class Config:
    sample_rate = 22050


class PiperVoice:
    def __init__(self, path):
        self.config = Config()

    @classmethod
    def load(cls, path):
        return cls(path)

    def synthesize(self, text, syn_config=None):
        note = os.environ.get("STUB_NOTE")
        if note:
            scale = "default" if syn_config is None else repr(syn_config.length_scale)
            with open(note, "a", encoding="utf-8") as handle:
                handle.write(scale + "\\n")
        return [Chunk(self.config.sample_rate)]
"""

VOICES = [{"id": "voice-pt", "file": "pt_BR-faber-medium.onnx", "languages": ["pt"]}]


def load_serve():
    spec = importlib.util.spec_from_file_location("parlo_piper_serve", HERE / "serve.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Piper(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp(prefix="parlo-piper-"))
        (self.folder / "piper").mkdir()
        (self.folder / "piper" / "__init__.py").write_text(STUB, encoding="utf-8")
        (self.folder / "voices").mkdir()
        (self.folder / "voices" / "pt_BR-faber-medium.onnx").write_bytes(b"stub")
        self.note = self.folder / "note.txt"
        self.saved = {
            key: os.environ.get(key)
            for key in ("PARLO_TTS_MODELS", "PARLO_TTS_MODELS_DIR", "PARLO_PIPER_VOICES", "STUB_NOTE", "PYTHONPATH")
        }
        os.environ["PARLO_TTS_MODELS"] = json.dumps(VOICES)
        os.environ["PARLO_TTS_MODELS_DIR"] = str(self.folder / "voices")
        os.environ["STUB_NOTE"] = str(self.note)
        os.environ["PYTHONPATH"] = str(self.folder)
        sys.path.insert(0, str(self.folder))
        self.serve = load_serve()

    def tearDown(self):
        sys.path.remove(str(self.folder))
        for key, value in self.saved.items():
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value
        shutil.rmtree(self.folder, ignore_errors=True)

    def test_the_factor_becomes_the_inverse_length_scale(self):
        engine = self.serve.Engine()
        engine.speak(1, "Ola", "voice-pt", 1.4)
        engine.speak(2, "Ola", "voice-pt", 0.75)
        engine.speak(3, "Ola", "voice-pt", 1.0)
        scales = self.note.read_text(encoding="utf-8").split()
        self.assertAlmostEqual(float(scales[0]), 1 / 1.4, places=9)
        self.assertAlmostEqual(float(scales[1]), 1 / 0.75, places=9)
        self.assertEqual(scales[2], "default")

    def test_the_engine_base_is_the_pace_a_request_that_names_none_gets(self):
        self.addCleanup(os.environ.pop, "PARLO_TTS_SPEED", None)
        engine = self.serve.Engine()
        os.environ["PARLO_TTS_SPEED"] = "0.8"
        engine.speak(1, "Ola", "voice-pt", self.serve.pace_of({"op": "speak"}))
        engine.speak(2, "Ola", "voice-pt", self.serve.pace_of({"op": "speak", "speed": 1.5}))
        engine.speak(3, "Ola", "voice-pt", self.serve.pace_of({"op": "speak", "speed": 2.0}))
        os.environ["PARLO_TTS_SPEED"] = "1.5"
        engine.speak(4, "Ola", "voice-pt", self.serve.pace_of({"op": "speak", "speed": 2.0}))
        os.environ["PARLO_TTS_SPEED"] = "fast"
        engine.speak(5, "Ola", "voice-pt", self.serve.pace_of({"op": "speak"}))
        scales = [float(scale) for scale in self.note.read_text(encoding="utf-8").split()[:4]]
        self.assertAlmostEqual(scales[0], 1 / 0.8, places=9)
        self.assertAlmostEqual(scales[1], 1 / 1.2, places=9)
        self.assertAlmostEqual(scales[2], 1 / 1.6, places=9)
        self.assertAlmostEqual(scales[3], 0.5, places=9)
        self.assertEqual(
            self.note.read_text(encoding="utf-8").split()[4],
            "default",
            "a base that is not a pace falls back to 1.0",
        )

    def test_a_request_without_a_pace_reads_at_the_engine_base(self):
        environment = dict(os.environ)
        environment["PARLO_TTS_SPEED"] = "0.8"
        environment["PYTHONPATH"] = str(self.folder)
        requests = [
            {"op": "speak", "id": 1, "text": "Ola", "voice": "voice-pt"},
            {"op": "bye"},
        ]
        lines = "".join(json.dumps(request) + "\n" for request in requests)
        output = subprocess.run(
            [sys.executable, str(HERE / "serve.py")],
            input=lines,
            capture_output=True,
            text=True,
            encoding="utf-8",
            env=environment,
            timeout=120,
            check=False,
            creationflags=HIDDEN,
        )
        replies = [json.loads(line) for line in output.stdout.splitlines() if line.strip()]
        self.assertEqual([reply["op"] for reply in replies], ["hello", "speak", "bye"])
        scales = self.note.read_text(encoding="utf-8").split()
        self.assertAlmostEqual(float(scales[0]), 1 / 0.8, places=9)


    def test_a_pace_out_of_range_is_refused_and_the_process_keeps_reading(self):
        environment = dict(os.environ)
        environment["PYTHONPATH"] = str(self.folder)
        requests = [
            {"op": "speak", "id": 1, "text": "Ola", "voice": "voice-pt", "speed": 3},
            {"op": "speak", "id": 2, "text": "Ola", "voice": "voice-pt", "speed": 1.4},
            {"op": "bye"},
        ]
        lines = "".join(json.dumps(request) + "\n" for request in requests)
        output = subprocess.run(
            [sys.executable, str(HERE / "serve.py")],
            input=lines,
            capture_output=True,
            text=True,
            encoding="utf-8",
            env=environment,
            timeout=120,
            check=False,
            creationflags=HIDDEN,
        )
        replies = [json.loads(line) for line in output.stdout.splitlines() if line.strip()]
        self.assertEqual([reply["op"] for reply in replies], ["hello", "error", "speak", "bye"])
        self.assertEqual(replies[1]["code"], "bad_speed")
        self.assertEqual(replies[2]["sample_rate"], 22050)


if __name__ == "__main__":
    unittest.main()
