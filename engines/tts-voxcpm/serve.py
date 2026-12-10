# SPDX-License-Identifier: AGPL-3.0-only
"""VoxCPM2 as a Parlo speech engine: one voice, built from words.

VoxCPM2 designs a voice from a natural-language description placed in
parentheses before the text, with no reference audio. That is what this engine
offers, so its `hello` declares the `design` capability and no voices: asking
it for a voice by id is a mistake the client never makes, and would be refused
here. Weights and runtime are Apache-2.0, so the engine is offered as
commercial; no package, no engine.
"""

import base64
import contextlib
import json
import math
import os
import sys
import threading

import numpy as np

PROTOCOL = 1
MAX_TEXT = 1_500
MAX_DESIGN = 600
MAX_SPEED = 2.0
MIN_SPEED = 0.5
BUSY_WAIT = 2.0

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
    return [entry for entry in entries if isinstance(entry, dict)]


class Engine:
    def __init__(self) -> None:
        self.directory = os.environ.get("PARLO_TTS_MODELS_DIR") or ""
        self.model = None
        self.model_folder = ""
        self.synthesize_lock = threading.Lock()
        self.references = {}
        for entry in declared():
            reference = entry.get("reference") or ""
            if reference and os.path.isfile(reference):
                self.references[entry["id"]] = reference

    def folder(self) -> str:
        if self.directory:
            return os.path.join(self.directory, "voxcpm")
        for entry in declared():
            file = entry.get("file") or ""
            if file:
                return os.path.dirname(file) or "."
        raise EngineError(
            "no_model_folder",
            "VoxCPM2 weights are not in the models folder; run parlo voice setup voxcpm",
        )

    def load(self):
        if self.model is not None:
            return self.model
        with contextlib.redirect_stdout(sys.stderr):
            try:
                from voxcpm import VoxCPM
            except Exception as error:
                raise EngineError(
                    "voxcpm_missing", f"voxcpm is not installed: {error}"
                )
            try:
                self.model = VoxCPM.from_pretrained(self.folder(), load_denoiser=False)
            except Exception as error:
                raise EngineError("voice_unreadable", f"cannot load VoxCPM2: {error}")
            self.model_folder = self.folder()
        return self.model

    def capabilities(self) -> list:
        return ["speak", "design", "clone"]

    def listed(self) -> list:
        return [
            {"id": voice, "installed": True, "cloned": True}
            for voice in sorted(self.references)
        ]

    def rate(self) -> int:
        model = self.load()
        return int(getattr(model, "tts_model", model).sample_rate)

    def speak(self, text: str, design: str, reference: str = ""):
        model = self.load()
        with contextlib.redirect_stdout(sys.stderr):
            if reference:
                audio = model.generate(
                    text=text,
                    reference_wav_path=reference,
                    cfg_value=2.0,
                    inference_timesteps=10,
                )
            else:
                audio = model.generate(
                    text=f"({design}){text}",
                    cfg_value=2.0,
                    inference_timesteps=10,
                )
        samples = np.asarray(audio, dtype=np.float32).reshape(-1)
        pcm16 = (samples.clip(-1.0, 1.0) * 32767).astype("<i2").tobytes()
        return pcm16, self.rate()


def speak_job(engine: Engine, request_id: int, text: str, design: str, reference: str, done) -> None:
    try:
        with engine.synthesize_lock:
            pcm16, rate = engine.speak(text, design, reference)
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


def speed_of(request: dict) -> float:
    speed = request.get("speed", 1.0)
    if speed is None:
        return 1.0
    if (
        isinstance(speed, bool)
        or not isinstance(speed, (int, float))
        or not math.isfinite(float(speed))
        or not MIN_SPEED <= float(speed) <= MAX_SPEED
    ):
        raise EngineError("bad_speed", "speed must be a number between 0.5 and 2.0")
    if abs(float(speed) - 1.0) > 1e-6:
        raise EngineError(
            "unsupported_speed",
            "VoxCPM2 has no pace of its own, so it refuses a speed other than 1.0",
        )
    return float(speed)


def design_of(request: dict, reference: bool) -> str:
    design = request.get("design")
    if reference:
        if design is None:
            return ""
        if not isinstance(design, str):
            raise EngineError("bad_design", "design must be a string")
        design = design.strip()
        if len(design) > MAX_DESIGN:
            raise EngineError("design_too_long", f"design is longer than {MAX_DESIGN} characters")
        return design
    if not isinstance(design, str) or not design.strip():
        raise EngineError(
            "bad_design",
            "this engine builds its voice from a description or a reference, so a speak needs one",
        )
    design = design.strip()
    if len(design) > MAX_DESIGN:
        raise EngineError("design_too_long", f"design is longer than {MAX_DESIGN} characters")
    return design


def main() -> int:
    engine = Engine()
    detail = None
    try:
        import voxcpm  # noqa: F401
    except Exception:
        detail = "the voxcpm package is not installed, so no voice can be designed"
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "voxcpm",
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
            voice = request.get("voice") or ""
            if not isinstance(voice, str):
                raise EngineError("bad_voice", "voice must be a string")
            reference = engine.references.get(voice, "")
            if voice and voice not in engine.references:
                known = ", ".join(["", *sorted(engine.references)]).strip()
                raise EngineError(
                    "unknown_voice",
                    f"the engine has no reference recording named {voice}; known voices: {known or 'none'}",
                )
            design = design_of(request, bool(reference))
            speed_of(request)
            if not done.is_set():
                done.wait(timeout=BUSY_WAIT)
            if not done.is_set():
                raise EngineError("busy", "the engine is still speaking the previous request")
            engine.load()
            done = threading.Event()
            worker = threading.Thread(
                target=speak_job,
                args=(engine, request["id"], text.strip(), design, reference, done),
                daemon=True,
            )
            worker.start()
        except EngineError as error:
            reply({"op": "error", "code": error.code, "message": str(error)})
            if op == "speak":
                done.set()


if __name__ == "__main__":
    raise SystemExit(main())
