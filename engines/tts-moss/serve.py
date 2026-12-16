# SPDX-License-Identifier: AGPL-3.0-only
import base64
import contextlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import wave

HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)

PROTOCOL = 1
RATE = 48_000
MAX_TEXT = 1_500
BUSY_WAIT = 2.0
COMMAND = "moss-tts-nano"

sys.stdin.reconfigure(encoding="utf-8", errors="replace")
sys.stdout.reconfigure(encoding="utf-8", errors="replace")

OUT = sys.stdout
write_lock = threading.Lock()


def reply(payload: dict) -> None:
    with write_lock:
        OUT.write(json.dumps(payload) + "\n")
        OUT.flush()


class EngineError(Exception):
    def __init__(self, code: str, message: str) -> None:
        super().__init__(message)
        self.code = code


def declared() -> list:
    return ENGINE_MODELS


def models_dir() -> str:
    return os.environ.get("PARLO_TTS_MODELS_DIR") or ""


ENGINE_MODELS = []
if models_dir():
    path = os.path.join(models_dir(), "moss", "voices.json")
    if os.path.isfile(path):
        with contextlib.suppress(Exception):
            with open(path, encoding="utf-8") as handle:
                ENGINE_MODELS = json.load(handle) or []


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.voices = {}
        for entry in declared():
            reference = entry.get("reference") or ""
            if not reference or not os.path.isfile(reference):
                continue
            languages = entry.get("languages") or []
            self.voices[entry["id"]] = (languages[0] if languages else "", reference)

    def folder(self) -> str:
        return os.path.join(models_dir(), "moss") if models_dir() else ""

    def listed(self) -> list:
        return [
            {"id": voice, "language": language, "installed": True, "cloned": True}
            for voice, (language, _) in sorted(self.voices.items())
        ]

    def capabilities(self) -> list:
        return ["speak", "clone"]

    def program(self) -> str:
        found = shutil.which(COMMAND)
        if found:
            return found
        raise EngineError(
            "moss_missing",
            "MOSS-TTS-Nano is not installed: pip install the package from "
            "https://github.com/OpenMOSS/MOSS-TTS-Nano and try again",
        )

    def speak(self, text: str, voice: str):
        held = self.voices.get(voice)
        if held is None:
            known = ", ".join(sorted(self.voices)) or "none"
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; installed voices: {known}",
            )
        reference = held[1]
        if not os.path.isdir(self.folder()):
            raise EngineError(
                "voice_unreadable",
                f"the MOSS-TTS-Nano folder {self.folder()} is not installed",
            )
        with tempfile.TemporaryDirectory(prefix="parlo-moss-") as folder:
            target = os.path.join(folder, "out.wav")
            command = [
                self.program(),
                "generate",
                "--text",
                text,
                "--ref-audio",
                reference,
                "--out",
                target,
            ]
            finished = subprocess.run(
                command,
                capture_output=True,
                text=True,
                encoding="utf-8",
                timeout=600,
                creationflags=HIDDEN,
            )
            if finished.returncode != 0 or not os.path.isfile(target):
                detail = (finished.stderr or finished.stdout or "").strip()
                raise EngineError(
                    "engine_error",
                    f"MOSS-TTS-Nano failed: {detail[:400] or 'no output'}",
                )
            with wave.open(target, "rb") as audio:
                rate = audio.getframerate()
                frames = audio.readframes(audio.getnframes())
        if rate == RATE:
            return frames, RATE
        raise EngineError(
            "bad_rate",
            f"MOSS-TTS-Nano returned {rate} Hz, and this engine expects {RATE} Hz",
        )


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "moss",
            "id": "moss",
            "name": "MOSS-TTS-Nano",
            "capabilities": ENGINE.capabilities(),
            "voices": ENGINE.listed(),
            "sample_rate": RATE,
        }
    )


def request_id(request: dict) -> int:
    value = request.get("id")
    if isinstance(value, bool) or not isinstance(value, int) or value < 1:
        raise EngineError("bad_request", "id must be a positive integer")
    return value


def speak_job(request: dict, done: threading.Event) -> None:
    try:
        request_id(request)
        text = request.get("text")
        if not isinstance(text, str) or not text.strip():
            raise EngineError("bad_text", "a speak needs text")
        if len(text) > MAX_TEXT:
            raise EngineError("too_long", f"text must be at most {MAX_TEXT} characters")
        voice = request.get("voice") or ""
        if not isinstance(voice, str):
            raise EngineError("bad_voice", "voice must be a string")
        with ENGINE.lock:
            pcm16, rate = ENGINE.speak(text.strip(), voice)
        reply(
            {
                "op": "speak",
                "id": request["id"],
                "pcm16": base64.b64encode(pcm16).decode("ascii"),
                "sample_rate": rate,
            }
        )
    except EngineError as error:
        reply({"op": "error", "id": request.get("id"), "code": error.code, "message": str(error)})
    except Exception as error:
        reply({"op": "error", "id": request.get("id"), "code": "engine_error", "message": str(error)})
    finally:
        done.set()


def main() -> None:
    hello()
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            request = json.loads(line)
        except Exception:
            reply({"op": "error", "code": "bad_json", "message": "the request is not valid JSON"})
            continue
        if not isinstance(request, dict):
            reply({"op": "error", "code": "bad_request", "message": "the request must be an object"})
            continue
        op = request.get("op")
        if op == "bye":
            reply({"op": "bye"})
            return
        if op != "speak":
            reply({"op": "error", "code": "bad_op", "message": f"unknown op {op}"})
            continue
        done = threading.Event()
        worker = threading.Thread(target=speak_job, args=(request, done), daemon=True)
        worker.start()
        while not done.wait(BUSY_WAIT):
            reply({"op": "busy", "id": request.get("id"), "phase": "speaking"})


if __name__ == "__main__":
    main()
