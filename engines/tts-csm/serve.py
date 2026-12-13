# SPDX-License-Identifier: AGPL-3.0-only
import base64
import json
import os
import sys
import threading

PROTOCOL = 1
RATE = 24_000
MAX_TEXT = 1_500
BUSY_WAIT = 2.0
MAX_NEW_TOKENS = 2_048
VOICE = "voice-csm-1b"
MODEL = "sesame/csm-1b"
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
    return os.path.join(models_dir(), "csm") if models_dir() else ""


def pcm16_of(audio) -> bytes:
    import numpy as np

    if isinstance(audio, (list, tuple)):
        audio = audio[0]
    if hasattr(audio, "detach"):
        samples = audio.detach().cpu().float().numpy()
    else:
        samples = np.asarray(audio, dtype=np.float32)
    samples = samples.reshape(-1)
    return (np.clip(samples, -1.0, 1.0) * 32767).astype("<i2").tobytes()


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.processor = None
        self.model = None
        self.device = "cpu"

    def listed(self) -> list:
        if not self.installed():
            return []
        return [{"id": VOICE, "language": LANGUAGE, "installed": True}]

    def capabilities(self) -> list:
        return ["speak"]

    def installed(self) -> bool:
        return os.path.isfile(os.path.join(folder(), "config.json")) and any(
            name.startswith("model") and name.endswith(".safetensors")
            for name in (os.listdir(folder()) if os.path.isdir(folder()) else [])
        )

    def language(self, asked) -> str:
        if asked is None or asked == "":
            return LANGUAGE
        if not isinstance(asked, str):
            raise EngineError("bad_language", "language must be an ISO code")
        language = asked.strip().lower().replace("_", "-").split("-")[0]
        if language != LANGUAGE:
            raise EngineError(
                "bad_language",
                f"CSM-1B reads no {asked}; it reads en",
            )
        return language

    def loaded(self):
        if self.model is not None:
            return self.model
        try:
            import torch
            from transformers import AutoProcessor, CsmForConditionalGeneration
        except Exception as error:
            raise EngineError(
                "csm_missing",
                "CSM-1B is not installed: pip install \"transformers>=4.52.1\" torch soundfile, "
                f"then download its weights in Models and try again ({error})",
            )
        if not self.installed():
            raise EngineError(
                "weights_missing",
                f"the CSM-1B weights folder {folder()} is not installed; accept the "
                "licence at https://huggingface.co/sesame/csm-1b, download them in "
                "Models and try again",
            )
        self.device = "cuda" if torch.cuda.is_available() else "cpu"
        dtype = torch.float16 if self.device == "cuda" else torch.float32
        try:
            self.processor = AutoProcessor.from_pretrained(folder())
            self.model = CsmForConditionalGeneration.from_pretrained(
                folder(), torch_dtype=dtype
            ).to(self.device)
        except Exception as error:
            raise EngineError("voice_unreadable", f"cannot load CSM-1B: {error}")
        return self.model

    def speak(self, text: str, voice: str, language: str):
        if voice != VOICE:
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; it reads {VOICE}",
            )
        self.language(language)
        model = self.loaded()
        inputs = self.processor("[0]" + text, add_special_tokens=True).to(self.device)
        audio = model.generate(**inputs, output_audio=True, max_new_tokens=MAX_NEW_TOKENS)
        pcm16 = pcm16_of(audio)
        if not pcm16:
            raise EngineError("engine_error", "CSM-1B wrote no audio")
        return pcm16, RATE


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "csm",
            "id": "csm",
            "name": "CSM-1B",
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
