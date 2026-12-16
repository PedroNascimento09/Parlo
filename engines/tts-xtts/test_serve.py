# SPDX-License-Identifier: AGPL-3.0-only
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)


def installed() -> bool:
    return subprocess.run(
        [sys.executable, "-c", "import TTS"],
        capture_output=True,
        check=False,
        creationflags=HIDDEN,
    ).returncode == 0


@unittest.skipIf(installed(), "coqui-tts is installed here, so this checks the other path")
class MissingPackage(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp(prefix="parlo-xtts-"))
        self.models = self.folder / "models"
        (self.models / "xtts").mkdir(parents=True)
        (self.models / "xtts" / "model.pth").write_bytes(b"stub")
        (self.models / "xtts" / "config.json").write_text("{}", encoding="utf-8")
        self.reference = self.folder / "reference.wav"
        self.reference.write_bytes(b"RIFF")

    def run_engine(self, entries, requests):
        environment = dict(os.environ)
        environment["PARLO_TTS_MODELS_DIR"] = str(self.models)
        environment["PARLO_TTS_MODELS"] = json.dumps(entries)
        lines = "".join(json.dumps(request) + "\n" for request in requests)
        output = subprocess.run(
            [sys.executable, str(HERE / "serve.py")],
            input=lines,
            capture_output=True,
            text=True,
            env=environment,
            check=False,
            creationflags=HIDDEN,
        )
        return [json.loads(line) for line in output.stdout.splitlines() if line.strip()]

    def test_a_declared_reference_is_offered_and_the_missing_package_is_named(self):
        entries = [
            {
                "id": "clone-ana",
                "file": "xtts/model.pth",
                "languages": ["pt"],
                "reference": str(self.reference),
                "cloned": True,
            }
        ]
        replies = self.run_engine(
            entries, [{"op": "speak", "id": 1, "text": "Ola.", "voice": "clone-ana"}]
        )
        self.assertEqual(replies[0]["op"], "hello")
        self.assertEqual(replies[0]["engine"], "xtts")
        self.assertIn("clone", replies[0]["capabilities"])
        self.assertIn("CPML", replies[0]["licence"])
        self.assertEqual(replies[1]["code"], "xtts_missing")
        self.assertIn("coqui-tts is not installed", replies[1]["message"])

    def test_a_voice_without_a_reference_is_not_offered(self):
        entries = [{"id": "clone-ana", "file": "xtts/model.pth", "languages": ["pt"]}]
        replies = self.run_engine(entries, [])
        self.assertEqual(replies[0]["voices"], [])
        self.assertIn("no cloned voice", replies[0]["detail"])
