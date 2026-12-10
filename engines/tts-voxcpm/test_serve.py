# SPDX-License-Identifier: AGPL-3.0-only
"""The VoxCPM2 adapter, proved against a stand-in for the model.

No weights are installed here, so the model is a stub that records what it was
asked for. What the test proves is the contract the engine owes the protocol:
the description reaches the model in the form VoxCPM2 reads it, a speak without
one is refused by name, and a pace the model has no control over is refused
rather than ignored.
"""

import importlib.util
import sys
import types
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ADAPTER = Path(__file__).with_name("serve.py")


def load():
    spec = importlib.util.spec_from_file_location("parlo_voxcpm", ADAPTER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Model:
    def __init__(self):
        self.calls = []
        self.tts_model = types.SimpleNamespace(sample_rate=48_000)

    def generate(self, **options):
        self.calls.append(options)
        return [0.0, 0.5, -0.5, 0.0]


class SpeakTest(unittest.TestCase):
    def engine(self, module, model):
        package = types.ModuleType("voxcpm")
        package.VoxCPM = types.SimpleNamespace(
            from_pretrained=lambda folder, **options: model
        )
        patcher = mock.patch.dict(sys.modules, {"voxcpm": package})
        patcher.start()
        self.addCleanup(patcher.stop)
        folder = tempfile.mkdtemp()
        env = mock.patch.dict(os.environ, {"PARLO_TTS_MODELS_DIR": folder})
        env.start()
        self.addCleanup(env.stop)
        return module.Engine()

    def test_the_description_is_read_before_the_text(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        pcm16, rate = engine.speak("Bom dia.", "warm elderly storyteller")
        self.assertEqual(rate, 48_000)
        self.assertGreater(len(pcm16), 0)
        self.assertEqual(model.calls[0]["text"], "(warm elderly storyteller)Bom dia.")

    def test_the_engine_offers_design_and_a_clone_from_a_reference(self):
        module = load()
        self.assertEqual(
            module.Engine().capabilities(), ["speak", "design", "clone"]
        )

    def test_a_reference_is_read_before_the_text(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        pcm16, rate = engine.speak("Bom dia.", "", "reference.wav")
        self.assertEqual(rate, 48_000)
        self.assertGreater(len(pcm16), 0)
        self.assertEqual(model.calls[0]["text"], "Bom dia.")
        self.assertEqual(model.calls[0]["reference_wav_path"], "reference.wav")

    def test_a_speak_without_a_description_is_refused(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.design_of({"text": "Bom dia."}, False)
        self.assertEqual(caught.exception.code, "bad_design")

    def test_a_pace_is_refused_because_the_model_has_none(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.speed_of({"speed": 1.4})
        self.assertEqual(caught.exception.code, "unsupported_speed")


if __name__ == "__main__":
    unittest.main()
