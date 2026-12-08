import tempfile
import unittest
import wave
from pathlib import Path

import evaluate
import prepare
import train_lora


def write_clip(folder, language, name, seconds):
    target = folder / language
    target.mkdir(parents=True, exist_ok=True)
    wav = target / f"{name}.wav"
    with wave.open(str(wav), "wb") as audio:
        audio.setnchannels(1)
        audio.setsampwidth(2)
        audio.setframerate(24000)
        audio.writeframes(b"\x00\x00" * int(24000 * seconds))
    wav.with_suffix(".txt").write_text("one sentence", encoding="utf-8")
    return wav


def build_clips(root, seconds):
    for language in ["en", "pt"]:
        for index in range(seconds):
            write_clip(root, language, f"clip{index}", 2)


class PrepareTest(unittest.TestCase):
    def test_a_clip_without_a_licence_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            write_clip(root, "en", "one", 12)
            with self.assertRaises(ValueError):
                prepare.build(root, "", "Corpus, v1", [])
            with self.assertRaises(ValueError):
                prepare.build(root, "CC-BY-4.0", "", [])

    def test_a_mono_clip_becomes_a_manifest_entry(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            write_clip(root, "en", "one", 12)
            entries = prepare.build(root, "CC-BY-4.0", "Corpus, v1, url", [])
            self.assertEqual(len(entries), 1)
            self.assertEqual(entries[0]["language"], "en")
            self.assertEqual(entries[0]["rate"], 24000)
            rows = prepare.summary(entries)
            self.assertEqual(rows[0]["reference_candidates"], ["en/one"])

    def test_a_clip_over_the_limit_is_refused_with_its_length(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            write_clip(root, "en", "long", 40)
            with self.assertRaises(ValueError) as raised:
                prepare.build(root, "CC-BY-4.0", "Corpus, v1", [])
            self.assertIn("40.0 s", str(raised.exception))
            self.assertIn("sentence boundary", str(raised.exception))

    def test_a_stereo_clip_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            wav = write_clip(root, "en", "one", 2)
            with wave.open(str(wav), "wb") as audio:
                audio.setnchannels(2)
                audio.setsampwidth(2)
                audio.setframerate(24000)
                audio.writeframes(b"\x00\x00" * 48000)
            with self.assertRaises(ValueError):
                prepare.build(root, "CC-BY-4.0", "Corpus, v1", [])


class TrainTest(unittest.TestCase):
    def entries(self, counts):
        rows = []
        for language, count in counts.items():
            for index in range(count):
                rows.append({"id": f"{language}/{index}", "language": language})
        return rows

    def test_a_thin_language_stops_the_run(self):
        with self.assertRaises(ValueError):
            train_lora.balance(self.entries({"en": 10, "pt": 2}), 8)

    def test_the_subset_is_capped_by_the_smallest_language(self):
        spec, _, picked = train_lora.spec_for(
            self.entries({"en": 10, "pt": 4}), 4, Path("out")
        )
        self.assertEqual(spec["clips_per_language"], 4)
        self.assertEqual(spec["clips"], 8)
        self.assertEqual(spec["languages"], ["en", "pt"])


class EvaluateTest(unittest.TestCase):
    def test_a_score_outside_the_scale_is_refused(self):
        rows = [{"rater": "a", "clip": "c", "language": "pt", "system": "base", "score": "9"}]
        with self.assertRaises(ValueError):
            evaluate.ratings_by_language(rows)

    def test_a_language_without_a_rating_says_not_measured(self):
        rows = [{"rater": "a", "clip": "c", "language": "pt", "system": "base", "score": "3"}]
        ratings = evaluate.ratings_by_language(rows)
        lines = evaluate.report(ratings, {}, ["pt"])
        self.assertTrue(any("base: 1 ratings, median 3.0" in line for line in lines))
        self.assertTrue(any("tune: not measured" in line for line in lines))


if __name__ == "__main__":
    unittest.main()
