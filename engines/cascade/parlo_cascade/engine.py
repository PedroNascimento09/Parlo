# SPDX-License-Identifier: AGPL-3.0-only
import importlib.util
import json
import os
import sys
import re
import time
import uuid
from dataclasses import dataclass, replace
from pathlib import Path

from .corrections import CLEAN_MODES, clean
from .intelligence import Intelligence, config_path, settings_from_config
from .models import models_dir
from .streaming import OnlineSession, StreamingSession, TextEvent
from .tts import PiperVoice, VoiceUnavailable
from .vad import announce, energy_trim, gate_from_environment

SAMPLE_RATE = 16_000
MIN_SEGMENT_SECONDS = 2.5
SILENCE_RMS = 0.01
SILENCE_HOLD_SECONDS = 0.45
MODEL_DIR = models_dir()
REQUIRED_MODULES = ("numpy", "sherpa_onnx")
DEFAULT_THREADS = 4
KEPT_WRITERS = 2
STT_BACKENDS = (
    "parakeet",
    "parakeet-v2",
    "moonshine",
    "sensevoice",
    "torch-whisper",
    "whisperx",
    "whispercpp",
    "sherpa-whisper",
    "remote",
    "whisper",
    "stream",
)
STT_DEVICES = {
    "parakeet": ("cuda", "directml"),
    "parakeet-v2": ("cuda", "directml"),
    "torch-whisper": ("cuda",),
    "whisperx": ("cuda",),
    "whisper": ("cuda",),
}
INFERENCE_BACKENDS = ("cpu", "cuda", "directml", "vulkan")
WHISPER_SIZES = (
    "tiny",
    "base",
    "small",
    "medium",
    "large-v2",
    "large-v3",
    "large-v3-turbo",
    "distil-large-v3",
)
PARAKEET_DIR = MODEL_DIR / "parakeet"
PARAKEET_V2_DIR = MODEL_DIR / "parakeet-v2"
MOONSHINE_DIR = MODEL_DIR / "moonshine"
MOONSHINE_FILES = (
    "preprocess.onnx",
    "encode.int8.onnx",
    "uncached_decode.int8.onnx",
    "cached_decode.int8.onnx",
    "tokens.txt",
)
SENSEVOICE_DIR = MODEL_DIR / "sensevoice"
SENSEVOICE_FILES = ("model.int8.onnx", "tokens.txt")
TORCH_WHISPER_DIR = MODEL_DIR / "torch-whisper"
TORCH_WHISPER_FILES = (
    "config.json",
    "preprocessor_config.json",
    "tokenizer.json",
    "model.safetensors",
)
WHISPERCPP_DIR = MODEL_DIR / "whispercpp"
SHERPA_WHISPER_DIR = MODEL_DIR / "stream" / "whisper-tiny"
SHERPA_WHISPER_FILES = (
    "tiny-encoder.int8.onnx",
    "tiny-decoder.int8.onnx",
    "tokens.txt",
)
WHISPERX_ALIGN_DIR = MODEL_DIR / "whisperx-align"
WHISPERX_ALIGN_FILES = (
    "config.json",
    "preprocessor_config.json",
    "model.safetensors",
    "vocab.json",
    "special_tokens_map.json",
)
PARAKEET_FILES = ("encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt")
VOICES = {
    "pt": "pt_PT-tugão-medium.onnx",
    "en": "en_US-lessac-medium.onnx",
    "es": "es_ES-shar-medium.onnx",
    "fr": "fr_FR-siwis-medium.onnx",
    "de": "de_DE-thorsten-medium.onnx",
    "it": "it_IT-riccardo-medium.onnx",
    "nl": "nl_NL-nathalie-medium.onnx",
    "ru": "ru_RU-irina-medium.onnx",
    "pl": "pl_PL-gosia-medium.onnx",
    "sv": "sv_SE-lisa-medium.onnx",
    "cs": "cs_CZ-jirka-medium.onnx",
    "da": "da_DK-talesyntese-medium.onnx",
    "fi": "fi_FI-harri-medium.onnx",
    "el": "el_GR-joy-medium.onnx",
    "ro": "ro_RO-mihai-medium.onnx",
    "hu": "hu_HU-anna-medium.onnx",
    "tr": "tr_TR-dfki-medium.onnx",
    "uk": "uk_UA-tetiana-high.onnx",
    "ca": "ca_ES-upc_ona-medium.onnx",
}
GLOSSARY_FILE = Path(__file__).resolve().parent.parent / "glossary.txt"
UNLOAD_DEFAULT_MINUTES = 30
UNLOAD_LIMIT_MINUTES = 1_440
UNITS = ("recognition", "translation", "dictation translation", "voice")


class EngineUnavailable(RuntimeError):
    pass


@dataclass(frozen=True)
class Translation:
    pcm16: bytes
    text: str | None
    latency_ms: int


def available() -> bool:
    return all(importlib.util.find_spec(name) is not None for name in REQUIRED_MODULES)


def configured_unload() -> int:
    minutes = None
    try:
        payload = json.loads(config_path().read_text(encoding="utf-8"))
        minutes = payload.get("unload") if isinstance(payload, dict) else None
    except (OSError, ValueError):
        minutes = None
    if isinstance(minutes, bool) or not isinstance(minutes, int):
        from_environment = os.environ.get("PARLO_UNLOAD_MINUTES")
        try:
            minutes = int(from_environment) if from_environment else UNLOAD_DEFAULT_MINUTES
        except ValueError:
            minutes = UNLOAD_DEFAULT_MINUTES
    return max(0, min(minutes, UNLOAD_LIMIT_MINUTES))


def policy_table() -> tuple[int, dict[str, int], bool]:
    policies: dict[str, int] = {}
    manage = True
    try:
        payload = json.loads(config_path().read_text(encoding="utf-8"))
    except (OSError, ValueError):
        payload = {}
    if isinstance(payload, dict):
        stored = payload.get("policies")
        if isinstance(stored, dict):
            for unit, minutes in stored.items():
                if (
                    unit in UNITS
                    and isinstance(minutes, int)
                    and not isinstance(minutes, bool)
                ):
                    policies[unit] = max(0, min(minutes, UNLOAD_LIMIT_MINUTES))
        if isinstance(payload.get("manage_memory"), bool):
            manage = payload["manage_memory"]
    return configured_unload(), policies, manage


def pcm16_to_float(pcm16: bytes):
    import numpy as np

    usable = len(pcm16) - (len(pcm16) % 2)
    if usable == 0:
        return np.zeros(0, dtype="float32")
    samples = np.frombuffer(pcm16, dtype="<i2", count=usable // 2)
    return samples.astype("float32") / 32_768.0


def float_to_pcm16(samples) -> bytes:
    import numpy as np

    clipped = np.clip(np.asarray(samples, dtype="float32"), -1.0, 1.0)
    return (clipped * 32_767).astype("<i2").tobytes()


def wav_bytes(samples) -> bytes:
    import io
    import wave

    buffer = io.BytesIO()
    with wave.open(buffer, "wb") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(SAMPLE_RATE)
        handle.writeframes(float_to_pcm16(samples))
    return buffer.getvalue()


def rms(samples) -> float:
    if len(samples) == 0:
        return 0.0
    import numpy as np

    values = np.asarray(samples, dtype="float32")
    return float(np.sqrt(np.mean(values * values)))


def trim_silence(samples):
    return energy_trim(samples)


def load_glossary(path: Path) -> dict[str, str]:
    if not path.exists():
        return {}
    pairs = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        clean = line.strip()
        if not clean or clean.startswith("#") or "=" not in clean:
            continue
        wrong, _, right = clean.partition("=")
        if wrong.strip() and right.strip():
            pairs[wrong.strip()] = right.strip()
    return pairs


def apply_glossary(text: str, glossary: dict[str, str]) -> str:
    for wrong, right in glossary.items():
        text = re.sub(rf"\b{re.escape(wrong)}\b", right, text, flags=re.IGNORECASE)
    return text


def resample(samples, from_rate: int, to_rate: int):
    import numpy as np

    values = np.asarray(samples, dtype="float32")
    if from_rate == to_rate or values.size == 0:
        return values
    count = max(int(round(values.size * to_rate / from_rate)), 1)
    positions = np.linspace(0, values.size - 1, count)
    return np.interp(positions, np.arange(values.size), values).astype("float32")


class CascadeEngine:
    id = "cascade"
    stream_mode = "reprocess"
    sample_rate = SAMPLE_RATE

    def __init__(self, source: str = "pt", target: str = "en", voice: Path | None = None):
        self.source = source
        self.target = target
        self.target_languages = (target,)
        self.min_segment = float(os.environ.get("PARLO_CASCADE_SEGMENT", MIN_SEGMENT_SECONDS))
        self.model_name = os.environ.get("PARLO_CASCADE_MODEL", "base")
        self.stt = os.environ.get("PARLO_CASCADE_STT", "parakeet").lower()
        if self.stt not in STT_BACKENDS:
            raise ValueError(f"unknown recogniser {self.stt}, expected {STT_BACKENDS}")
        if self.stt == "whisper" and self.model_name not in WHISPER_SIZES:
            raise ValueError(
                f"unknown whisper model {self.model_name}, expected {WHISPER_SIZES}"
            )
        self.device_requested = os.environ.get("PARLO_CASCADE_DEVICE", "cpu").strip().lower()
        if self.device_requested not in INFERENCE_BACKENDS:
            raise ValueError(
                f"unknown inference backend {self.device_requested}, expected {INFERENCE_BACKENDS}"
            )
        self.device = "cpu"
        self.device_note = ""
        threads = os.environ.get("PARLO_CASCADE_THREADS")
        self.threads = int(threads) if threads else DEFAULT_THREADS
        self.captions = os.environ.get("PARLO_CASCADE_CAPTIONS") == "1"
        self.dictate = os.environ.get("PARLO_CASCADE_DICTATE") == "1"
        self.clean_mode = os.environ.get("PARLO_CASCADE_CLEAN", "light").lower()
        self.trim = os.environ.get("PARLO_CASCADE_TRIM", "1") != "0"
        self.vad_mode = os.environ.get("PARLO_CASCADE_VAD", "silero").strip().lower()
        self.vad_note = ""
        self._gate = None
        if self.clean_mode not in CLEAN_MODES:
            raise ValueError(
                f"unknown cleanup mode {self.clean_mode}, expected {CLEAN_MODES}"
            )
        self.last_original = ""
        self.last_engine = ""
        self.last_timings: dict[str, float] = {}
        self.touched: dict[str, float] = {}
        self.intelligence = Intelligence(settings_from_config(self.clean_mode), source)
        self.glossary = load_glossary(GLOSSARY_FILE)
        self._explicit_voice = voice
        self.voice_path = voice or MODEL_DIR / VOICES.get(target, VOICES["pt"])
        self._buffer = bytearray()
        self._ready = available()
        self._stt = None
        self._aligner = None
        self._tts = None
        self._translator = None
        self._writers: dict[str, object] = {}
        self._stream: StreamingSession | OnlineSession | None = None
        self._online = None
        self.stream_mode = "online" if self.stt == "stream" else "reprocess"
        self._silent_seconds = 0.0
        self._embedder = None
        self._diariser = None

    @property
    def available(self) -> bool:
        return self._ready

    def warmup_stages(self) -> tuple[str, ...]:
        if not self._ready:
            return ()
        labels = ["recognition"]
        if not self.dictate:
            labels.append("translation")
            if self.voice_path.exists():
                labels.append("voice")
        return tuple(labels)

    def warmup(self) -> None:
        for label in self.warmup_stages():
            self.warmup_stage(label)

    def warmup_stage(self, label: str) -> None:
        stages = {
            "recognition": self._load_stt,
            "translation": self._translate_warmup,
            "voice": self._synthesize_warmup,
        }
        stage = stages.get(label)
        if stage is None:
            raise ValueError(f"unknown warmup stage {label}")
        try:
            stage()
        except Exception as error:
            print(f"warmup deferred for {label}: {error}", file=sys.stderr)

    def _translate_warmup(self) -> None:
        self._translate("warmup")

    def _synthesize_warmup(self) -> None:
        self._synthesize("warmup")

    def _load_stt(self):
        if self._stt is not None:
            return self._stt
        backend = self._stt_backend()
        try:
            self._stt = self._open_stt(backend)
        except Exception as error:
            if backend == "cpu":
                raise
            self.device_note = (
                f"{backend} could not start: {error}, so the words are read on the processor"
            )
            print(
                f"inference: {self.stt} fell back to cpu because {backend} could not start: {error}",
                file=sys.stderr,
                flush=True,
            )
            self._stt = self._open_stt("cpu")
            self.device = "cpu"
        else:
            self.device = backend
            print(f"inference: {self.stt} reads on {backend}", file=sys.stderr, flush=True)
        return self._stt

    def _stt_backend(self) -> str:
        requested = self.device_requested
        if requested == "cpu":
            return "cpu"
        if requested not in STT_DEVICES.get(self.stt, ()):
            self.device_note = (
                f"{self.stt} has no {requested} backend, so the words are read on the processor"
            )
            print(
                f"inference: {self.stt} has no {requested} backend, so it reads on cpu",
                file=sys.stderr,
                flush=True,
            )
            return "cpu"
        return requested

    def _open_stt(self, backend: str):
        if self.stt in ("parakeet", "parakeet-v2"):
            import sherpa_onnx

            folder = PARAKEET_DIR if self.stt == "parakeet" else PARAKEET_V2_DIR
            missing = [name for name in PARAKEET_FILES if not (folder / name).is_file()]
            if missing:
                raise EngineUnavailable(
                    f"missing {self.stt} files {missing}; run engines/cascade/scripts/setup_models.py"
                )
            return sherpa_onnx.OfflineRecognizer.from_transducer(
                encoder=str(folder / "encoder.int8.onnx"),
                decoder=str(folder / "decoder.int8.onnx"),
                joiner=str(folder / "joiner.int8.onnx"),
                tokens=str(folder / "tokens.txt"),
                num_threads=self.threads,
                model_type="nemo_transducer",
                provider=backend,
            )
        if self.stt == "moonshine":
            import sherpa_onnx

            folder = MOONSHINE_DIR / self.model_name
            missing = [name for name in MOONSHINE_FILES if not (folder / name).is_file()]
            if missing:
                raise EngineUnavailable(
                    f"missing moonshine files {missing}; run engines/cascade/scripts/setup_models.py"
                )
            return sherpa_onnx.OfflineRecognizer.from_moonshine(
                preprocessor=str(folder / "preprocess.onnx"),
                encoder=str(folder / "encode.int8.onnx"),
                uncached_decoder=str(folder / "uncached_decode.int8.onnx"),
                cached_decoder=str(folder / "cached_decode.int8.onnx"),
                tokens=str(folder / "tokens.txt"),
                num_threads=self.threads,
                provider=backend,
            )
        if self.stt == "sensevoice":
            import sherpa_onnx

            missing = [
                name for name in SENSEVOICE_FILES if not (SENSEVOICE_DIR / name).is_file()
            ]
            if missing:
                raise EngineUnavailable(
                    f"missing sensevoice files {missing}; run engines/cascade/scripts/setup_models.py"
                )
            return sherpa_onnx.OfflineRecognizer.from_sense_voice(
                model=str(SENSEVOICE_DIR / "model.int8.onnx"),
                tokens=str(SENSEVOICE_DIR / "tokens.txt"),
                num_threads=self.threads,
                language="auto",
                use_itn=True,
                provider=backend,
            )
        if self.stt == "remote":
            url = os.environ.get("PARLO_CASCADE_REMOTE_URL", "").strip()
            if not url:
                raise EngineUnavailable(
                    "no remote server is set; add its address in Settings, Licences"
                )
            return {
                "url": url,
                "model": os.environ.get("PARLO_CASCADE_REMOTE_MODEL", "").strip(),
                "key": os.environ.get("PARLO_CASCADE_REMOTE_KEY", "").strip(),
            }
        if self.stt == "sherpa-whisper":
            import sherpa_onnx

            missing = [
                name
                for name in SHERPA_WHISPER_FILES
                if not (SHERPA_WHISPER_DIR / name).is_file()
            ]
            if missing:
                raise EngineUnavailable(
                    f"missing whisper files {missing}; run engines/cascade/scripts/setup_models.py"
                )
            return sherpa_onnx.OfflineRecognizer.from_whisper(
                encoder=str(SHERPA_WHISPER_DIR / "tiny-encoder.int8.onnx"),
                decoder=str(SHERPA_WHISPER_DIR / "tiny-decoder.int8.onnx"),
                tokens=str(SHERPA_WHISPER_DIR / "tokens.txt"),
                language=self.source or "en",
                task="transcribe",
                num_threads=self.threads,
                decoding_method="greedy_search",
                provider=backend,
            )
        if self.stt == "whispercpp":
            import shutil

            folder = WHISPERCPP_DIR / "bin" / "Release"
            binary = folder / "whisper-cli.exe"
            if not binary.is_file():
                binary = folder / "main.exe"
            if not binary.is_file():
                found = shutil.which("whisper-cli")
                if found is None:
                    raise EngineUnavailable(
                        "whisper.cpp is not installed; run engines/cascade/scripts/setup_models.py"
                    )
                binary = Path(found)
            if not (WHISPERCPP_DIR / "ggml-base.bin").is_file():
                raise EngineUnavailable(
                    "missing whisper.cpp model ggml-base.bin; run engines/cascade/scripts/setup_models.py"
                )
            return binary
        if self.stt == "whisperx":
            try:
                import whisperx
            except ImportError as error:
                raise EngineUnavailable(
                    "whisperx is not installed; run pip install whisperx"
                ) from error
            align = WHISPERX_ALIGN_DIR / self.source
            missing = [
                name for name in WHISPERX_ALIGN_FILES if not (align / name).is_file()
            ]
            if missing:
                raise EngineUnavailable(
                    f"missing whisperx alignment files {missing}; run engines/cascade/scripts/setup_models.py"
                )
            device = "cuda" if backend != "cpu" else "cpu"
            self._aligner = whisperx.load_align_model(
                language_code=self.source,
                device=device,
                model_name=str(align),
            )
            return whisperx.load_model(
                self.model_name,
                device,
                compute_type="int8" if device == "cpu" else "float16",
            )
        if self.stt == "torch-whisper":
            import torch
            from transformers import pipeline

            folder = TORCH_WHISPER_DIR / self.model_name
            missing = [
                name for name in TORCH_WHISPER_FILES if not (folder / name).is_file()
            ]
            if missing:
                raise EngineUnavailable(
                    f"missing torch-whisper files {missing}; run engines/cascade/scripts/setup_models.py"
                )
            return pipeline(
                "automatic-speech-recognition",
                model=str(folder),
                device=0 if backend != "cpu" else -1,
                torch_dtype=torch.float16 if backend != "cpu" else torch.float32,
            )
        from faster_whisper import WhisperModel

        return WhisperModel(
            self.model_name,
            device=backend,
            compute_type="int8" if backend == "cpu" else "float16",
            cpu_threads=self.threads,
        )

    def loaded_units(self) -> tuple[str, ...]:
        units = []
        if self._stt is not None:
            units.append("recognition")
        if self._translator is not None:
            units.append("translation")
        if self._writers:
            units.append("dictation translation")
        if self._tts is not None:
            units.append("voice")
        return tuple(units)

    def _touch(self, unit: str) -> None:
        self.touched[unit] = time.time()

    def policy(self, unit: str) -> tuple[int, str]:
        default, policies, _ = policy_table()
        if unit in policies:
            return policies[unit], "model"
        return default, "global"

    def lifecycle(self, now: float | None = None) -> dict:
        moment = time.time() if now is None else now
        _, _, manage = policy_table()
        loaded = set(self.loaded_units())
        units = []
        for unit in UNITS:
            minutes, origin = self.policy(unit)
            used = self.touched.get(unit)
            units.append(
                {
                    "unit": unit,
                    "state": "loaded" if unit in loaded else "unloaded",
                    "idle_seconds": None if used is None else max(0, int(moment - used)),
                    "policy": minutes,
                    "policy_origin": origin,
                }
            )
        return {"manage": manage, "units": units}

    def load_unit(self, unit: str) -> None:
        if unit == "recognition":
            self._load_stt()
        elif unit == "translation":
            self._load_translation()
        elif unit == "dictation translation":
            self._load_writer(self.target)
        elif unit == "voice":
            self._load_voice()
        else:
            raise ValueError(f"unknown unit {unit}")
        self._touch(unit)

    def unload_unit(self, unit: str) -> bool:
        if unit == "recognition":
            held = self._stt is not None
            self._stt = None
        elif unit == "translation":
            held = self._translator is not None
            self._translator = None
        elif unit == "dictation translation":
            held = bool(self._writers)
            self._writers.clear()
        elif unit == "voice":
            held = self._tts is not None
            self._release_voice()
        else:
            raise ValueError(f"unknown unit {unit}")
        self.touched.pop(unit, None)
        return held

    def unload_if_idle(self, now: float | None = None) -> tuple[str, ...]:
        _, _, manage = policy_table()
        if not manage:
            return ()
        moment = time.time() if now is None else now
        dropped = []
        for unit in self.loaded_units():
            minutes, _ = self.policy(unit)
            if minutes <= 0:
                continue
            used = self.touched.get(unit)
            if used is None or moment - used < minutes * 60:
                continue
            if self.unload_unit(unit):
                dropped.append(unit)
        return tuple(dropped)

    def set_pair(self, source: str, target: str) -> None:
        source = source.strip().lower()
        target = target.strip().lower()
        if (
            len(source) != 2
            or len(target) != 2
            or not source.isalpha()
            or not target.isalpha()
        ):
            raise ValueError("a language pair needs two letter codes")
        if source == target:
            raise ValueError("the two languages must differ")
        if source == self.source and target == self.target:
            return
        self._release_voice()
        self._translator = None
        if source != self.source:
            self._writers.clear()
        self._buffer.clear()
        self._stream = None
        self._silent_seconds = 0.0
        self.source = source
        self.target = target
        self.target_languages = (target,)
        self.voice_path = self._explicit_voice or MODEL_DIR / VOICES.get(
            target, VOICES["pt"]
        )
        self.intelligence = Intelligence(settings_from_config(self.clean_mode), source)

    def translate(self, pcm16: bytes) -> Translation:
        if not self._ready:
            raise EngineUnavailable(
                "install the cascade requirements: pip install -r engines/cascade/requirements.txt"
            )
        self._buffer.extend(pcm16)
        if len(self._buffer) < int(self.min_segment * SAMPLE_RATE * 2):
            return Translation(b"", None, 0)

        buffered = pcm16_to_float(bytes(self._buffer))
        self._buffer.clear()
        return self._speak_buffer(buffered)

    def flush(self) -> Translation:
        if not self._ready:
            raise EngineUnavailable(
                "install the cascade requirements: pip install -r engines/cascade/requirements.txt"
            )
        if not self._buffer:
            return Translation(b"", None, 0)
        buffered = pcm16_to_float(bytes(self._buffer))
        self._buffer.clear()
        return self._speak_buffer(buffered)

    def _speak_buffer(self, buffered) -> Translation:
        if rms(buffered) < SILENCE_RMS:
            return Translation(b"", None, 0)

        started = time.perf_counter()
        text = self._transcribe(buffered)
        if not text:
            return Translation(b"", None, 0)
        if self.dictate:
            self.intelligence = Intelligence(
                settings_from_config(self.clean_mode, "cleanup"), self.source
            )
            edit = self.intelligence.edit(text)
            self.last_original = edit.original
            self.last_engine = edit.engine
            elapsed = int((time.perf_counter() - started) * 1000)
            return Translation(pcm16=b"", text=edit.text, latency_ms=elapsed)
        translated = self._translate(text)
        if self.captions:
            elapsed = int((time.perf_counter() - started) * 1000)
            return Translation(pcm16=b"", text=translated, latency_ms=elapsed)
        try:
            audio = self._synthesize(translated)
        except VoiceUnavailable as error:
            raise EngineUnavailable(str(error)) from error
        elapsed = int((time.perf_counter() - started) * 1000)
        return Translation(pcm16=audio, text=translated, latency_ms=elapsed)

    def translate_file(self, pcm16: bytes) -> Translation:
        if not self._ready:
            raise EngineUnavailable(
                "install the cascade requirements: pip install -r engines/cascade/requirements.txt"
            )
        samples = pcm16_to_float(pcm16)
        if len(samples) == 0:
            return Translation(b"", None, 0)

        started = time.perf_counter()
        step = int(self.min_segment * SAMPLE_RATE)
        texts = []
        for start in range(0, len(samples), step):
            chunk = samples[start:start + step]
            if rms(chunk) < SILENCE_RMS:
                continue
            text = self._transcribe(chunk)
            if text:
                texts.append(text)
        self.unload_unit("recognition")
        if not texts:
            return Translation(b"", None, 0)

        if self.dictate:
            self.intelligence = Intelligence(
                settings_from_config(self.clean_mode, "cleanup"), self.source
            )
            edited = []
            for text in texts:
                edit = self.intelligence.edit(text)
                self.last_original = edit.original
                self.last_engine = edit.engine
                edited.append(edit.text)
            elapsed = int((time.perf_counter() - started) * 1000)
            return Translation(b"", " ".join(edited), elapsed)

        translated = [self._translate(text) for text in texts]
        if self.captions:
            elapsed = int((time.perf_counter() - started) * 1000)
            return Translation(b"", " ".join(translated), elapsed)

        audio = bytearray()
        for text in translated:
            audio.extend(self._synthesize(text))
        elapsed = int((time.perf_counter() - started) * 1000)
        return Translation(bytes(audio), " ".join(translated), elapsed)

    def transcribe(self, pcm16: bytes) -> str:
        return self.transcribe_timed(pcm16)[0]

    def transcribe_timed(self, pcm16: bytes) -> tuple[str, list[dict]]:
        if not self._ready:
            raise EngineUnavailable(
                "install the cascade requirements: pip install -r engines/cascade/requirements.txt"
            )
        samples = pcm16_to_float(pcm16)
        if len(samples) == 0:
            return "", []
        return self._transcribe_timed(samples)

    def clean_text(self, text: str, mode: str | None = None) -> str:
        spoken = text.strip()
        if not spoken:
            return ""
        settings = settings_from_config(self.clean_mode, "cleanup")
        if mode in CLEAN_MODES:
            settings = replace(settings, clean=mode)
        edit = Intelligence(settings, self.source).edit(spoken)
        self.last_original = edit.original
        self.last_engine = edit.engine
        return edit.text

    def speak(self, text: str) -> bytes:
        if not self._ready:
            raise EngineUnavailable(
                "install the cascade requirements: pip install -r engines/cascade/requirements.txt"
            )
        spoken = text.strip()
        if not spoken:
            raise ValueError("text must not be empty")
        try:
            return self._synthesize(spoken)
        except VoiceUnavailable as failure:
            raise EngineUnavailable(str(failure)) from failure

    def diarize(self, pcm16: bytes, speakers: int | None = None) -> list[dict]:
        from .diarisation import Diariser, MissingDiariser

        if self._diariser is None:
            try:
                self._diariser = Diariser()
            except MissingDiariser as failure:
                raise EngineUnavailable(str(failure)) from failure
        return self._diariser(pcm16_to_float(pcm16), speakers)

    def embed(self, pcm16: bytes) -> list[float]:
        from .speakers import Embedder, MissingSpeakerModel

        if self._embedder is None:
            try:
                self._embedder = Embedder()
            except MissingSpeakerModel as failure:
                raise EngineUnavailable(str(failure)) from failure
        return self._embedder(pcm16_to_float(pcm16))

    def write(
        self, pcm16: bytes, target: str | None = None, clean_mode: str | None = None
    ) -> tuple[str, str]:
        self.last_warning = ""
        started = time.perf_counter()
        text = self.transcribe(pcm16)
        decoded = time.perf_counter()
        if not text:
            self.last_timings = {
                "decode_ms": round((decoded - started) * 1000, 1),
                "post_ms": 0.0,
            }
            return "", ""
        mode = clean_mode if clean_mode in CLEAN_MODES else self.clean_mode
        if mode in CLEAN_MODES:
            settings = settings_from_config(self.clean_mode, "cleanup")
            if clean_mode in CLEAN_MODES:
                settings = replace(settings, clean=clean_mode)
            self.intelligence = Intelligence(settings, self.source)
            edit = self.intelligence.edit(text)
            self.last_original = edit.original
            self.last_engine = edit.engine
            text = edit.text
            if not text:
                self.last_timings = {
                    "decode_ms": round((decoded - started) * 1000, 1),
                    "post_ms": round((time.perf_counter() - decoded) * 1000, 1),
                }
                return "", ""
        self.last_timings = {
            "decode_ms": round((decoded - started) * 1000, 1),
            "post_ms": round((time.perf_counter() - decoded) * 1000, 1),
        }
        language = (target or self.target).lower()
        if language == self.source:
            return text, text
        try:
            translator = self._load_writer(language)
            self._touch("dictation translation")
            return text, translator(text)
        except Exception as failure:
            print(
                f"translation: off, because {failure}; the words stay as spoken",
                file=sys.stderr,
                flush=True,
            )
            return text, ""

    def stream(self, pcm16: bytes) -> list[TextEvent]:
        return self._feed_stream(pcm16, 6.0)

    def stream_window(self, pcm16: bytes, segment: float) -> list[TextEvent]:
        return self._feed_stream(pcm16, segment)

    def _feed_stream(self, pcm16: bytes, segment: float) -> list[TextEvent]:
        if not self._ready:
            raise EngineUnavailable(
                "install the cascade requirements: pip install -r engines/cascade/requirements.txt"
            )
        window = 6.0 if segment < 0.4 or segment > 30 else float(segment)
        if getattr(self, "stream_segment", 6.0) != window:
            self._stream = None
            self.stream_segment = window
        samples = pcm16_to_float(pcm16)
        if self.stt == "stream":
            if not isinstance(self._stream, OnlineSession):
                self._stream = OnlineSession(
                    self._online_transcriber(), segment_seconds=window
                )
            return self._stream.feed(samples)
        if self._stream is None:
            self._stream = StreamingSession(self._transcribe, segment_seconds=window)
        return self._stream.feed(samples)

    def _online_transcriber(self):
        from .online import OnlineTranscriber, StreamingUnavailable, model_folder

        if self._online is None:
            name = os.environ.get("PARLO_CASCADE_STREAM_MODEL", "en").strip() or "en"
            try:
                self._online = OnlineTranscriber(model_folder(name))
            except StreamingUnavailable as failure:
                raise EngineUnavailable(str(failure)) from failure
            print(f"stream: native partials from {name}", file=sys.stderr, flush=True)
        return self._online

    def close_stream(self) -> list[TextEvent]:
        if self._stream is None:
            return []
        return self._stream.close()

    def _load_translation(self):
        from . import mt

        if self._translator is None:
            translator = mt.from_environment(self.source, self.target)
            if translator is None:
                raise EngineUnavailable(
                    f"no translation model for {self.source}->{self.target}; "
                    "run engines/cascade/scripts/setup_models.py"
                )
            self._translator = translator
        return self._translator

    def _load_writer(self, language: str):
        from . import mt

        translator = self._writers.pop(language, None)
        if translator is None:
            translator = mt.from_environment(self.source, language)
            if translator is None:
                raise EngineUnavailable(
                    f"no translation model for {self.source}->{language}; "
                    "run engines/cascade/scripts/setup_models.py"
                )
            print(
                f"translation: on, {self.source} to {language}",
                file=sys.stderr,
                flush=True,
            )
            while len(self._writers) >= KEPT_WRITERS:
                self._writers.pop(next(iter(self._writers)))
        self._writers[language] = translator
        return translator

    def _release_voice(self) -> None:
        voice, self._tts = self._tts, None
        close = getattr(voice, "close", None)
        if callable(close):
            close()

    def _load_voice(self):
        if self._tts is None:
            if not self.voice_path.is_file():
                raise EngineUnavailable(f"the voice {self.voice_path.name} is not installed")
            self._tts = PiperVoice(self.voice_path)
        return self._tts

    def _voice_gate(self):
        if self._gate is None:
            wanted = self.vad_mode if self.trim else "off"
            self._gate, self.vad_note = gate_from_environment(wanted)
            announce(self._gate, self.vad_note)
        return self._gate

    def _transcribe(self, samples) -> str:
        return self._transcribe_timed(samples)[0]

    def _transcribe_timed(self, samples) -> tuple[str, list[dict]]:
        import numpy as np

        from .words import from_aligned, from_chunks, from_whisper, merge

        samples = np.asarray(samples, dtype="float32")
        samples = self._voice_gate().trim(samples)
        if rms(samples) < SILENCE_RMS:
            return "", []
        model = self._load_stt()
        self._touch("recognition")
        if self.stt == "remote":
            return self._transcribe_remote(samples, model)
        if self.stt == "whispercpp":
            return self._transcribe_cpp(samples, model)
        if self.stt == "whisperx":
            import whisperx

            result = model.transcribe(samples, batch_size=8, language=self.source)
            aligned = whisperx.align(
                result["segments"],
                self._aligner[0],
                self._aligner[1],
                samples,
                self.device,
                return_char_alignments=False,
            )
            text = " ".join(
                str(segment.get("text", "")).strip()
                for segment in aligned["segments"]
            ).strip()
            words = from_aligned(aligned["segments"])
            return apply_glossary(text, self.glossary), words
        if self.stt == "torch-whisper":
            result = model(
                samples,
                return_timestamps="word",
                generate_kwargs={"language": self.source},
            )
            text = str(result.get("text", "")).strip()
            words = from_chunks(result.get("chunks") or [])
            return apply_glossary(text, self.glossary), words
        if self.stt in (
            "parakeet",
            "parakeet-v2",
            "moonshine",
            "sensevoice",
            "sherpa-whisper",
        ):
            stream = model.create_stream()
            stream.accept_waveform(SAMPLE_RATE, samples)
            model.decode_stream(stream)
            result = stream.result
            text = result.text.strip()
            tokens = list(getattr(result, "tokens", []) or [])
            starts = list(getattr(result, "timestamps", []) or [])
            durations = getattr(result, "durations", None)
            words = merge(tokens, starts, list(durations) if durations else None)
        else:
            segments, _ = model.transcribe(
                np.asarray(samples, dtype="float32"),
                language=self.source,
                vad_filter=False,
                beam_size=1,
                condition_on_previous_text=False,
                word_timestamps=True,
            )
            segments = list(segments)
            text = " ".join(segment.text.strip() for segment in segments).strip()
            words = from_whisper(segments)
        return apply_glossary(text, self.glossary), words

    def _transcribe_remote(self, samples, server: dict) -> tuple[str, list[dict]]:
        import json
        import urllib.error
        import urllib.request

        boundary = "parlo" + uuid.uuid4().hex
        fields = [("file", "audio.wav", wav_bytes(samples), "audio/wav")]
        if server["model"]:
            fields.append(("model", None, server["model"].encode(), None))
        if self.source:
            fields.append(("language", None, self.source.encode(), None))
        body = bytearray()
        for name, filename, value, kind in fields:
            body.extend(f"--{boundary}\r\n".encode())
            if filename is None:
                body.extend(f'Content-Disposition: form-data; name="{name}"\r\n'.encode())
            else:
                body.extend(
                    f'Content-Disposition: form-data; name="{name}"; filename="{filename}"\r\n'.encode()
                )
                body.extend(f"Content-Type: {kind}\r\n".encode())
            body.extend(b"\r\n")
            body.extend(value)
            body.extend(b"\r\n")
        body.extend(f"--{boundary}--\r\n".encode())
        request = urllib.request.Request(
            server["url"].rstrip("/") + "/audio/transcriptions",
            data=bytes(body),
            method="POST",
            headers={"Content-Type": f"multipart/form-data; boundary={boundary}"},
        )
        if server["key"]:
            request.add_header("Authorization", "Bearer " + server["key"])
        try:
            with urllib.request.urlopen(request, timeout=180) as answer:
                report = json.loads(answer.read().decode("utf-8"))
        except urllib.error.HTTPError as error:
            detail = error.read().decode("utf-8", "replace").strip()
            raise EngineUnavailable(
                f"the remote server refused the audio: {error.code} {detail[-160:]}"
            ) from error
        except (urllib.error.URLError, OSError) as error:
            raise EngineUnavailable(f"the remote server did not answer: {error}") from error
        text = str(report.get("text", "")).strip()
        return apply_glossary(text, self.glossary), []

    def _transcribe_cpp(self, samples, binary: Path) -> tuple[str, list[dict]]:
        import json
        import subprocess
        import tempfile
        import wave

        language = self.source if self.source else "auto"
        with tempfile.TemporaryDirectory() as folder:
            audio = Path(folder) / "audio.wav"
            with wave.open(str(audio), "wb") as handle:
                handle.setnchannels(1)
                handle.setsampwidth(2)
                handle.setframerate(SAMPLE_RATE)
                handle.writeframes(float_to_pcm16(samples))
            prefix = Path(folder) / "text"
            outcome = subprocess.run(
                [
                    str(binary),
                    "-m",
                    str(WHISPERCPP_DIR / "ggml-base.bin"),
                    "-f",
                    str(audio),
                    "-l",
                    language,
                    "-oj",
                    "-of",
                    str(prefix),
                    "-np",
                ],
                cwd=str(binary.parent),
                capture_output=True,
                timeout=600,
            )
            if outcome.returncode != 0:
                message = outcome.stderr.decode("utf-8", "replace").strip()
                raise EngineUnavailable(f"whisper.cpp failed: {message[-200:]}")
            report = json.loads((prefix.with_suffix(".json")).read_text(encoding="utf-8"))
        text = " ".join(
            str(segment.get("text", "")).strip()
            for segment in report.get("transcription") or []
        ).strip()
        return apply_glossary(text, self.glossary), []

    def translate_text(self, provider: str, source: str, target: str, text: str, key: str = "", url: str = "", model: str = "") -> str:
        from . import remote_mt

        wanted = (provider or "").strip() or (os.environ.get("PARLO_CASCADE_MT") or "").strip()
        if not wanted:
            raise EngineUnavailable("no translator is picked")
        changed = {}
        for variable, value in (("PARLO_MT_KEY", key), ("PARLO_LLM_URL", url), ("PARLO_LLM_MODEL", model)):
            changed[variable] = os.environ.get(variable)
            if value:
                os.environ[variable] = value
            elif variable in os.environ:
                del os.environ[variable]
        try:
            translator = remote_mt.from_environment(wanted, source, target)
            if translator is None:
                raise EngineUnavailable("that translator cannot answer for this pair")
            return translator(text)
        finally:
            for variable, previous in changed.items():
                if previous is None:
                    os.environ.pop(variable, None)
                else:
                    os.environ[variable] = previous

    def _translate(self, text: str) -> str:
        self._touch("translation")
        return self._load_translation()(text)

    def _synthesize(self, text: str, length_scale: float | None = None) -> bytes:
        self._touch("voice")
        pcm16, rate = self._load_voice().synthesize(text, length_scale)
        return float_to_pcm16(resample(pcm16_to_float(pcm16), rate, SAMPLE_RATE))
