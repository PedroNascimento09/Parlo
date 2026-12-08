# SPDX-License-Identifier: AGPL-3.0-only
"""The CosyVoice adapter, proved against a stand-in for the model.

CosyVoice-300M-Instruct builds a voice from an instruction in words. The stub
records the instruction and the pace it was handed, so the test shows the engine
passes both through untouched, offers `design` and no voice, and refuses a speak
that carries no instruction.
"""

import importlib.util
import sys
import types
import unittest
from pathlib import Path
from unittest import mock

ADAPTER = Path(__file__).with_name("serve.py")


def load():
    spec = importlib.util.spec_from_file_location("parlo_cosyvoice", ADAPTER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Model:
    def __init__(self):
        self.calls = []
        self.sample_rate = 22_050

    def inference_instruct(self, text, instruct, stream=False, speed=1.0):
        self.calls.append(
            {"text": text, "instruct": instruct, "stream": stream, "speed": speed}
        )
        return [{"tts_speech": [0.1, -0.1, 0.0]}, {"tts_speech": [0.05]}]


class SpeakTest(unittest.TestCase):
    def engine(self, module, model):
        package = types.ModuleType("cosyvoice")
        cli = types.ModuleType("cosyvoice.cli")
        models = types.ModuleType("cosyvoice.cli.cosyvoice")
        models.CosyVoice = lambda folder: model
        package.cli = cli
        cli.cosyvoice = models
        patcher = mock.patch.dict(
            sys.modules,
            {"cosyvoice": package, "cosyvoice.cli": cli, "cosyvoice.cli.cosyvoice": models},
        )
        patcher.start()
        self.addCleanup(patcher.stop)
        return module.Engine()

    def test_the_instruction_and_the_pace_reach_the_model(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        pcm16, rate = engine.speak("Bom dia.", "a calm narrator, slightly faster", 1.2)
        self.assertEqual(rate, 22_050)
        self.assertGreater(len(pcm16), 0)
        self.assertEqual(model.calls[0]["instruct"], "a calm narrator, slightly faster")
        self.assertAlmostEqual(model.calls[0]["speed"], 1.2)
        self.assertEqual(model.calls[0]["text"], "Bom dia.")
        self.assertFalse(model.calls[0]["stream"])

    def test_the_engine_offers_design_and_no_voice_of_its_own(self):
        module = load()
        self.assertEqual(module.Engine().capabilities(), ["speak", "design"])

    def test_a_speak_without_an_instruction_is_refused(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.design_of({"text": "Bom dia."})
        self.assertEqual(caught.exception.code, "bad_design")

    def test_a_pace_outside_the_range_is_refused(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.number_of({"speed": 3.0}, "speed")
        self.assertEqual(caught.exception.code, "bad_speed")


if __name__ == "__main__":
    unittest.main()
