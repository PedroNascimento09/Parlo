# SPDX-License-Identifier: AGPL-3.0-only
import os
from pathlib import Path

SAMPLE_RATE = 16_000


class StreamingUnavailable(RuntimeError):
    pass


def model_folder(name: str) -> Path:
    root = Path(os.environ.get("PARLO_MODELS_DIR") or ".")
    return root / "stream" / name


def _pick(folder: Path, prefix: str) -> Path:
    matches = sorted(folder.glob(f"{prefix}*.onnx"))
    if not matches:
        raise StreamingUnavailable(
            f"no {prefix} model in {folder}; install the streaming recogniser"
        )
    quantised = [path for path in matches if ".int8." in path.name]
    return (quantised or matches)[0]


class OnlineTranscriber:
    """A streaming recogniser that answers with the words heard so far.

    Audio is decoded as it arrives, so a partial arrives before the phrase ends,
    instead of the whole buffer being read again every window.
    """

    sample_rate = SAMPLE_RATE

    def __init__(self, folder: Path, threads: int = 2):
        try:
            import sherpa_onnx
        except ImportError as failure:
            raise StreamingUnavailable(
                "install the cascade requirements to dictate with a streaming recogniser"
            ) from failure
        folder = Path(folder)
        tokens = folder / "tokens.txt"
        if not tokens.is_file():
            raise StreamingUnavailable(f"{tokens} is missing; install the streaming recogniser")
        self.folder = folder
        if "paraformer" in folder.name:
            self.recognizer = sherpa_onnx.OnlineRecognizer.from_paraformer(
                tokens=str(tokens),
                encoder=str(_pick(folder, "encoder")),
                decoder=str(_pick(folder, "decoder")),
                num_threads=threads,
                sample_rate=self.sample_rate,
                feature_dim=80,
                decoding_method="greedy_search",
            )
        else:
            self.recognizer = sherpa_onnx.OnlineRecognizer.from_transducer(
                tokens=str(tokens),
                encoder=str(_pick(folder, "encoder")),
                decoder=str(_pick(folder, "decoder")),
                joiner=str(_pick(folder, "joiner")),
                num_threads=threads,
                sample_rate=self.sample_rate,
                feature_dim=80,
                decoding_method="greedy_search",
            )
        self.stream = self.recognizer.create_stream()

    def accept(self, samples) -> str:
        self.stream.accept_waveform(self.sample_rate, samples)
        while self.recognizer.is_ready(self.stream):
            self.recognizer.decode_stream(self.stream)
        return self.recognizer.get_result(self.stream)

    def finish(self) -> str:
        self.stream.input_finished()
        while self.recognizer.is_ready(self.stream):
            self.recognizer.decode_stream(self.stream)
        return self.recognizer.get_result(self.stream)

    def reset(self) -> None:
        self.stream = self.recognizer.create_stream()
