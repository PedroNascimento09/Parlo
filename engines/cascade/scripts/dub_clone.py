# SPDX-License-Identifier: AGPL-3.0-only
import os
from pathlib import Path

import numpy as np

from dub_audio import write_wav
from dub_model import SAMPLE_RATE
from parlo_cascade.engine import MODEL_DIR

MAX_REFERENCE_SECONDS = 10.0


def references(samples, pieces, speaker_names, directory: Path) -> dict[str, Path]:
    gathered: dict[str, list[np.ndarray]] = {}
    for (piece, _), name in zip(pieces, speaker_names):
        window = samples[piece.start : piece.end]
        gathered.setdefault(name, []).append(window)
    written = {}
    for name, windows in gathered.items():
        joined = np.concatenate(windows)
        joined = joined[: int(MAX_REFERENCE_SECONDS * SAMPLE_RATE)]
        if len(joined) < int(0.8 * SAMPLE_RATE):
            raise SystemExit(f"speaker {name} has too little audio to clone")
        path = directory / f"speaker-{name}.wav"
        write_wav(path, joined)
        written[name] = path
    return written


def available() -> bool:
    try:
        import chatterbox  # noqa: F401
    except ImportError:
        return False
    return True


class Studio:
    def __init__(self, directory: Path | None = None):
        if os.environ.get("PARLO_TTS_EXPRESSIVE", "") not in ("1", "true", "on"):
            raise SystemExit(
                "cloning with Chatterbox stays off until PARLO_TTS_EXPRESSIVE=1, "
                "or the switch is turned on in Parlo"
            )
        from chatterbox.tts import ChatterboxTTS

        held = os.environ.get("PARLO_TTS_MODELS_DIR")
        folder = directory or ((Path(held) if held else MODEL_DIR) / "chatterbox")
        if not folder.is_dir():
            raise SystemExit(f"the Chatterbox weights are not installed at {folder}")
        self.model = ChatterboxTTS.from_local(str(folder), device="cpu")
        self.rate = int(getattr(self.model, "sr", 24_000))

    def read(self, text: str, reference: Path) -> np.ndarray:
        import librosa

        wav = self.model.generate(text, audio_prompt_path=str(reference))
        audio = wav.squeeze().cpu().numpy().astype(np.float32)
        if self.rate != SAMPLE_RATE:
            audio = librosa.resample(audio, orig_sr=self.rate, target_sr=SAMPLE_RATE)
        return np.clip(audio, -1.0, 1.0)
