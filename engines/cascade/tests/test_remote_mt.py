# SPDX-License-Identifier: AGPL-3.0-only
import json
import os
import sys
import threading
import unittest
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from parlo_cascade import mt, remote_mt
from parlo_cascade.mt import MissingModel


class Answer:
    def __init__(self, status, body):
        self.status = status
        self.body = json.dumps(body).encode("utf-8")


class Fake:
    def __init__(self, answer):
        self.answer = answer
        self.requests = []

    def handler(self):
        fake = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def reply(self):
                length = int(self.headers.get("Content-Length") or 0)
                body = self.rfile.read(length) if length else b""
                fake.requests.append(
                    {
                        "method": self.command,
                        "path": self.path,
                        "headers": dict(self.headers),
                        "body": body.decode("utf-8"),
                    }
                )
                self.send_response(fake.answer.status)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(fake.answer.body)))
                self.end_headers()
                self.wfile.write(fake.answer.body)

            def do_GET(self):
                self.reply()

            def do_POST(self):
                self.reply()

        return Handler


class RemoteTest(unittest.TestCase):
    def setUp(self):
        self.saved = {
            name: os.environ.get(name)
            for name in ("PARLO_MT_KEY", "PARLO_MT_URL", "PARLO_CASCADE_MT")
        }
        for name in self.saved:
            os.environ.pop(name, None)
        self.server = None

    def tearDown(self):
        if self.server is not None:
            self.server.shutdown()
            self.server.server_close()
        for name, value in self.saved.items():
            if value is None:
                os.environ.pop(name, None)
            else:
                os.environ[name] = value

    def serve(self, status, body):
        fake = Fake(Answer(status, body))
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), fake.handler())
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        os.environ["PARLO_MT_URL"] = f"http://127.0.0.1:{self.server.server_port}/"
        return fake

    def test_a_language_the_provider_does_not_list_falls_through(self):
        self.assertFalse(remote_mt.speaks("deepl", "en", "hi"))
        self.assertTrue(remote_mt.speaks("mymemory", "en", "hi"))
        self.assertIsNone(remote_mt.from_environment("deepl", "en", "hi"))

    def test_a_keyed_provider_without_a_key_says_where_to_put_it(self):
        with self.assertRaises(MissingModel) as raised:
            remote_mt.from_environment("deepl", "pt", "en")
        self.assertIn("Settings, Translation", str(raised.exception))

    def test_deepl_sends_the_key_and_the_upper_case_pair(self):
        fake = self.serve(200, {"translations": [{"text": " Good morning "}]})
        os.environ["PARLO_MT_KEY"] = "abc:fx"
        translator = remote_mt.from_environment("deepl", "pt", "en")
        self.assertEqual(translator("Bom dia"), "Good morning")
        sent = fake.requests[0]
        self.assertEqual(sent["method"], "POST")
        self.assertEqual(sent["headers"]["Authorization"], "DeepL-Auth-Key abc:fx")
        body = json.loads(sent["body"])
        self.assertEqual(body["source_lang"], "PT")
        self.assertEqual(body["target_lang"], "EN")

    def test_a_free_key_uses_the_free_host(self):
        self.assertEqual(
            remote_mt.endpoint("deepl"),
            "https://api.deepl.com/v2/translate",
        )
        os.environ["PARLO_MT_KEY"] = "abc:fx"
        self.assertEqual(
            remote_mt.endpoint("deepl"),
            "https://api-free.deepl.com/v2/translate",
        )

    def test_a_refused_key_names_the_key(self):
        self.serve(403, {"message": "forbidden"})
        os.environ["PARLO_MT_KEY"] = "abc"
        translator = remote_mt.from_environment("deepl", "pt", "en")
        with self.assertRaises(remote_mt.RemoteRefused) as raised:
            translator("Bom dia")
        self.assertIn("refused the key", str(raised.exception))

    def test_an_empty_translation_is_refused(self):
        self.serve(200, {"translations": []})
        os.environ["PARLO_MT_KEY"] = "abc"
        translator = remote_mt.from_environment("deepl", "pt", "en")
        with self.assertRaises(remote_mt.RemoteRefused):
            translator("Bom dia")

    def test_mymemory_needs_no_key_and_asks_with_a_query(self):
        fake = self.serve(
            200,
            {"responseStatus": 200, "responseData": {"translatedText": "Good morning"}},
        )
        translator = remote_mt.from_environment("mymemory", "pt", "en")
        self.assertEqual(translator("Bom dia"), "Good morning")
        query = urllib.parse.parse_qs(urllib.parse.urlparse(fake.requests[0]["path"]).query)
        self.assertEqual(query["q"], ["Bom dia"])
        self.assertEqual(query["langpair"], ["pt-PT|en"])

    def test_mymemory_refuses_text_over_its_limit_before_the_network(self):
        fake = self.serve(200, {"responseStatus": 200, "responseData": {"translatedText": "x"}})
        translator = remote_mt.from_environment("mymemory", "pt", "en")
        with self.assertRaises(remote_mt.RemoteRefused) as raised:
            translator("a" * 501)
        self.assertIn("500 characters", str(raised.exception))
        self.assertEqual(fake.requests, [])

    def test_mymemory_reports_a_refusal_status(self):
        self.serve(200, {"responseStatus": "403", "responseDetails": "quota"})
        translator = remote_mt.from_environment("mymemory", "pt", "en")
        with self.assertRaises(remote_mt.RemoteRefused) as raised:
            translator("Bom dia")
        self.assertIn("quota", str(raised.exception))

    def test_an_unreachable_provider_is_a_sentence(self):
        os.environ["PARLO_MT_URL"] = "http://127.0.0.1:1/"
        translator = remote_mt.from_environment("mymemory", "pt", "en")
        with self.assertRaises(remote_mt.RemoteRefused) as raised:
            translator("Bom dia")
        self.assertIn("could not be reached", str(raised.exception))

    def test_the_engine_picks_the_provider_when_it_is_switched_on(self):
        os.environ["PARLO_MT_URL"] = "http://127.0.0.1:1/"
        os.environ["PARLO_CASCADE_MT"] = "mymemory"
        translator = mt.from_environment("pt", "en")
        self.assertIsInstance(translator, remote_mt.RemoteTranslator)
        os.environ["PARLO_CASCADE_MT"] = "something-else"
        self.assertNotIsInstance(mt.from_environment("pt", "en"), remote_mt.RemoteTranslator)

    def test_remote_is_never_chosen_by_itself(self):
        os.environ.pop("PARLO_CASCADE_MT", None)
        self.assertNotIsInstance(mt.from_environment("pt", "en"), remote_mt.RemoteTranslator)


if __name__ == "__main__":
    unittest.main()
