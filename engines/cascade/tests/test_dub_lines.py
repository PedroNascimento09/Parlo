# SPDX-License-Identifier: AGPL-3.0-only
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

import numpy as np

SCRIPTS = Path(__file__).resolve().parent.parent / "scripts"
sys.path.insert(0, str(SCRIPTS))

import dub

HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)


class LineCacheKeyTest(unittest.TestCase):
    def test_an_old_single_voice_line_keeps_its_exact_key(self):
        self.assertEqual(dub.line_file("line-1"), "line-1.wav")
        self.assertEqual(dub.line_file("line-1", None, 1.0), "line-1.wav")

    def test_the_words_of_a_line_change_the_key(self):
        self.assertNotEqual(
            dub.line_file("line-1", None, 1.0, "Bom dia."),
            dub.line_file("line-1", None, 1.0, "Boa noite."),
        )
        self.assertEqual(
            dub.line_file("line-1", None, 1.0, "Bom dia."),
            dub.line_file("line-1", None, 1.0, "  Bom dia.  "),
        )

    def test_voice_and_pace_change_the_key(self):
        base = dub.line_file("line-1")
        self.assertNotEqual(base, dub.line_file("line-1", "pt_BR-cadu-medium", 1.0))
        self.assertNotEqual(
            dub.line_file("line-1", "pt_BR-cadu-medium", 1.0),
            dub.line_file("line-1", "pt_BR-cadu-medium", 1.1),
        )

    def test_a_report_keeps_the_voice_and_the_cache_flag_after_a_restart(self):
        line = dub.line_from_document(
            {
                "id": "l1",
                "source": "Bom dia.",
                "translated": "Bom dia.",
                "voice": "pt_BR-cadu-medium",
                "cached": True,
            }
        )
        self.assertEqual(line.voice, "pt_BR-cadu-medium")
        self.assertTrue(line.cached)

    def test_an_old_report_without_a_voice_still_reads(self):
        line = dub.line_from_document({"id": "l1", "source": "Bom dia."})
        self.assertIsNone(line.voice)
        self.assertFalse(line.cached)

    def test_the_duck_floor_says_how_quiet_the_music_goes(self):
        line = dub.Line(start=1.0, end=2.0, source="a", translated="a")
        length = int(3 * dub.SAMPLE_RATE)
        quiet = dub.ducking(length, [line], floor=0.2)
        present = dub.ducking(length, [line], floor=0.8)
        self.assertLess(float(quiet.min()), 0.3)
        self.assertGreater(float(present.min()), 0.7)
        # A line that is longer than the track still leaves a usable envelope.
        self.assertEqual(len(quiet), length)

    def test_a_rerender_keeps_the_reading_it_replaces(self):
        with tempfile.TemporaryDirectory() as scratch:
            directory = Path(scratch)
            dub.write_wav(directory / "l1.wav", np.zeros(8, dtype=np.float32))
            self.assertEqual(dub.keep_take(directory, "l1.wav"), "l1-take-1.wav")
            self.assertFalse((directory / "l1.wav").exists())
            dub.write_wav(directory / "l1.wav", np.zeros(16, dtype=np.float32))
            self.assertEqual(dub.keep_take(directory, "l1.wav"), "l1-take-2.wav")
            self.assertTrue((directory / "l1-take-1.wav").is_file())
            self.assertTrue((directory / "l1-take-2.wav").is_file())
            self.assertIsNone(dub.keep_take(directory, "absent.wav"))

    def test_the_mix_reads_the_file_the_line_names(self):
        with tempfile.TemporaryDirectory() as scratch:
            directory = Path(scratch)
            dub.write_wav(directory / "l1.wav", np.ones(100, dtype=np.float32) * 0.5)
            dub.write_wav(directory / "l1-take-1.wav", np.ones(900, dtype=np.float32) * 0.5)
            line = dub.Line(
                start=0.0,
                end=100 / dub.SAMPLE_RATE,
                source="a",
                translated="a",
                file="l1.wav",
            )
            mix = dub.rebuild([line], 1000, directory)
            voiced = int(np.count_nonzero(np.abs(mix) > 0.1))
            self.assertLess(
                voiced,
                200,
                "the mix reads the active take, not a spare one beside it",
            )

    def test_the_floor_from_the_command_line_is_the_floor_the_mix_applies(self):
        args = dub.parser().parse_args(["source.mp4", "--duck-floor", "0.2"])
        self.assertEqual(args.duck_floor, 0.2)
        self.assertEqual(
            dub.parser().parse_args(["source.mp4"]).duck_floor, dub.DUCKING_FLOOR
        )
        line = dub.Line(start=1.0, end=2.0, source="a", translated="a")
        length = int(3 * dub.SAMPLE_RATE)
        from_cli = dub.ducking(length, [line], floor=args.duck_floor)
        requested = dub.ducking(length, [line], floor=0.2)
        default = dub.ducking(length, [line], floor=dub.DUCKING_FLOOR)
        self.assertTrue(np.array_equal(from_cli, requested))
        self.assertFalse(np.array_equal(from_cli, default))
        track = np.zeros(length, dtype=np.float32)
        samples = np.ones(length, dtype=np.float32) * 0.5
        mixed = dub.mix_background(track, samples, [line], args.duck_floor)
        self.assertTrue(
            np.array_equal(mixed, dub.mix_background(track, samples, [line], 0.2)),
            "the command line floor and an explicit 0.2 make the same audio",
        )
        self.assertFalse(
            np.array_equal(mixed, dub.mix_background(track, samples, [line], dub.DUCKING_FLOOR))
        )

    def test_two_processes_make_the_same_envelope_for_the_same_floor(self):
        script = (
            "import hashlib, sys\n"
            "sys.path.insert(0, sys.argv[1])\n"
            "import dub\n"
            "mode = sys.argv[2]\n"
            "if mode == 'cli':\n"
            "    floor = dub.parser().parse_args(['source.mp4', '--duck-floor', '0.2']).duck_floor\n"
            "else:\n"
            "    floor = float(mode)\n"
            "line = dub.Line(start=1.0, end=2.0, source='a', translated='a')\n"
            "envelope = dub.ducking(int(3 * dub.SAMPLE_RATE), [line], floor=floor)\n"
            "print(hashlib.sha256(envelope.tobytes()).hexdigest())\n"
        )

        def digest(mode):
            result = subprocess.run(
                [sys.executable, "-c", script, str(SCRIPTS), mode],
                capture_output=True,
                text=True,
                cwd=str(SCRIPTS.parent),
                creationflags=HIDDEN,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            return result.stdout.strip()

        self.assertEqual(
            digest("cli"),
            digest("0.2"),
            "a real command line of 0.2 makes the same envelope as 0.2",
        )
        self.assertNotEqual(digest("cli"), digest(str(dub.DUCKING_FLOOR)))

    def test_the_script_itself_offers_the_floor(self):
        result = subprocess.run(
            [sys.executable, str(SCRIPTS / "dub.py"), "--help"],
            capture_output=True,
            text=True,
            cwd=str(SCRIPTS.parent),
            env={**os.environ, "PYTHONPATH": str(SCRIPTS.parent)},
            creationflags=HIDDEN,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("--duck-floor", result.stdout)

    def test_selecting_the_voice_already_loaded_does_not_reload_it(self):
        voice = "pt_BR-cadu-medium"
        model = dub.MODEL_DIR / f"{voice}.onnx"
        if not model.is_file():
            self.skipTest("the story voice models are not installed")
        releases = []
        engine = SimpleNamespace(
            voice_path=Path("another-voice.onnx"),
            _release_voice=lambda: releases.append(True),
        )
        dub.select_voice(engine, voice, None)
        self.assertEqual(engine.voice_path, model)
        self.assertEqual(len(releases), 1)
        dub.select_voice(engine, voice, None)
        self.assertEqual(len(releases), 1)


if __name__ == "__main__":
    unittest.main()
