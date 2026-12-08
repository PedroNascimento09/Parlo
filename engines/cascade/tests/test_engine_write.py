# SPDX-License-Identifier: AGPL-3.0-only
import contextlib
import io
import os
import tempfile
import unittest
from unittest import mock

from parlo_cascade.engine import CascadeEngine


class Broken:
    def __call__(self, text):
        raise RuntimeError("the translation model is missing")


class Working:
    def __call__(self, text):
        return "Good morning, how are you?"


class WriteKeepsTheWordsTest(unittest.TestCase):
    def setUp(self):
        self.errors = io.StringIO()
        self.quiet = contextlib.redirect_stderr(self.errors)
        self.quiet.__enter__()
        self.addCleanup(self.quiet.__exit__, None, None, None)

    def engine(self, translator, target="en"):
        engine = CascadeEngine.__new__(CascadeEngine)
        engine.source = "pt"
        engine.target = target
        engine.transcribe = lambda pcm16: "Bom dia, tudo bem?"
        engine._load_writer = lambda language: translator
        engine._touch = lambda name: None
        engine.clean_mode = "light"
        return engine

    def test_a_broken_translation_stage_keeps_the_words(self):
        text, translation = self.engine(Broken()).write(b"pcm")
        self.assertEqual(text, "Bom dia, tudo bem?")
        self.assertEqual(translation, "")

    def test_a_working_translation_stage_answers_in_the_other_language(self):
        text, translation = self.engine(Working()).write(b"pcm")
        self.assertEqual(text, "Bom dia, tudo bem?")
        self.assertEqual(translation, "Good morning, how are you?")

    def test_writing_the_same_language_needs_no_translator(self):
        def refuse(language):
            raise AssertionError("a translator was loaded for the same language")

        text, translation = self.engine(refuse, target="pt").write(b"pcm")
        self.assertEqual(text, "Bom dia, tudo bem?")
        self.assertEqual(translation, text)

    def test_silence_stays_empty(self):
        engine = self.engine(Working())
        engine.transcribe = lambda pcm16: ""
        self.assertEqual(engine.write(b"pcm"), ("", ""))


class WriteSaysWhatItDidTest(unittest.TestCase):
    def engine(self):
        engine = CascadeEngine.__new__(CascadeEngine)
        engine.source = "pt"
        engine.target = "en"
        engine.transcribe = lambda pcm16: "Bom dia, tudo bem?"
        engine._writers = {}
        engine._touch = lambda name: None
        engine.clean_mode = "light"
        return engine

    def test_a_missing_model_keeps_the_words_and_says_why(self):
        printed = io.StringIO()
        with tempfile.TemporaryDirectory() as empty:
            with mock.patch.dict(os.environ, {"PARLO_MT_PACKS_DIR": empty}):
                with contextlib.redirect_stderr(printed):
                    text, translation = self.engine().write(b"pcm")
        self.assertEqual(text, "Bom dia, tudo bem?")
        self.assertEqual(translation, "")
        self.assertIn(
            "translation: off, because no translation model for pt->en",
            printed.getvalue(),
        )

    def test_a_loaded_model_says_which_languages_it_writes(self):
        printed = io.StringIO()
        engine = self.engine()
        with mock.patch("parlo_cascade.mt.from_environment", return_value=lambda text: "Good morning"):
            with contextlib.redirect_stderr(printed):
                text, translation = engine.write(b"pcm")
        self.assertEqual(text, "Bom dia, tudo bem?")
        self.assertEqual(translation, "Good morning")
        self.assertIn("translation: on, pt to en", printed.getvalue())


if __name__ == "__main__":
    unittest.main()
