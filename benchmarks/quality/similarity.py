# SPDX-License-Identifier: AGPL-3.0-only
"""Measures speaker similarity between a reference recording and a clone.

The number is the cosine between two CAM++ speaker embeddings (3D-Speaker,
Apache-2.0, exported for sherpa-onnx). It says how much of the speaker survived
the clone, not how good the audio sounds: a take can be similar and still be
flat, clipped or wrong. The run file is shaped for `parlo eval --run`.
"""

import argparse
import json
import sys
from datetime import datetime, timezone
from pathlib import Path

TARGET_RATE = 16000
MIN_SECONDS = 1.0
DEFAULT_MODEL = "3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx"


def cosine(left: list, right: list) -> float:
    if not left or len(left) != len(right):
        raise ValueError(
            f"two speaker embeddings of {len(left)} and {len(right)} values cannot be compared"
        )
    dot = sum(a * b for a, b in zip(left, right))
    left_norm = sum(value * value for value in left) ** 0.5
    right_norm = sum(value * value for value in right) ** 0.5
    if left_norm == 0.0 or right_norm == 0.0:
        raise ValueError("a speaker embedding of zeros has no direction")
    return dot / (left_norm * right_norm)


def read_audio(path: Path):
    import librosa
    import numpy

    samples, rate = librosa.load(path, sr=None, mono=True)
    if samples.size == 0:
        raise ValueError(f"{path} carries no samples")
    seconds = samples.size / float(rate)
    if seconds < MIN_SECONDS:
        raise ValueError(
            f"{path} lasts {seconds:.2f} s; a speaker embedding needs at least {MIN_SECONDS:.0f} s"
        )
    if rate != TARGET_RATE:
        samples = librosa.resample(samples, orig_sr=rate, target_sr=TARGET_RATE)
    return numpy.asarray(samples, dtype=numpy.float32)


def embed(extractor, samples) -> list:
    stream = extractor.create_stream()
    stream.accept_waveform(TARGET_RATE, samples)
    stream.input_finished()
    if not extractor.is_ready(stream):
        raise ValueError("the speaker embedding extractor is not ready")
    return [float(value) for value in extractor.compute(stream)]


def load(model: Path):
    import sherpa_onnx

    if not model.is_file():
        raise ValueError(f"the speaker model is not at {model}")
    config = sherpa_onnx.SpeakerEmbeddingExtractorConfig(
        model=str(model), num_threads=1, debug=False, provider="cpu"
    )
    if not config.validate():
        raise ValueError(f"the speaker model at {model} does not load")
    return sherpa_onnx.SpeakerEmbeddingExtractor(config)


def build(reference: Path, clones: list, model: Path) -> dict:
    extractor = load(model)
    reference_embedding = embed(extractor, read_audio(reference))
    entries = []
    for clone in clones:
        cloned_embedding = embed(extractor, read_audio(clone))
        entries.append(
            {
                "id": clone.stem,
                "reference": str(reference),
                "cloned": str(clone),
                "reference_embedding": reference_embedding,
                "cloned_embedding": cloned_embedding,
                "cosine": round(cosine(reference_embedding, cloned_embedding), 4),
            }
        )
    return {
        "corpus": f"speaker similarity, {len(entries)} pair(s) against one reference",
        "conditions": (
            f"CAM++ speaker embeddings ({model.name}) on this machine, "
            "cosine between the reference recording and each clone; it measures "
            "the speaker, not the naturalness of the audio"
        ),
        "clones": entries,
        "measurements": [],
        "measured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
    }


def parse(argv: list) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Measure how much of a speaker a clone kept."
    )
    parser.add_argument("--reference", required=True, help="the recording a clone was made from")
    parser.add_argument("--cloned", required=True, nargs="+", help="one or more cloned wavs")
    parser.add_argument(
        "--models-dir",
        default="engines/cascade/models",
        help="where the speaker model lives, the folder the product uses",
    )
    parser.add_argument("--model", default="", help="override the speaker model file")
    parser.add_argument("--out", default="", help="write the run file as JSON to this path")
    return parser.parse_args(argv)


def main(argv: list) -> int:
    args = parse(argv)
    model = Path(args.model) if args.model else Path(args.models_dir) / DEFAULT_MODEL
    try:
        run = build(Path(args.reference), [Path(path) for path in args.cloned], model)
    except (OSError, ValueError) as error:
        print(f"similarity: {error}", file=sys.stderr)
        return 1
    for entry in run["clones"]:
        print(f"{entry['id']}: cosine {entry['cosine']:.3f} against {entry['reference']}")
    if args.out:
        Path(args.out).write_text(json.dumps(run, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"wrote {args.out}; parlo eval --run {args.out} prints it again")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
