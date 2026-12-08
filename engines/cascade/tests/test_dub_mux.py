# SPDX-License-Identifier: AGPL-3.0-only
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

from dub_audio import audio_codec


class MuxCodecTest(unittest.TestCase):
    def test_an_mp3_target_uses_the_lame_encoder(self):
        self.assertEqual(
            audio_codec(Path("dub.mp3")),
            ["-c:a", "libmp3lame", "-b:a", "192k"],
        )

    def test_a_wav_target_stays_pcm_whatever_the_case(self):
        self.assertEqual(audio_codec(Path("dub.WAV")), ["-c:a", "pcm_s16le"])

    def test_other_containers_keep_aac(self):
        self.assertEqual(
            audio_codec(Path("dub.m4a")), ["-c:a", "aac", "-b:a", "192k"]
        )


if __name__ == "__main__":
    unittest.main()
