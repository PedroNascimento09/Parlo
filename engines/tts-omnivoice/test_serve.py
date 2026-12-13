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


class Prompt:
    def __init__(self, reference):
        self.reference = reference
        self.saved = []

    def save(self, path):
        self.saved.append(path)


class Model:
    def __init__(self):
        self.calls = []
        self.prompts = []

    def create_voice_clone_prompt(self, reference, ref_text=None):
        self.prompts.append(reference)
        return Prompt(reference)

    def generate(self, **options):
        self.calls.append(options)
        return [numpy.array([0.0, 0.5, -0.5, 0.0])]


class Untranscribed(Model):
    def create_voice_clone_prompt(self, reference, ref_text=None):
        self.prompts.append(ref_text)
        if ref_text is None:
            raise OSError("the paging file is too small for this operation to complete")
        return Prompt(reference)


class SpeakTest(unittest.TestCase):
    def engine(self, module, model):
        engine = module.Engine()
        engine.model = model
        return engine

    def test_a_reference_that_cannot_be_transcribed_gets_a_prompt_without_text(self):
        module = load()
        model = Untranscribed()
        engine = self.engine(module, model)
        prompt = engine.prompt_of(model, "somewhere.wav")
        self.assertEqual(model.prompts, [None, ""])
        self.assertEqual(prompt.reference, "somewhere.wav")
        engine.prompt_of(model, "elsewhere.wav")
        self.assertEqual(model.prompts, [None, "", ""], "a failure is not tried again")

    def test_design_and_clone_are_both_offered(self):
        module = load()
        self.assertEqual(
            module.Engine().capabilities(), ["speak", "clone", "design", "load"]
        )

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
        engine.voices = {"ana": ("pt", "ana.wav", None)}
        engine.speak("Bom dia.", "ana")
        self.assertIsInstance(model.calls[0]["voice_clone_prompt"], Prompt)
        self.assertNotIn("ref_audio", model.calls[0])
        self.assertNotIn("instruct", model.calls[0])

    def test_a_clone_prompt_is_made_once_and_reused(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", None)}
        engine.speak("Bom dia.", "ana")
        engine.speak("Boa noite.", "ana")
        self.assertEqual(model.prompts, ["ana.wav"])
        self.assertEqual(len(model.calls[0]["voice_clone_prompt"].saved), 1)

    def test_warming_one_voice_builds_only_its_prompt(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", None), "rui": ("pt", "rui.wav", None)}
        engine.warm("rui")
        self.assertEqual(model.prompts, ["rui.wav"])

    def test_warming_without_a_voice_builds_every_prompt(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", None), "rui": ("pt", "rui.wav", None)}
        engine.warm()
        self.assertEqual(sorted(model.prompts), ["ana.wav", "rui.wav"])

    def test_a_read_is_told_the_language_and_the_pace(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.speak("Bom dia.", "", "british accent, female", "PT", 1.2)
        self.assertEqual(model.calls[0]["language"], "pt")
        self.assertEqual(model.calls[0]["speed"], 1.2)

    def test_a_clone_without_a_language_is_told_the_language_of_the_voice(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", None)}
        engine.speak("Bom dia.", "ana")
        self.assertEqual(model.calls[0]["language"], "pt")

    def test_a_declared_voice_reads_at_the_guidance_it_was_declared_with(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", None)}
        engine.tuning = {
            "ana": {"guidance": 1.5, "class_temperature": 0.2, "audio_chunk": 20.0}
        }
        engine.speak("Bom dia.", "ana")
        self.assertEqual(model.calls[0]["guidance_scale"], 1.5)
        self.assertEqual(model.calls[0]["class_temperature"], 0.2)
        self.assertEqual(model.calls[0]["audio_chunk_duration"], 20.0)
        self.assertEqual(model.calls[0]["audio_chunk_threshold"], 20.0)

    def test_a_request_can_ask_for_its_own_guidance(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", None)}
        engine.tuning = {"ana": {"guidance": 2.0}}
        engine.speak("Bom dia.", "ana", reading={"guidance": 1.0})
        self.assertEqual(model.calls[0]["guidance_scale"], 1.0)

    def test_a_zero_chunk_keeps_a_long_read_in_one_piece(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", None)}
        engine.tuning = {"ana": {"audio_chunk": 0.0}}
        engine.speak("Bom dia.", "ana")
        self.assertNotIn("audio_chunk_duration", model.calls[0])

    def test_guidance_out_of_the_range_is_refused(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.number_of({"guidance": 5.0}, "guidance", 0.0, 3.0)
        self.assertEqual(caught.exception.code, "bad_guidance")

    def test_a_language_the_model_does_not_declare_is_refused(self):
        module = load()
        with self.assertRaises(module.EngineError) as caught:
            module.language_of({"language": "xx"})
        self.assertEqual(caught.exception.code, "unknown_language")

    def test_arabic_is_read_as_standard_arabic(self):
        module = load()
        self.assertEqual(module.language_of({"language": "AR"}), "arb")

    def test_thirty_two_steps_is_the_default(self):
        module = load()
        with mock.patch.dict(module.os.environ, {}, clear=True):
            self.assertEqual(module.steps_of(), 32)

    def test_a_request_can_ask_for_its_own_steps(self):
        module = load()
        self.assertEqual(module.steps_of_request({"steps": 16}), 16)
        self.assertEqual(module.steps_of_request({"steps": 8}), 8)
        self.assertIsNone(module.steps_of_request({}))

    def test_a_voice_is_read_at_the_steps_it_was_declared_with(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", 16)}
        with mock.patch.dict(module.os.environ, {}, clear=True):
            engine.speak("Bom dia.", "ana")
        self.assertEqual(model.calls[0]["num_step"], 16)

    def test_a_request_overrides_the_steps_of_the_voice(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", 16)}
        engine.speak("Bom dia.", "ana", steps=32)
        self.assertEqual(model.calls[0]["num_step"], 32)

    def test_a_voice_without_steps_falls_back_to_the_machine(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", None)}
        with mock.patch.dict(module.os.environ, {"PARLO_OMNIVOICE_STEPS": "24"}, clear=True):
            engine.speak("Bom dia.", "ana")
        self.assertEqual(model.calls[0]["num_step"], 24)

    def test_steps_out_of_the_range_are_refused(self):
        module = load()
        for value in (3, 65, 16.5, True, "16"):
            with self.assertRaises(module.EngineError) as caught:
                module.steps_of_request({"steps": value})
            self.assertEqual(caught.exception.code, "bad_steps")

    def test_a_cpu_reads_in_full_precision_and_a_carded_one_in_half(self):
        module = load()
        with mock.patch.dict(module.os.environ, {}, clear=True):
            where, dtype = module.device()
        self.assertEqual((where, str(dtype).split(".")[-1]), ("cpu", "float32"))
        with mock.patch.dict(module.os.environ, {"PARLO_TTS_DEVICE": "cuda:0"}, clear=True):
            where, dtype = module.device()
        self.assertEqual(where, "cuda:0")
        self.assertEqual(str(dtype).split(".")[-1], "float16")
        with mock.patch.dict(
            module.os.environ, {"PARLO_TTS_DEVICE": "cpu", "PARLO_TTS_DTYPE": "bfloat16"}, clear=True
        ):
            where, dtype = module.device()
        self.assertEqual((where, str(dtype).split(".")[-1]), ("cpu", "bfloat16"))

    def test_the_sentence_reaches_the_model_as_it_was_written(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.voices = {"ana": ("pt", "ana.wav", None)}
        engine.speak("Bo día.", "ana")
        self.assertEqual(model.calls[0]["text"], "Bo día.")
        engine.speak("Esta é unha proba longa que non é un saúdo.", "ana")
        self.assertEqual(
            model.calls[1]["text"], "Esta é unha proba longa que non é un saúdo."
        )

    def test_a_take_without_speech_is_taken_again(self):
        module = load()
        voice = numpy.zeros(2400 * 10, dtype=numpy.float32)

        class Silent(Model):
            def generate(self, **options):
                self.calls.append(options)
                return [voice]

        text = (
            "Bo día. Esta é unha proba longa que comproba canto se repite unha toma curta. "
            "A frase segue ata pasar o límite que fai repetir a toma."
        )
        self.assertGreaterEqual(len(text), module.TAKE_MIN_CHARS)
        engine = self.engine(module, Silent())
        engine.speak(text, "", "british accent, female")
        self.assertEqual(len(engine.model.calls), 3)

    def test_a_short_take_is_not_taken_again(self):
        module = load()
        voice = numpy.zeros(2400 * 10, dtype=numpy.float32)

        class Silent(Model):
            def generate(self, **options):
                self.calls.append(options)
                return [voice]

        engine = self.engine(module, Silent())
        engine.speak("Bo día.", "", "british accent, female")
        self.assertEqual(len(engine.model.calls), 1)

    def test_a_take_with_speech_is_kept_at_once(self):
        module = load()
        voice = numpy.full(2400 * 10, 0.01, dtype=numpy.float32)
        voice[2 * 2400 : 7 * 2400] = 0.2

        class Speaking(Model):
            def generate(self, **options):
                self.calls.append(options)
                return [voice]

        engine = self.engine(module, Speaking())
        engine.speak("Bo día.", "", "british accent, female")
        self.assertEqual(len(engine.model.calls), 1)

    def test_a_biased_take_is_centred(self):
        module = load()

        class Biased(Model):
            def generate(self, **options):
                self.calls.append(options)
                return [numpy.array([0.5, 1.0, 0.0, 0.5])]

        engine = self.engine(module, Biased())
        pcm16, _ = engine.speak("Bom dia.", "", "british accent, female")
        samples = numpy.frombuffer(pcm16, dtype="<i2")
        self.assertLess(abs(samples.mean()), 10)

    def test_no_language_is_language_agnostic(self):
        module = load()
        model = Model()
        engine = self.engine(module, model)
        engine.speak("Bom dia.", "", "british accent, female")
        self.assertIsNone(model.calls[0]["language"])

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
