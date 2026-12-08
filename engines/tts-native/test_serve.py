# SPDX-License-Identifier: AGPL-3.0-only
import base64
import json
import subprocess
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent


class Engine:
    def __init__(self, environment=None):
        self.process = subprocess.Popen(
            [sys.executable, str(HERE / "serve.py")],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            env=environment,
        )
        self.hello = self.read()

    def read(self):
        line = self.process.stdout.readline()
        if not line:
            raise AssertionError("the engine said nothing")
        return json.loads(line)

    def send(self, payload):
        self.process.stdin.write(json.dumps(payload) + "\n")
        self.process.stdin.flush()

    def speak(self, text, voice="voice-native-pt", request_id=1, **extra):
        self.send({"op": "speak", "id": request_id, "text": text, "voice": voice, **extra})
        return self.read()

    def close(self):
        self.send({"op": "bye"})
        self.read()
        self.process.stdin.close()
        self.process.stdout.close()
        self.process.wait(timeout=10)


class NativeEngineTest(unittest.TestCase):
    def setUp(self):
        self.engine = Engine()

    def tearDown(self):
        self.engine.close()

    def test_the_engine_announces_two_voices_and_needs_no_file(self):
        self.assertEqual(self.engine.hello["op"], "hello")
        self.assertEqual(self.engine.hello["protocol"], 1)
        self.assertEqual(self.engine.hello["engine"], "native")
        identifiers = [voice["id"] for voice in self.engine.hello["voices"]]
        self.assertEqual(identifiers, ["voice-native-en", "voice-native-pt"])
        self.assertIsNone(self.engine.hello["detail"])

    def test_a_sentence_becomes_a_wave_with_sound_in_it(self):
        answer = self.engine.speak("Bom dia, esta frase serve para medir a voz.")
        self.assertEqual(answer["op"], "speak")
        self.assertEqual(answer["sample_rate"], 22_050)
        pcm = base64.b64decode(answer["pcm16"])
        seconds = len(pcm) / 2 / answer["sample_rate"]
        self.assertGreater(seconds, 1.0, "a sentence takes more than a second")
        peak = max(int.from_bytes(pcm[index : index + 2], "little", signed=True)
                   for index in range(0, len(pcm), 2))
        self.assertGreater(peak, 2_000, "the wave is not silent")
        self.assertLessEqual(peak, 32_767)

    def test_the_same_text_twice_is_the_same_bytes(self):
        first = self.engine.speak("A chuva caiu toda a tarde.", request_id=1)
        second = self.engine.speak("A chuva caiu toda a tarde.", request_id=2)
        self.assertEqual(first["pcm16"], second["pcm16"])

    def test_a_faster_pace_makes_a_shorter_wave(self):
        slow = self.engine.speak("Amanhã levanto cedo.", request_id=1)
        fast = self.engine.speak("Amanhã levanto cedo.", request_id=2, speed=1.6)
        self.assertLess(len(base64.b64decode(fast["pcm16"])), len(base64.b64decode(slow["pcm16"])))

    def test_digits_are_spoken_as_words(self):
        answer = self.engine.speak("Tem 2026 dias.", request_id=1)
        self.assertEqual(answer["op"], "speak")
        self.assertGreater(len(base64.b64decode(answer["pcm16"])), 4_000)

    def test_english_reads_through_its_own_rules(self):
        answer = self.engine.speak("Good morning.", voice="voice-native-en", request_id=1)
        self.assertEqual(answer["op"], "speak")

    def test_an_unknown_voice_is_refused_by_name(self):
        answer = self.engine.speak("Bom dia.", voice="voice-ghost", request_id=1)
        self.assertEqual(answer["op"], "error")
        self.assertEqual(answer["code"], "unknown_voice")
        self.assertIn("voice-native-pt", answer["message"])

    def test_an_empty_text_is_refused(self):
        answer = self.engine.speak("   ", request_id=1)
        self.assertEqual(answer["op"], "error")
        self.assertEqual(answer["code"], "bad_text")

    def test_a_pace_outside_the_range_is_refused(self):
        answer = self.engine.speak("Bom dia.", request_id=1, speed=3.0)
        self.assertEqual(answer["op"], "error")
        self.assertEqual(answer["code"], "bad_speed")

    def test_a_text_longer_than_the_limit_is_refused(self):
        answer = self.engine.speak("a" * 4_001, request_id=1)
        self.assertEqual(answer["op"], "error")
        self.assertEqual(answer["code"], "text_too_long")

    def test_a_cancel_names_the_request(self):
        self.engine.send({"op": "cancel", "id": 7})
        self.assertEqual(self.engine.read()["op"], "cancelled")


if __name__ == "__main__":
    unittest.main()
