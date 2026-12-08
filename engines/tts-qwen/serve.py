# SPDX-License-Identifier: AGPL-3.0-only
import base64
import contextlib
import json
import math
import os
import sys
import threading

PROTOCOL = 1
MAX_TEXT = 400
MAX_SPEED = 2.0
MIN_SPEED = 0.5
BUSY_WAIT = 2.0
SAMPLE_RATE = 24000
LANGUAGES = {
    "zh": "Chinese",
    "en": "English",
    "ja": "Japanese",
    "ko": "Korean",
    "de": "German",
    "fr": "French",
    "ru": "Russian",
    "pt": "Portuguese",
    "es": "Spanish",
    "it": "Italian",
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


def declared() -> list:
    raw = os.environ.get("PARLO_TTS_MODELS")
    if not raw:
        return []
    try:
        entries = json.loads(raw)
    except json.JSONDecodeError:
        return []
    if not isinstance(entries, list):
        return []
    return [entry for entry in entries if isinstance(entry, dict) and entry.get("id") and entry.get("file")]


def device() -> tuple:
    import torch

    if torch.cuda.is_available():
        return ("cuda:0", torch.bfloat16)
    return ("cpu", torch.float32)


class Engine:
    def __init__(self) -> None:
        self.directory = os.environ.get("PARLO_TTS_MODELS_DIR") or ""
        self.voices = {}
        self.models = {}
        self.synthesize_lock = threading.Lock()
        self._scan()

    def _scan(self) -> None:
        if not self.directory or not os.path.isdir(self.directory):
            return
        for entry in declared():
            languages = entry.get("languages") or []
            language = languages[0] if languages else ""
            if language not in LANGUAGES:
                continue
            path = os.path.join(self.directory, entry["file"])
            if not os.path.isfile(path):
                continue
            reference = entry.get("reference") or ""
            if reference and not os.path.isfile(reference):
                continue
            self.voices[entry["id"]] = (
                os.path.dirname(path),
                language,
                str(entry.get("speaker") or ""),
                reference,
            )

    def listed(self) -> list:
        return [
            {
                "id": voice,
                "language": language,
                "installed": True,
                "cloned": bool(reference),
            }
            for voice, (_, language, _, reference) in sorted(self.voices.items())
        ]

    def capabilities(self) -> list:
        offered = ["speak"]
        if any(reference for _, _, _, reference in self.voices.values()):
            offered.append("clone")
        return offered

    def load(self, voice: str):
        held = self.voices.get(voice)
        if held is None:
            known = ", ".join(sorted(self.voices)) or "none"
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; installed voices: {known}",
            )
        folder = held[0]
        if folder not in self.models:
            with contextlib.redirect_stdout(sys.stderr):
                try:
                    from qwen_tts import Qwen3TTSModel
                except Exception as error:
                    raise EngineError("qwen_missing", f"qwen-tts is not installed: {error}")
                where, dtype = device()
                try:
                    self.models[folder] = Qwen3TTSModel.from_pretrained(
                        folder, device_map=where, dtype=dtype
                    )
                except Exception as error:
                    raise EngineError("voice_unreadable", f"cannot load {voice}: {error}")
        return self.models[folder]

    def speak(self, text: str, voice: str, speed: float):
        model = self.load(voice)
        _, code, speaker, reference = self.voices[voice]
        language = LANGUAGES[code]
        with contextlib.redirect_stdout(sys.stderr):
            if speaker:
                wavs, rate = model.generate_custom_voice(
                    text=text, language=language, speaker=speaker
                )
            else:
                if not reference:
                    raise EngineError(
                        "reference_required",
                        f"{voice} has no preset speaker, so it needs a reference recording to clone",
                    )
                wavs, rate = model.generate_voice_clone(
                    text=text,
                    language=language,
                    ref_audio=reference,
                    x_vector_only_mode=True,
                )
        samples = wavs[0]
        pcm16 = (samples * 32767).clip(-32768, 32767).astype("<i2").tobytes()
        return pcm16, int(rate or SAMPLE_RATE)


def speak_job(
    engine: Engine,
    request_id: int,
    text: str,
    voice: str,
    speed: float,
    done: threading.Event,
) -> None:
    try:
        with engine.synthesize_lock:
            pcm16, rate = engine.speak(text, voice, speed)
        reply(
            {
                "op": "speak",
                "id": request_id,
                "voice": voice,
                "pcm16": base64.b64encode(pcm16).decode("ascii"),
                "sample_rate": rate,
            }
        )
    except EngineError as error:
        reply({"op": "error", "id": request_id, "code": error.code, "message": str(error)})
    except Exception as error:
        reply({"op": "error", "id": request_id, "code": "engine_error", "message": str(error)})
    finally:
        done.set()


def request_id(request: dict):
    value = request.get("id")
    if isinstance(value, bool) or not isinstance(value, int) or value < 1:
        raise EngineError("bad_request", "id must be a positive integer")
    return value


def speed_of(request: dict) -> float:
    speed = request.get("speed", 1.0)
    if speed is None:
        return 1.0
    if (
        isinstance(speed, bool)
        or not isinstance(speed, (int, float))
        or not math.isfinite(speed)
        or not MIN_SPEED <= float(speed) <= MAX_SPEED
    ):
        raise EngineError("bad_speed", "speed must be a number between 0.5 and 2.0")
    if abs(float(speed) - 1.0) > 1e-6:
        raise EngineError(
            "unsupported_speed",
            "the qwen3 engine has no speed control, so it refuses a speed other than 1.0",
        )
    return float(speed)


def main() -> int:
    engine = Engine()
    detail = None
    if not engine.directory:
        detail = "PARLO_TTS_MODELS_DIR is not set, so no voice can be loaded"
    elif not os.path.isdir(engine.directory):
        detail = f"the voice folder {engine.directory} does not exist"
    elif not engine.voices:
        detail = f"no voice model is installed in {engine.directory}"
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "qwen3",
            "voices": engine.listed(),
            "capabilities": engine.capabilities(),
            "detail": detail,
        }
    )

    worker = None
    done = threading.Event()
    done.set()
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            request = json.loads(line)
        except json.JSONDecodeError:
            reply({"op": "error", "code": "bad_json", "message": "the request is not valid JSON"})
            continue
        if not isinstance(request, dict):
            reply({"op": "error", "code": "bad_request", "message": "the request must be an object"})
            continue
        op = request.get("op")
        try:
            if op == "bye":
                if worker is not None and worker.is_alive():
                    worker.join(timeout=30)
                reply({"op": "bye"})
                return 0
            if op == "cancel":
                request_id(request)
                reply({"op": "cancelled", "id": request["id"], "running": True})
                continue
            if op != "speak":
                raise EngineError("unknown_op", f"unknown op: {op}")
            request_id(request)
            text = request.get("text")
            if not isinstance(text, str) or not text.strip():
                raise EngineError("bad_text", "text must be a non empty string")
            if len(text) > MAX_TEXT:
                raise EngineError("text_too_long", f"text is longer than {MAX_TEXT} characters")
            voice = request.get("voice")
            if not isinstance(voice, str) or not voice:
                raise EngineError("bad_voice", "voice must be a non empty string")
            speed = speed_of(request)
            if not done.is_set():
                done.wait(timeout=BUSY_WAIT)
            if not done.is_set():
                raise EngineError("busy", "the engine is still speaking the previous request")
            engine.load(voice)
            done = threading.Event()
            worker = threading.Thread(
                target=speak_job,
                args=(engine, request["id"], text, voice, speed, done),
                daemon=True,
            )
            worker.start()
            continue
        except EngineError as error:
            reply(
                {
                    "op": "error",
                    "id": request.get("id") if isinstance(request.get("id"), int) else None,
                    "code": error.code,
                    "message": str(error),
                }
            )
            continue
    if worker is not None and worker.is_alive():
        worker.join(timeout=30)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
