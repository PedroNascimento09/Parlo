# SPDX-License-Identifier: AGPL-3.0-only
import base64
import contextlib
import json
import math
import os
import sys
import threading
import time

PROTOCOL = 1
MAX_TEXT = 400
MAX_DESIGN = 600
MAX_SPEED = 2.0
MIN_SPEED = 0.5
DEFAULT_STEPS = 32
LANGUAGE_ALIASES = {"ar": "arb"}
BUSY_WAIT = 2.0
SAMPLE_RATE = 24000
BLOCK_SAMPLES = 2400
STRONG_BLOCK = 0.09
STRONG_MIN = 3
TAKE_ATTEMPTS = 3
TAKE_MIN_CHARS = 80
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


def log(event: str) -> None:
    path = os.environ.get("PARLO_ENGINE_LOG")
    if not path:
        return
    try:
        with open(path, "a", encoding="utf-8") as handle:
            handle.write("%.3f %d %s\n" % (time.time(), os.getpid(), event))
    except OSError:
        pass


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


def directml_device():
    try:
        import torch_directml
    except Exception:
        return None
    with contextlib.suppress(Exception):
        if torch_directml.is_available():
            return "privateuseone:0"
    return None


def dtype_of(where: str):
    """Half precision on a card, the processor's own width on a processor."""
    import torch

    chosen = os.environ.get("PARLO_TTS_DTYPE", "").strip().lower()
    if chosen in ("float32", "bfloat16", "float16"):
        return getattr(torch, chosen)
    return torch.float32 if where.startswith("cpu") else torch.float16


def device() -> tuple:
    import torch

    chosen = os.environ.get("PARLO_TTS_DEVICE", "").strip()
    if chosen:
        return (chosen, dtype_of(chosen))
    if torch.cuda.is_available():
        return ("cuda:0", dtype_of("cuda:0"))
    with contextlib.suppress(Exception):
        if torch.backends.mps.is_available():
            return ("mps", dtype_of("mps"))
    with contextlib.suppress(Exception):
        if torch.xpu.is_available():
            return ("xpu", dtype_of("xpu"))
    shared = directml_device()
    if shared is not None:
        return (shared, dtype_of(shared))
    return ("cpu", dtype_of("cpu"))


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
        self.tuning = {}
        self.prompts = {}
        self.model = None
        self.asr = None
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
            steps = entry.get("steps")
            if isinstance(steps, bool) or not isinstance(steps, int) or not 4 <= steps <= 64:
                steps = None
            self.voices[entry["id"]] = (
                languages[0] if languages else "",
                reference,
                steps,
            )
            shown = {}
            for name, low, high in (
                ("guidance", 0.0, 3.0),
                ("class_temperature", 0.0, 1.0),
                ("audio_chunk", 0.0, 60.0),
            ):
                value = entry.get(name)
                if (
                    isinstance(value, bool)
                    or not isinstance(value, (int, float))
                    or not math.isfinite(float(value))
                    or not low <= float(value) <= high
                ):
                    continue
                shown[name] = value
            self.tuning[entry["id"]] = shown

    def listed(self) -> list:
        return [
            {"id": voice, "language": language, "installed": True, "cloned": True}
            for voice, (language, _, _) in sorted(self.voices.items())
        ]

    def capabilities(self) -> list:
        return ["speak", "clone", "design", "load"]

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
                log("load device=%s dtype=%s" % (where, str(dtype).split(".")[-1]))
                if where == "cpu":
                    with contextlib.suppress(Exception):
                        import torch

                        torch.set_num_threads(threads_for())
                        torch.set_num_interop_threads(1)
                started = time.monotonic()
                try:
                    self.model = OmniVoice.from_pretrained(
                        self.folder, device_map=where, dtype=dtype
                    )
                except Exception as error:
                    raise EngineError("voice_unreadable", f"cannot load OmniVoice: {error}")
                log(
                    "load ready ms=%d" % int((time.monotonic() - started) * 1000)
                )
        return self.model

    def warm(self, voice: str = ""):
        model = self.load()
        if voice:
            held = self.voices.get(voice)
            if held is not None:
                self.prompt_for(held[1])
            return model
        for _, reference, _ in self.voices.values():
            self.prompt_for(reference)
        return model

    def prompt_of(self, model, reference: str):
        """The clone prompt of a reference, with its transcript when it can be made.

        Transcription loads Whisper, which needs about 3 GB more than the
        weights and is not always possible on a small machine, so a reference
        that cannot be transcribed still gets a prompt, without its text.
        """
        if self.asr is not False:
            try:
                prompt = model.create_voice_clone_prompt(reference)
                self.asr = True
                self.free_asr(model)
                return prompt
            except Exception as error:
                self.asr = False
                self.free_asr(model)
                print(
                    f"the reference was not transcribed, so its clone prompt has no text: {error}",
                    file=sys.stderr,
                )
        return model.create_voice_clone_prompt(reference, ref_text="")

    def free_asr(self, model) -> None:
        if getattr(model, "_asr_pipe", None) is None:
            return
        model._asr_pipe = None
        import gc

        gc.collect()

    def prompt_for(self, reference: str):
        if reference in self.prompts:
            return self.prompts[reference]
        model = self.load()
        cache = reference + ".prompt"
        fresh = os.path.isfile(cache) and os.path.getmtime(cache) >= os.path.getmtime(
            reference
        )
        reused = fresh
        started = time.monotonic()
        with contextlib.redirect_stdout(sys.stderr):
            if fresh:
                try:
                    from omnivoice import VoiceClonePrompt

                    prompt = VoiceClonePrompt.load(cache)
                except Exception:
                    fresh = False
            if not fresh:
                prompt = self.prompt_of(model, reference)
                try:
                    prompt.save(cache)
                except Exception as error:
                    print(f"cannot keep the clone prompt: {error}", file=sys.stderr)
        self.prompts[reference] = prompt
        log(
            "prompt ms=%d reused=%s reference=%s"
            % (
                int((time.monotonic() - started) * 1000),
                reused,
                os.path.basename(reference),
            )
        )
        return prompt

    def speak(
        self,
        text: str,
        voice: str,
        design: str = "",
        language: str = "",
        speed: float = 1.0,
        steps: int | None = None,
        reading: dict | None = None,
    ):
        model = self.load()
        language = (language or "").strip().lower()
        options = {"text": text, "language": language or None, "speed": speed}
        held = self.voices.get(voice)
        if not language and held is not None:
            options["language"] = held[0]
        if steps is None:
            steps = held[2] if held is not None and held[2] is not None else steps_of()
        if steps is not None:
            options["num_step"] = steps
        chosen = dict(self.tuning.get(voice) or {})
        if reading:
            chosen.update(reading)
        if "guidance" in chosen:
            options["guidance_scale"] = chosen["guidance"]
        if "class_temperature" in chosen:
            options["class_temperature"] = chosen["class_temperature"]
        if chosen.get("audio_chunk"):
            options["audio_chunk_duration"] = chosen["audio_chunk"]
            options["audio_chunk_threshold"] = chosen["audio_chunk"]
        if design:
            options["instruct"] = design_of(design)
        else:
            if held is None:
                known = ", ".join(sorted(self.voices)) or "none"
                raise EngineError(
                    "unknown_voice",
                    f"the engine has no voice named {voice}; installed voices: {known}",
                )
            options["voice_clone_prompt"] = self.prompt_for(held[1])
        best = None
        attempts = TAKE_ATTEMPTS if len(text) >= TAKE_MIN_CHARS else 1
        for attempt in range(attempts):
            started = time.monotonic()
            samples, rate = self.render(model, options)
            score = strong_blocks(samples)
            log(
                "render attempt=%d of=%d ms=%d score=%d chars=%d steps=%s"
                % (
                    attempt + 1,
                    attempts,
                    int((time.monotonic() - started) * 1000),
                    score,
                    len(text),
                    steps,
                )
            )
            if best is None or score > best[0]:
                best = (score, samples, rate)
            if score >= STRONG_MIN:
                break
        _, samples, rate = best
        started = time.monotonic()
        pcm16 = (samples * 32767).clip(-32768, 32767).astype("<i2").tobytes()
        log(
            "encode ms=%d bytes=%d rate=%d"
            % (
                int((time.monotonic() - started) * 1000),
                len(pcm16),
                int(rate or SAMPLE_RATE),
            )
        )
        return pcm16, int(rate or SAMPLE_RATE)

    def render(self, model, options: dict):
        import numpy as np
        import torch

        with contextlib.redirect_stdout(sys.stderr), torch.inference_mode():
            result = model.generate(**options)
        if isinstance(result, tuple) and len(result) == 2:
            wav, rate = result
        else:
            wav, rate = result, SAMPLE_RATE
        samples = wav[0] if isinstance(wav, (list, tuple)) else wav
        if hasattr(samples, "squeeze"):
            samples = samples.squeeze()
        if hasattr(samples, "cpu"):
            samples = samples.cpu().numpy()
        samples = np.asarray(samples, dtype=np.float32)
        samples = samples - float(samples.mean())
        peak = float(np.abs(samples).max()) if samples.size else 0.0
        rms = float(np.sqrt((samples * samples).mean())) if samples.size else 0.0
        if peak > 0.0 and rms > 1e-5:
            gain = min(0.12 / rms, 0.9 / peak)
            samples = samples * gain
        return samples, int(rate or SAMPLE_RATE)


def strong_blocks(samples) -> int:
    import numpy as np

    count = 0
    total = samples.size // BLOCK_SAMPLES
    for index in range(2, max(2, total - 2)):
        chunk = samples[index * BLOCK_SAMPLES : (index + 1) * BLOCK_SAMPLES]
        level = float(np.sqrt((chunk * chunk).mean())) if chunk.size else 0.0
        if level >= STRONG_BLOCK:
            count += 1
    return count


def speak_once(
    engine: Engine,
    request_id: int,
    text: str,
    voice: str,
    design: str,
    language: str,
    speed: float,
    steps: int | None,
    reading: dict | None,
):
    return engine.speak(text, voice, design, language, speed, steps, reading)


def speak_job(
    engine: Engine,
    request_id: int,
    text: str,
    voice: str,
    design: str,
    language: str,
    speed: float,
    steps: int | None,
    reading: dict | None,
    done: threading.Event,
) -> None:
    try:
        log("generate id=%s start chars=%s lang=%s" % (request_id, len(text), language))
        with engine.synthesize_lock:
            pcm16, rate = speak_once(
                engine, request_id, text, voice, design, language, speed, steps, reading
            )
        log("generate id=%s done bytes=%s" % (request_id, len(pcm16)))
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
        log("error id=%s code=%s %s" % (request_id, error.code, error))
        reply({"op": "error", "id": request_id, "code": error.code, "message": str(error)})
    except Exception as error:
        log("error id=%s engine_error %s" % (request_id, error))
        reply({"op": "error", "id": request_id, "code": "engine_error", "message": str(error)})
    finally:
        log("generate id=%s released" % request_id)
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


def steps_of_request(request: dict):
    """The steps this request asks for, or nothing when it asks for none."""
    value = request.get("steps")
    if value is None:
        return None
    if isinstance(value, bool) or not isinstance(value, int) or not 4 <= value <= 64:
        raise EngineError("bad_steps", "steps must be a whole number between 4 and 64")
    return value


def number_of(request: dict, name: str, low: float, high: float):
    """One reading knob this request asks for, or nothing when it asks for none."""
    value = request.get(name)
    if value is None:
        return None
    if (
        isinstance(value, bool)
        or not isinstance(value, (int, float))
        or not math.isfinite(float(value))
        or not low <= float(value) <= high
    ):
        raise EngineError(
            f"bad_{name}", f"{name} must be a number between {low} and {high}"
        )
    return value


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
        log("request op=%s id=%s chars=%s" % (op, request.get("id"), len(str(request.get("text") or ""))))
        try:
            if op == "bye":
                if worker is not None and worker.is_alive():
                    worker.join(timeout=30)
                reply({"op": "bye"})
                return 0
            if op == "load":
                request_id(request)
                if not done.is_set():
                    raise EngineError("busy", "the engine is still speaking the previous request")
                if not engine.directory:
                    raise EngineError("weights_missing", detail or "no models folder is set")
                voice = request.get("voice")
                engine.warm(voice if isinstance(voice, str) else "")
                reply({"op": "load", "id": request["id"], "ready": True})
                continue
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
            steps = steps_of_request(request)
            reading = {
                name: number_of(request, name, low, high)
                for name, low, high in (
                    ("guidance", 0.0, 3.0),
                    ("class_temperature", 0.0, 1.0),
                    ("audio_chunk", 0.0, 60.0),
                )
            }
            reading = {
                name: value for name, value in reading.items() if value is not None
            }
            if not done.is_set():
                done.wait(timeout=BUSY_WAIT)
            if not done.is_set():
                raise EngineError("busy", "the engine is still speaking the previous request")
            engine.load()
            done = threading.Event()
            worker = threading.Thread(
                target=speak_job,
                args=(
                    engine,
                    request["id"],
                    text,
                    voice,
                    design,
                    language,
                    speed,
                    steps,
                    reading,
                    done,
                ),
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
