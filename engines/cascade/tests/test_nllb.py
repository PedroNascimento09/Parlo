# SPDX-License-Identifier: AGPL-3.0-only
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from parlo_cascade import mt, nllb


class SwitchTests(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        os.environ["PARLO_MODELS_DIR"] = self.folder.name
        os.environ["PARLO_MT_PACKS_DIR"] = self.folder.name
        os.environ.pop("PARLO_CASCADE_MT_DIR", None)
        self.previous_packs = os.environ.get("PARLO_MT_PACKS_DIR")
        self.previous = os.environ.get("PARLO_CASCADE_MT")
        self.previous_threads = os.environ.get("PARLO_CASCADE_THREADS")
        os.environ.pop("PARLO_CASCADE_THREADS", None)

    def tearDown(self):
        self.folder.cleanup()
        for key, value in (
            ("PARLO_MODELS_DIR", None),
            ("PARLO_MT_PACKS_DIR", self.previous_packs),
            ("PARLO_CASCADE_MT", self.previous),
            ("PARLO_CASCADE_THREADS", self.previous_threads),
        ):
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value

    def install(self):
        folder = Path(self.folder.name) / "nllb-200"
        folder.mkdir()
        (folder / "config.json").write_text("{}", encoding="utf-8")
        (folder / "sentencepiece.bpe.model").write_text("", encoding="utf-8")
        return folder

    def test_nllb_is_used_only_when_it_is_switched_on_and_installed(self):
        os.environ["PARLO_CASCADE_MT"] = "nllb"
        self.assertIsNone(mt.from_environment("pt", "en"))
        folder = self.install()
        asked = {}

        def fake(found, source, target, threads=0):
            asked["pair"] = (str(found), source, target, threads)
            return "translator"

        original = nllb.NllbTranslator
        nllb.NllbTranslator = fake
        try:
            self.assertEqual(mt.from_environment("pt", "en"), "translator")
        finally:
            nllb.NllbTranslator = original
        self.assertEqual(asked["pair"], (str(folder), "pt", "en", 0))

        os.environ.pop("PARLO_CASCADE_MT")
        self.assertIsNone(mt.from_environment("pt", "en"))

    def test_a_language_nllb_does_not_list_falls_through(self):
        self.install()
        os.environ["PARLO_CASCADE_MT"] = "nllb"
        self.assertIsNone(mt.from_environment("pt", "cy"))

    def test_the_folder_needs_both_files(self):
        os.environ["PARLO_CASCADE_MT"] = "nllb"
        folder = Path(self.folder.name) / "nllb-200"
        folder.mkdir()
        (folder / "config.json").write_text("{}", encoding="utf-8")
        self.assertIsNone(nllb.folder_from_environment())
        (folder / "sentencepiece.bpe.model").write_text("", encoding="utf-8")
        self.assertEqual(nllb.folder_from_environment(), folder)


if __name__ == "__main__":
    unittest.main()
