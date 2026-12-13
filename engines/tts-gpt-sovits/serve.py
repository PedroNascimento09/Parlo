# SPDX-License-Identifier: AGPL-3.0-only
import base64
import contextlib
import io
import json
import os
import sys
import threading
import urllib.error
import urllib.request
import wave

PROTOCOL = 1
RATE = 32_000
MAX_TEXT = 1_500
BUSY_WAIT = 2.0
VOICE = "voice-gpt-sovits-clone"
DEFAULT_LANGUAGE = "en"
DEFAULT_ENDPOINT = "http://127.0.0.1:9880"
LANGUAGES = ("zh", "en", "ja", "ko", "yue")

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
    return os.path.join(models_dir(), "gpt-sovits") if models_dir() else ""


def endpoint() -> str:
    return (os.environ.get("GPT_SOVITS_URL") or DEFAULT_ENDPOINT).rstrip("/")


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
                entry.get("prompt_text") or "",
                entry.get("prompt_language") or (languages[0] if languages else DEFAULT_LANGUAGE),
            )

    def listed(self) -> list:
        return [
            {
                "id": voice,
                "language": held[2],
                "installed": True,
                "cloned": True,
            }
            for voice, held in sorted(self.voices.items())
        ]

    def capabilities(self) -> list:
        return ["speak", "clone"]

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
                f"GPT-SoVITS reads no {asked}; it reads {known}",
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

    def speak(self, text: str, voice: str, language: str, speed):
        reference, prompt_text, prompt_language = self.voice(voice)
        body = {
            "text": text,
            "text_lang": language,
            "ref_audio_path": reference,
            "prompt_text": prompt_text,
            "prompt_lang": prompt_language,
            "text_split_method": "cut0",
            "streaming_mode": False,
            "media_type": "wav",
        }
        if speed is not None:
            body["speed_factor"] = speed
        request = urllib.request.Request(
            endpoint() + "/tts",
            json.dumps(body).encode("utf-8"),
            {"Content-Type": "application/json"},
        )
        try:
            with urllib.request.urlopen(request, timeout=600) as answer:
                raw = answer.read()
        except urllib.error.HTTPError as error:
            detail = error.read().decode("utf-8", "replace")[:400]
            raise EngineError("engine_error", f"GPT-SoVITS refused the text: {detail}")
        except Exception as error:
            raise EngineError(
                "server_missing",
                "the GPT-SoVITS server is not reachable at "
                f"{endpoint()}: start it with python api_v2.py -a 127.0.0.1 -p 9880 "
                f"-c GPT_SoVITS/configs/tts_infer.yaml ({error})",
            )
        try:
            with wave.open(io.BytesIO(raw), "rb") as audio:
                rate = audio.getframerate()
                frames = audio.readframes(audio.getnframes())
        except Exception as error:
            raise EngineError("bad_audio", f"GPT-SoVITS returned unreadable audio: {error}")
        if rate <= 0:
            raise EngineError("bad_rate", "GPT-SoVITS returned no sample rate")
        return frames, rate


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "gpt-sovits",
            "id": "gpt-sovits",
            "name": "GPT-SoVITS",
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
        speed = request.get("speed")
        if speed is not None and not isinstance(speed, (int, float)):
            raise EngineError("bad_speed", "speed must be a number")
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
