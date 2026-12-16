# SPDX-License-Identifier: AGPL-3.0-only
import argparse
import importlib.util
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np

HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)

SAMPLE_RATE = 16_000
SEPARATOR_RATE = 44_100
MIN_SIDE_RMS = 0.004
MODEL = "htdemucs"
CLEANER = "DeepFilterNet3"
TIMEOUT_FLOOR = 120
TIMEOUT_PER_SECOND = 6
TIMEOUT_CEILING = 1800
DETAIL_LIMIT = 200


def write_wav(path: Path, samples: np.ndarray) -> None:
    pcm = (np.clip(samples, -1.0, 1.0) * 32767).astype("<i2")
    with wave.open(str(path), "wb") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(SAMPLE_RATE)
        handle.writeframes(pcm.tobytes())


def read_stereo(path: Path) -> np.ndarray | None:
    with wave.open(str(path), "rb") as handle:
        if handle.getnchannels() != 2 or handle.getsampwidth() != 2:
            return None
        raw = handle.readframes(handle.getnframes())
    return np.frombuffer(raw, dtype="<i2").astype(np.float32).reshape(-1, 2) / 32768.0


def center_side(stereo: np.ndarray) -> np.ndarray:
    return np.clip((stereo[:, 0] - stereo[:, 1]) * 0.5, -1.0, 1.0)


def separator_available() -> bool:
    return importlib.util.find_spec("demucs") is not None


def cleaner_available() -> bool:
    if importlib.util.find_spec("df") is None:
        return False
    return cleaner_binary() is not None


def cleaner_binary() -> str | None:
    found = shutil.which("deepFilter")
    if found:
        return found
    name = "deepFilter.exe" if os.name == "nt" else "deepFilter"
    candidate = Path(sys.executable).with_name(name)
    return str(candidate) if candidate.is_file() else None


def timeout_for(seconds: float) -> int:
    if not math.isfinite(seconds) or seconds <= 0:
        return TIMEOUT_FLOOR
    return int(min(max(seconds * TIMEOUT_PER_SECOND, TIMEOUT_FLOOR), TIMEOUT_CEILING))


def channels(ffprobe: str, source: Path) -> int | None:
    try:
        result = subprocess.run(
            [
                ffprobe,
                "-v",
                "error",
                "-select_streams",
                "a:0",
                "-show_entries",
                "stream=channels",
                "-of",
                "default=nw=1:nk=1",
                str(source),
            ],
            capture_output=True,
            text=True,
            creationflags=HIDDEN,
        )
    except OSError:
        return None
    if result.returncode != 0:
        return None
    lines = [line.strip() for line in result.stdout.splitlines() if line.strip()]
    if not lines:
        return None
    try:
        return int(lines[0])
    except ValueError:
        return None


def decode(ffmpeg: str, source: Path, target: Path, count: int, rate: int) -> str | None:
    try:
        result = subprocess.run(
            [
                ffmpeg,
                "-nostdin",
                "-y",
                "-v",
                "error",
                "-i",
                str(source),
                "-vn",
                "-ac",
                str(count),
                "-ar",
                str(rate),
                "-c:a",
                "pcm_s16le",
                str(target),
            ],
            capture_output=True,
            text=True,
            creationflags=HIDDEN,
        )
    except OSError as error:
        return f"the separator could not start: {error}"
    if result.returncode != 0:
        return "the separator could not read this file"
    if not target.is_file() or target.stat().st_size == 0:
        return "the separator produced no audio"
    return None


def stems_of(source: Path, work: Path, seconds: float) -> tuple[Path | None, str]:
    """Runs the separator once and answers the folder that holds both stems."""
    limit = timeout_for(seconds)
    out = work / "separated"
    try:
        result = subprocess.run(
            [
                sys.executable,
                "-m",
                "demucs",
                "--two-stems",
                "vocals",
                "-n",
                MODEL,
                "-o",
                str(out),
                str(source),
            ],
            capture_output=True,
            text=True,
            timeout=limit,
            creationflags=HIDDEN,
        )
    except subprocess.TimeoutExpired:
        return None, f"the separator took longer than {limit} s"
    except OSError as error:
        return None, f"the separator could not start: {error}"
    if result.returncode != 0:
        lines = [line.strip() for line in result.stderr.splitlines() if line.strip()]
        detail = lines[-1][:DETAIL_LIMIT] if lines else f"status {result.returncode}"
        return None, f"the separator failed: {detail}"
    return out / MODEL / source.stem, ""


def separate_stems(
    ffmpeg: str, source: Path, target: Path, work: Path, seconds: float
) -> tuple[Path | None, str]:
    folder, reason = stems_of(source, work, seconds)
    if folder is None:
        return None, reason
    stem = folder / "no_vocals.wav"
    if not stem.is_file():
        return None, "the separator produced no background track"
    failure = decode(ffmpeg, stem, target, 1, SAMPLE_RATE)
    if failure:
        return None, failure
    return target, f"The {MODEL} separator removed the voice and kept the music."


def split_stems(
    ffmpeg: str,
    source: Path,
    vocals: Path,
    background: Path,
    work: Path,
    seconds: float,
) -> tuple[bool, str]:
    """Both halves of a recording: the voice on its own and what sits under it."""
    folder, reason = stems_of(source, work, seconds)
    if folder is None:
        return False, reason
    for name, target in (("vocals.wav", vocals), ("no_vocals.wav", background)):
        stem = folder / name
        if not stem.is_file():
            return False, f"the separator produced no {name[:-4]} track"
        failure = decode(ffmpeg, stem, target, 1, SAMPLE_RATE)
        if failure:
            return False, failure
    return True, f"The {MODEL} separator split the recording into voice and background."


def isolate(
    ffmpeg: str, source: Path, target: Path, work: Path, seconds: float
) -> tuple[Path | None, str]:
    """The voice on its own, with the music and the noise it sat in removed."""
    binary = cleaner_binary()
    if not cleaner_available() or binary is None:
        return None, "DeepFilterNet is not installed, so the voice was read as recorded."
    plain = work / "clean-source.wav"
    failure = decode(ffmpeg, source, plain, 1, 48_000)
    if failure:
        return None, f"{failure}, so the voice was read as recorded."
    limit = timeout_for(seconds)
    try:
        result = subprocess.run(
            [binary, str(plain), "-o", str(work)],
            capture_output=True,
            text=True,
            timeout=limit,
            creationflags=HIDDEN,
        )
    except subprocess.TimeoutExpired:
        return None, f"DeepFilterNet took longer than {limit} s, so the voice was read as recorded."
    except OSError as error:
        return None, f"DeepFilterNet could not start: {error}, so the voice was read as recorded."
    cleaned = work / f"{plain.stem}_{CLEANER}.wav"
    if result.returncode != 0 or not cleaned.is_file():
        detail = result.stderr.strip().splitlines()
        reason = detail[-1][:DETAIL_LIMIT] if detail else f"status {result.returncode}"
        return None, f"DeepFilterNet failed: {reason}, so the voice was read as recorded."
    failure = decode(ffmpeg, cleaned, target, 1, SAMPLE_RATE)
    if failure:
        return None, f"{failure}, so the voice was read as recorded."
    return target, f"{CLEANER} cleaned the voice before it was read."


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Split a recording into its voice and its background"
    )
    parser.add_argument("source", type=Path)
    parser.add_argument("--vocals", type=Path)
    parser.add_argument("--background", type=Path)
    parser.add_argument("--clean", type=Path)
    parser.add_argument("--work", type=Path)
    parser.add_argument("--seconds", type=float, default=0.0)
    args = parser.parse_args()

    if not args.source.is_file():
        raise SystemExit(f"{args.source} does not exist")
    ffmpeg = shutil.which("ffmpeg")
    if ffmpeg is None:
        raise SystemExit("ffmpeg is not on the path")
    with tempfile.TemporaryDirectory(prefix="parlo-stems-") as scratch:
        work = args.work or Path(scratch)
        work.mkdir(parents=True, exist_ok=True)
        if args.clean is not None:
            args.clean.parent.mkdir(parents=True, exist_ok=True)
            cleaned, note = isolate(ffmpeg, args.source, args.clean, work, args.seconds)
            print(json.dumps({"clean": str(args.clean), "note": note}))
            return 0 if cleaned is not None else 1
        if args.vocals is None or args.background is None:
            raise SystemExit("splitting a recording needs --vocals and --background")
        if not separator_available():
            raise SystemExit(
                f"the {MODEL} separator is not installed; add the separation models with the setup"
            )
        args.vocals.parent.mkdir(parents=True, exist_ok=True)
        args.background.parent.mkdir(parents=True, exist_ok=True)
        ok, note = split_stems(
            ffmpeg, args.source, args.vocals, args.background, work, args.seconds
        )
    print(
        json.dumps(
            {"vocals": str(args.vocals), "background": str(args.background), "note": note}
        )
    )
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())


def ducked(reason: str) -> tuple[None, str, str]:
    return None, "ducking", f"{reason}, so the background was ducked"


def fallback(
    ffmpeg: str,
    source_channels: int | None,
    source: Path,
    target: Path,
    work: Path,
    reason: str,
) -> tuple[Path | None, str, str]:
    if source_channels == 1:
        return ducked(f"{reason}, and the source is mono")
    stereo_path = work / "source-stereo.wav"
    failure = decode(ffmpeg, source, stereo_path, 2, SAMPLE_RATE)
    if failure:
        return ducked(f"{reason}, and {failure}")
    try:
        stereo = read_stereo(stereo_path)
    except (OSError, wave.Error):
        return ducked(f"{reason}, and the stereo track could not be read")
    if stereo is None or len(stereo) == 0:
        return ducked(f"{reason}, and the source is mono")
    side = center_side(stereo)
    mid = (stereo[:, 0] + stereo[:, 1]) * 0.5
    side_rms = float(np.sqrt(np.mean(side * side)))
    mid_rms = float(np.sqrt(np.mean(mid * mid)))
    if side_rms < max(MIN_SIDE_RMS, mid_rms * 0.05):
        return ducked(
            f"{reason}, and the stereo channels carry the same signal, "
            "so separation would remove the music too"
        )
    write_wav(target, np.clip(side * 2.0, -1.0, 1.0))
    return target, "center", f"{reason}, so the stereo centre was cut instead."


def separate(
    ffmpeg: str,
    ffprobe: str,
    source: Path,
    target: Path,
    work: Path,
    seconds: float = 0.0,
) -> tuple[Path | None, str, str | None]:
    if not source.is_file():
        return None, "ducking", "the source file is missing, so the background was ducked"
    count = channels(ffprobe, source)
    if separator_available():
        wide = work / "source-wide.wav"
        failure = decode(ffmpeg, source, wide, 2, SEPARATOR_RATE)
        if failure:
            reason = failure
        else:
            background, note = separate_stems(ffmpeg, wide, target, work, seconds)
            if background is not None:
                return background, "stems", note
            reason = note
    else:
        reason = "the separator is not installed"
    return fallback(ffmpeg, count, source, target, work, reason)
