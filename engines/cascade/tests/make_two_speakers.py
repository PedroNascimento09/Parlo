# SPDX-License-Identifier: AGPL-3.0-only
import json
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path

HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)

TURNS = [
    ("voice-kokoro-pf-dora", "Bom dia. O comboio parte às sete da manhã."),
    ("voice-kokoro-pm-alex", "Eu levo os bilhetes e o mapa da cidade."),
    ("voice-kokoro-pf-dora", "Devemos sair antes de as ruas encherem."),
    ("voice-kokoro-pm-alex", "Fico à espera junto à entrada norte."),
]


def speak(base, token, voice, text):
    request = urllib.request.Request(
        base.rstrip("/") + "/v1/audio/speech",
        data=json.dumps(
            {"input": text, "voice": voice, "response_format": "wav"}
        ).encode("utf-8"),
        headers={"x-parlo-token": token, "content-type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(request, timeout=120) as answer:
        return answer.read()


def main() -> int:
    base = sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8787"
    token = sys.argv[2] if len(sys.argv) > 2 else ""
    target = Path(__file__).resolve().parent / "fixtures" / "two-speakers.wav"
    target.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="parlo-fixture-") as directory:
        parts = []
        for number, (voice, text) in enumerate(TURNS, start=1):
            path = Path(directory) / f"{number}.wav"
            path.write_bytes(speak(base, token, voice, text))
            parts.append(path)
        silence = Path(directory) / "silence.wav"
        subprocess.run(
            ["ffmpeg", "-y", "-v", "error", "-f", "lavfi", "-i",
             "anullsrc=r=24000:cl=mono", "-t", "1.2", str(silence)],
            check=True,
            creationflags=HIDDEN,
        )
        listing = Path(directory) / "parts.txt"
        sequence = []
        for number, path in enumerate(parts):
            sequence.append(path)
            if number + 1 < len(parts):
                sequence.append(silence)
        listing.write_text(
            "".join(f"file '{path.as_posix()}'\n" for path in sequence),
            encoding="utf-8",
        )
        subprocess.run(
            ["ffmpeg", "-y", "-v", "error", "-f", "concat", "-safe", "0",
             "-i", str(listing), "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le",
             str(target)],
            check=True,
            creationflags=HIDDEN,
        )
    print(target)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
