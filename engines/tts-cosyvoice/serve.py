# SPDX-License-Identifier: AGPL-3.0-only
"""CosyVoice as a Parlo speech engine: a voice built from a sentence.

CosyVoice-300M-Instruct reads an instruction in words — a role, an emotion, a
pace, a dialect — and speaks in the voice the instruction asks for, with no
reference clip. The engine therefore declares the `design` capability and no
voices, and a `speak` without a design is refused. Weights and runtime are
Apache-2.0; the pace is the model's own, so a factor is passed through.
"""

import base64
import contextlib
import json
import math
import os
import sys
import threading

PROTOCOL = 1
MAX_TEXT = 1_500
MAX_DESIGN = 600
MAX_SPEED = 2.0
MIN_SPEED = 0.5
BUSY_WAIT = 2.0
DEFAULT_MODEL = "CosyVoice-300M-Instruct"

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


class Engine:
    def __init__(self) -> None:
        self.directory = os.environ.get("PARLO_TTS_MODELS_DIR") or ""
        self.model = None
        self.synthesize_lock = threading.Lock()

    def folder(self) -> str:
        if self.directory:
            return self.directory
        return DEFAULT_MODEL

    def load(self):
        if self.model is not None:
            return self.model
        with contextlib.redirect_stdout(sys.stderr):
            try:
                from cosyvoice.cli.cosyvoice import CosyVoice
            except Exception as error:
                raise EngineError(
                    "cosyvoice_missing", f"CosyVoice is not installed: {error}"
                )
            try:
                self.model = CosyVoice(self.folder())
            except Exception as error:
                raise EngineError(
                    "voice_unreadable", f"cannot load CosyVoice from {self.folder()}: {error}"
                )
        return self.model

    def capabilities(self) -> list:
        return ["speak", "design"]

    def rate(self) -> int:
        model = self.load()
        return int(getattr(model, "sample_rate", 22050))

    def speak(self, text: str, design: str, speed: float):
        model = self.load()
        with contextlib.redirect_stdout(sys.stderr):
            pieces = list(
                model.inference_instruct(text, design, stream=False, speed=speed)
            )
        import numpy as np

        chunks = [
            np.asarray(piece["tts_speech"], dtype=np.float32).reshape(-1)
            for piece in pieces
            if isinstance(piece, dict) and "tts_speech" in piece
        ]
        if not chunks:
            raise EngineError("no_audio", "the model returned no speech for that text")
        samples = np.concatenate(chunks)
        pcm16 = (samples.clip(-1.0, 1.0) * 32767).astype("<i2").tobytes()
        return pcm16, self.rate()


def speak_job(engine: Engine, request_id: int, text: str, design: str, speed: float, done) -> None:
    try:
        with engine.synthesize_lock:
            pcm16, rate = engine.speak(text, design, speed)
        reply(
            {
                "op": "speak",
                "id": request_id,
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


def request_id(request: dict) -> int:
    value = request.get("id")
    if isinstance(value, bool) or not isinstance(value, int) or value < 1:
        raise EngineError("bad_request", "id must be a positive integer")
    return value


def number_of(request: dict, name: str) -> float:
    value = request.get(name, 1.0)
    if value is None:
        return 1.0
    if (
        isinstance(value, bool)
        or not isinstance(value, (int, float))
        or not math.isfinite(float(value))
        or not MIN_SPEED <= float(value) <= MAX_SPEED
    ):
        raise EngineError("bad_speed", "speed must be a number between 0.5 and 2.0")
    return float(value)


def design_of(request: dict) -> str:
    design = request.get("design")
    if not isinstance(design, str) or not design.strip():
        raise EngineError(
            "bad_design",
            "this engine builds its voice from an instruction, so a speak needs design",
        )
    design = design.strip()
    if len(design) > MAX_DESIGN:
        raise EngineError("design_too_long", f"design is longer than {MAX_DESIGN} characters")
    return design


def main() -> int:
    engine = Engine()
    detail = None
    try:
        import cosyvoice  # noqa: F401
    except Exception:
        detail = "the CosyVoice package is not installed, so no voice can be designed"
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "cosyvoice",
            "voices": [],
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
            design = design_of(request)
            speed = number_of(request, "speed")
            if not done.is_set():
                done.wait(timeout=BUSY_WAIT)
            if not done.is_set():
                raise EngineError("busy", "the engine is still speaking the previous request")
            engine.load()
            done = threading.Event()
            worker = threading.Thread(
                target=speak_job,
                args=(engine, request["id"], text.strip(), design, speed, done),
                daemon=True,
            )
            worker.start()
        except EngineError as error:
            reply({"op": "error", "code": error.code, "message": str(error)})
            if op == "speak":
                done.set()


if __name__ == "__main__":
    raise SystemExit(main())
