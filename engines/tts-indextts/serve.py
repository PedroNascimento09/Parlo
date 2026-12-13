# SPDX-License-Identifier: AGPL-3.0-only
"""IndexTTS-2 as a Parlo emotion engine.

IndexTTS-2 separates the timbre of a reference recording from the emotion of
the delivery, so a read keeps the voice it came with and only the emotion
moves. The emotion is an eight number vector, in the model's own order:
happy, angry, sad, afraid, disgusted, melancholic, surprised, calm.

The engine is asked for a tone by name. A name it does not know is refused
before the model loads, so a tag never reaches the model as silence.
"""

import base64
import contextlib
import inspect
import json
import os
import sys
import tempfile
import threading
import wave

PROTOCOL = 1
MAX_TEXT = 1_500
BUSY_WAIT = 2.0
FOLDER = "indextts"
DEFAULT_LANGUAGE = "en"
LANGUAGES = ("zh", "en")
ORDER = ("happy", "angry", "sad", "afraid", "disgusted", "melancholic", "surprised", "calm")

TONES = {
    "excited": {"happy": 0.9, "surprised": 0.1},
    "happy": {"happy": 1.0},
    "sad": {"sad": 1.0},
    "angry": {"angry": 1.0},
    "calm": {"calm": 1.0},
    "surprised": {"surprised": 1.0},
    "tired": {"melancholic": 1.0},
    "melancholic": {"melancholic": 1.0},
    "warm": {"happy": 0.35, "calm": 0.6},
    "tender": {"happy": 0.25, "calm": 0.7},
    "bright": {"happy": 0.7, "surprised": 0.3},
    "serious": {"calm": 0.8, "sad": 0.2},
    "confident": {"calm": 0.6, "happy": 0.3},
    "playful": {"happy": 0.75, "surprised": 0.25},
    "dramatic": {"happy": 0.4, "angry": 0.35, "surprised": 0.25},
    "friendly": {"happy": 0.6, "calm": 0.4},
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
    return os.path.join(models_dir(), FOLDER) if models_dir() else ""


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


def directml_device():
    try:
        import torch_directml
    except Exception:
        return None
    with contextlib.suppress(Exception):
        if torch_directml.is_available():
            return torch_directml.device()
    return None


def device_of(torch_module) -> str:
    with contextlib.suppress(Exception):
        if torch_module.cuda.is_available():
            return "cuda:0"
    with contextlib.suppress(Exception):
        if torch_module.backends.mps.is_available():
            return "mps"
    with contextlib.suppress(Exception):
        if torch_module.xpu.is_available():
            return "xpu"
    shared = directml_device()
    if shared is not None:
        return shared
    return "cpu"


def weights_from_disk():
    import torch

    if getattr(torch.load, "parlo_mapped", False):
        return torch
    original = torch.load

    def mapped(*args, **kwargs):
        kwargs.setdefault("mmap", True)
        try:
            return original(*args, **kwargs)
        except (RuntimeError, ValueError, TypeError):
            kwargs.pop("mmap", None)
            return original(*args, **kwargs)

    mapped.parlo_mapped = True
    torch.load = mapped
    return torch


def threads_for() -> int:
    chosen = os.environ.get("PARLO_TTS_THREADS", "").strip()
    if chosen.isdigit() and int(chosen) > 0:
        return int(chosen)
    with contextlib.suppress(Exception):
        import psutil

        physical = psutil.cpu_count(logical=False)
        logical = psutil.cpu_count(logical=True) or os.cpu_count() or 2
        if physical and logical > physical:
            return physical
    return max(1, (os.cpu_count() or 2) - 1)


def tune(model) -> None:
    raw = os.environ.get("PARLO_TTS_STEPS", "").strip()
    steps = int(raw) if raw.isdigit() else 0
    if steps <= 0:
        if not str(model.device).startswith("cpu"):
            return
        steps = 16
    with contextlib.suppress(Exception):
        cfm = model.s2mel.models["cfm"]
        original = cfm.inference
        if getattr(original, "parlo_tuned", False):
            return

        def inference(*args, **kwargs):
            if len(args) > 5:
                args = args[:5] + (steps,) + args[6:]
            else:
                kwargs["n_timesteps"] = steps
            return original(*args, **kwargs)

        inference.parlo_tuned = True
        cfm.inference = inference


def vector_of(tone: str) -> list:
    if not tone:
        return []
    weights = TONES.get(tone.strip().lower())
    if weights is None:
        known = ", ".join(sorted(TONES))
        raise EngineError(
            "unknown_tone",
            f'"{tone}" is not an emotion this engine knows; it acts {known}',
        )
    return [float(weights.get(name, 0.0)) for name in ORDER]


class Engine:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.model = None
        self.device = os.environ.get("PARLO_TTS_DEVICE", "").strip() or None
        self.voices = {}
        for entry in declared():
            reference = entry.get("reference") or os.path.join(
                models_dir(), entry.get("file") or ""
            )
            if not reference or not os.path.isfile(reference):
                continue
            languages = entry.get("languages") or []
            self.voices[entry["id"]] = (
                reference,
                languages[0] if languages else DEFAULT_LANGUAGE,
            )

    def listed(self) -> list:
        return [
            {"id": voice, "language": held[1], "installed": True, "cloned": True}
            for voice, held in sorted(self.voices.items())
        ]

    def capabilities(self) -> list:
        return ["speak", "clone", "emotion", "load"]

    def config(self) -> str:
        path = os.path.join(folder(), "config.yaml")
        if not os.path.isfile(path):
            raise EngineError(
                "weights_missing",
                f"the IndexTTS-2 weights are not in {folder()}; download them in Models",
            )
        return path

    def load(self):
        if self.model is not None:
            return self.model
        torch = weights_from_disk()
        device = self.device or device_of(torch)
        with contextlib.suppress(Exception):
            if device == "cpu":
                torch.set_num_threads(threads_for())
                torch.set_num_interop_threads(1)
                torch.set_flush_denormal(True)
        with contextlib.redirect_stdout(sys.stderr):
            try:
                from indextts.infer_v2 import IndexTTS2
            except Exception as error:
                raise EngineError(
                    "indextts_missing", f"IndexTTS-2 is not installed: {error}"
                )
            config = self.config()
            try:
                self.model = IndexTTS2(
                    cfg_path=config,
                    model_dir=os.path.dirname(config),
                    use_fp16=device != "cpu",
                    device=device,
                )
            except Exception as error:
                raise EngineError(
                    "voice_unreadable", f"cannot load IndexTTS-2: {error}"
                )
        tune(self.model)
        return self.model

    def language(self, asked) -> str:
        if asked is None or asked == "":
            return DEFAULT_LANGUAGE
        if not isinstance(asked, str):
            raise EngineError("bad_language", "language must be an ISO code")
        language = asked.strip().lower().replace("_", "-").split("-")[0]
        if language not in LANGUAGES:
            raise EngineError(
                "bad_language",
                f"IndexTTS-2 reads no {asked}; it reads {', '.join(LANGUAGES)}",
            )
        return language

    def voice(self, asked: str) -> str:
        held = self.voices.get(asked)
        if held is None:
            known = ", ".join(sorted(self.voices)) or "none"
            raise EngineError(
                "unknown_voice",
                f"the engine has no reference recording named {asked}; known voices: {known}",
            )
        return held[0]

    def speak(self, text: str, voice: str, tone: str) -> tuple:
        reference = self.voice(voice)
        vector = vector_of(tone)
        model = self.load()
        name = f"parlo-indextts-{os.getpid()}-{threading.get_ident()}.wav"
        target = os.path.join(tempfile.gettempdir(), name)
        options = {
            "spk_audio_prompt": reference,
            "text": text,
            "output_path": target,
            "verbose": False,
        }
        accepted = inspect.signature(model.infer).parameters
        if vector and "emo_vector" in accepted:
            options["emo_vector"] = vector
        elif vector and "use_emo_text" in accepted:
            options["use_emo_text"] = True
            options["emo_text"] = tone
        with contextlib.redirect_stdout(sys.stderr):
            model.infer(**options)
        try:
            with wave.open(target, "rb") as audio:
                rate = audio.getframerate()
                frames = audio.readframes(audio.getnframes())
        finally:
            with contextlib.suppress(OSError):
                os.remove(target)
        if rate <= 0:
            raise EngineError("bad_rate", "IndexTTS-2 returned no sample rate")
        return frames, rate


ENGINE = Engine()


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
        voice = request.get("voice")
        if not isinstance(voice, str) or not voice:
            raise EngineError("bad_voice", "voice must be a non empty string")
        ENGINE.language(request.get("language"))
        tone = request.get("tone")
        if tone is not None and not isinstance(tone, str):
            raise EngineError("bad_tone", "tone must be a string")
        with ENGINE.lock:
            pcm16, rate = ENGINE.speak(text.strip(), voice, tone or "")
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


def main() -> int:
    detail = None
    if not models_dir():
        detail = "PARLO_TTS_MODELS_DIR is not set, so no voice can be loaded"
    elif not os.path.isfile(os.path.join(folder(), "config.yaml")):
        detail = f"the IndexTTS-2 weights are not in {folder()}"
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "indextts",
            "voices": ENGINE.listed(),
            "capabilities": ENGINE.capabilities(),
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
        if op == "bye":
            if worker is not None and worker.is_alive():
                worker.join(timeout=30)
            reply({"op": "bye"})
            return 0
        if op == "load":
            try:
                request_id(request)
                ENGINE.language(request.get("language"))
                ENGINE.load()
            except EngineError as error:
                reply(
                    {
                        "op": "error",
                        "id": request.get("id"),
                        "code": error.code,
                        "message": str(error),
                    }
                )
                continue
            reply({"op": "load", "id": request["id"], "ready": True})
            continue
        if op != "speak":
            reply({"op": "error", "code": "unknown_op", "message": f"unknown op: {op}"})
            continue
        if not done.is_set():
            done.wait(timeout=BUSY_WAIT)
        if not done.is_set():
            reply({"op": "busy", "id": request.get("id"), "phase": "speaking"})
            continue
        ENGINE.load()
        done = threading.Event()
        worker = threading.Thread(target=speak_job, args=(request, done), daemon=True)
        worker.start()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
