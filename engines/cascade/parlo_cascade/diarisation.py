# SPDX-License-Identifier: AGPL-3.0-only
from pathlib import Path

from .models import models_dir

SAMPLE_RATE = 16_000
MAX_SPEAKERS = 20
FILES = (
    "config.yaml",
    "segmentation/config.yaml",
    "segmentation/pytorch_model.bin",
    "embedding/config.yaml",
    "embedding/pytorch_model.bin",
)


class MissingDiariser(RuntimeError):
    pass


def model_dir(root=None) -> Path:
    return (Path(root) if root else models_dir()) / "pyannote"


def installed(root=None) -> bool:
    folder = model_dir(root)
    return all((folder / name).is_file() for name in FILES)


class Diariser:
    def __init__(self, root=None):
        folder = model_dir(root)
        missing = [name for name in FILES if not (folder / name).is_file()]
        if missing:
            raise MissingDiariser(
                "speaker turns are not installed; add pyannote 3.1 in the Model library"
            )
        try:
            import torch
            from pyannote.audio import Pipeline
        except ImportError as failure:
            raise MissingDiariser(
                "pyannote.audio is not installed; run pip install pyannote.audio"
            ) from failure
        if not torch.cuda.is_available():
            torch.set_num_threads(2)
        try:
            self.pipeline = Pipeline.from_pretrained(str(folder / "config.yaml"))
        except Exception as failure:
            raise MissingDiariser(
                f"pyannote could not open the weights in {folder}: {failure}"
            ) from failure
        self.folder = folder

    def __call__(self, samples, speakers=None) -> list[dict]:
        import numpy as np
        import torch

        audio = np.asarray(samples, dtype="float32")
        if len(audio) < SAMPLE_RATE:
            raise ValueError("speaker turns are measured from at least a second of speech")
        options = {}
        if speakers:
            options["num_speakers"] = max(1, min(int(speakers), MAX_SPEAKERS))
        annotation = self.pipeline(
            {"waveform": torch.from_numpy(audio).unsqueeze(0), "sample_rate": SAMPLE_RATE},
            **options,
        )
        order: dict[str, int] = {}
        turns = []
        for segment, _, label in annotation.itertracks(yield_label=True):
            if label not in order:
                order[label] = min(len(order) + 1, MAX_SPEAKERS)
            turns.append(
                {
                    "start": int(round(segment.start * 1000)),
                    "end": int(round(segment.end * 1000)),
                    "speaker": order[label],
                }
            )
        return turns
