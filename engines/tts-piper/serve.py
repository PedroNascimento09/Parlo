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



def read_utf8(stream) -> None:
    """A stream that cannot be re-encoded is left alone rather than crashing:
    the engine still speaks when its stdin is a pipe the test harness owns."""
    try:
        stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass


read_utf8(sys.stdin)
read_utf8(sys.stdout)

write_lock = threading.Lock()
cancel_lock = threading.Lock()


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


class Engine:
    def __init__(self) -> None:
        self.directory = os.environ.get("PARLO_TTS_MODELS_DIR") or os.environ.get("PARLO_PIPER_VOICES") or ""
        self.voices = {}
        self.loaded = {}
        self.synthesize_lock = threading.Lock()
        self.cancelled = set()
        self._scan()

    def _scan(self) -> None:
        if not self.directory or not os.path.isdir(self.directory):
            return
        for entry in declared():
            name = entry["file"]
            if not name.endswith(".onnx"):
                continue
            path = os.path.join(self.directory, name)
            if os.path.isfile(path):
                languages = entry.get("languages") or []
                self.voices[entry["id"]] = (path, languages[0] if languages else "und")

    def listed(self) -> list:
        return [
            {"id": voice, "language": language, "installed": True}
            for voice, (_, language) in sorted(self.voices.items())
        ]

    def load(self, voice: str):
        if voice in self.loaded:
            return self.loaded[voice]
        held = self.voices.get(voice)
        if held is None:
            known = ", ".join(sorted(self.voices)) or "none"
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; installed voices: {known}",
            )
        try:
            from piper import PiperVoice
        except Exception as error:
            raise EngineError("piper_missing", f"piper is not installed: {error}")
        try:
            model = PiperVoice.load(held[0])
        except Exception as error:
            raise EngineError("voice_unreadable", f"cannot load {voice}: {error}")
        self.loaded[voice] = model
        return model

    def is_cancelled(self, request_id: int) -> bool:
        with cancel_lock:
            return request_id in self.cancelled

    def speak(self, request_id: int, text: str, voice: str, pace: float | None):
        model = self.load(voice)
        # No pace is the engine's own, not a request to build a speed config.
        if pace is None or pace == 1.0:
            frames = model.synthesize(text)
        else:
            from piper import SynthesisConfig

            frames = model.synthesize(
                text, syn_config=SynthesisConfig(length_scale=1.0 / pace)
            )
        rate = int(model.config.sample_rate)
        audio = bytearray()
        for chunk in frames:
            if self.is_cancelled(request_id):
                with cancel_lock:
                    self.cancelled.discard(request_id)
                raise EngineError("cancelled", "the request was cancelled")
            rate = int(chunk.sample_rate)
            audio.extend(chunk.audio_int16_bytes)
        return bytes(audio), rate


def speak_job(
    engine: Engine, request_id: int, text: str, voice: str, pace: float, done: threading.Event
) -> None:
    try:
        with engine.synthesize_lock:
            pcm16, rate = engine.speak(request_id, text, voice, pace)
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
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "piper",
            "voices": engine.listed(),
            "capabilities": ["speak", "cancel"],
            "detail": detail,
        }
    )

    worker = None
    pending = None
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
                if worker is not None and worker.is_alive() and pending is not None:
                    with cancel_lock:
                        engine.cancelled.add(pending)
                    worker.join(timeout=5)
                reply({"op": "bye"})
                return 0
            if op == "cancel":
                request_id(request)
                with cancel_lock:
                    engine.cancelled.add(request["id"])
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
            pending = request["id"]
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
