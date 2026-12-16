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


class Samples:
    def __init__(self, values):
        self.values = list(values)

    def __mul__(self, other):
        return Samples([value * other for value in self.values])

    def clip(self, low, high):
        return Samples([min(max(value, low), high) for value in self.values])

    def astype(self, dtype):
        return self

    def tobytes(self):
        return b"".join(int(value).to_bytes(2, "little", signed=True) for value in self.values)


class Kokoro:
    def __init__(self, model, voices):
        self.model = model
        self.voices = voices

    def create(self, text, voice=None, speed=1.0, lang="en-us"):
        pace = os.environ.get("STUB_SPEED")
        if pace:
            with open(pace, "a", encoding="utf-8") as handle:
                handle.write(str(speed) + "\\n")
        note = os.environ.get("STUB_NOTE")
        if note:
            with open(note, "a", encoding="utf-8") as handle:
                handle.write("%s|%s|%s\\n" % (lang, voice, text))
        return Samples([0] * 12), 24000
"""

VOICES = [
    {"id": "voice-kokoro-af-heart", "file": "kokoro-v1.0.onnx", "languages": ["en"], "speaker": "af_heart"},
    {"id": "voice-kokoro-bf-alice", "file": "kokoro-v1.0.onnx", "languages": ["en"], "speaker": "bf_alice"},
    {"id": "voice-kokoro-ef-dora", "file": "kokoro-v1.0.onnx", "languages": ["es"], "speaker": "ef_dora"},
    {"id": "voice-kokoro-jm-kumo", "file": "kokoro-v1.0.onnx", "languages": ["ja"], "speaker": "jm_kumo"},
    {"id": "voice-kokoro-pf-dora", "file": "kokoro-v1.0.onnx", "languages": ["pt"], "speaker": "pf_dora"},
    {"id": "voice-kokoro-zm-yunxi", "file": "kokoro-v1.0.onnx", "languages": ["zh"], "speaker": "zm_yunxi"},
    {"id": "voice-kokoro-en", "file": "kokoro-v1.0.onnx", "languages": ["en"]},
]


def load_serve():
    spec = importlib.util.spec_from_file_location("parlo_kokoro_serve", HERE / "serve.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Kokoro(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp(prefix="parlo-kokoro-"))
        (self.folder / "kokoro-v1.0.onnx").write_bytes(b"stub")
        (self.folder / "voices-v1.0.bin").write_bytes(b"pack")
        (self.folder / "kokoro_onnx.py").write_text(STUB, encoding="utf-8")
        self.note = self.folder / "note"
        self.saved = {
            key: os.environ.get(key)
            for key in (
            "PARLO_TTS_MODELS",
            "PARLO_TTS_MODELS_DIR",
            "STUB_NOTE",
            "STUB_SPEED",
            "PYTHONPATH",
        )
        }
        os.environ["PARLO_TTS_MODELS"] = json.dumps(VOICES)
        os.environ["PARLO_TTS_MODELS_DIR"] = str(self.folder)
        os.environ["STUB_NOTE"] = str(self.note)
        os.environ["STUB_SPEED"] = str(self.folder / "speed.txt")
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

    def test_each_speaker_carries_the_language_of_its_letter(self):
        engine = self.serve.Engine()
        self.assertEqual(len(engine.voices), len(VOICES))
        self.assertEqual(engine.load("voice-kokoro-af-heart"), ("en-us", "af_heart"))
        self.assertEqual(engine.load("voice-kokoro-bf-alice"), ("en-gb", "bf_alice"))
        self.assertEqual(engine.load("voice-kokoro-ef-dora"), ("es", "ef_dora"))
        self.assertEqual(engine.load("voice-kokoro-jm-kumo"), ("ja", "jm_kumo"))
        self.assertEqual(engine.load("voice-kokoro-pf-dora"), ("pt-br", "pf_dora"))
        self.assertEqual(engine.load("voice-kokoro-zm-yunxi"), ("cmn", "zm_yunxi"))

    def test_the_carrier_voice_reads_english_with_the_default_speaker(self):
        engine = self.serve.Engine()
        self.assertEqual(engine.load("voice-kokoro-en"), ("en-us", "af_heart"))

    def test_a_second_language_speaks_in_that_language_not_the_previous_one(self):
        engine = self.serve.Engine()
        engine.speak("Ola", "voice-kokoro-pf-dora", 1.0)
        engine.speak("Hello", "voice-kokoro-af-heart", 1.0)
        engine.speak("Ola outra vez", "voice-kokoro-pf-dora", 1.0)
        lines = self.note.read_text(encoding="utf-8").splitlines()
        self.assertEqual(
            [line.split("|")[:2] for line in lines],
            [["pt-br", "pf_dora"], ["en-us", "af_heart"], ["pt-br", "pf_dora"]],
        )

    def test_an_unknown_voice_is_refused_by_the_engine(self):
        engine = self.serve.Engine()
        with self.assertRaises(self.serve.EngineError) as raised:
            engine.load("zz_nobody")
        self.assertEqual(raised.exception.code, "unknown_voice")

    def test_the_pace_of_the_request_reaches_the_model(self):
        engine = self.serve.Engine()
        engine.speak("Ola", "voice-kokoro-af-heart", 1.4)
        engine.speak("Ola outra vez", "voice-kokoro-af-heart", 1.0)
        paces = (self.folder / "speed.txt").read_text(encoding="utf-8").split()
        self.assertEqual(paces, ["1.4", "1.0"])

    def test_the_engine_base_is_the_pace_a_request_that_names_none_gets(self):
        self.addCleanup(os.environ.pop, "PARLO_TTS_SPEED", None)
        engine = self.serve.Engine()
        os.environ["PARLO_TTS_SPEED"] = "1.2"
        engine.speak("Ola", "voice-kokoro-af-heart", self.serve.pace_of({"op": "speak"}))
        engine.speak(
            "Ola outra vez",
            "voice-kokoro-af-heart",
            self.serve.pace_of({"op": "speak", "speed": 0.9}),
        )
        paces = (self.folder / "speed.txt").read_text(encoding="utf-8").split()
        self.assertEqual([round(float(pace), 2) for pace in paces], [1.2, 1.08])

    def test_a_request_without_a_pace_reads_at_the_engine_base(self):
        environment = dict(os.environ)
        environment["PARLO_TTS_SPEED"] = "0.8"
        requests = [
            {
                "op": "speak",
                "id": 1,
                "text": "Ola",
                "voice": "voice-kokoro-af-heart",
            },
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
        paces = (self.folder / "speed.txt").read_text(encoding="utf-8").split()
        self.assertAlmostEqual(float(paces[0]), 0.8, places=9)


    def test_a_pace_out_of_range_is_refused_and_the_process_keeps_reading(self):
        requests = [
            {
                "op": "speak",
                "id": 1,
                "text": "uma frase",
                "voice": "voice-kokoro-af-heart",
                "speed": 3,
            },
            {
                "op": "speak",
                "id": 2,
                "text": "uma frase",
                "voice": "voice-kokoro-af-heart",
                "speed": 1.4,
            },
            {"op": "bye"},
        ]
        lines = "".join(json.dumps(request) + "\n" for request in requests)
        output = subprocess.run(
            [sys.executable, str(HERE / "serve.py")],
            input=lines,
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=120,
            check=False,
            creationflags=HIDDEN,
        )
        replies = [json.loads(line) for line in output.stdout.splitlines() if line.strip()]
        self.assertEqual([reply["op"] for reply in replies], ["hello", "error", "speak", "bye"])
        self.assertEqual(replies[1]["code"], "bad_speed")
        self.assertEqual(replies[2]["sample_rate"], 24000)

    def test_the_protocol_speaks_two_languages_in_one_process(self):
        process = subprocess.Popen(
            [sys.executable, str(HERE / "serve.py")],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            creationflags=HIDDEN,
        )
        try:
            hello = json.loads(process.stdout.readline())
            self.assertEqual(hello["op"], "hello")
            ids = [voice["id"] for voice in hello["voices"]]
            self.assertIn("voice-kokoro-af-heart", ids)
            self.assertIn("voice-kokoro-pf-dora", ids)
            for request_id, voice in [(1, "voice-kokoro-af-heart"), (2, "voice-kokoro-pf-dora")]:
                process.stdin.write(
                    json.dumps(
                        {"op": "speak", "id": request_id, "text": "uma frase", "voice": voice, "speed": 1.0}
                    )
                    + "\n"
                )
                process.stdin.flush()
                answer = json.loads(process.stdout.readline())
                self.assertEqual(answer["op"], "speak", answer)
                self.assertEqual(answer["sample_rate"], 24000)
                self.assertEqual(answer["voice"], voice)
            process.stdin.write(json.dumps({"op": "bye"}) + "\n")
            process.stdin.flush()
            self.assertEqual(json.loads(process.stdout.readline())["op"], "bye")
        finally:
            process.kill()
        lines = self.note.read_text(encoding="utf-8").splitlines()
        self.assertEqual(
            [line.split("|")[:2] for line in lines],
            [["en-us", "af_heart"], ["pt-br", "pf_dora"]],
        )


if __name__ == "__main__":
    unittest.main()
