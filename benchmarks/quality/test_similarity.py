# SPDX-License-Identifier: AGPL-3.0-only

import tempfile
import unittest
from pathlib import Path

import similarity


class CosineTest(unittest.TestCase):
    def test_identical_direction_is_one(self):
        self.assertAlmostEqual(similarity.cosine([1.0, 2.0], [2.0, 4.0]), 1.0)

    def test_orthogonal_is_zero(self):
        self.assertAlmostEqual(similarity.cosine([1.0, 0.0], [0.0, 1.0]), 0.0)

    def test_opposite_is_minus_one(self):
        self.assertAlmostEqual(similarity.cosine([1.0, 0.0], [-1.0, 0.0]), -1.0)

    def test_empty_is_refused(self):
        with self.assertRaises(ValueError):
            similarity.cosine([], [])

    def test_mismatched_lengths_are_refused(self):
        with self.assertRaises(ValueError):
            similarity.cosine([1.0], [1.0, 0.0])

    def test_zero_vector_is_refused(self):
        with self.assertRaises(ValueError):
            similarity.cosine([0.0, 0.0], [1.0, 0.0])


class AudioTest(unittest.TestCase):
    def test_a_clip_shorter_than_a_second_is_refused(self):
        import soundfile

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "short.wav"
            soundfile.write(path, [0.0] * 8000, 16000)
            with self.assertRaises(ValueError) as raised:
                similarity.read_audio(path)
            self.assertIn("at least 1 s", str(raised.exception))

    def test_a_missing_file_is_an_error(self):
        with self.assertRaises(OSError):
            similarity.read_audio(Path(tempfile.gettempdir()) / "parlo-no-such-clip.wav")

    def test_a_long_clip_is_resampled_to_sixteen_kilohertz(self):
        import soundfile

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "long.wav"
            soundfile.write(path, [0.0] * 44100, 44100)
            samples = similarity.read_audio(path)
            self.assertEqual(len(samples), 16000)
            self.assertEqual(str(samples.dtype), "float32")


class ModelTest(unittest.TestCase):
    def test_a_missing_model_is_refused(self):
        with self.assertRaises(ValueError) as raised:
            similarity.load(Path(tempfile.gettempdir()) / "parlo-no-such-model.onnx")
        self.assertIn("is not at", str(raised.exception))


if __name__ == "__main__":
    unittest.main()
