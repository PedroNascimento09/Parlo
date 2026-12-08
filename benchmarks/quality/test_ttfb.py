# SPDX-License-Identifier: AGPL-3.0-only

import base64
import json
import sys
import tempfile
import unittest
from pathlib import Path

import ttfb

FAKE_ENGINE = '''
import base64
import json
import sys
import time

VOICES = {"voice-test": 16000}


def reply(payload):
    sys.stdout.write(json.dumps(payload) + "\\n")
    sys.stdout.flush()


reply({"op": "hello", "protocol": 1, "engine": "fake",
       "voices": [{"id": "voice-test", "language": "en", "installed": True}],
       "capabilities": ["speak"]})
for line in sys.stdin:
    message = json.loads(line)
    if message["op"] == "bye":
        break
    if message["op"] != "speak":
        reply({"op": "error", "id": message.get("id"), "error": "unknown op"})
        continue
    if message.get("voice") not in VOICES:
        reply({"op": "error", "id": message["id"],
               "error": "no voice named " + str(message.get("voice"))})
        continue
    time.sleep(0.01)
    reply({"op": "speak", "id": message["id"], "voice": message["voice"],
           "pcm16": base64.b64encode(b"\\x00\\x00" * 1600).decode(),
           "sample_rate": 16000})
'''

WRONG_PROTOCOL = '''
import json
import sys

sys.stdout.write(json.dumps({"op": "hello", "protocol": 2, "engine": "future"}) + "\\n")
sys.stdout.flush()
for line in sys.stdin:
    break
'''


class TtfbTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        self.models = self.root / "models"
        self.models.mkdir()
        self.engine_dir = self.root / "engine"
        self.engine_dir.mkdir()

    def tearDown(self):
        self.directory.cleanup()

    def start(self, source=FAKE_ENGINE):
        (self.engine_dir / "serve.py").write_text(source, encoding="utf-8")
        spec = ttfb.voice_spec("voice-test", "model.onnx", "en", "")
        return ttfb.start(self.engine_dir, sys.executable, self.models, spec, 30)

    def test_measure_reports_the_audio_the_engine_sent(self):
        engine = self.start()
        try:
            readings = ttfb.measure(engine, "One sentence.", "voice-test", 2, 0)
            name = engine.hello["engine"]
        finally:
            engine.close()
        self.assertEqual(name, "fake")
        self.assertEqual(len(readings), 2)
        self.assertEqual(readings[0]["sample_rate"], 16000)
        self.assertAlmostEqual(readings[0]["audio_ms"], 100.0, places=1)
        self.assertGreaterEqual(readings[0]["first_audio_ms"], 10)

    def test_warmup_runs_are_not_reported(self):
        engine = self.start()
        try:
            readings = ttfb.measure(engine, "One sentence.", "voice-test", 2, 1)
        finally:
            engine.close()
        self.assertEqual(len(readings), 2)

    def test_unknown_voice_is_named_in_the_refusal(self):
        engine = self.start()
        try:
            with self.assertRaises(ttfb.EngineRefused) as caught:
                engine.speak(1, "One sentence.", "voice-other", None)
        finally:
            engine.close()
        self.assertIn("voice-other", str(caught.exception))

    def test_a_future_protocol_is_refused(self):
        with self.assertRaises(ttfb.EngineRefused) as caught:
            self.start(WRONG_PROTOCOL)
        self.assertIn("protocol", str(caught.exception))

    def test_a_split_reading_sends_one_request_per_sentence(self):
        self.assertEqual(ttfb.sentences("One. Two! Three?"), ["One.", "Two!", "Three?"])
        engine = self.start()
        try:
            readings = ttfb.measure(engine, "One. Two.", "voice-test", 1, 0, split=True)
        finally:
            engine.close()
        self.assertEqual(len(readings), 1)
        self.assertEqual(readings[0]["audio_ms"], 100.0)

    def test_percentile_uses_the_nearest_rank(self):
        self.assertEqual(ttfb.percentile([4, 1, 3, 2], 0.5), 2)
        self.assertEqual(ttfb.percentile([4, 1, 3, 2], 0.95), 4)

    def test_summarise_names_every_reading(self):
        summary = ttfb.summarise(
            [
                {"first_audio_ms": 100.0},
                {"first_audio_ms": 200.0},
                {"first_audio_ms": 300.0},
            ]
        )
        self.assertEqual(summary["runs"], 3)
        self.assertEqual(summary["p50_ms"], 200.0)
        self.assertEqual(summary["min_ms"], 100.0)
        self.assertEqual(summary["max_ms"], 300.0)


if __name__ == "__main__":
    unittest.main()
