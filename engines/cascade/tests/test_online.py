# SPDX-License-Identifier: AGPL-3.0-only
import tempfile
import unittest
from pathlib import Path

from parlo_cascade.online import OnlineTranscriber, StreamingUnavailable
from parlo_cascade.streaming import OnlineSession

SAMPLE_RATE = 16_000
CHUNK = SAMPLE_RATE // 10


class FakeTranscriber:
    """Holds one more word for every chunk it hears, like a streaming model that
    is still deciding what the end of the phrase says."""

    def __init__(self, words=("hello", "there", "friend")):
        self.words = list(words)
        self.heard = 0
        self.fed = 0
        self.resets = 0

    def accept(self, samples):
        self.heard += 1
        self.fed += len(samples)
        return " ".join(self.words[: self.heard])

    def finish(self):
        return " ".join(self.words)

    def reset(self):
        self.resets += 1
        self.heard = 0


def voiced(count=CHUNK):
    return [0.2] * count


def silence(count=CHUNK):
    return [0.0] * count


def states(events):
    return [event.state for event in events]


class PartialTest(unittest.TestCase):
    def test_a_partial_arrives_before_the_phrase_ends(self):
        session = OnlineSession(FakeTranscriber())

        events = session.feed(voiced())

        self.assertEqual(states(events), ["partial"])
        self.assertEqual(events[0].text, "hello")
        self.assertEqual(session.audio_ms, 100)

    def test_the_text_grows_with_each_chunk_and_stable_words_are_confirmed(self):
        session = OnlineSession(FakeTranscriber())

        first = session.feed(voiced())
        second = session.feed(voiced())

        self.assertEqual([event.text for event in first], ["hello"])
        self.assertEqual(
            [(event.state, event.text) for event in second],
            [("partial", "hello there"), ("stable", "hello")],
        )

        third = session.feed(voiced())

        self.assertEqual(
            [(event.state, event.text) for event in third],
            [("partial", "hello there friend"), ("stable", "there")],
        )

    def test_a_partial_never_waites_for_the_end_of_the_phrase(self):
        session = OnlineSession(FakeTranscriber(), segment_seconds=30.0)
        seen = []
        for _ in range(4):
            seen.extend(session.feed(voiced()))

        self.assertNotIn("final", states(seen))
        self.assertGreaterEqual(states(seen).count("partial"), 3)


class FinalTest(unittest.TestCase):
    def test_silence_closes_the_phrase_and_the_recogniser_starts_again(self):
        transcriber = FakeTranscriber()
        session = OnlineSession(transcriber, silence_seconds=0.45)

        session.feed(voiced())
        events = []
        for _ in range(6):
            events.extend(session.feed(silence()))

        self.assertIn("final", states(events))
        final = [event for event in events if event.state == "final"][0]
        self.assertEqual(final.text, "hello there friend")
        self.assertEqual(transcriber.resets, 1)

    def test_closing_by_hand_reports_what_was_heard(self):
        session = OnlineSession(FakeTranscriber())

        session.feed(voiced())
        events = session.close()

        self.assertEqual(states(events), ["final"])
        self.assertEqual(events[0].text, "hello there friend")

    def test_the_segment_limit_closes_a_phrase_that_never_pauses(self):
        session = OnlineSession(FakeTranscriber(), segment_seconds=0.2)

        session.feed(voiced())
        events = session.feed(voiced())

        self.assertIn("final", states(events))

    def test_a_recogniser_without_finish_still_answers_its_last_words(self):
        class NoFinish:
            def accept(self, samples):
                return "one two"

            def reset(self):
                pass

        session = OnlineSession(NoFinish(), segment_seconds=0.1)

        events = session.feed(voiced())

        self.assertEqual([event.text for event in events if event.state == "final"], [])


class AdapterTest(unittest.TestCase):
    def test_a_folder_without_weights_says_which_file_is_missing(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaises(StreamingUnavailable) as raised:
                OnlineTranscriber(Path(directory))

        self.assertIn("streaming recogniser", str(raised.exception))


if __name__ == "__main__":
    unittest.main()
