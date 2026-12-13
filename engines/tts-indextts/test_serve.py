# SPDX-License-Identifier: AGPL-3.0-only
import importlib.util
import sys
import unittest
from pathlib import Path

ADAPTER = Path(__file__).with_name("serve.py")


def load():
    spec = importlib.util.spec_from_file_location("parlo_indextts", ADAPTER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class ToneTest(unittest.TestCase):
    def test_a_tone_becomes_the_eight_number_vector_the_model_reads(self):
        module = load()
        vector = module.vector_of("calm")
        self.assertEqual(len(vector), 8)
        self.assertEqual(vector[module.ORDER.index("calm")], 1.0)
        self.assertEqual(sum(vector), 1.0)

    def test_a_mixed_tone_spreads_over_more_than_one_emotion(self):
        module = load()
        vector = module.vector_of("dramatic")
        self.assertEqual(len(vector), 8)
        self.assertGreater(vector[module.ORDER.index("angry")], 0.0)
        self.assertGreater(vector[module.ORDER.index("happy")], 0.0)
        self.assertAlmostEqual(sum(vector), 1.0, places=6)

    def test_no_tone_asks_the_model_for_its_own_delivery(self):
        self.assertEqual(load().vector_of(""), [])

    def test_an_unknown_tone_is_named_in_the_refusal(self):
        module = load()
        with self.assertRaises(module.EngineError) as raised:
            module.vector_of("grumpy")
        self.assertEqual(raised.exception.code, "unknown_tone")
        self.assertIn("calm", str(raised.exception))

    def test_every_tone_the_reader_sends_has_a_vector(self):
        module = load()
        for tone in [
            "excited",
            "sad",
            "angry",
            "calm",
            "warm",
            "bright",
            "serious",
            "playful",
            "surprised",
            "tender",
            "confident",
            "dramatic",
            "tired",
            "friendly",
        ]:
            self.assertEqual(len(module.vector_of(tone)), 8, tone)

    def test_the_weights_are_read_from_disk_once_and_not_wrapped_twice(self):
        module = load()
        try:
            import torch
        except ImportError:
            self.skipTest("torch is not installed")
        original = torch.load
        try:
            module.weights_from_disk()
            first = torch.load
            module.weights_from_disk()
            self.assertIs(torch.load, first)
            self.assertTrue(getattr(torch.load, "parlo_mapped", False))
        finally:
            torch.load = original

    def test_the_fastest_card_that_answers_wins(self):
        module = load()

        class Backend:
            def __init__(self, answers):
                self.answers = answers

            def is_available(self):
                return self.answers

        class Torch:
            def __init__(self, cuda, mps, xpu):
                self.cuda = Backend(cuda)
                self.backends = type("B", (), {"mps": Backend(mps)})()
                self.xpu = Backend(xpu)

        self.assertEqual(module.device_of(Torch(True, True, True)), "cuda:0")
        self.assertEqual(module.device_of(Torch(False, True, True)), "mps")
        self.assertEqual(module.device_of(Torch(False, False, True)), "xpu")
        self.assertEqual(module.device_of(Torch(False, False, False)), "cpu")

    def test_the_language_is_one_the_model_reads(self):
        module = load()
        engine = module.Engine()
        self.assertEqual(engine.language("en-US"), "en")
        self.assertEqual(engine.language(None), "en")
        with self.assertRaises(module.EngineError) as raised:
            engine.language("pt")
        self.assertEqual(raised.exception.code, "bad_language")


if __name__ == "__main__":
    sys.exit(unittest.main())
