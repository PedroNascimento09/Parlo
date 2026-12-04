import hashlib
import http.server
import json
import sys
import tempfile
import threading
import unittest
from pathlib import Path
from unittest import mock
from urllib.error import URLError

SCRIPTS = Path(__file__).resolve().parent.parent / "scripts"
sys.path.insert(0, str(SCRIPTS))

import setup_models

PAYLOAD = b"parlo model payload" * 64
DIGEST = hashlib.sha256(PAYLOAD).hexdigest()


class Response:
    def __init__(self, body: bytes):
        self.body = body

    def read(self, size: int = -1) -> bytes:
        if size is None or size < 0:
            body, self.body = self.body, b""
            return body
        body, self.body = self.body[:size], self.body[size:]
        return body

    def __enter__(self):
        return self

    def __exit__(self, *arguments):
        return False


class OnlyTest(unittest.TestCase):
    def test_only_whisper_leaves_every_voice_out(self):
        with mock.patch.object(setup_models, "install_voices") as voices, mock.patch.object(
            setup_models, "warm_whisper"
        ) as whisper, mock.patch.object(setup_models, "install_parakeet") as parakeet:
            setup_models.main(["--only", "whisper"])
        voices.assert_called_once_with([])
        whisper.assert_called_once_with("base")
        parakeet.assert_not_called()

    def test_an_empty_voice_list_downloads_nothing(self):
        with mock.patch.object(setup_models, "download") as download:
            setup_models.install_voices([])
        download.assert_not_called()


class DownloadTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        self.source = self.root / "source.bin"
        self.source.write_bytes(PAYLOAD)
        self.target = self.root / "models" / "model.bin"

    def tearDown(self):
        self.directory.cleanup()

    def part(self) -> Path:
        return self.target.with_suffix(self.target.suffix + ".part")

    def test_a_matching_file_is_installed(self):
        setup_models.download(self.source.as_uri(), self.target, DIGEST, len(PAYLOAD))
        self.assertEqual(self.target.read_bytes(), PAYLOAD)
        self.assertFalse(self.part().exists())

    def test_the_digest_alone_is_enough(self):
        setup_models.download(self.source.as_uri(), self.target, DIGEST, None)
        self.assertEqual(self.target.read_bytes(), PAYLOAD)

    def test_the_size_alone_is_enough(self):
        setup_models.download(self.source.as_uri(), self.target, None, len(PAYLOAD))
        self.assertEqual(self.target.read_bytes(), PAYLOAD)

    def test_a_wrong_digest_installs_nothing(self):
        with self.assertRaises(SystemExit) as raised:
            setup_models.download(self.source.as_uri(), self.target, "0" * 64, len(PAYLOAD))
        self.assertIn("digest", str(raised.exception))
        self.assertFalse(self.target.exists())
        self.assertFalse(self.part().exists())

    def test_a_short_transfer_installs_nothing_and_keeps_its_bytes(self):
        with self.assertRaises(SystemExit) as raised:
            setup_models.download(self.source.as_uri(), self.target, DIGEST, len(PAYLOAD) + 1)
        self.assertIn("bytes", str(raised.exception))
        self.assertFalse(self.target.exists())
        self.assertEqual(self.part().read_bytes(), PAYLOAD)

    def test_a_missing_source_leaves_no_half_file(self):
        with self.assertRaises(URLError):
            setup_models.download((self.root / "absent.bin").as_uri(), self.target, DIGEST, 10)
        self.assertFalse(self.target.exists())
        self.assertFalse(self.part().exists())

    def test_an_existing_file_of_the_published_size_is_not_downloaded_again(self):
        self.target.parent.mkdir(parents=True)
        self.target.write_bytes(b"already here")
        setup_models.download(self.source.as_uri(), self.target, None, 12)
        self.assertEqual(self.target.read_bytes(), b"already here")

    def test_an_existing_file_of_the_wrong_size_is_replaced(self):
        self.target.parent.mkdir(parents=True)
        self.target.write_bytes(b"truncated")
        expected = hashlib.sha256(self.source.read_bytes()).hexdigest()
        setup_models.download(
            self.source.as_uri(), self.target, expected, self.source.stat().st_size
        )
        self.assertEqual(self.target.read_bytes(), self.source.read_bytes())
        self.assertFalse(self.target.with_suffix(self.target.suffix + ".part").exists())


class MetadataTest(unittest.TestCase):
    def tree(self, entries):
        body = json.dumps(entries).encode("utf-8")
        return mock.patch.object(
            setup_models.urllib.request, "urlopen", return_value=Response(body)
        )

    def test_reads_the_published_digest_of_a_large_file(self):
        entries = [
            {
                "type": "file",
                "path": "encoder.int8.onnx",
                "size": 652184281,
                "lfs": {"oid": DIGEST, "size": 652184281},
            }
        ]
        with self.tree(entries):
            self.assertEqual(
                setup_models.metadata("repo", "encoder.int8.onnx"), (DIGEST, 652184281)
            )

    def test_reads_the_size_of_a_file_without_a_digest(self):
        entries = [{"type": "file", "path": "tokens.txt", "size": 93939}]
        with self.tree(entries):
            self.assertEqual(setup_models.metadata("repo", "tokens.txt"), (None, 93939))

    def test_a_directory_entry_is_skipped(self):
        entries = [
            {"type": "directory", "path": "test_wavs", "size": 0},
            {"type": "file", "path": "tokens.txt", "size": 12},
        ]
        with self.tree(entries):
            self.assertEqual(setup_models.metadata("repo", "tokens.txt"), (None, 12))

    def test_an_unpublished_file_is_reported(self):
        with self.tree([{"type": "file", "path": "tokens.txt", "size": 12}]):
            with self.assertRaises(LookupError):
                setup_models.metadata("repo", "missing.onnx")

    def test_a_nested_path_lists_its_own_directory(self):
        captured = []

        def urlopen(url, timeout=0):
            captured.append(url)
            return Response(b"[]")

        with mock.patch.object(setup_models.urllib.request, "urlopen", urlopen):
            with self.assertRaises(LookupError):
                setup_models.metadata("rhasspy/piper-voices", "pt/pt_BR/faber/model.onnx")
        self.assertTrue(captured[0].endswith("/tree/main/pt/pt_BR/faber"))

    def test_a_failed_lookup_degrades_to_no_expectation(self):
        with mock.patch.object(
            setup_models.urllib.request, "urlopen", side_effect=URLError("offline")
        ):
            self.assertEqual(
                setup_models.expected("repo", "encoder.int8.onnx", Path("encoder.int8.onnx")),
                (None, None),
            )


class RangedServer(http.server.BaseHTTPRequestHandler):
    seen: list = []

    def do_GET(self):
        header = self.headers.get("Range")
        RangedServer.seen.append(header)
        start = 0
        if header and header.startswith("bytes="):
            start = int(header.split("=")[1].split("-")[0])
        body = PAYLOAD[start:]
        self.send_response(206 if start else 200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *arguments):
        return


class PlainServer(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Length", str(len(PAYLOAD)))
        self.end_headers()
        self.wfile.write(PAYLOAD)

    def log_message(self, *arguments):
        return


class ResumableDownloadTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        self.target = self.root / "models" / "model.bin"
        self.target.parent.mkdir(parents=True)
        RangedServer.seen = []
        self.server = http.server.HTTPServer(("127.0.0.1", 0), RangedServer)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.url = f"http://127.0.0.1:{self.server.server_address[1]}/model.bin"

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        self.directory.cleanup()

    def part(self) -> Path:
        return self.target.with_suffix(self.target.suffix + ".part")

    def serve(self, handler):
        server = http.server.HTTPServer(("127.0.0.1", 0), handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        return server, f"http://127.0.0.1:{server.server_address[1]}/model.bin"

    def test_a_half_download_resumes_where_it_stopped(self):
        self.part().write_bytes(PAYLOAD[:1000])
        setup_models.download(self.url, self.target, DIGEST, len(PAYLOAD))
        self.assertEqual(self.target.read_bytes(), PAYLOAD)
        self.assertEqual(RangedServer.seen[-1], "bytes=1000-")
        self.assertFalse(self.part().exists())

    def test_a_server_without_ranges_starts_again(self):
        server, url = self.serve(PlainServer)
        try:
            self.part().write_bytes(PAYLOAD[:1000])
            setup_models.download(url, self.target, DIGEST, len(PAYLOAD))
        finally:
            server.shutdown()
            server.server_close()
        self.assertEqual(self.target.read_bytes(), PAYLOAD)

    def test_a_complete_part_is_checked_without_a_request(self):
        self.part().write_bytes(PAYLOAD)
        RangedServer.seen = []
        setup_models.download(self.url, self.target, DIGEST, len(PAYLOAD))
        self.assertEqual(self.target.read_bytes(), PAYLOAD)
        self.assertEqual(RangedServer.seen, [])

    def test_a_part_larger_than_the_published_size_is_dropped(self):
        self.part().write_bytes(PAYLOAD + b"extra")
        setup_models.download(self.url, self.target, DIGEST, len(PAYLOAD))
        self.assertEqual(self.target.read_bytes(), PAYLOAD)


if __name__ == "__main__":
    unittest.main()
