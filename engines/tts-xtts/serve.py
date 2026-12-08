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
LICENCE = "CPML, non commercial weights and output"
LANGUAGES = {
    "en": "en",
    "es": "es",
    "fr": "fr",
    "de": "de",
    "it": "it",
    "pt": "pt",
    "pl": "pl",
    "tr": "tr",
    "ru": "ru",
    "nl": "nl",
    "cs": "cs",
    "ar": "ar",
    "zh": "zh-cn",
    "hu": "hu",
    "ko": "ko",
    "ja": "ja",
    "hi": "hi",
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
            if not reference or not os.path.isfile(reference):
                continue
            self.voices[entry["id"]] = (os.path.dirname(path), language, reference)

    def listed(self) -> list:
        return [
            {"id": voice, "language": language, "installed": True, "cloned": True}
            for voice, (_, language, _) in sorted(self.voices.items())
        ]

    def load(self, voice: str):
        held = self.voices.get(voice)
        if held is None:
            known = ", ".join(sorted(self.voices)) or "none"
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; installed voices: {known}",
            )
        if held[0] not in self.models:
            if not os.path.isfile(os.path.join(held[0], "config.json")):
                raise EngineError(
                    "voice_unreadable",
                    f"the XTTS folder {held[0]} has no config.json, so the weights are not complete",
                )
            with contextlib.redirect_stdout(sys.stderr):
                try:
                    from TTS.api import TTS
                except Exception as error:
                    raise EngineError(
                        "xtts_missing", f"coqui-tts is not installed: {error}"
                    )
                try:
                    self.models[held[0]] = TTS(
                        model_path=held[0],
                        config_path=os.path.join(held[0], "config.json"),
                    ).to("cpu")
                except Exception as error:
                    raise EngineError("voice_unreadable", f"cannot load {voice}: {error}")
        return LANGUAGES[held[1]]

    def speak(self, text: str, voice: str, speed: float):
        code = self.load(voice)
        reference = self.voices[voice][2]
        model = self.models[self.voices[voice][0]]
        with contextlib.redirect_stdout(sys.stderr):
            samples = model.tts(text=text, speaker_wav=reference, language=code)
            rate = int(model.synthesizer.output_sample_rate)
        pcm16 = b"".join(
            max(-32768, min(32767, int(round(float(sample) * 32767)))).to_bytes(2, "little", signed=True)
            for sample in samples
        )
        return pcm16, rate


def speak_job(
    engine: Engine, request_id: int, text: str, voice: str, speed: float, done: threading.Event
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
            "the xtts engine refuses a speed other than 1.0 until one is measured",
        )
    return float(speed)


def main() -> int:
    engine = Engine()
    detail = None
    if not engine.directory:
        detail = "PARLO_TTS_MODELS_DIR is not set, so no reference can be loaded"
    elif not os.path.isdir(engine.directory):
        detail = f"the voice folder {engine.directory} does not exist"
    elif not engine.voices:
        detail = f"no cloned voice is declared in {engine.directory}"
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "xtts",
            "licence": LICENCE,
            "voices": engine.listed(),
            "capabilities": ["speak", "clone"],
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
