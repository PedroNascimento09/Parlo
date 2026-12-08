# SPDX-License-Identifier: AGPL-3.0-only
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

import dub_speakers


def vector(*values):
    return np.asarray(values, dtype=np.float32)


class SpeakerPlanTest(unittest.TestCase):
    def test_two_voices_never_swap(self):
        labels = dub_speakers.cluster(
            [vector(1, 0), vector(0, 1), vector(0.98, 0.1), vector(0.05, 0.99)]
        )
        self.assertEqual(labels, [0, 1, 0, 1])
        self.assertEqual(dub_speakers.names(labels), ["S1", "S2", "S1", "S2"])
        self.assertEqual(
            dub_speakers.voices(labels, ["first", "second"]),
            ["first", "second", "first", "second"],
        )

    def test_a_missing_measurement_keeps_the_speaker_before_it(self):
        self.assertEqual(
            dub_speakers.cluster([vector(1, 0), None, vector(0, 1), None]),
            [0, 0, 1, 1],
        )

    def test_a_leading_gap_takes_the_first_speaker_heard(self):
        self.assertEqual(dub_speakers.fill([None, None, 1, 0]), [1, 1, 1, 0])

    def test_speakers_are_numbered_by_when_they_first_speak(self):
        self.assertEqual(
            dub_speakers.names([2, 2, 0, 2, 0]), ["S1", "S1", "S2", "S1", "S2"]
        )

    def test_more_speakers_than_voices_reuses_the_list_in_order(self):
        self.assertEqual(
            dub_speakers.voices([0, 1, 2, 3], ["one", "two"]),
            ["one", "two", "one", "two"],
        )

    def test_no_voice_list_leaves_every_line_unvoiced(self):
        self.assertEqual(dub_speakers.voices([0, 1], []), [None, None])

    def test_a_piece_the_model_refuses_is_not_measured(self):
        class Refuses:
            def __call__(self, samples):
                raise ValueError("too short")

        samples = np.zeros(16_000 * 2, dtype=np.float32)
        piece = type("Piece", (), {"start": 0, "end": 16_000 * 2})()
        self.assertEqual(
            dub_speakers.embed_pieces(Refuses(), samples, [(piece, None)]), [None]
        )


if __name__ == "__main__":
    unittest.main()
