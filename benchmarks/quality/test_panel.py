# SPDX-License-Identifier: AGPL-3.0-only

import json
import tempfile
import unittest
from pathlib import Path

import panel


class PanelTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)

    def tearDown(self):
        self.directory.cleanup()

    def clip(self, name: str) -> str:
        path = self.root / name
        path.write_bytes(b"RIFF")
        return str(path)

    def sheet(self, count: int) -> Path:
        clips = [
            {"id": f"c{index}", "system": "kokoro", "path": self.clip(f"c{index}.wav")}
            for index in range(count)
        ]
        path = self.root / "sheet.json"
        path.write_text(json.dumps({"clips": clips}), encoding="utf-8")
        return path

    def test_t_critical_falls_back_to_the_normal_value(self):
        self.assertEqual(panel.t_critical(30), 2.042)
        self.assertEqual(panel.t_critical(40), 1.96)

    def test_identical_ratings_have_no_interval(self):
        mean, half = panel.interval([4, 4, 4, 4, 4])
        self.assertEqual(mean, 4.0)
        self.assertEqual(half, 0.0)

    def test_one_rating_has_no_interval(self):
        mean, half = panel.interval([5])
        self.assertEqual(mean, 5.0)
        self.assertEqual(half, float("inf"))

    def test_interval_widens_with_spread(self):
        tight = panel.interval([4, 4, 4, 5, 4])[1]
        wide = panel.interval([1, 5, 1, 5, 1])[1]
        self.assertGreater(wide, tight)

    def test_a_sheet_without_ids_is_refused(self):
        path = self.root / "bad.json"
        path.write_text(json.dumps({"clips": [{"system": "kokoro", "path": "x"}]}))
        with self.assertRaises(ValueError):
            panel.load_sheet(path)

    def test_two_clips_with_the_same_id_are_refused(self):
        clips = [
            {"id": "c1", "system": "kokoro", "path": self.clip("a.wav")},
            {"id": "c1", "system": "piper", "path": self.clip("b.wav")},
        ]
        path = self.root / "sheet.json"
        path.write_text(json.dumps({"clips": clips}))
        with self.assertRaises(ValueError):
            panel.load_sheet(path)

    def test_a_missing_clip_is_refused_before_a_panel_sits_down(self):
        clips = [{"id": "c1", "system": "kokoro", "path": str(self.root / "gone.wav")}]
        path = self.root / "sheet.json"
        path.write_text(json.dumps({"clips": clips}))
        with self.assertRaises(ValueError):
            panel.load_sheet(path)

    def test_rate_collects_and_writes(self):
        clips = panel.load_sheet(self.sheet(2))
        answers = iter(["5", "not a number", "3"])
        target = panel.rate(
            clips,
            "Ana",
            self.root / "panel",
            ask=lambda prompt: next(answers),
            show=lambda line: None,
        )
        payload = json.loads(Path(target).read_text(encoding="utf-8"))
        self.assertEqual(payload["rater"], "Ana")
        self.assertEqual([entry["score"] for entry in payload["ratings"]], [5, 3])

    def test_report_refuses_a_system_below_the_minimum(self):
        clips = panel.load_sheet(self.sheet(3))
        panel.rate(clips, "Ana", self.root / "panel", ask=lambda prompt: "4", show=lambda line: None)
        collected = panel.read_ratings(self.root / "panel")
        lines, short = panel.render(collected)
        self.assertEqual(lines, [])
        self.assertIn("needs 5", short[0])

    def test_report_names_the_mean_and_interval(self):
        clips = panel.load_sheet(self.sheet(5))
        scores = iter(["4", "4", "5", "4", "5"])
        panel.rate(
            clips,
            "Ana",
            self.root / "panel",
            ask=lambda prompt: next(scores),
            show=lambda line: None,
        )
        lines, short = panel.render(panel.read_ratings(self.root / "panel"))
        self.assertEqual(short, [])
        self.assertIn("kokoro", lines[0])
        self.assertIn("over 5 ratings", lines[0])

    def test_blind_mode_hides_system_and_clip_and_shuffles(self):
        clips = panel.load_sheet(self.sheet(4))
        shown = []
        panel.rate(
            clips,
            "Ana",
            self.root / "blind",
            ask=lambda prompt: "4",
            show=shown.append,
            blind=True,
            seed=7,
        )
        joined = " ".join(shown)
        self.assertNotIn("kokoro", joined)
        self.assertNotIn("c0", joined)
        payload = json.loads((self.root / "blind" / "ana.json").read_text(encoding="utf-8"))
        self.assertTrue(payload["blind"])
        order = [rating["clip"] for rating in payload["ratings"]]
        self.assertNotEqual(order, ["c0", "c1", "c2", "c3"])
        self.assertEqual(sorted(order), ["c0", "c1", "c2", "c3"])

    def test_blind_seed_repeats_the_order(self):
        clips = panel.load_sheet(self.sheet(4))
        def order(name, seed):
            panel.rate(
                clips,
                name,
                self.root / "seeded",
                ask=lambda prompt: "4",
                show=lambda line: None,
                blind=True,
                seed=seed,
            )
            payload = json.loads((self.root / "seeded" / f"{name}.json").read_text(encoding="utf-8"))
            return [rating["clip"] for rating in payload["ratings"]]
        self.assertEqual(order("ana", 7), order("bia", 7))

    def test_parse_accepts_a_blind_session_with_a_seed(self):
        args = panel.parse(["rate", "--sheet", "s.json", "--rater", "Ana", "--blind", "--seed", "7"])
        self.assertTrue(args.blind)
        self.assertEqual(args.seed, 7)

if __name__ == "__main__":
    unittest.main()
