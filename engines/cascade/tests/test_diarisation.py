# SPDX-License-Identifier: AGPL-3.0-only
import base64
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
sys.path.insert(0, str(Path(__file__).resolve().parent.parent.parent / "hibiki"))

from parlo_cascade.diarisation import FILES, Diariser, MissingDiariser, installed, model_dir
from parlo_cascade.engine import EngineUnavailable
from parlo_hibiki.protocol import diarize


class FakeDiariser:
    def __init__(self, turns=None, failure=None):
        self.turns = turns or []
        self.failure = failure

    def diarize(self, pcm16, speakers=None):
        if self.failure is not None:
            raise self.failure
        return self.turns


def request(speakers=None):
    payload = {"op": "diarize", "seq": 4, "pcm16": base64.b64encode(b"\x00\x00" * 16_000).decode()}
    if speakers is not None:
        payload["speakers"] = speakers
    return payload


class DiariserFilesTest(unittest.TestCase):
    def test_the_folder_is_named_before_anything_loads(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertFalse(installed(folder))
            self.assertEqual(model_dir(folder), Path(folder) / "pyannote")
            with self.assertRaises(MissingDiariser) as raised:
                Diariser(folder)
            self.assertIn("Model library", str(raised.exception))

    def test_installed_files_are_seen(self):
        with tempfile.TemporaryDirectory() as folder:
            for name in FILES:
                target = Path(folder) / "pyannote" / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(b"weights")
            self.assertTrue(installed(folder))


class DiarizeOpTest(unittest.TestCase):
    def test_turns_come_back_numbered(self):
        engine = FakeDiariser(
            [
                {"start": 0, "end": 1200, "speaker": 1},
                {"start": 1200, "end": 2400, "speaker": 2},
            ]
        )
        answer = diarize(request(), engine)
        self.assertEqual(answer["op"], "diarised")
        self.assertEqual(answer["seq"], 4)
        self.assertEqual(len(answer["turns"]), 2)
        self.assertEqual(answer["turns"][1]["speaker"], 2)

    def test_a_missing_model_is_reported_as_a_sentence(self):
        engine = FakeDiariser(failure=EngineUnavailable("speaker turns are not installed"))
        answer = diarize(request(), engine)
        self.assertEqual(answer["op"], "error")
        self.assertIn("not installed", answer["error"])

    def test_a_speaker_count_outside_the_range_is_refused(self):
        for value in (0, 21, "2", True):
            answer = diarize(request(speakers=value), FakeDiariser())
            self.assertEqual(answer["op"], "error")
            self.assertIn("between 1 and 20", answer["error"])

    def test_an_engine_without_diarisation_is_refused(self):
        answer = diarize(request(), object())
        self.assertEqual(answer["op"], "error")
        self.assertIn("speaker turns", answer["error"])


if __name__ == "__main__":
    unittest.main()
