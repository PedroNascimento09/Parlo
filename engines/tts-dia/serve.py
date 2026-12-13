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
VOICE = "voice-dia-en"
MODEL = "nari-labs/Dia-1.6B-0626"
LANGUAGE = "en"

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
    return os.path.join(models_dir(), "dia") if models_dir() else ""


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.model = None

    def listed(self) -> list:
        if not self.installed():
            return []
        return [{"id": VOICE, "language": LANGUAGE, "installed": True}]

    def capabilities(self) -> list:
        return ["speak"]

    def installed(self) -> bool:
        return bool(folder()) and os.path.isdir(folder()) and os.listdir(folder())

    def language(self, asked) -> str:
        if asked is None or asked == "":
            return LANGUAGE
        if not isinstance(asked, str):
            raise EngineError("bad_language", "language must be an ISO code")
        language = asked.strip().lower().replace("_", "-").split("-")[0]
        if language != LANGUAGE:
            raise EngineError(
                "bad_language",
                f"Dia-1.6B reads no {asked}; it reads en",
            )
        return language

    def loaded(self):
        if self.model is not None:
            return self.model
        try:
            import torch
            from dia.model import Dia
        except Exception as error:
            raise EngineError(
                "dia_missing",
                "Dia-1.6B is not installed: run pip install "
                "git+https://github.com/nari-labs/dia and download its weights in "
                f"Models, then try again ({error})",
            )
        if not self.installed():
            raise EngineError(
                "weights_missing",
                f"the Dia-1.6B weights folder {folder()} is not installed; download "
                "them in Models and try again",
            )
        dtype = "float16" if torch.cuda.is_available() else "float32"
        self.model = Dia.from_pretrained(folder(), compute_dtype=dtype)
        return self.model

    def tagged(self, text: str) -> str:
        if "[S1]" in text or "[S2]" in text:
            return text
        return f"[S1] {text}"

    def speak(self, text: str, voice: str, language: str):
        if voice != VOICE:
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; it reads {VOICE}",
            )
        self.language(language)
        model = self.loaded()
        with tempfile.TemporaryDirectory(prefix="parlo-dia-") as scratch:
            target = os.path.join(scratch, "out.wav")
            audio = model.generate(
                self.tagged(text),
                use_torch_compile=False,
                verbose=False,
            )
            model.save_audio(target, audio)
            if not os.path.isfile(target):
                raise EngineError("engine_error", "Dia-1.6B wrote no audio")
            with wave.open(target, "rb") as held:
                rate = held.getframerate()
                frames = held.readframes(held.getnframes())
        if rate <= 0:
            raise EngineError("bad_rate", "Dia-1.6B returned no sample rate")
        return frames, rate


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "dia",
            "id": "dia",
            "name": "Dia-1.6B",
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
        with ENGINE.lock:
            pcm16, rate = ENGINE.speak(text.strip(), voice, language)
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
