# SPDX-License-Identifier: AGPL-3.0-only
import base64
import contextlib
import json
import os
import sys
import threading

PROTOCOL = 1
RATE = 24_000
MAX_TEXT = 1_500
MAX_LENGTH = 8_192
BUSY_WAIT = 2.0
VOICE = "voice-outetts-clone"
MODEL = "OuteAI/Llama-OuteTTS-1.0-1B"
DEFAULT_SPEAKER = "EN-FEMALE-1-NEUTRAL"
DEFAULT_LANGUAGE = "en"
LANGUAGES = (
    "en", "ar", "zh", "nl", "fr", "de", "it", "ja", "ko", "lt", "ru", "es",
    "pt", "be", "bn", "ka", "hu", "lv", "fa", "pl", "sw", "ta", "uk",
)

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
    return os.path.join(models_dir(), "outetts") if models_dir() else ""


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
        self.interface = None
        self.speakers = {}
        self.references = {}
        for entry in declared():
            reference = entry.get("reference") or ""
            if reference and os.path.isfile(reference):
                self.references[entry["id"]] = reference

    def listed(self) -> list:
        if not self.installed():
            return []
        rows = [{"id": VOICE, "language": DEFAULT_LANGUAGE, "installed": True}]
        for voice in sorted(self.references):
            rows.append(
                {
                    "id": voice,
                    "language": DEFAULT_LANGUAGE,
                    "installed": True,
                    "cloned": True,
                }
            )
        return rows

    def capabilities(self) -> list:
        return ["speak", "clone"]

    def installed(self) -> bool:
        return os.path.isfile(os.path.join(folder(), "config.json"))

    def language(self, asked) -> str:
        if asked is None or asked == "":
            return DEFAULT_LANGUAGE
        if not isinstance(asked, str):
            raise EngineError("bad_language", "language must be an ISO code")
        language = asked.strip().lower().replace("_", "-").split("-")[0]
        if language not in LANGUAGES:
            known = ", ".join(LANGUAGES)
            raise EngineError(
                "bad_language",
                f"OuteTTS reads no {asked}; it reads {known}",
            )
        return language

    def loaded(self):
        if self.interface is not None:
            return self.interface
        try:
            import torch
            import outetts
        except Exception as error:
            raise EngineError(
                "outetts_missing",
                "OuteTTS is not installed: pip install outetts, then download its "
                f"weights in Models and try again ({error})",
            )
        if not self.installed():
            raise EngineError(
                "weights_missing",
                f"the OuteTTS weights folder {folder()} is not installed; download "
                "them in Models and try again",
            )
        device = "cuda" if torch.cuda.is_available() else "cpu"
        dtype = torch.float16 if device == "cuda" else torch.float32
        try:
            config = outetts.ModelConfig(
                model_path=folder(),
                tokenizer_path=folder(),
                interface_version=outetts.InterfaceVersion.V3,
                backend=outetts.Backend.HF,
                device=device,
                dtype=dtype,
            )
            self.interface = outetts.Interface(config)
        except Exception as error:
            raise EngineError("voice_unreadable", f"cannot load OuteTTS: {error}")
        return self.interface

    def speaker(self, voice: str, reference: str):
        held = self.speakers.get(voice)
        if held is not None:
            return held
        interface = self.loaded()
        try:
            if reference:
                held = interface.create_speaker(reference)
            else:
                held = interface.load_default_speaker(DEFAULT_SPEAKER)
        except Exception as error:
            raise EngineError("voice_unreadable", f"cannot read the voice {voice}: {error}")
        self.speakers[voice] = held
        return held

    def speak(self, text: str, voice: str, language: str):
        self.language(language)
        if voice != VOICE and voice not in self.references:
            known = ", ".join([VOICE, *sorted(self.references)])
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; it reads {known}",
            )
        import outetts

        interface = self.loaded()
        speaker = self.speaker(voice, self.references.get(voice, ""))
        output = interface.generate(
            outetts.GenerationConfig(
                text=text,
                speaker=speaker,
                generation_type=outetts.GenerationType.CHUNKED,
                max_length=MAX_LENGTH,
            )
        )
        pcm16 = pcm16_of(output.audio)
        if not pcm16:
            raise EngineError("engine_error", "OuteTTS wrote no audio")
        return pcm16, int(getattr(output, "sr", RATE))


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "outetts",
            "id": "outetts",
            "name": "OuteTTS 1.0",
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
