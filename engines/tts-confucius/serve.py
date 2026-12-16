# SPDX-License-Identifier: AGPL-3.0-only
import base64
import contextlib
import json
import os
import subprocess
import sys
import tempfile
import threading
import wave

HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)

PROTOCOL = 1
RATE = 22_050
MAX_TEXT = 1_500
BUSY_WAIT = 2.0
MODULE = "confuciustts.cli.inference"
CONFIG = "config/inference_config.yaml"
VOICE = "voice-confucius-clone"
DEFAULT_LANGUAGE = "en"
LANGUAGES = (
    "zh", "en", "ja", "ko", "de", "fr", "es", "id", "it", "th", "pt", "ru", "ms", "vi",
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
    return os.path.join(models_dir(), "confucius") if models_dir() else ""


def declared() -> list:
    path = os.path.join(folder(), "voices.json")
    if not os.path.isfile(path):
        return []
    with contextlib.suppress(Exception):
        with open(path, encoding="utf-8") as handle:
            return json.load(handle) or []
    return []


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.voices = {}
        for entry in declared():
            reference = entry.get("reference") or ""
            if not reference or not os.path.isfile(reference):
                continue
            languages = entry.get("languages") or []
            self.voices[entry["id"]] = (
                reference,
                languages[0] if languages else DEFAULT_LANGUAGE,
            )

    def listed(self) -> list:
        return [
            {"id": voice, "language": held[1], "installed": True, "cloned": True}
            for voice, held in sorted(self.voices.items())
        ]

    def capabilities(self) -> list:
        return ["speak", "clone"]

    def config(self) -> str:
        path = os.path.join(folder(), CONFIG)
        if not os.path.isfile(path):
            raise EngineError(
                "confucius_missing",
                "Confucius4-TTS is not installed: clone "
                "https://github.com/netease-youdao/Confucius4-TTS into "
                f"{folder()}, install its requirements, and download its weights in "
                "Models, then try again",
            )
        return path

    def weights(self) -> str:
        if folder() and os.path.isdir(folder()) and os.listdir(folder()):
            return folder()
        raise EngineError(
            "weights_missing",
            f"the Confucius4-TTS weights folder {folder()} is not installed; download "
            "them in Models and try again",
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
                f"Confucius4-TTS reads no {asked}; it reads {known}",
            )
        return language

    def voice(self, asked: str):
        held = self.voices.get(asked)
        if held is None:
            known = ", ".join(sorted(self.voices)) or "none"
            raise EngineError(
                "unknown_voice",
                f"the engine has no reference recording named {asked}; add one to "
                f"{os.path.join(folder(), 'voices.json')} and restart; known voices: {known}",
            )
        return held

    def speak(self, text: str, voice: str, language: str):
        reference, _ = self.voice(voice)
        config = self.config()
        self.weights()
        with tempfile.TemporaryDirectory(prefix="parlo-confucius-") as scratch:
            target = os.path.join(scratch, "out.wav")
            command = [
                sys.executable,
                "-m",
                MODULE,
                "--text",
                text,
                "--lang",
                language,
                "--prompt_wav",
                reference,
                "--output",
                target,
                "--config",
                config,
            ]
            finished = subprocess.run(
                command,
                cwd=folder(),
                capture_output=True,
                text=True,
                encoding="utf-8",
                timeout=900,
                creationflags=HIDDEN,
            )
            if finished.returncode != 0 or not os.path.isfile(target):
                detail = (finished.stderr or finished.stdout or "").strip()
                raise EngineError(
                    "engine_error",
                    f"Confucius4-TTS failed: {detail[:400] or 'no output'}",
                )
            with wave.open(target, "rb") as audio:
                rate = audio.getframerate()
                frames = audio.readframes(audio.getnframes())
        if rate <= 0:
            raise EngineError("bad_rate", "Confucius4-TTS returned no sample rate")
        return frames, rate


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "confucius",
            "id": "confucius",
            "name": "Confucius4-TTS",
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
