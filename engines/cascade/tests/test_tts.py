# SPDX-License-Identifier: AGPL-3.0-only
import json
import subprocess
import sys
import tempfile
import textwrap
import threading
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from parlo_cascade import tts as tts_module
from parlo_cascade.tts import PiperVoice, VoiceUnavailable

HELLO = (
    'print(json.dumps({"op": "hello", "protocol": 1, "engine": "piper", '
    '"voices": [{"id": "voice", "language": "pt", "installed": True}], '
    '"capabilities": ["speak", "cancel"], "detail": None}), flush=True)'
)

ADAPTER = textwrap.dedent(
    f"""
    import base64, json, sys
    {HELLO}
    for line in sys.stdin:
        request = json.loads(line)
        if request.get("op") == "speak":
            audio = base64.b64encode(bytes([1, 0]) * 4).decode("ascii")
            print(json.dumps({{"op": "speak", "id": request["id"], "voice": request["voice"], "pcm16": audio, "sample_rate": 22050}}), flush=True)
        elif request.get("op") == "bye":
            print(json.dumps({{"op": "bye"}}), flush=True)
            break
    """
)

TWO = textwrap.dedent(
    """
    import base64, json, sys
    print(json.dumps({"op": "hello", "protocol": 1, "engine": "piper", "voices": [{"id": "voice", "language": "pt", "installed": True}, {"id": "second", "language": "en", "installed": True}], "capabilities": ["speak", "cancel"], "detail": None}), flush=True)
    for line in sys.stdin:
        request = json.loads(line)
        if request.get("op") == "speak":
            audio = base64.b64encode(request["voice"].encode("utf-8")).decode("ascii")
            print(json.dumps({"op": "speak", "id": request["id"], "voice": request["voice"], "pcm16": audio, "sample_rate": 22050}), flush=True)
    """
)

ONCE = textwrap.dedent(
    f"""
    import base64, json, sys
    {HELLO}
    for line in sys.stdin:
        request = json.loads(line)
        if request.get("op") == "speak":
            audio = base64.b64encode(bytes([1, 0]) * 4).decode("ascii")
            print(json.dumps({{"op": "speak", "id": request["id"], "voice": request["voice"], "pcm16": audio, "sample_rate": 22050}}), flush=True)
            sys.exit(1)
    """
)

CRASHING = textwrap.dedent(
    f"""
    import json, sys
    {HELLO}
    for line in sys.stdin:
        sys.stderr.write("onnxruntime: bad allocation\\n")
        sys.stderr.flush()
        sys.exit(3)
    """
)

LENGTH = textwrap.dedent(
    f"""
    import base64, json, sys
    {HELLO}
    for line in sys.stdin:
        request = json.loads(line)
        if request.get("op") == "speak":
            audio = base64.b64encode(bytes([1, 0]) * 4).decode("ascii")
            rate = int(10000 / request.get("speed", 1))
            print(json.dumps({{"op": "speak", "id": request["id"], "voice": request["voice"], "pcm16": audio, "sample_rate": rate}}), flush=True)
    """
)

UNAVAILABLE = textwrap.dedent(
    """
    import json
    print(json.dumps({"op": "hello", "protocol": 1, "engine": "piper", "voices": [], "capabilities": ["speak", "cancel"], "detail": "piper is not installed"}), flush=True)
    """
)


class AdapterTest(unittest.TestCase):
    def make(self, script, voice=True):
        directory = Path(tempfile.mkdtemp())
        (directory / "serve.py").write_text(script, encoding="utf-8")
        model = directory / "voice.onnx"
        if voice:
            model.write_bytes(b"")
        return directory, model

    def test_missing_adapter_is_reported(self):
        directory, model = self.make(ADAPTER)
        voice = PiperVoice(model, directory=directory / "absent")
        with self.assertRaises(VoiceUnavailable) as raised:
            voice.synthesize("bom dia")
        self.assertIn("piper adapter is not installed", str(raised.exception))

    def test_missing_voice_is_reported(self):
        directory, model = self.make(ADAPTER, voice=False)
        voice = PiperVoice(model, directory=directory)
        with self.assertRaises(VoiceUnavailable) as raised:
            voice.synthesize("bom dia")
        self.assertIn("missing voice model", str(raised.exception))

    def test_unavailable_adapter_is_reported(self):
        directory, model = self.make(UNAVAILABLE)
        voice = PiperVoice(model, directory=directory)
        with self.assertRaises(VoiceUnavailable) as raised:
            voice.synthesize("bom dia")
        self.assertIn("piper is not installed", str(raised.exception))

    def test_synthesis_roundtrip(self):
        directory, model = self.make(ADAPTER)
        voice = PiperVoice(model, directory=directory)
        pcm16, rate = voice.synthesize("bom dia")
        self.assertEqual(rate, 22050)
        self.assertEqual(pcm16, bytes([1, 0]) * 4)
        voice.close()

    def test_length_scale_reaches_the_adapter(self):
        directory, model = self.make(LENGTH)
        voice = PiperVoice(model, directory=directory)
        _, rate = voice.synthesize("bom dia", 0.8)
        self.assertEqual(rate, 8000)
        voice.close()

    def test_a_dead_adapter_is_replaced_for_the_next_sentence(self):
        directory, model = self.make(ONCE)
        voice = PiperVoice(model, directory=directory)
        first, _ = voice.synthesize("bom dia")
        second, _ = voice.synthesize("boa tarde")
        self.assertEqual(first, bytes([1, 0]) * 4)
        self.assertEqual(second, bytes([1, 0]) * 4)
        voice.close()

    def test_a_dead_adapter_reports_its_last_words(self):
        directory, model = self.make(CRASHING)
        voice = PiperVoice(model, directory=directory)
        with self.assertRaises(VoiceUnavailable) as raised:
            voice.synthesize("bom dia")
        self.assertIn("bad allocation", str(raised.exception))

    def test_installed_requires_both_files(self):
        directory, model = self.make(ADAPTER)
        self.assertTrue(PiperVoice(model, directory=directory).installed())
        self.assertFalse(PiperVoice(model, directory=directory / "absent").installed())


class SeveralVoicesTest(unittest.TestCase):
    def test_four_voices_speak_in_one_process(self):
        directory = Path(tempfile.mkdtemp())
        (directory / "serve.py").write_text(TWO, encoding="utf-8")
        first = directory / "voice.onnx"
        second = directory / "second.onnx"
        first.write_bytes(b"")
        second.write_bytes(b"")
        voice = PiperVoice(first, directory=directory, voices=[first, second])
        self.addCleanup(voice.close)
        heard, _ = voice.synthesize("bom dia")
        other, _ = voice.synthesize("good morning", voice="second")
        self.assertEqual(heard, b"voice")
        self.assertEqual(other, b"second")

    def test_the_declared_list_carries_every_voice(self):
        directory = Path(tempfile.mkdtemp())
        (directory / "serve.py").write_text(ADAPTER, encoding="utf-8")
        first = directory / "pt_PT-tugão-medium.onnx"
        second = directory / "en_US-lessac-medium.onnx"
        first.write_bytes(b"")
        second.write_bytes(b"")
        voice = PiperVoice(first, directory=directory, voices=[first, second])
        declared = json.loads(voice.declared())
        self.assertEqual(
            [item["id"] for item in declared],
            ["pt_PT-tugão-medium", "en_US-lessac-medium"],
        )
        self.assertEqual(declared[1]["languages"], ["en"])


class ConcurrentStartTest(unittest.TestCase):
    def test_two_threads_start_one_adapter(self):
        directory = Path(tempfile.mkdtemp())
        (directory / "serve.py").write_text(ADAPTER, encoding="utf-8")
        model = directory / "voice.onnx"
        model.write_bytes(b"")
        voice = PiperVoice(model, directory=directory)
        self.addCleanup(voice.close)

        real = subprocess.Popen
        spawned = []
        ready = threading.Barrier(2)

        def slow(*arguments, **keywords):
            spawned.append(arguments)
            time.sleep(0.2)
            return real(*arguments, **keywords)

        def boot():
            ready.wait()
            voice.start()

        with mock.patch.object(tts_module.subprocess, "Popen", slow):
            threads = [threading.Thread(target=boot) for _ in range(2)]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join()

        self.assertEqual(
            len(spawned),
            1,
            f"the piper adapter started {len(spawned)} processes for one voice",
        )


if __name__ == "__main__":
    unittest.main()
