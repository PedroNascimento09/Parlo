import json
import sys
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from parlo_client import Client, ParloError


class FakeServer(BaseHTTPRequestHandler):
    paths = []

    def _reply(self, body, content_type="application/json"):
        self.send_response(200)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        FakeServer.paths.append(self.path)
        if self.path.endswith("/preview"):
            self._reply(b"RIFF....", "audio/wav")
        elif self.path.startswith("/v1/voices"):
            self._reply(json.dumps({"data": [{"id": "voice-pt"}]}).encode())
        else:
            self.send_error(404)

    def do_POST(self):
        FakeServer.paths.append(self.path)
        length = int(self.headers.get("Content-Length", "0"))
        body = self.rfile.read(length)
        if self.path in ("/v1/audio/speech", "/v1/text-to-dialogue"):
            self._reply(b"RIFF....", "audio/wav")
        elif self.path == "/v1/audio/transcriptions":
            self._reply(json.dumps({"text": "Bom dia", "words": []}).encode())
        elif self.path == "/media/denoise":
            self._reply(json.dumps({"output": "clean.wav"}).encode())
        else:
            self.send_error(404)

    def log_message(self, *args):
        pass


class ClientTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = HTTPServer(("127.0.0.1", 0), FakeServer)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()
        cls.client = Client(base=f"http://127.0.0.1:{cls.server.server_port}")

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()

    def test_voices_returns_the_catalogue(self):
        voices = self.client.voices()
        self.assertEqual(voices, [{"id": "voice-pt"}])

    def test_speak_returns_wav_bytes(self):
        audio = self.client.speak("Bom dia.", speed=1.1)
        self.assertTrue(audio.startswith(b"RIFF"))

    def test_speak_dialogue_returns_wav_bytes(self):
        audio = self.client.speak_dialogue([("voice-pt", "Bom dia.")])
        self.assertTrue(audio.startswith(b"RIFF"))

    def test_preview_returns_wav_bytes(self):
        audio = self.client.preview_voice("voice-pt")
        self.assertTrue(audio.startswith(b"RIFF"))

    def test_transcribe_returns_the_text(self):
        answer = self.client.transcribe(b"RIFF....")
        self.assertEqual(answer["text"], "Bom dia")

    def test_denoise_returns_the_output_path(self):
        answer = self.client.denoise("/tmp/noisy.wav")
        self.assertEqual(answer["output"], "clean.wav")

    def test_a_missing_route_raises_parlo_error(self):
        with self.assertRaises(ParloError):
            self.client._call("GET", "/nope")


if __name__ == "__main__":
    unittest.main()
