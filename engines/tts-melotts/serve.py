# SPDX-License-Identifier: AGPL-3.0-only
import base64
import json
import os
import sys
import tempfile
import threading
import wave

PROTOCOL = 1
RATE = 44_100
MAX_TEXT = 1_500
BUSY_WAIT = 2.0
VOICE = "voice-melotts-multi"
LANGUAGES = {
    "en": "EN",
    "es": "ES",
    "fr": "FR",
    "zh": "ZH",
    "ja": "JP",
    "ko": "KR",
}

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
    return os.path.join(models_dir(), "melotts") if models_dir() else ""


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.models = {}

    def listed(self) -> list:
        if not self.installed():
            return []
        return [{"id": VOICE, "language": "en", "installed": True}]

    def capabilities(self) -> list:
        return ["speak"]

    def installed(self) -> bool:
        return os.path.isdir(folder()) and bool(os.listdir(folder()))

    def language(self, asked) -> str:
        if asked is None or asked == "":
            return "en"
        if not isinstance(asked, str):
            raise EngineError("bad_language", "language must be an ISO code")
        language = asked.strip().lower().replace("_", "-").split("-")[0]
        if language not in LANGUAGES:
            known = ", ".join(LANGUAGES)
            raise EngineError(
                "bad_language",
                f"MeloTTS reads no {asked}; it reads {known}",
            )
        return language

    def loaded(self, language: str):
        held = self.models.get(language)
        if held is not None:
            return held
        try:
            from melo.api import TTS
        except Exception as error:
            raise EngineError(
                "melotts_missing",
                "MeloTTS is not installed: pip install git+https://github.com/myshell-ai/MeloTTS.git "
                f"and run python -m unidic download, then try again ({error})",
            )
        code = LANGUAGES[language]
        options = {}
        config = os.path.join(folder(), code.lower(), "config.json")
        checkpoint = os.path.join(folder(), code.lower(), "checkpoint.pth")
        if os.path.isfile(config) and os.path.isfile(checkpoint):
            options = {"config_path": config, "ckpt_path": checkpoint}
        try:
            model = TTS(language=code, device="auto", **options)
        except Exception as error:
            raise EngineError("voice_unreadable", f"cannot load MeloTTS {code}: {error}")
        self.models[language] = model
        return model

    def speaker(self, model) -> int:
        ids = model.hps.data.spk2id
        if "EN-Default" in ids:
            return ids["EN-Default"]
        return ids[sorted(ids)[0]]

    def speak(self, text: str, voice: str, language: str, speed: float):
        if voice != VOICE:
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; it reads {VOICE}",
            )
        model = self.loaded(language)
        with tempfile.TemporaryDirectory(prefix="parlo-melotts-") as scratch:
            target = os.path.join(scratch, "out.wav")
            model.tts_to_file(
                text,
                self.speaker(model),
                target,
                speed=speed,
                quiet=True,
            )
            if not os.path.isfile(target):
                raise EngineError("engine_error", "MeloTTS wrote no audio")
            with wave.open(target, "rb") as audio:
                rate = audio.getframerate()
                frames = audio.readframes(audio.getnframes())
        if rate <= 0:
            raise EngineError("bad_rate", "MeloTTS returned no sample rate")
        return frames, rate


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "melotts",
            "id": "melotts",
            "name": "MeloTTS",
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


def speed_of(request: dict) -> float:
    speed = request.get("speed", 1.0)
    if speed is None:
        return 1.0
    if isinstance(speed, bool) or not isinstance(speed, (int, float)):
        raise EngineError("bad_speed", "speed must be a number between 0.5 and 2.0")
    speed = float(speed)
    if not 0.5 <= speed <= 2.0:
        raise EngineError("bad_speed", "speed must be a number between 0.5 and 2.0")
    return speed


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
        speed = speed_of(request)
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
