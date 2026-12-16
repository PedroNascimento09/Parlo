import base64
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)
sys.path.insert(0, str(HERE))

from spoken import expand

STUB = """
import os


class Samples:
    def detach(self):
        return self

    def cpu(self):
        return self

    def numpy(self):
        import numpy

        return numpy.array([0.0] * 12, dtype="float32")

    def squeeze(self):
        return self


class State:
    def __init__(self, language, speaker):
        self.language = language
        self.speaker = speaker


class TTSModel:
    sample_rate = 24000

    @classmethod
    def load_model(cls, language="english"):
        note = os.environ.get("STUB_NOTE")
        if note:
            with open(note, "a", encoding="utf-8") as handle:
                handle.write("load|%s\\n" % language)
        model = cls()
        model.language = language
        return model

    def get_state_for_audio_prompt(self, speaker):
        return State(self.language, speaker)

    def generate_audio(self, state, text):
        note = os.environ.get("STUB_NOTE")
        if note:
            with open(note, "a", encoding="utf-8") as handle:
                handle.write("speak|%s|%s|%s\\n" % (state.language, state.speaker, text))
        return Samples()
"""


def load_serve():
    spec = importlib.util.spec_from_file_location("parlo_pocket_serve", HERE / "serve.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Pocket(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp(prefix="parlo-pocket-"))
        (self.folder / "pocket_tts.py").write_text(STUB, encoding="utf-8")
        self.note = self.folder / "note"
        self.saved = {key: os.environ.get(key) for key in ("STUB_NOTE", "PYTHONPATH")}
        os.environ["STUB_NOTE"] = str(self.note)
        os.environ["PYTHONPATH"] = str(self.folder)
        sys.path.insert(0, str(self.folder))
        self.serve = load_serve()

    def tearDown(self):
        sys.path.remove(str(self.folder))
        for key, value in self.saved.items():
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value
        shutil.rmtree(self.folder, ignore_errors=True)

    def test_the_engine_lists_the_voice_of_each_language(self):
        engine = self.serve.Engine()
        listed = {voice["id"]: voice for voice in engine.listed()}
        self.assertEqual(
            sorted(listed),
            [
                "voice-pocket-alba",
                "voice-pocket-anna",
                "voice-pocket-azelma",
                "voice-pocket-bill-boerst",
                "voice-pocket-caro-davy",
                "voice-pocket-charles",
                "voice-pocket-cosette",
                "voice-pocket-daan",
                "voice-pocket-eponine",
                "voice-pocket-estelle",
                "voice-pocket-eve",
                "voice-pocket-fantine",
                "voice-pocket-george",
                "voice-pocket-giovanni",
                "voice-pocket-javert",
                "voice-pocket-jean",
                "voice-pocket-juergen",
                "voice-pocket-lola",
                "voice-pocket-marius",
                "voice-pocket-mary",
                "voice-pocket-michael",
                "voice-pocket-paul",
                "voice-pocket-peter-yearsley",
                "voice-pocket-rafael",
                "voice-pocket-stuart-bell",
                "voice-pocket-vera",
            ],
        )
        self.assertEqual(listed["voice-pocket-rafael"]["speaker"], "rafael")
        self.assertEqual(listed["voice-pocket-rafael"]["language"], "pt")
        self.assertEqual(listed["voice-pocket-juergen"]["language"], "de")

    def test_each_language_loads_its_own_model_once(self):
        engine = self.serve.Engine()
        engine.speak("Ola", "voice-pocket-rafael")
        engine.speak("Hello", "voice-pocket-alba")
        engine.speak("Ola outra vez", "voice-pocket-rafael")
        lines = self.note.read_text(encoding="utf-8").splitlines()
        self.assertEqual(
            [line for line in lines if line.startswith("load|")],
            ["load|portuguese", "load|english"],
        )
        self.assertEqual(
            [line for line in lines if line.startswith("speak|")],
            [
                "speak|portuguese|rafael|Ola",
                "speak|english|alba|Hello",
                "speak|portuguese|rafael|Ola outra vez",
            ],
        )

    def test_digits_hours_and_percent_are_spoken_as_words(self):
        self.assertEqual(
            expand("Custa 12 euros e 50 cêntimos.", "pt"),
            "Custa doze euros e cinquenta cêntimos.",
        )
        self.assertEqual(expand("São 1 250 pessoas.", "pt"), "São mil e duzentos e cinquenta pessoas.")
        self.assertEqual(expand("Às 8:30.", "pt"), "Às oito e meia.")
        self.assertEqual(expand("Às 14:05.", "pt"), "Às catorze e cinco.")
        self.assertEqual(expand("2,4% do total", "pt"), "dois vírgula quatro por cento do total")
        assert expand("He has 12 and 8:30.", "en") == "He has twelve and eight thirty."

    def test_millions_currencies_and_ordinals_are_spoken_as_words(self):
        self.assertEqual(expand("1 500 000 pessoas", "pt"), "um milhão e quinhentos mil pessoas")
        self.assertEqual(expand("2,5 milhões", "pt"), "dois vírgula cinco milhões")
        self.assertEqual(expand("Custa 1€ e 12,50$.", "pt"), "Custa um euro e doze vírgula cinquenta dólares.")
        self.assertEqual(expand("He paid £5.", "en"), "He paid five pounds.")
        self.assertEqual(expand("Ficou em 1.º lugar e 2.ª divisão.", "pt"), "Ficou em primeiro lugar e segunda divisão.")
        self.assertEqual(expand("He came 3rd and 11th.", "en"), "He came third and eleventh.")

    def test_the_five_other_languages_expand_numbers_amounts_and_hours(self):
        self.assertEqual(
            expand("Il est 1 200 000 euros à 14:05.", "fr"),
            "Il est un million deux cent mille euros à quatorze heures cinq.",
        )
        self.assertEqual(
            expand("Son las 14:05 y 2,4 millones.", "es"),
            "Son las catorce y cinco y dos coma cuatro millones.",
        )
        self.assertEqual(
            expand("Sono le 14:05 e 1€.", "it"),
            "Sono le quattordici e cinque e un euro.",
        )
        self.assertEqual(
            expand("Es ist 14:05 Uhr und 1,5 Millionen Euro.", "de"),
            "Es ist vierzehn Uhr fünf und eins Komma fünf Millionen Euro.",
        )
        self.assertEqual(
            expand("Het is 14:05 en €12.", "nl"),
            "Het is veertien uur vijf en twaalf euros.",
        )
        self.assertEqual(
            expand("Hij liep op de 1e plaats.", "nl"),
            "Hij liep op de eerste plaats.",
        )
        self.assertEqual(
            expand("Il finit 2e et 1er.", "fr"),
            "Il finit deuxième et premier.",
        )

    def test_a_language_the_expander_does_not_know_is_left_exactly_as_it_was(self):
        self.assertEqual(expand("12 euros e 50", "ja"), "12 euros e 50")

    def test_the_model_reads_the_expanded_sentence_not_the_digits(self):
        engine = self.serve.Engine()
        engine.speak("Custa 12 euros.", "voice-pocket-rafael")
        lines = self.note.read_text(encoding="utf-8").splitlines()
        self.assertIn("speak|portuguese|rafael|Custa doze euros.", lines)

    def test_the_audio_is_twenty_four_kilohertz_pcm16(self):
        engine = self.serve.Engine()
        pcm, rate = engine.speak("Ola", "voice-pocket-rafael")
        self.assertEqual(rate, 24000)
        self.assertEqual(len(pcm), 24)

    def test_an_unknown_voice_is_refused_by_the_engine(self):
        engine = self.serve.Engine()
        with self.assertRaises(self.serve.EngineError) as raised:
            engine.state("zz_nobody")
        self.assertEqual(raised.exception.code, "unknown_voice")

    def test_the_protocol_speaks_two_languages_in_one_process(self):
        process = subprocess.Popen(
            [sys.executable, str(HERE / "serve.py")],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            creationflags=HIDDEN,
        )
        try:
            hello = json.loads(process.stdout.readline())
            self.assertEqual(hello["op"], "hello")
            self.assertEqual(hello["engine"], "pocket")
            ids = [voice["id"] for voice in hello["voices"]]
            self.assertIn("voice-pocket-rafael", ids)
            self.assertIn("voice-pocket-alba", ids)
            for request_id, voice in [(1, "voice-pocket-rafael"), (2, "voice-pocket-alba")]:
                process.stdin.write(
                    json.dumps(
                        {"op": "speak", "id": request_id, "text": "uma frase", "voice": voice}
                    )
                    + "\n"
                )
                process.stdin.flush()
                answer = json.loads(process.stdout.readline())
                self.assertEqual(answer["op"], "speak", answer)
                self.assertEqual(answer["sample_rate"], 24000)
                self.assertEqual(answer["voice"], voice)
                self.assertEqual(len(base64.b64decode(answer["pcm16"])), 24)
            process.stdin.write(json.dumps({"op": "bye"}) + "\n")
            process.stdin.flush()
            self.assertEqual(json.loads(process.stdout.readline())["op"], "bye")
        finally:
            process.kill()
        lines = self.note.read_text(encoding="utf-8").splitlines()
        self.assertEqual(
            [line for line in lines if line.startswith("speak|")],
            [
                "speak|portuguese|rafael|uma frase",
                "speak|english|alba|uma frase",
            ],
        )

    def test_a_pace_the_model_cannot_read_is_refused_and_the_process_keeps_reading(self):
        requests = [
            {"op": "speak", "id": 1, "text": "uma frase", "voice": "voice-pocket-rafael", "speed": 1.4},
            {"op": "speak", "id": 2, "text": "uma frase", "voice": "voice-pocket-rafael", "speed": 1.0},
            {"op": "speak", "id": 3, "text": "uma frase", "voice": "voice-pocket-rafael", "speed": 3},
            {"op": "bye"},
        ]
        lines = "".join(json.dumps(request) + "\n" for request in requests)
        output = subprocess.run(
            [sys.executable, str(HERE / "serve.py")],
            input=lines,
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=120,
            check=False,
            creationflags=HIDDEN,
        )
        replies = [json.loads(line) for line in output.stdout.splitlines() if line.strip()]
        self.assertEqual([reply["op"] for reply in replies], ["hello", "error", "speak", "error", "bye"])
        self.assertEqual(replies[1]["code"], "unsupported_speed")
        self.assertEqual(replies[3]["code"], "bad_speed")

    def test_an_unknown_voice_is_refused_over_the_protocol(self):
        requests = [
            {"op": "speak", "id": 1, "text": "uma frase", "voice": "voice-pocket-nobody"},
            {"op": "bye"},
        ]
        lines = "".join(json.dumps(request) + "\n" for request in requests)
        output = subprocess.run(
            [sys.executable, str(HERE / "serve.py")],
            input=lines,
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=120,
            check=False,
            creationflags=HIDDEN,
        )
        replies = [json.loads(line) for line in output.stdout.splitlines() if line.strip()]
        self.assertEqual([reply["op"] for reply in replies], ["hello", "error", "bye"])
        self.assertEqual(replies[1]["code"], "unknown_voice")
        self.assertIn("voice-pocket-rafael", replies[1]["message"])


if __name__ == "__main__":
    unittest.main()
