# SPDX-License-Identifier: AGPL-3.0-only
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from parlo_cascade import mt, transformers_mt


class SwitchTests(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        os.environ["PARLO_MODELS_DIR"] = self.folder.name
        os.environ["PARLO_MT_PACKS_DIR"] = self.folder.name
        os.environ.pop("PARLO_CASCADE_MT_DIR", None)
        self.previous = os.environ.get("PARLO_CASCADE_MT")
        self.previous_threads = os.environ.get("PARLO_CASCADE_THREADS")
        os.environ.pop("PARLO_CASCADE_THREADS", None)

    def tearDown(self):
        self.folder.cleanup()
        for key, value in (
            ("PARLO_MODELS_DIR", None),
            ("PARLO_MT_PACKS_DIR", None),
            ("PARLO_CASCADE_MT", self.previous),
            ("PARLO_CASCADE_THREADS", self.previous_threads),
        ):
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value

    def install(self, name):
        folder = Path(self.folder.name) / name
        folder.mkdir()
        (folder / "config.json").write_text("{}", encoding="utf-8")
        return folder

    def test_a_multilingual_model_is_used_only_when_it_is_switched_on(self):
        os.environ["PARLO_CASCADE_MT"] = "m2m100"
        self.assertIsNone(mt.from_environment("pt", "en"))
        folder = self.install("m2m100-418m")
        asked = {}

        def fake(name, found, source, target, threads=0):
            asked["pair"] = (name, str(found), source, target, threads)
            return "translator"

        original = transformers_mt.TransformersTranslator
        transformers_mt.TransformersTranslator = fake
        try:
            self.assertEqual(mt.from_environment("pt", "en"), "translator")
        finally:
            transformers_mt.TransformersTranslator = original
        self.assertEqual(asked["pair"], ("m2m100", str(folder), "pt", "en", 0))
        os.environ.pop("PARLO_CASCADE_MT")
        self.assertIsNone(mt.from_environment("pt", "en"))

    def test_each_switch_names_its_own_folder(self):
        for switch, folder in (
            ("nllb", "nllb-200"),
            ("m2m100", "m2m100-418m"),
            ("opus-mul-en", "opus-mul-en"),
        ):
            self.install(folder)
            os.environ["PARLO_CASCADE_MT"] = switch
            self.assertEqual(transformers_mt.folder_for(switch), Path(self.folder.name) / folder)

    def test_a_language_the_model_does_not_list_falls_through(self):
        self.install("m2m100-418m")
        os.environ["PARLO_CASCADE_MT"] = "m2m100"
        self.assertIsNone(mt.from_environment("pt", "cy"))
        self.assertIsNone(mt.from_environment("cy", "pt"))

    def test_the_english_only_model_refuses_another_target(self):
        self.install("opus-mul-en")
        os.environ["PARLO_CASCADE_MT"] = "opus-mul-en"
        self.assertIsNone(mt.from_environment("pt", "fr"))
        self.assertTrue(transformers_mt.speaks("opus-mul-en", "pt", "en"))
        self.assertFalse(transformers_mt.speaks("opus-mul-en", "en", "pt"))

    def test_the_folder_needs_its_config(self):
        os.environ["PARLO_CASCADE_MT"] = "nllb"
        folder = Path(self.folder.name) / "nllb-200"
        folder.mkdir()
        self.assertIsNone(transformers_mt.folder_for("nllb"))
        (folder / "config.json").write_text("{}", encoding="utf-8")
        self.assertEqual(transformers_mt.folder_for("nllb"), folder)

    def test_an_unknown_switch_is_ignored(self):
        self.install("m2m100-418m")
        os.environ["PARLO_CASCADE_MT"] = "something-else"
        self.assertIsNone(mt.from_environment("pt", "en"))


if __name__ == "__main__":
    unittest.main()
