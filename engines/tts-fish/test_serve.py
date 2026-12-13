# SPDX-License-Identifier: AGPL-3.0-only
import importlib.util
import sys
import unittest
from pathlib import Path

ADAPTER = Path(__file__).with_name("serve.py")


def load():
    spec = importlib.util.spec_from_file_location("parlo_fish", ADAPTER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class ToneTest(unittest.TestCase):
    def test_a_tone_opens_the_text_as_a_cue_the_model_reads(self):
        self.assertEqual(load().tone_prefix("excited"), "[excited] ")

    def test_no_tone_leaves_the_text_alone(self):
        module = load()
        self.assertEqual(module.tone_prefix(""), "")
        self.assertEqual(module.tone_prefix(None), "")

    def test_a_tone_carries_letters_and_spaces_only(self):
        module = load()
        with self.assertRaises(module.EngineError) as raised:
            module.tone_prefix("[angry] read this")
        self.assertEqual(raised.exception.code, "bad_tone")

    def test_a_tone_is_short_enough_for_a_cue(self):
        module = load()
        with self.assertRaises(module.EngineError) as raised:
            module.tone_prefix("x" * 41)
        self.assertEqual(raised.exception.code, "bad_tone")


if __name__ == "__main__":
    sys.exit(unittest.main())
