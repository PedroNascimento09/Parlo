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
MAX_DESIGN = 600
MAX_SPEED = 2.0
MIN_SPEED = 0.5
DEFAULT_STEPS = 16
LANGUAGE_ALIASES = {"ar": "arb"}
BUSY_WAIT = 2.0
SAMPLE_RATE = 24000
FOLDER = "omnivoice"

DESIGN_TAGS = {
    "gender": ["male", "female"],
    "age": ["child", "teenager", "young adult", "middle-aged", "elderly"],
    "pitch": ["very low pitch", "low pitch", "moderate pitch", "high pitch", "very high pitch"],
    "style": ["whisper"],
    "accent": [
        "american accent",
        "british accent",
        "australian accent",
        "chinese accent",
        "canadian accent",
        "indian accent",
        "korean accent",
        "portuguese accent",
        "russian accent",
        "japanese accent",
    ],
    "dialect": [
        "河南话",
        "陕西话",
        "四川话",
        "贵州话",
        "云南话",
        "桂林话",
        "济南话",
        "石家庄话",
        "甘肃话",
        "宁夏话",
        "青岛话",
        "东北话",
    ],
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


def device() -> tuple:
    import torch

    if torch.cuda.is_available():
        return ("cuda:0", torch.float16)
    return ("cpu", torch.float32)


def design_of(raw: str) -> str:
    """The tag string the model reads, or a refusal naming the tags it knows."""
    if len(raw) > MAX_DESIGN:
        raise EngineError("design_too_long", f"the description is longer than {MAX_DESIGN} characters")
    chosen = {}
    for item in raw.split(","):
        tag = item.strip().lower()
        if not tag:
            continue
        for category, tags in DESIGN_TAGS.items():
            if tag in tags:
                if category in chosen:
                    raise EngineError(
                        "design_conflict",
                        f'"{chosen[category]}" and "{tag}" are both a {category}, and a voice has one',
                    )
                chosen[category] = tag
                break
        else:
            allowed = ", ".join(tag for tags in DESIGN_TAGS.values() for tag in tags)
            raise EngineError(
                "unknown_design_tag",
                f'"{tag}" is not a tag this model knows; it reads {allowed}',
            )
    if not chosen:
        raise EngineError("bad_design", "the description carries no tag this model knows")
    if "accent" in chosen and "dialect" in chosen:
        raise EngineError(
            "design_conflict",
            "an accent is English and a dialect is Chinese, and a voice has one of them",
        )
    return ", ".join(chosen[category] for category in DESIGN_TAGS if category in chosen)


class Engine:
    def __init__(self) -> None:
        self.directory = os.environ.get("PARLO_TTS_MODELS_DIR") or ""
        self.folder = os.path.join(self.directory, FOLDER) if self.directory else ""
        self.voices = {}
        self.prompts = {}
        self.model = None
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
        return ["speak", "clone", "design"]

    def load(self):
        if self.model is None:
            with contextlib.redirect_stdout(sys.stderr):
                try:
                    from omnivoice import OmniVoice
                except Exception as error:
                    raise EngineError("omnivoice_missing", f"omnivoice is not installed: {error}")
                if not self.folder or not os.path.isdir(self.folder):
                    raise EngineError(
                        "voice_unreadable", f"the OmniVoice folder {self.folder} is not installed"
                    )
                where, dtype = device()
                try:
                    self.model = OmniVoice.from_pretrained(
                        self.folder, device_map=where, dtype=dtype
                    )
                except Exception as error:
                    raise EngineError("voice_unreadable", f"cannot load OmniVoice: {error}")
        return self.model

    def prompt_for(self, reference: str):
        if reference in self.prompts:
            return self.prompts[reference]
        model = self.load()
        cache = reference + ".prompt"
        fresh = os.path.isfile(cache) and os.path.getmtime(cache) >= os.path.getmtime(
            reference
        )
        with contextlib.redirect_stdout(sys.stderr):
            if fresh:
                try:
                    from omnivoice import VoiceClonePrompt

                    prompt = VoiceClonePrompt.load(cache)
                except Exception:
                    fresh = False
            if not fresh:
                prompt = model.create_voice_clone_prompt(reference)
                try:
                    prompt.save(cache)
                except Exception as error:
                    print(f"cannot keep the clone prompt: {error}", file=sys.stderr)
        self.prompts[reference] = prompt
        return prompt

    def speak(
        self,
        text: str,
        voice: str,
        design: str = "",
        language: str = "",
        speed: float = 1.0,
    ):
        model = self.load()
        language = (language or "").strip().lower()
        options = {"text": text, "language": language or None, "speed": speed}
        steps = steps_of()
        if steps is not None:
            options["num_step"] = steps
        with contextlib.redirect_stdout(sys.stderr):
            if design:
                result = model.generate(instruct=design_of(design), **options)
            else:
                held = self.voices.get(voice)
                if held is None:
                    known = ", ".join(sorted(self.voices)) or "none"
                    raise EngineError(
                        "unknown_voice",
                        f"the engine has no voice named {voice}; installed voices: {known}",
                    )
                result = model.generate(
                    voice_clone_prompt=self.prompt_for(held[1]), **options
                )
        if isinstance(result, tuple) and len(result) == 2:
            wav, rate = result
        else:
            wav, rate = result, SAMPLE_RATE
        samples = wav[0] if isinstance(wav, (list, tuple)) else wav
        if hasattr(samples, "squeeze"):
            samples = samples.squeeze()
        if hasattr(samples, "cpu"):
            samples = samples.cpu().numpy()
        pcm16 = (samples * 32767).clip(-32768, 32767).astype("<i2").tobytes()
        return pcm16, int(rate or SAMPLE_RATE)


def speak_job(
    engine: Engine,
    request_id: int,
    text: str,
    voice: str,
    design: str,
    language: str,
    speed: float,
    done: threading.Event,
) -> None:
    try:
        with engine.synthesize_lock:
            pcm16, rate = engine.speak(text, voice, design, language, speed)
        reply(
            {
                "op": "speak",
                "id": request_id,
                "voice": voice,
                "designed": bool(design),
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
    return float(speed)


def language_of(request: dict) -> str:
    language = request.get("language")
    if language is None:
        return ""
    if not isinstance(language, str):
        raise EngineError("bad_language", "language must be a language code")
    if len(language) > 32:
        raise EngineError("bad_language", "language is longer than 32 characters")
    language = language.strip().lower()
    if not language:
        return ""
    language = LANGUAGE_ALIASES.get(language, language)
    from omnivoice.utils.lang_map import LANG_IDS, LANG_NAME_TO_ID

    if language not in LANG_IDS and language not in LANG_NAME_TO_ID:
        raise EngineError(
            "unknown_language",
            f'OmniVoice does not declare "{language}"; it declares {len(LANG_IDS)} languages',
        )
    return language


def steps_of():
    raw = os.environ.get("PARLO_OMNIVOICE_STEPS", str(DEFAULT_STEPS))
    if not raw:
        return None
    try:
        value = int(raw)
    except ValueError:
        return None
    return value if 4 <= value <= 64 else None


def main() -> int:
    engine = Engine()
    detail = None
    if not engine.directory:
        detail = "PARLO_TTS_MODELS_DIR is not set, so no voice can be loaded"
    elif not os.path.isdir(engine.folder):
        detail = f"the OmniVoice folder {engine.folder} is not installed"
    elif not engine.voices:
        detail = "OmniVoice clones a reference recording or designs a voice from tags, and no profile is installed"
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "omnivoice",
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
            design = request.get("design")
            if design is None:
                design = ""
            if not isinstance(design, str):
                raise EngineError("bad_design", "design must be a string of tags")
            design = design_of(design) if design.strip() else ""
            voice = request.get("voice")
            if not design:
                if not isinstance(voice, str) or not voice:
                    raise EngineError(
                        "bad_voice", "a clone needs a voice and a design needs tags"
                    )
            elif not isinstance(voice, str):
                voice = ""
            speed = speed_of(request)
            language = language_of(request)
            if not done.is_set():
                done.wait(timeout=BUSY_WAIT)
            if not done.is_set():
                raise EngineError("busy", "the engine is still speaking the previous request")
            engine.load()
            done = threading.Event()
            worker = threading.Thread(
                target=speak_job,
                args=(engine, request["id"], text, voice, design, language, speed, done),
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
