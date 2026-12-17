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
DEFAULT_LANGUAGE = "en"
VOICE = "voice-phonon-en"
LANGUAGES = ("en",)

VOICES = {
    "voice-phonon-en": "Zoey",
    "voice-phonon-easton": "Easton",
    "voice-phonon-hadley": "Hadley",
    "voice-phonon-miles": "Miles",
    "voice-phonon-maeve": "Maeve",
    "voice-phonon-alfie": "Alfie",
    "voice-phonon-bryony": "Bryony",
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
    return os.path.join(models_dir(), "phonon") if models_dir() else ""


def installed() -> bool:
    return (
        bool(folder())
        and os.path.isdir(folder())
        and os.path.isfile(os.path.join(folder(), "config.json"))
        and os.path.isfile(os.path.join(folder(), "voices.jsonl"))
    )


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.loaded = {}

    def catalog(self) -> dict:
        rows = {}
        try:
            with open(os.path.join(folder(), "voices.jsonl"), encoding="utf-8") as handle:
                for line in handle:
                    line = line.strip()
                    if not line:
                        continue
                    entry = json.loads(line)
                    name = entry.get("name")
                    filename = entry.get("filename")
                    if isinstance(name, str) and isinstance(filename, str):
                        rows[name] = filename
        except OSError:
            return {}
        return rows

    def voice_file(self, name: str) -> str:
        filename = self.catalog().get(name)
        if not filename:
            return ""
        return os.path.join(folder(), filename)

    def listed(self) -> list:
        if not installed():
            return []
        rows = []
        for voice, name in VOICES.items():
            if os.path.isfile(self.voice_file(name)):
                rows.append({"id": voice, "language": DEFAULT_LANGUAGE, "installed": True})
        return rows

    def capabilities(self) -> list:
        return ["speak"]

    def library(self):
        try:
            import ptts
        except Exception as error:
            raise EngineError(
                "phonon_missing",
                "Phonon is not installed: run pip install ptts and download "
                f"its weights in Models, then try again ({error})",
            )
        return ptts

    def model(self, voice: str):
        name = VOICES.get(voice)
        if name is None:
            known = ", ".join(VOICES)
            raise EngineError(
                "unknown_voice", f"the engine has no voice named {voice}; it reads {known}"
            )
        if not installed():
            raise EngineError(
                "weights_missing",
                f"the Phonon weights folder {folder()} is not installed; "
                "download them in Models and try again",
            )
        path = self.voice_file(name)
        if not path or not os.path.isfile(path):
            raise EngineError(
                "weights_missing",
                f"the Phonon voice {name} is not installed in {folder()}; "
                "download the Phonon weights in Models and try again",
            )
        if name in self.loaded:
            return self.loaded[name]
        ptts = self.library()
        try:
            model = ptts.TTS(
                model=folder(),
                device="cpu",
                quant="q8_0",
                lang=DEFAULT_LANGUAGE,
                voice_catalog=folder(),
                voice=name,
            )
        except Exception as error:
            raise EngineError("engine_error", f"Phonon failed to load: {error}")
        self.loaded[name] = model
        return model

    def language(self, asked) -> str:
        if asked is None or asked == "":
            return DEFAULT_LANGUAGE
        if not isinstance(asked, str):
            raise EngineError("bad_language", "language must be an ISO code")
        language = asked.strip().lower().replace("_", "-").split("-")[0]
        if language not in LANGUAGES:
            known = ", ".join(LANGUAGES)
            raise EngineError("bad_language", f"Phonon 31M reads no {asked}; it reads {known}")
        return language

    def speak(self, text: str, voice: str, language: str):
        model = self.model(voice)
        import numpy

        name = VOICES[voice]
        try:
            audio = model.synth(text, voice=name)
        except Exception as error:
            raise EngineError("engine_error", f"Phonon failed: {error}")
        rate = int(getattr(model, "sample_rate", RATE) or RATE)
        pcm = numpy.clip(numpy.asarray(audio, dtype=numpy.float32), -1.0, 1.0)
        return (pcm * 32767.0).astype(numpy.int16).tobytes(), rate


ENGINE = Engine()


def hello() -> None:
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "phonon",
            "id": "phonon",
            "name": "Phonon 31M",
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
        reply(
            {"op": "error", "id": request.get("id"), "code": "engine_error", "message": str(error)}
        )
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
            reply(
                {"op": "error", "code": "bad_request", "message": "the request must be an object"}
            )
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
