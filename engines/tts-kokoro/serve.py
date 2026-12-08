# SPDX-License-Identifier: AGPL-3.0-only
import base64
import json
import math
import os
import sys
import threading

PROTOCOL = 1
MAX_TEXT = 4_000
MAX_SPEED = 2.0
MIN_SPEED = 0.5
BUSY_WAIT = 2.0
BASE_SPEED_VAR = "PARLO_TTS_SPEED"


def base_speed() -> float:
    """The pace the engine reads at when a request asks for none."""
    raw = os.environ.get(BASE_SPEED_VAR)
    if raw is None or not raw.strip():
        return 1.0
    try:
        value = float(raw)
    except ValueError:
        value = math.nan
    if not math.isfinite(value) or not MIN_SPEED <= value <= MAX_SPEED:
        print(
            f"{BASE_SPEED_VAR}={raw} is not a pace between {MIN_SPEED} and {MAX_SPEED};"
            " reading at 1.0",
            file=sys.stderr,
            flush=True,
        )
        return 1.0
    return value


def pace_of(request: dict) -> float:
    """The pace of one request: its factor over the engine's base, in range."""
    pace = base_speed()
    requested = request.get("speed")
    if requested is not None:
        pace *= float(requested)
    return min(max(pace, MIN_SPEED), MAX_SPEED)


VOICE_PACK = "voices-v1.0.bin"

SPEAKER_LANGUAGES = {
    "a": "en-us",
    "b": "en-gb",
    "e": "es",
    "f": "fr-fr",
    "h": "hi",
    "i": "it",
    "j": "ja",
    "p": "pt-br",
    "z": "cmn",
}

LANGUAGE_CODES = {
    "en": "en-us",
    "es": "es",
    "fr": "fr-fr",
    "hi": "hi",
    "it": "it",
    "ja": "ja",
    "pt": "pt-br",
    "zh": "cmn",
}

DEFAULT_SPEAKER = {
    "en-us": "af_heart",
    "en-gb": "bf_alice",
    "es": "ef_dora",
    "fr-fr": "ff_siwis",
    "hi": "hf_alpha",
    "it": "if_sara",
    "ja": "jf_alpha",
    "pt-br": "pf_dora",
    "cmn": "zf_xiaobei",
}

sys.stdin.reconfigure(encoding="utf-8", errors="replace")
sys.stdout.reconfigure(encoding="utf-8", errors="replace")

write_lock = threading.Lock()


def reply(payload: dict) -> None:
    with write_lock:
        sys.stdout.write(json.dumps(payload) + "\n")
        sys.stdout.flush()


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


def language_of(entry: dict):
    speaker = str(entry.get("speaker") or "").strip()
    languages = entry.get("languages") or []
    language = languages[0] if languages else ""
    if speaker:
        code = SPEAKER_LANGUAGES.get(speaker[:1])
    else:
        code = LANGUAGE_CODES.get(language)
        speaker = DEFAULT_SPEAKER.get(code or "", "")
    if not code or not speaker:
        return None
    return language or code, code, speaker


class Engine:
    def __init__(self) -> None:
        self.directory = os.environ.get("PARLO_TTS_MODELS_DIR") or ""
        self.voices = {}
        self.model = None
        self.synthesize_lock = threading.Lock()
        self._scan()

    def _scan(self) -> None:
        if not self.directory or not os.path.isdir(self.directory):
            return
        for entry in declared():
            held = language_of(entry)
            if held is None:
                continue
            path = os.path.join(self.directory, entry["file"])
            if os.path.isfile(path):
                self.voices[entry["id"]] = (path,) + held

    def listed(self) -> list:
        return [
            {"id": voice, "language": held[1], "speaker": held[3], "installed": True}
            for voice, held in sorted(self.voices.items())
        ]

    def load(self, voice: str):
        held = self.voices.get(voice)
        if held is None:
            known = ", ".join(sorted(self.voices)) or "none"
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; installed voices: {known}",
            )
        if self.model is None:
            pack = os.path.join(self.directory, VOICE_PACK)
            if not os.path.isfile(pack):
                raise EngineError(
                    "voice_pack_missing",
                    f"the Kokoro voice pack is missing at {pack}",
                )
            try:
                from kokoro_onnx import Kokoro
            except Exception as error:
                raise EngineError("kokoro_missing", f"kokoro-onnx is not installed: {error}")
            try:
                self.model = Kokoro(held[0], pack)
            except Exception as error:
                raise EngineError("voice_unreadable", f"cannot load {voice}: {error}")
        return held[2], held[3]

    def speak(self, text: str, voice: str, pace: float):
        code, speaker = self.load(voice)
        samples, rate = self.model.create(
            text,
            voice=speaker,
            speed=pace,
            lang=code,
        )
        pcm16 = (samples * 32767).clip(-32768, 32767).astype("<i2").tobytes()
        return pcm16, int(rate)


def speak_job(
    engine: Engine, request_id: int, text: str, voice: str, pace: float, done: threading.Event
) -> None:
    try:
        with engine.synthesize_lock:
            pcm16, rate = engine.speak(text, voice, pace)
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


def main() -> int:
    engine = Engine()
    detail = None
    if not engine.directory:
        detail = "PARLO_TTS_MODELS_DIR is not set, so no voice can be loaded"
    elif not os.path.isdir(engine.directory):
        detail = f"the voice folder {engine.directory} does not exist"
    elif not engine.voices:
        detail = f"no voice model is installed in {engine.directory}"
    elif not os.path.isfile(os.path.join(engine.directory, VOICE_PACK)):
        detail = f"the voice pack {VOICE_PACK} is missing from {engine.directory}"
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "kokoro",
            "voices": engine.listed(),
            "capabilities": ["speak"],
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
            speed = request.get("speed")
            if (
                speed is not None
                and (
                    isinstance(speed, bool)
                    or not isinstance(speed, (int, float))
                    or not math.isfinite(speed)
                    or not MIN_SPEED <= float(speed) <= MAX_SPEED
                )
            ):
                raise EngineError("bad_speed", "speed must be a number between 0.5 and 2.0")
            pace = pace_of(request)
            if not done.is_set():
                done.wait(timeout=BUSY_WAIT)
            if not done.is_set():
                raise EngineError("busy", "the engine is still speaking the previous request")
            engine.load(voice)
            done = threading.Event()
            worker = threading.Thread(
                target=speak_job,
                args=(engine, request["id"], text, voice, pace, done),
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
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
