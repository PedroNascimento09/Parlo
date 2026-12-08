# SPDX-License-Identifier: AGPL-3.0-only
"""Reads the fixed corpus aloud, transcribes it and writes a run file for `parlo eval`.

Two servers are needed, one per direction, because a session speaks one language
pair: start `parlo serve --from en --to pt` and `parlo serve --from pt --to en`.
The audio is not committed; this script makes it and keeps it in the temp folder.
"""

import argparse
import base64
import json
import os
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
import wave

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CORPUS = os.path.join(ROOT, "docs", "eval", "corpus-v1.json")
PIPER = os.path.join(ROOT, "engines", "tts-piper", "serve.py")

VOICES = {
    "en": ("voice-en", "en_US-lessac-medium.onnx"),
    "pt": ("voice-pt", "pt_BR-faber-medium.onnx"),
}


def default_models() -> str:
    if os.name == "nt":
        return os.path.join(os.environ.get("APPDATA", ""), "parlo", "models")
    if sys.platform == "darwin":
        return os.path.join(os.path.expanduser("~"), "Library", "Application Support", "parlo", "models")
    return os.path.join(os.path.expanduser("~"), ".local", "share", "parlo", "models")


def speak(models: str, language: str, text: str, out: str) -> str:
    voice, model = VOICES[language]
    env = dict(os.environ)
    env["PARLO_TTS_MODELS_DIR"] = models
    env["PARLO_TTS_MODELS"] = json.dumps([{"id": voice, "file": model, "languages": [language]}])
    sidecar = subprocess.Popen(
        [sys.executable, PIPER],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        env=env,
    )
    hello = json.loads(sidecar.stdout.readline().decode())
    if not hello.get("voices"):
        sidecar.kill()
        raise SystemExit("piper has no voice installed: " + (hello.get("detail") or "unknown reason"))
    sidecar.stdin.write(
        (json.dumps({"op": "speak", "id": 1, "text": text, "voice": voice, "speed": 1.0}) + "\n").encode()
    )
    sidecar.stdin.flush()
    answer = json.loads(sidecar.stdout.readline().decode())
    if answer.get("op") != "speak":
        sidecar.kill()
        raise SystemExit("piper did not speak: " + answer.get("message", "unknown reason"))
    raw = out + ".raw.wav"
    with wave.open(raw, "wb") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(answer["sample_rate"])
        handle.writeframes(base64.b64decode(answer["pcm16"]))
    sidecar.stdin.write((json.dumps({"op": "bye"}) + "\n").encode())
    sidecar.stdin.flush()
    sidecar.wait(timeout=30)
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-i", raw, "-ar", "16000", "-ac", "1", "-c:a", "pcm_s16le", out],
        check=True,
    )
    os.remove(raw)
    return out


def transcribe(port: int, token: str, path: str, language: str) -> str:
    with open(path, "rb") as handle:
        audio = handle.read()
    request = urllib.request.Request(
        "http://127.0.0.1:%d/dictate" % port,
        data=audio,
        method="POST",
        headers={
            "Authorization": "Bearer " + token,
            "Content-Type": "audio/wav",
            "x-parlo-write": language,
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=300) as answer:
            payload = json.loads(answer.read().decode())
    except urllib.error.HTTPError as error:
        raise SystemExit("the dictation route answered %s: %s" % (error.code, error.read().decode()))
    return payload["text"].strip()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--port-en", type=int, default=8799)
    parser.add_argument("--port-pt", type=int, default=8801)
    parser.add_argument("--token", default="testtoken")
    parser.add_argument("--models", default=default_models())
    parser.add_argument("--out", default=os.path.join(tempfile.gettempdir(), "corpus-run.json"))
    parser.add_argument("--conditions", default="")
    options = parser.parse_args()

    with open(CORPUS, encoding="utf-8") as handle:
        corpus = json.load(handle)
    ports = {"en": options.port_en, "pt": options.port_pt}
    folder = tempfile.mkdtemp(prefix="parlo-corpus-")
    references = {}
    hypotheses = {}
    for sentence in corpus["sentences"]:
        language = sentence["language"]
        path = speak(
            options.models,
            language,
            sentence["text"],
            os.path.join(folder, sentence["id"] + ".wav"),
        )
        heard = transcribe(ports[language], options.token, path, language)
        print("%s -> %s" % (sentence["id"], heard))
        references.setdefault(language, []).append(sentence["text"])
        hypotheses.setdefault(language, []).append(heard)

    conditions = options.conditions or (
        "piper reading the fixed sentences of corpus-v1 at speed 1.0 "
        "(en_US-lessac-medium, pt_BR-faber-medium) resampled to 16 kHz mono, transcribed "
        "through the cascade pipeline on this machine; synthetic speech, one voice per "
        "language, no noise"
    )
    run = {
        "corpus": corpus["version"],
        "conditions": conditions,
        "recognisers": [
            {
                "id": "parakeet-" + language,
                "reference": " ".join(references[language]),
                "hypothesis": " ".join(hypotheses[language]),
            }
            for language in sorted(references)
        ],
    }
    with open(options.out, "w", encoding="utf-8") as handle:
        json.dump(run, handle, ensure_ascii=False, indent=2)
    print("wrote", options.out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
