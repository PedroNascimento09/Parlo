# SPDX-License-Identifier: AGPL-3.0-only
import importlib.util
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ADAPTER = Path(__file__).resolve().parents[2] / "tts-piper" / "serve.py"


def load_adapter():
    spec = importlib.util.spec_from_file_location("parlo_piper_adapter", ADAPTER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Chunk:
    def __init__(self, audio: bytes, rate: int):
        self.audio_int16_bytes = audio
        self.sample_rate = rate


class Voice:
    def __init__(self, chunks, rate: int = 22050):
        self.chunks = chunks
        self.config = type("Config", (), {"sample_rate": rate})()
        self.syn_configs = []

    def synthesize(self, text: str, syn_config=None):
        self.syn_configs.append(syn_config)
        yield from self.chunks


def engine_for(voice, name="voice.onnx", voice_id="voice"):
    directory = Path(tempfile.mkdtemp())
    (directory / name).write_bytes(b"")
    declared = [{"id": voice_id, "file": name, "languages": ["pt"]}]
    environment = {
        "PARLO_TTS_MODELS_DIR": str(directory),
        "PARLO_TTS_MODELS": json.dumps(declared),
    }
    module = load_adapter()
    with mock.patch.dict(os.environ, environment):
        return module.Engine()


def fake_piper(voice):
    module = type(sys)("piper")
    module.PiperVoice = type("PiperVoice", (), {"load": staticmethod(lambda path: voice)})
    return module


class SpeakTest(unittest.TestCase):
    def test_text_without_phonemes_answers_with_silence(self):
        voice = Voice([])
        with mock.patch.dict(sys.modules, {"piper": fake_piper(voice)}):
            audio, rate = engine_for(voice).speak(1, "...", "voice", None)
        self.assertEqual(audio, b"")
        self.assertEqual(rate, 22050)

    def test_chunks_are_joined_in_order(self):
        voice = Voice([Chunk(b"\x01\x00", 22050), Chunk(b"\x02\x00", 24000)])
        with mock.patch.dict(sys.modules, {"piper": fake_piper(voice)}):
            audio, rate = engine_for(voice).speak(1, "Bom dia.", "voice", None)
        self.assertEqual(audio, b"\x01\x00\x02\x00")
        self.assertEqual(rate, 24000)
        self.assertEqual(voice.syn_configs, [None])

    def test_a_pace_becomes_the_inverse_length_scale_piper_reads(self):
        class SynthesisConfig:
            def __init__(self, **values):
                self.values = values

        voice = Voice([Chunk(b"\x01\x00", 22050)])
        piper = fake_piper(voice)
        piper.SynthesisConfig = SynthesisConfig
        with mock.patch.dict(sys.modules, {"piper": piper}):
            audio, _ = engine_for(voice).speak(1, "Bom dia.", "voice", 0.8)
        self.assertEqual(audio, b"\x01\x00")
        # A pace is a speed factor: 0.8 is slower, so Piper's length scale grows.
        self.assertAlmostEqual(voice.syn_configs[0].values["length_scale"], 1.25)

    def test_a_request_without_a_pace_leaves_the_voice_alone(self):
        class SynthesisConfig:
            def __init__(self, **values):
                self.values = values

        voice = Voice([Chunk(b"\x01\x00", 22050)])
        piper = fake_piper(voice)
        piper.SynthesisConfig = SynthesisConfig
        with mock.patch.dict(sys.modules, {"piper": piper}):
            engine_for(voice).speak(1, "Bom dia.", "voice", None)
        self.assertEqual(voice.syn_configs, [None])

    def test_an_unknown_voice_is_refused_by_name(self):
        engine = engine_for(Voice([]))
        with self.assertRaisesRegex(Exception, "no voice named other"):
            engine.load("other")

    def test_a_cancelled_request_stops_between_chunks(self):
        voice = Voice([Chunk(b"\x01\x00", 22050), Chunk(b"\x02\x00", 22050)])
        engine = engine_for(voice)
        engine.cancelled.add(1)
        with mock.patch.dict(sys.modules, {"piper": fake_piper(voice)}):
            with self.assertRaisesRegex(Exception, "cancelled"):
                engine.speak(1, "Bom dia.", "voice", None)


if __name__ == "__main__":
    unittest.main()
