# SPDX-License-Identifier: AGPL-3.0-only
import sys
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent.parent / "scripts"
sys.path.insert(0, str(SCRIPTS))

import dub
import timing
from dub_model import line_from_document


def report_line(**fields):
    base = {
        "start": 0.0,
        "end": 2.0,
        "source": "Get the invoice out today.",
        "translated": "Manda a fatura hoje.",
        "id": "line-1",
        "voice": None,
        "slot_end": 2.0,
        "file": "line-1.wav",
        "issues": [],
        "failed": False,
        "failure": None,
        "skipped": False,
        "cached": False,
        "tempo": 1.0,
        "dropped": 0,
        "capped": False,
    }
    base.update(fields)
    return base


class QualityFlagTest(unittest.TestCase):
    def test_a_clean_line_carries_no_flag(self):
        line = dub.inspect(line_from_document(report_line(end=1.9, slot_end=2.0)), 30.0)
        self.assertEqual(line.issues, ())

    def test_a_line_the_fitter_shortened_is_cut_short(self):
        line = dub.inspect(line_from_document(report_line(dropped=3)), 30.0)
        self.assertIn("cut-short", line.issues)

    def test_a_line_pinned_at_the_speed_limit_is_flagged(self):
        line = dub.inspect(line_from_document(report_line(capped=True)), 30.0)
        self.assertIn("speed-capped", line.issues)

    def test_a_line_past_its_cue_is_overlong(self):
        line = dub.inspect(line_from_document(report_line(end=2.6, slot_end=2.0)), 30.0)
        self.assertIn("overlong", line.issues)

    def test_a_line_past_the_end_of_the_audio_is_clipped(self):
        line = dub.inspect(line_from_document(report_line(end=2.2, slot_end=2.4)), 2.0)
        self.assertIn("clipped", line.issues)

    def test_the_flags_survive_a_report_round_trip(self):
        original = dub.inspect(
            line_from_document(report_line(dropped=1, capped=True)), 30.0
        )
        again = line_from_document(dub.line_document(original))
        self.assertEqual(again.dropped, 1)
        self.assertTrue(again.capped)
        self.assertEqual(dub.inspect(again, 30.0).issues, original.issues)


class SpeedLimitTest(unittest.TestCase):
    def test_the_planner_pins_a_line_that_cannot_fit(self):
        placed = timing.plan(
            "smart-fit", 0.0, 2.0, 4.0, 6.0, fastest=1.25, slowest=0.9, video=False
        )
        self.assertAlmostEqual(placed.tempo, 1.25)
        self.assertTrue(dub.pinned(placed.tempo, 1.25))

    def test_a_line_that_fits_is_not_pinned(self):
        placed = timing.plan(
            "smart-fit", 0.0, 2.0, 4.0, 2.2, fastest=1.25, slowest=0.9, video=False
        )
        self.assertFalse(dub.pinned(placed.tempo, 1.25))


if __name__ == "__main__":
    unittest.main()
