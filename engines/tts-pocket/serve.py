import base64
import contextlib
import json
import math
import sys
import threading

import numpy

from spoken import expand

PROTOCOL = 1
MAX_TEXT = 4_000
MAX_SPEED = 2.0
MIN_SPEED = 0.5
BUSY_WAIT = 2.0

LANGUAGES = {
    "en": "english",
    "pt": "portuguese",
    "fr": "french",
    "de": "german",
    "es": "spanish",
    "it": "italian",
    "nl": "dutch",
}

VOICES = {
    "voice-pocket-rafael": ("pt", "rafael"),
    "voice-pocket-alba": ("en", "alba"),
    "voice-pocket-estelle": ("fr", "estelle"),
    "voice-pocket-giovanni": ("it", "giovanni"),
    "voice-pocket-lola": ("es", "lola"),
    "voice-pocket-juergen": ("de", "juergen"),
    "voice-pocket-daan": ("nl", "daan"),
    "voice-pocket-anna": ("pt", "anna"),
    "voice-pocket-azelma": ("pt", "azelma"),
    "voice-pocket-bill-boerst": ("pt", "bill_boerst"),
    "voice-pocket-caro-davy": ("pt", "caro_davy"),
    "voice-pocket-charles": ("pt", "charles"),
    "voice-pocket-cosette": ("pt", "cosette"),
    "voice-pocket-eponine": ("pt", "eponine"),
    "voice-pocket-eve": ("pt", "eve"),
    "voice-pocket-fantine": ("pt", "fantine"),
    "voice-pocket-george": ("pt", "george"),
    "voice-pocket-javert": ("pt", "javert"),
    "voice-pocket-jean": ("pt", "jean"),
    "voice-pocket-marius": ("pt", "marius"),
    "voice-pocket-mary": ("pt", "mary"),
    "voice-pocket-michael": ("pt", "michael"),
    "voice-pocket-paul": ("pt", "paul"),
    "voice-pocket-peter-yearsley": ("pt", "peter_yearsley"),
    "voice-pocket-stuart-bell": ("pt", "stuart_bell"),
    "voice-pocket-vera": ("pt", "vera"),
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


class Engine:
    def __init__(self) -> None:
        self.models = {}
        self.states = {}
        self.synthesize_lock = threading.Lock()

    def listed(self) -> list:
        return [
            {"id": voice, "language": code, "speaker": speaker, "installed": True}
            for voice, (code, speaker) in sorted(VOICES.items())
        ]

    def model(self, code: str):
        held = self.models.get(code)
        if held is not None:
            return held
        with contextlib.redirect_stdout(sys.stderr):
            try:
                from pocket_tts import TTSModel
            except Exception as error:
                raise EngineError(
                    "pocket_missing",
                    "pocket-tts is not installed; install engines/tts-pocket/requirements.txt: "
                    f"{error}",
                )
            try:
                held = TTSModel.load_model(language=LANGUAGES[code])
            except Exception as error:
                raise EngineError(
                    "model_unavailable",
                    f"cannot load the {LANGUAGES[code]} model; its weights download on first use: {error}",
                )
        self.models[code] = held
        return held

    def state(self, voice: str):
        if voice not in VOICES:
            known = ", ".join(sorted(VOICES))
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; installed voices: {known}",
            )
        code, speaker = VOICES[voice]
        key = (code, speaker)
        held = self.states.get(key)
        if held is not None:
            return self.model(code), held
        model = self.model(code)
        with contextlib.redirect_stdout(sys.stderr):
            try:
                held = model.get_state_for_audio_prompt(speaker)
            except Exception as error:
                raise EngineError(
                    "unknown_voice", f"cannot use the voice {voice}: {error}"
                )
        self.states[key] = held
        return model, held

    def speak(self, text: str, voice: str):
        model, state = self.state(voice)
        spoken = expand(text, VOICES[voice][0])
        with contextlib.redirect_stdout(sys.stderr):
            audio = model.generate_audio(state, spoken)

        samples = audio.detach().cpu().numpy().squeeze()
        if samples.ndim != 1 or samples.size == 0:
            raise EngineError("empty_audio", "the model returned no audio")
        pcm16 = (numpy.clip(samples, -1.0, 1.0) * 32767).astype("<i2").tobytes()
        return pcm16, int(model.sample_rate)


def speak_job(engine: Engine, request_id: int, text: str, voice: str, done) -> None:
    try:
        with engine.synthesize_lock:
            pcm16, rate = engine.speak(text, voice)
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


def request_id(request: dict) -> int:
    value = request.get("id")
    if isinstance(value, bool) or not isinstance(value, int) or value < 1:
        raise EngineError("bad_request", "id must be a positive integer")
    return value


def main() -> int:
    engine = Engine()
    detail = None
    try:
        import pocket_tts  # noqa: F401
    except Exception:
        detail = (
            "pocket-tts is not installed; install engines/tts-pocket/requirements.txt "
            "into the interpreter Parlo runs with"
        )
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "pocket",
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
            # One speak at a time: wait for the previous one before answering,
            # so a refusal never overtakes the reading it follows.
            if not done.is_set():
                done.wait(timeout=BUSY_WAIT)
            if not done.is_set():
                raise EngineError("busy", "the engine is still speaking the previous request")
            text = request.get("text")
            if not isinstance(text, str) or not text.strip():
                raise EngineError("bad_text", "text must be a non empty string")
            if len(text) > MAX_TEXT:
                raise EngineError("text_too_long", f"text is longer than {MAX_TEXT} characters")
            voice = request.get("voice")
            if not isinstance(voice, str) or voice not in VOICES:
                known = ", ".join(sorted(VOICES))
                raise EngineError(
                    "unknown_voice",
                    f"the engine has no voice named {voice}; installed voices: {known}",
                )
            speed = request.get("speed")
            if speed is not None and (
                isinstance(speed, bool)
                or not isinstance(speed, (int, float))
                or not math.isfinite(float(speed))
                or not MIN_SPEED <= float(speed) <= MAX_SPEED
            ):
                raise EngineError("bad_speed", "speed must be a number between 0.5 and 2.0")
            if speed is not None and abs(float(speed) - 1.0) > 1e-6:
                raise EngineError(
                    "unsupported_speed",
                    "Pocket TTS has no pace of its own, so it refuses a speed other than 1.0",
                )
            engine.state(voice)
            done = threading.Event()
            worker = threading.Thread(
                target=speak_job,
                args=(engine, request["id"], text, voice, done),
                daemon=True,
            )
            worker.start()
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
