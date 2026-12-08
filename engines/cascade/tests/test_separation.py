# SPDX-License-Identifier: AGPL-3.0-only
import shutil
import sys
import tempfile
import unittest
import wave
from pathlib import Path
from unittest import mock

import numpy as np

SCRIPTS = Path(__file__).resolve().parent.parent / "scripts"
sys.path.insert(0, str(SCRIPTS))

import separation

FIXTURES = Path(__file__).resolve().parent / "fixtures" / "separation"
TIMING = Path(__file__).resolve().parent / "fixtures" / "timing"
FFMPEG = shutil.which("ffmpeg")
FFPROBE = shutil.which("ffprobe")
TOOLS = FFMPEG and FFPROBE


def correlation(first, second):
    length = min(len(first), len(second))
    left = first[:length] - np.mean(first[:length])
    right = second[:length] - np.mean(second[:length])
    return float(np.dot(left, right) / (np.linalg.norm(left) * np.linalg.norm(right)))


def read_mono(path):
    with wave.open(str(path), "rb") as handle:
        raw = handle.readframes(handle.getnframes())
    return np.frombuffer(raw, dtype="<i2").astype(np.float32) / 32768.0


def write_wave(path, samples, channels):
    with wave.open(str(path), "wb") as handle:
        handle.setnchannels(channels)
        handle.setsampwidth(2)
        handle.setframerate(separation.SAMPLE_RATE)
        handle.writeframes((np.clip(samples, -1, 1) * 32767).astype("<i2").tobytes())


class CenterTest(unittest.TestCase):
    def test_center_side_removes_center_speech_and_keeps_sides(self):
        time = np.arange(separation.SAMPLE_RATE) / separation.SAMPLE_RATE
        voice = 0.35 * np.sin(2 * np.pi * 500 * time)
        left = voice + 0.4 * np.sin(2 * np.pi * 220 * time)
        right = voice + 0.4 * np.sin(2 * np.pi * 330 * time)
        stereo = np.stack([left, right], axis=1)
        side = separation.center_side(stereo)
        left_side = side + voice
        self.assertLess(np.max(np.abs(side - (stereo[:, 0] - stereo[:, 1]) * 0.5)), 1e-6)
        self.assertGreater(np.max(np.abs(left_side)), 0.2)


class TimeoutTest(unittest.TestCase):
    def test_the_bound_grows_with_the_source_and_stops_at_the_ceiling(self):
        self.assertEqual(separation.timeout_for(0), separation.TIMEOUT_FLOOR)
        self.assertEqual(separation.timeout_for(10), separation.TIMEOUT_FLOOR)
        self.assertEqual(separation.timeout_for(300), 300 * separation.TIMEOUT_PER_SECOND)
        self.assertEqual(separation.timeout_for(900), separation.TIMEOUT_CEILING)
        self.assertEqual(separation.timeout_for(7200), separation.TIMEOUT_CEILING)
        self.assertEqual(separation.timeout_for(float("nan")), separation.TIMEOUT_FLOOR)


@unittest.skipUnless(TOOLS, "ffmpeg and ffprobe are required to separate a file")
class FallbackTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.work = Path(self.directory.name)
        self.target = self.work / "music.wav"

    def tearDown(self):
        self.directory.cleanup()

    def separate_without_separator(self, source):
        with mock.patch.object(separation, "separator_available", lambda: False):
            return separation.separate(
                FFMPEG, FFPROBE, source, self.target, self.work, 6.0
            )

    def test_a_missing_separator_still_returns_the_centre_cut(self):
        fixture = FIXTURES / "centered-speech.wav"
        background, mode, note = self.separate_without_separator(fixture)
        self.assertEqual(mode, "center", note)
        self.assertEqual(background, self.target)
        self.assertIn("not installed", note)
        self.assertIn("centre was cut", note)
        samples = read_mono(self.target)
        self.assertGreater(float(np.sqrt(np.mean(samples * samples))), 0.05)
        stereo = separation.read_stereo(fixture)
        music = (stereo[:, 0] - stereo[:, 1]) * 0.5
        self.assertGreater(correlation(samples, music), 0.9)

    def test_a_centred_only_source_says_the_cut_would_remove_the_music(self):
        voice = read_mono(TIMING / "source.wav")
        source = self.work / "centred.wav"
        write_wave(source, np.stack([voice, voice], axis=1), 2)
        background, mode, note = self.separate_without_separator(source)
        self.assertIsNone(background)
        self.assertEqual(mode, "ducking")
        self.assertIn("same signal", note)
        self.assertFalse(self.target.exists())

    def test_a_mono_source_says_why_it_is_ducked(self):
        source = self.work / "mono.wav"
        write_wave(source, read_mono(TIMING / "source.wav"), 1)
        background, mode, note = self.separate_without_separator(source)
        self.assertIsNone(background)
        self.assertEqual(mode, "ducking")
        self.assertIn("mono", note)
        self.assertIn("not installed", note)
        self.assertFalse(self.target.exists())

    def test_a_failed_separator_says_why_and_falls_back(self):
        fixture = FIXTURES / "centered-speech.wav"
        with mock.patch.object(separation, "separator_available", lambda: True):
            with mock.patch.object(
                separation,
                "separate_stems",
                lambda *arguments: (None, "the separator failed: boom"),
            ):
                background, mode, note = separation.separate(
                    FFMPEG, FFPROBE, fixture, self.target, self.work, 6.0
                )
        self.assertEqual(mode, "center", note)
        self.assertEqual(background, self.target)
        self.assertIn("boom", note)
        self.assertIn("centre was cut", note)


@unittest.skipUnless(
    TOOLS and separation.separator_available(),
    "ffmpeg, ffprobe and the demucs separator are required",
)
class StemsTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.work = Path(self.directory.name)
        self.target = self.work / "music.wav"

    def tearDown(self):
        self.directory.cleanup()

    def test_the_fixture_is_separated_into_music_without_the_voice(self):
        fixture = FIXTURES / "centered-speech.wav"
        background, mode, note = separation.separate(
            FFMPEG, FFPROBE, fixture, self.target, self.work, 6.0
        )
        self.assertEqual(mode, "stems", note)
        self.assertEqual(background, self.target)
        self.assertIn(separation.MODEL, note)
        samples = read_mono(self.target)
        self.assertGreater(float(np.sqrt(np.mean(samples * samples))), 0.02)
        voice = read_mono(TIMING / "source.wav")
        self.assertLess(abs(correlation(samples, voice)), 0.1)

    def test_a_mono_source_is_separated_too(self):
        voice = read_mono(TIMING / "source.wav")
        time = np.arange(len(voice)) / separation.SAMPLE_RATE
        music = 0.25 * np.sin(2 * np.pi * 220 * time)
        source = self.work / "mono.wav"
        write_wave(source, voice + music, 1)
        background, mode, note = separation.separate(
            FFMPEG, FFPROBE, source, self.target, self.work, 6.0
        )
        self.assertEqual(mode, "stems", note)
        self.assertEqual(background, self.target)
        self.assertTrue(self.target.is_file())


class CleanerTest(unittest.TestCase):
    def test_without_the_cleaner_the_voice_is_read_as_recorded(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            with mock.patch.object(separation, "cleaner_available", return_value=False):
                target, note = separation.isolate(
                    FFMPEG or "ffmpeg", root / "a.wav", root / "out.wav", root, 1.0
                )
        self.assertIsNone(target)
        self.assertIn("not installed", note)
        self.assertIn("read as recorded", note)

    def test_the_cleaner_is_not_found_without_its_binary(self):
        with mock.patch.object(separation.shutil, "which", return_value=None):
            with mock.patch.object(separation.sys, "executable", "/nonexistent/python"):
                self.assertIsNone(separation.cleaner_binary())


if __name__ == "__main__":
    unittest.main()

class SplitTest(unittest.TestCase):
    def test_both_halves_are_written_from_one_run_of_the_separator(self):
        if not TOOLS:
            self.skipTest("ffmpeg is not installed")
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            source = root / "song.wav"
            write_wave(source, np.zeros(separation.SAMPLE_RATE, dtype=np.float32), 2)
            work = root / "work"
            work.mkdir()
            vocals = root / "out-vocals.wav"
            background = root / "out-background.wav"
            calls = []

            real_run = separation.subprocess.run

            def fake_run(command, **kwargs):
                if "demucs" not in command:
                    return real_run(command, **kwargs)
                calls.append(command)
                folder = work / "separated" / separation.MODEL / "song"
                folder.mkdir(parents=True, exist_ok=True)
                write_wave(
                    folder / "vocals.wav",
                    np.full(separation.SEPARATOR_RATE, 0.25, dtype=np.float32),
                    1,
                )
                write_wave(
                    folder / "no_vocals.wav",
                    np.full(separation.SEPARATOR_RATE, 0.1, dtype=np.float32),
                    1,
                )
                return mock.Mock(returncode=0, stderr="")

            with mock.patch.object(separation.subprocess, "run", fake_run):
                ok, note = separation.split_stems(
                    FFMPEG, source, vocals, background, work, 1.0
                )
            self.assertTrue(ok, note)
            self.assertEqual(len(calls), 1, "the separator runs once for both stems")
            self.assertTrue(vocals.is_file())
            self.assertTrue(background.is_file())
            self.assertIn("split", note)

    def test_a_missing_separator_is_named_before_anything_is_decoded(self):
        with tempfile.TemporaryDirectory() as scratch:
            source = Path(scratch) / "song.wav"
            write_wave(source, np.zeros(8, dtype=np.float32), 2)
            with mock.patch.object(separation, "separator_available", return_value=False):
                with mock.patch.object(
                    sys,
                    "argv",
                    [
                        "separation.py",
                        str(source),
                        "--vocals",
                        str(Path(scratch) / "a.wav"),
                        "--background",
                        str(Path(scratch) / "b.wav"),
                    ],
                ):
                    with self.assertRaises(SystemExit) as raised:
                        separation.main()
        self.assertIn("not installed", str(raised.exception))

