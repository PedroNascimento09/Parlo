# SPDX-License-Identifier: AGPL-3.0-only
import os
import unittest
from unittest import mock

CHUNK = b"\x00\x00" * 1600


class Words:
    def __init__(self):
        self.heard = 0

    def accept(self, samples):
        self.heard += 1
        return " ".join(["one", "two", "three"][: self.heard])

    def finish(self):
        return "one two three"

    def reset(self):
        self.heard = 0


class StreamTest(unittest.TestCase):
    def engine(self, stt):
        from parlo_cascade.engine import CascadeEngine

        with mock.patch.dict(os.environ, {"PARLO_CASCADE_STT": stt}):
            engine = CascadeEngine()
        engine._ready = True
        return engine

    def test_the_streaming_choice_reports_partials_without_any_weights(self):
        from parlo_cascade.streaming import OnlineSession

        engine = self.engine("stream")
        engine._online = Words()

        events = engine.stream(CHUNK)

        self.assertIsInstance(engine._stream, OnlineSession)
        self.assertEqual(engine.stream_mode, "online")
        self.assertEqual([(event.state, event.text) for event in events], [("partial", "one")])

    def test_a_closed_stream_answers_with_the_finished_phrase(self):
        engine = self.engine("stream")
        engine._online = Words()

        engine.stream(CHUNK)
        events = engine.close_stream()

        self.assertEqual([(event.state, event.text) for event in events], [("final", "one two three")])
        self.assertEqual(engine.stream_mode, "online")

    def test_a_windowed_recogniser_keeps_reading_whole_buffers(self):
        from parlo_cascade.streaming import OnlineSession, StreamingSession

        engine = self.engine("parakeet")
        engine._transcribe = lambda samples: "whole buffer"

        engine.stream(CHUNK)

        self.assertIsInstance(engine._stream, StreamingSession)
        self.assertNotIsInstance(engine._stream, OnlineSession)
        self.assertEqual(engine.stream_mode, "reprocess")


if __name__ == "__main__":
    unittest.main()
