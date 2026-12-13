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
FOLDER = "fish"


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
    return [entry for entry in entries if isinstance(entry, dict) and entry.get("id")]


class Engine:
    def __init__(self) -> None:
        self.directory = os.environ.get("PARLO_TTS_MODELS_DIR") or ""
        self.folder = os.path.join(self.directory, FOLDER) if self.directory else ""
        self.voices = {}
        self.engine = None
        self.synthesize_lock = threading.Lock()
        self._scan()

    def _scan(self) -> None:
        if not self.folder or not os.path.isdir(self.folder):
            return
        for entry in declared():
            reference = entry.get("reference") or ""
            if not reference or not os.path.isfile(reference):
                continue
            languages = entry.get("languages") or []
            self.voices[entry["id"]] = (languages[0] if languages else "", reference)

    def listed(self) -> list:
        return [
            {"id": voice, "language": language, "installed": True, "cloned": True}
            for voice, (language, _) in sorted(self.voices.items())
        ]

    def capabilities(self) -> list:
        return ["speak", "clone"]

    def load(self):
        if self.engine is None:
            with contextlib.redirect_stdout(sys.stderr):
                try:
                    from fish_speech.inference_engine import TTSInferenceEngine
                except Exception as error:
                    raise EngineError("fish_missing", f"fish-speech is not installed: {error}")
                try:
                    self.engine = TTSInferenceEngine(
                        llama_checkpoint_path=os.path.join(self.folder, "model-00001-of-00005.safetensors"),
                        decoder_checkpoint_path=os.path.join(self.folder, "codec.pth"),
                        decoder_config_name="modded_dac_vq",
                        precision="bfloat16",
                    )
                except Exception as error:
                    raise EngineError("voice_unreadable", f"cannot load Fish S2-Pro: {error}")
        return self.engine

    def speak(self, text: str, voice: str, tone: str = ""):
        held = self.voices.get(voice)
        if held is None:
            known = ", ".join(sorted(self.voices)) or "none"
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; installed voices: {known}",
            )
        engine = self.load()
        with open(held[1], "rb") as handle:
            audio = handle.read()
        with contextlib.redirect_stdout(sys.stderr):
            try:
                from fish_speech.utils.schema import ServeTTSRequest
            except Exception as error:
                raise EngineError("fish_missing", f"fish-speech is not installed: {error}")
            request = ServeTTSRequest(
                text=tone_prefix(tone) + text,
                references=[{"audio": audio, "text": ""}],
                format="wav",
                streaming=False,
            )
            chunks = list(engine.inference(request))
        if not chunks:
            raise EngineError("no_audio", "Fish S2-Pro returned no audio for that text")
        parts = []
        rate = 44100
        for audio_chunk, sample_rate in chunks:
            parts.append(audio_chunk)
            rate = int(sample_rate or rate)
        samples = parts[0] if len(parts) == 1 else __import__("numpy").concatenate(parts)
        if hasattr(samples, "squeeze"):
            samples = samples.squeeze()
        pcm16 = (samples * 32767).clip(-32768, 32767).astype("<i2").tobytes()
        return pcm16, rate


def speak_job(
    engine: Engine, request_id: int, text: str, voice: str, tone: str, done: threading.Event
) -> None:
    try:
        with engine.synthesize_lock:
            pcm16, rate = engine.speak(text, voice, tone)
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


def tone_prefix(tone) -> str:
    if tone is None or tone == "":
        return ""
    if not isinstance(tone, str):
        raise EngineError("bad_tone", "tone must be a string")
    words = tone.strip().lower()
    if not words or len(words) > 40 or any(letter not in "abcdefghijklmnopqrstuvwxyz " for letter in words):
        raise EngineError("bad_tone", "tone must be letters and spaces, at most 40")
    return f"[{words}] "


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
            "the fish engine has no speed control, so it refuses a speed other than 1.0",
        )
    return float(speed)


def main() -> int:
    engine = Engine()
    detail = None
    if not engine.directory:
        detail = "PARLO_TTS_MODELS_DIR is not set, so no voice can be loaded"
    elif not os.path.isdir(engine.folder):
        detail = f"the Fish folder {engine.folder} is not installed"
    elif not engine.voices:
        detail = "Fish S2-Pro clones a reference recording, and no profile is installed"
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "fish",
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
            tone = request.get("tone", "")
            if len(tone_prefix(tone) + text) > MAX_TEXT:
                raise EngineError("text_too_long", f"text is longer than {MAX_TEXT} characters")
            voice = request.get("voice")
            if not isinstance(voice, str) or not voice:
                raise EngineError("bad_voice", "voice must be a non empty string")
            speed = speed_of(request)
            if not done.is_set():
                done.wait(timeout=BUSY_WAIT)
            if not done.is_set():
                raise EngineError("busy", "the engine is still speaking the previous request")
            engine.load()
            done = threading.Event()
            worker = threading.Thread(
                target=speak_job,
                args=(engine, request["id"], text, voice, tone, done),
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
