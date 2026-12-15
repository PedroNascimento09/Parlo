# SPDX-License-Identifier: AGPL-3.0-only
import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("zonos3_serve", Path(__file__).with_name("serve.py"))
serve = importlib.util.module_from_spec(spec)
spec.loader.exec_module(serve)


class LanguageTest(unittest.TestCase):
    def test_english_is_the_default_and_pt_is_pt_br(self):
        self.assertEqual(serve.language_of({}), "en_us")
        self.assertEqual(serve.language_of({"language": "en"}), "en_us")
        self.assertEqual(serve.language_of({"language": "en-GB"}), "en_gb")
        self.assertEqual(serve.language_of({"language": "pt"}), "pt_br")
        self.assertEqual(serve.language_of({"language": "zh"}), "cmn")

    def test_an_unknown_language_is_refused_by_name(self):
        with self.assertRaises(serve.EngineError) as caught:
            serve.language_of({"language": "xx"})
        self.assertEqual(caught.exception.code, "unknown_language")


PARLO_TONES = (
    "angry",
    "bright",
    "calm",
    "confident",
    "dramatic",
    "excited",
    "friendly",
    "playful",
    "sad",
    "serious",
    "surprised",
    "tender",
    "tired",
    "warm",
)


class ControlsTest(unittest.TestCase):
    def test_every_parlo_tone_maps_to_a_control(self):
        for tone in serve.TONES:
            controls = serve.controls_of({"tone": tone})
            self.assertTrue(controls, tone)

    def test_every_tone_the_tag_parser_emits_is_acted_here(self):
        for tone in PARLO_TONES:
            self.assertTrue(serve.controls_of({"tone": tone}), tone)

    def test_an_unknown_tone_is_refused_not_approximated(self):
        with self.assertRaises(serve.EngineError) as caught:
            serve.controls_of({"tone": "ecstatic"})
        self.assertEqual(caught.exception.code, "unknown_tone")

    def test_a_pace_moves_delivery_tempo(self):
        controls = serve.controls_of({"speed": 1.25})
        self.assertIn("delivery.tempo", controls)

    def test_a_plain_read_carries_a_light_expressive_touch(self):
        controls = serve.controls_of({})
        self.assertEqual(controls.get("emotions.content"), 1.0)
        self.assertEqual(controls.get("mood.valence"), 0.5)
        self.assertNotIn("emotions.content", serve.controls_of({"tone": "sad"}))
        self.assertNotIn("emotions.content", serve.controls_of({"emotion": 1.0}))

    def test_an_out_of_range_pace_and_expression_are_refused(self):
        for request in ({"speed": 3.0}, {"speed": 0.1}, {"emotion": 4.0}, {"emotion": -1.0}):
            with self.assertRaises(serve.EngineError):
                serve.controls_of(request)


if __name__ == "__main__":
    unittest.main()
