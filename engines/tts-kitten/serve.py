# SPDX-License-Identifier: AGPL-3.0-only
import base64
import json
import os
import sys
import threading

PROTOCOL = 1
RATE = 24_000
MAX_TEXT = 1_500
BUSY_WAIT = 2.0
VOICE = "voice-kitten-mini"
MODEL = "KittenML/kitten-tts-2-mini"
DEFAULT_LANGUAGE = "en"
LANGUAGES = (
    "en", "de", "es", "it", "pt", "ru", "hi", "da", "fi", "fr", "ja", "ko", "nl",
    "sv", "sw", "tr",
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
    return os.path.join(models_dir(), "kitten") if models_dir() else ""


def installed() -> bool:
    return bool(folder()) and os.path.isdir(folder()) and os.listdir(folder())


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.loaded = None

    def listed(self) -> list:
        if not installed():
            return []
        return [{"id": VOICE, "language": DEFAULT_LANGUAGE, "installed": True}]

    def capabilities(self) -> list:
        return ["speak"]

    def library(self):
        try:
            from kittenml import KittenTTS
        except Exception as error:
            raise EngineError(
                "kitten_missing",
                "KittenTTS is not installed: run pip install kittenml and download "
                f"its weights in Models, then try again ({error})",
            )
        if not installed():
            raise EngineError(
                "weights_missing",
                f"the KittenTTS weights folder {folder()} is not installed; download "
                "them in Models and try again",
            )
        if self.loaded is None:
            self.loaded = KittenTTS(folder())
        return self.loaded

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
                f"KittenTTS reads no {asked}; it reads {known}",
            )
        return language

    def pace(self, asked) -> float:
        if asked is None:
            return 1.0
        if isinstance(asked, bool) or not isinstance(asked, (int, float)):
            raise EngineError("bad_speed", "speed must be a number")
        if not 0.5 <= asked <= 2.0:
            raise EngineError("bad_speed", "the speed must be between 0.5 and 2.0")
        return float(asked)

    def speak(self, text: str, voice: str, language: str, speed: float):
        if voice != VOICE:
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; it reads {VOICE}",
            )
        model = self.library()
        import numpy

        audio = model.generate(text, language=language, speed=speed)
        rate = int(getattr(model, "sample_rate", RATE) or RATE)
        pcm = numpy.clip(numpy.asarray(audio, dtype=numpy.float32), -1.0, 1.0)
        return (pcm * 32767.0).astype(numpy.int16).tobytes(), rate


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "kitten",
            "id": "kitten",
            "name": "KittenTTS 2 Mini",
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
        speed = ENGINE.pace(request.get("speed"))
        with ENGINE.lock:
            pcm16, rate = ENGINE.speak(text.strip(), voice, language, speed)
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
