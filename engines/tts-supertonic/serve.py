# SPDX-License-Identifier: AGPL-3.0-only
import base64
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
RATE = 24_000
MAX_TEXT = 1_500
BUSY_WAIT = 2.0
COMMAND = "supertonic"
DEFAULT_LANGUAGE = "en"
VOICE = "voice-supertonic-3"
DEFAULT_PRESET = "M1"
PRESETS = ("m1", "m2", "m3", "m4", "m5", "f1", "f2", "f3", "f4", "f5")
LANGUAGES = (
    "en", "ko", "ja", "ar", "bg", "cs", "da", "de", "el", "es", "et", "fi", "fr",
    "hi", "hr", "hu", "id", "it", "lt", "lv", "nl", "pl", "pt", "ro", "ru", "sk",
    "sl", "sv", "tr", "uk", "vi",
)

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


def models_dir() -> str:
    return os.environ.get("PARLO_TTS_MODELS_DIR") or ""


def folder() -> str:
    return os.path.join(models_dir(), "supertonic") if models_dir() else ""


def installed() -> bool:
    return bool(folder()) and os.path.isdir(folder())


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()

    def listed(self) -> list:
        if not installed():
            return []
        return [{"id": VOICE, "language": DEFAULT_LANGUAGE, "installed": True}]

    def capabilities(self) -> list:
        return ["speak"]

    def program(self) -> str:
        found = shutil.which(COMMAND)
        if found:
            return found
        raise EngineError(
            "supertonic_missing",
            "Supertonic-3 is not installed: run pip install supertonic and download "
            "its weights in Models, then try again",
        )

    def preset(self, voice: str) -> str:
        name = voice.strip().lower()
        if name == VOICE:
            return DEFAULT_PRESET
        for preset in PRESETS:
            if name.endswith("-" + preset) or name.endswith("_" + preset):
                return preset.upper()
        known = ", ".join(preset.upper() for preset in PRESETS)
        raise EngineError(
            "unknown_voice",
            f"the engine has no voice named {voice}; it reads {VOICE} and its "
            f"presets {known}",
        )

    def language(self, asked) -> str:
        if asked is None or asked == "":
            return DEFAULT_LANGUAGE
        if not isinstance(asked, str):
            raise EngineError("bad_language", "language must be an ISO code")
        language = asked.strip().lower().replace("_", "-").split("-")[0]
        if language not in LANGUAGES:
            known = ", ".join(LANGUAGES)
            raise EngineError(
                "bad_language",
                f"Supertonic-3 reads no {asked}; it reads {known}",
            )
        return language

    def speak(self, text: str, voice: str, language: str):
        preset = self.preset(voice)
        if not installed():
            raise EngineError(
                "weights_missing",
                f"the Supertonic-3 weights folder {folder()} is not installed; "
                "download them in Models and try again",
            )
        with tempfile.TemporaryDirectory(prefix="parlo-supertonic-") as scratch:
            target = os.path.join(scratch, "out.wav")
            command = [
                self.program(),
                "tts",
                text,
                "-o",
                target,
                "--voice",
                preset,
                "--lang",
                language,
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
                    f"Supertonic-3 failed: {detail[:400] or 'no output'}",
                )
            with wave.open(target, "rb") as audio:
                rate = audio.getframerate()
                frames = audio.readframes(audio.getnframes())
        if rate <= 0:
            raise EngineError("bad_rate", "Supertonic-3 returned no sample rate")
        return frames, rate


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "supertonic",
            "id": "supertonic",
            "name": "Supertonic-3",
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
        voice = request.get("voice") or VOICE
        if not isinstance(voice, str):
            raise EngineError("bad_voice", "voice must be a string")
        language = ENGINE.language(request.get("language"))
        with ENGINE.lock:
            pcm16, rate = ENGINE.speak(text.strip(), voice, language)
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
