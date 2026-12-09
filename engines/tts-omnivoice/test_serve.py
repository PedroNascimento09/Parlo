# SPDX-License-Identifier: AGPL-3.0-only
import importlib.util
import sys
import types
import unittest
from pathlib import Path
from unittest import mock

import numpy

ADAPTER = Path(__file__).with_name("serve.py")


def load():
    spec = importlib.util.spec_from_file_location("parlo_omnivoice", ADAPTER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Model:
    def __init__(self):
        self.calls = []

    def generate(self, **options):
        self.calls.append(options)
        return [numpy.array([0.0, 0.5, -0.5, 0.0])]


class SpeakTest(unittest.TestCase):
    def engine(self, module, model):
        engine = module.Engine()
        engine.model = model
        return engine

    def test_design_and_clone_are_both_offered(self):
        module = load()
        self.assertEqual(module.Engine().capabilities(), ["speak", "clone", "design"])

    def test_the_tags_reach_the_model_in_the_order_it_reads(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        pcm16, rate = engine.speak("Bom dia.", "", "british accent, female")
        self.assertEqual(rate, 24_000)
        self.assertGreater(len(pcm16), 0)
        self.assertEqual(model.calls[0]["instruct"], "female, british accent")
        self.assertNotIn("ref_audio", model.calls[0])

    def test_a_clone_still_hands_the_reference(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav")}
        engine.speak("Bom dia.", "ana")
        self.assertEqual(model.calls[0]["ref_audio"], "ana.wav")
        self.assertNotIn("instruct", model.calls[0])

    def test_a_tag_the_model_does_not_know_is_refused_by_name(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.design_of("male, sleepy")
        self.assertEqual(caught.exception.code, "unknown_design_tag")
        self.assertIn("sleepy", str(caught.exception))

    def test_one_voice_has_one_gender(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.design_of("male, female")
        self.assertEqual(caught.exception.code, "design_conflict")

    def test_a_dialect_is_a_tag_the_model_knows(self):
        module = load()
        self.assertEqual(module.design_of("female, 四川话"), "female, 四川话")

    def test_an_accent_and_a_dialect_cannot_share_a_voice(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.design_of("male, british accent, 河南话")
        self.assertEqual(caught.exception.code, "design_conflict")

    def test_an_empty_description_is_refused(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.design_of(" , ")
        self.assertEqual(caught.exception.code, "bad_design")


if __name__ == "__main__":
    unittest.main()
