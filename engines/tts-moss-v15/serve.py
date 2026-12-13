# SPDX-License-Identifier: AGPL-3.0-only
import base64
import json
import os
import sys
import tempfile
import threading

PROTOCOL = 1
RATE = 24_000
MAX_TEXT = 1_500
BUSY_WAIT = 2.0
VOICE = "voice-moss-v15"
DEFAULT_LANGUAGE = "en"
LANGUAGES = {
    "zh": "Chinese",
    "yue": "Cantonese",
    "en": "English",
    "ar": "Arabic",
    "cs": "Czech",
    "da": "Danish",
    "nl": "Dutch",
    "fi": "Finnish",
    "fr": "French",
    "de": "German",
    "el": "Greek",
    "he": "Hebrew",
    "hi": "Hindi",
    "hu": "Hungarian",
    "it": "Italian",
    "ja": "Japanese",
    "ko": "Korean",
    "mk": "Macedonian",
    "ms": "Malay",
    "fa": "Persian",
    "pl": "Polish",
    "pt": "Portuguese",
    "ro": "Romanian",
    "ru": "Russian",
    "es": "Spanish",
    "sw": "Swahili",
    "sv": "Swedish",
    "tl": "Tagalog",
    "th": "Thai",
    "tr": "Turkish",
    "vi": "Vietnamese",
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


def models_dir() -> str:
    return os.environ.get("PARLO_TTS_MODELS_DIR") or ""


def folder() -> str:
    return os.path.join(models_dir(), "moss-v15") if models_dir() else ""


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.processor = None
        self.model = None
        self.device = "cpu"

    def listed(self) -> list:
        if not self.installed():
            return []
        return [{"id": VOICE, "language": DEFAULT_LANGUAGE, "installed": True}]

    def capabilities(self) -> list:
        return ["speak"]

    def installed(self) -> bool:
        return bool(folder()) and os.path.isdir(folder()) and os.listdir(folder())

    def language(self, asked) -> str:
        if asked is None or asked == "":
            return DEFAULT_LANGUAGE
        if not isinstance(asked, str):
            raise EngineError("bad_language", "language must be an ISO code")
        language = asked.strip().lower().replace("_", "-").split("-")[0]
        if language not in LANGUAGES:
            known = ", ".join(sorted(LANGUAGES))
            raise EngineError(
                "bad_language",
                f"MOSS-TTS-v1.5 reads no {asked}; it reads {known}",
            )
        return language

    def loaded(self):
        if self.model is not None:
            return self.processor, self.model
        try:
            import torch
            from transformers import AutoModel, AutoProcessor
        except Exception as error:
            raise EngineError(
                "moss_v15_missing",
                "MOSS-TTS-v1.5 is not installed: clone "
                "https://github.com/OpenMOSS/MOSS-TTS into a Python environment with "
                f"transformers 5 and install it, then try again ({error})",
            )
        if not self.installed():
            raise EngineError(
                "weights_missing",
                f"the MOSS-TTS-v1.5 weights folder {folder()} is not installed; "
                "download them in Models and try again",
            )
        device = "cuda" if torch.cuda.is_available() else "cpu"
        dtype = torch.bfloat16 if device == "cuda" else torch.float32
        processor = AutoProcessor.from_pretrained(folder(), trust_remote_code=True)
        processor.audio_tokenizer = processor.audio_tokenizer.to(device)
        model = AutoModel.from_pretrained(
            folder(),
            trust_remote_code=True,
            attn_implementation="sdpa" if device == "cuda" else "eager",
            torch_dtype=dtype,
        ).to(device)
        model.eval()
        self.processor, self.model, self.device = processor, model, device
        return self.processor, self.model

    def speak(self, text: str, voice: str, language: str):
        if voice != VOICE:
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; it reads {VOICE}",
            )
        import torch
        import torchaudio

        processor, model = self.loaded()
        message = [processor.build_user_message(text=text, language=LANGUAGES[language])]
        batch = processor([message], mode="generation")
        with tempfile.TemporaryDirectory(prefix="parlo-moss-v15-") as scratch:
            target = os.path.join(scratch, "out.wav")
            with torch.no_grad():
                outputs = model.generate(
                    input_ids=batch["input_ids"].to(self.device),
                    attention_mask=batch["attention_mask"].to(self.device),
                    max_new_tokens=4096,
                )
            audio = next(iter(processor.decode(outputs))).audio_codes_list[0]
            torchaudio.save(
                target, audio.unsqueeze(0), processor.model_config.sampling_rate
            )
            import wave

            with wave.open(target, "rb") as held:
                rate = held.getframerate()
                frames = held.readframes(held.getnframes())
        if rate <= 0:
            raise EngineError("bad_rate", "MOSS-TTS-v1.5 returned no sample rate")
        return frames, rate


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "moss-v15",
            "id": "moss-v15",
            "name": "MOSS-TTS-v1.5",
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
