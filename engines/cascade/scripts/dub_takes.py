# SPDX-License-Identifier: AGPL-3.0-only

# SPDX-License-Identifier: AGPL-3.0-only
import argparse
import contextlib
import hashlib
import json
import math
import os
import sys
import tempfile

import exports
import separation
import timing
from dub_media import extract_audio, has_video, load_cues, require
import dub_clone
import dub_speakers
from dub_voice import cue_pieces, select_voice, warm_voice
from dub_render import DUCKING_FLOOR, ducking, inspect, rebuild, write_report
from dub_audio import (
    FRAME_SECONDS,
    PAUSE_SECONDS,
    MAX_SEGMENT_SECONDS,
    MIN_SEGMENT_SECONDS,
    VOICED_RMS,
    mux,
    read_wav,
    segment,
    split_long,
    voiced_frames,
    write_wav,
)
from dub_model import (
    SAMPLE_RATE,
    Cue,
    Line,
    Segment,
    line_document,
    line_from_document,
    timestamp,
    write_srt,
)
from dataclasses import replace
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from parlo_cascade import CascadeEngine
from parlo_cascade.engine import (
    MODEL_DIR,
    float_to_pcm16,
    pcm16_to_float,
)


BACKGROUND_GAIN = 0.55
VIDEO_SUFFIXES = {".mp4", ".mkv", ".mov", ".webm", ".avi", ".m4v"}



def pinned(tempo: float, fastest: float) -> bool:
    return tempo > 1.005 and abs(tempo - fastest) < 0.005


def speak(engine: CascadeEngine, text: str, pace: float = 1.0) -> np.ndarray:
    if pace == 1.0:
        audio = engine._synthesize(text)
    else:
        audio = engine._synthesize(text, length_scale=1.0 / pace)
    return np.asarray(pcm16_to_float(audio), dtype=np.float32)


def speak_for(engine: CascadeEngine, text: str, pace: float = 1.0) -> np.ndarray:
    """Speak through the dub module, so a patch on dub.speak takes effect."""
    import dub

    return dub.speak(engine, text, pace)


def build(
    engine: CascadeEngine,
    samples: np.ndarray,
    progress,
    cues: list[Cue] | None = None,
    mode: str = "natural",
    fastest: float = 1.25,
    slowest: float = 0.9,
    video: bool = True,
    ffmpeg: str | None = None,
    workdir: Path | None = None,
    lines_dir: Path | None = None,
    speaker_voices: list[str] | None = None,
    clone_speakers: bool = False,
) -> tuple[np.ndarray, list[Line]]:
    timing.check_mode(mode)
    timing.check_limits(fastest, slowest)
    if cues is None:
        segments = segment(samples)
        if not segments:
            raise SystemExit("no speech was found in the file")
        pieces = [(piece, None) for piece in segments]
    else:
        pieces = cue_pieces(cues, len(samples))

    speaker_names: list[str] | None = None
    speaker_choices: list[str | None] | None = None
    studio = None
    references: dict[str, Path] | None = None
    if speaker_voices or clone_speakers:
        speaker_names, speaker_choices = dub_speakers.plan(
            dub_speakers.embedder(), samples, pieces, [] if clone_speakers else speaker_voices
        )
    if clone_speakers:
        studio = dub_clone.Studio()
        references = dub_clone.references(
            samples, pieces, speaker_names, Path(tempfile.mkdtemp(prefix="parlo-speakers-"))
        )

    warming = warm_voice(engine)
    track = np.zeros(len(samples), dtype=np.float32)
    lines: list[Line] = []
    media = len(samples) / SAMPLE_RATE
    lines_dir = lines_dir or workdir
    for number, (piece, cue) in enumerate(pieces, start=1):
        voice = cue.voice if cue is not None else None
        source = cue.source if cue is not None else ""
        translated = ""
        start = piece.start / SAMPLE_RATE
        next_start = (
            pieces[number][0].start / SAMPLE_RATE
            if number < len(pieces)
            else len(samples) / SAMPLE_RATE
        )
        identifier = cue.id if cue is not None else f"auto-{number}"
        if speaker_choices:
            voice = speaker_choices[number - 1]
        synth = None
        if studio is not None and references is not None:
            reference = references[speaker_names[number - 1]]
            synth = lambda text, pace, held=reference: studio.read(text, held)
        try:
            line, audio = render_line(
                engine,
                samples,
                piece,
                cue,
                number,
                next_start,
                source,
                mode,
                fastest,
                slowest,
                video,
                ffmpeg,
                workdir,
                lines_dir,
                voice=voice,
                synth=synth,
            )
        except Exception as error:
            progress(f"[{number}/{len(pieces)}] failed: {error}")
            lines.append(
                inspect(
                    Line(
                        start=start,
                        end=start,
                        source=source,
                        translated=translated,
                        id=identifier,
                        voice=voice,
                        speaker=None if speaker_names is None else speaker_names[number - 1],
                        slot_end=piece.end / SAMPLE_RATE,
                        failure=str(error),
                        failed=True,
                    ),
                    media,
                )
            )
            continue
        end = min(piece.start + len(audio), len(track))
        if end > piece.start:
            track[piece.start : end] += audio[: end - piece.start]
        line = inspect(line, media)
        if speaker_names:
            line = replace(
                line,
                speaker=speaker_names[number - 1],
                voice=speaker_choices[number - 1],
            )
        lines.append(line)
        progress(
            f"[{number}/{len(pieces)}] {line.start:7.1f}s  {line.translated}"
        )
    if warming is not None:
        warming.join()
    return np.clip(track, -1.0, 1.0), lines


def line_file(
    identifier: str,
    voice: str | None = None,
    pace: float = 1.0,
    text: str | None = None,
) -> str:
    safe = "".join(
        character if character.isalnum() or character in "-_" else "_"
        for character in identifier
    )
    stem = safe[:80] or "line"
    if text is not None:
        spoken = hashlib.sha1(text.strip().encode("utf-8")).hexdigest()[:10]
        stem = f"{stem}-{spoken}"
    if voice is None and pace == 1.0:
        return f"{stem}.wav"
    key = hashlib.sha1(f"{voice or ''}|{pace:.4f}".encode("utf-8")).hexdigest()[:10]
    return f"{stem}-{key}.wav"


def keep_take(directory: Path, name: str) -> str | None:
    """Moves the audio a line has now to the next free take.

    A re-render replaces the file the mix reads, so the reading it replaces is
    kept beside it as `<stem>-take-N.wav` and can be promoted back.
    """
    current = directory / name
    if not current.is_file():
        return None
    stem = name[:-4] if name.endswith(".wav") else name
    number = 1
    existing = {path.name for path in directory.iterdir()} if directory.is_dir() else set()
    while f"{stem}-take-{number}.wav" in existing:
        number += 1
    kept = f"{stem}-take-{number}.wav"
    current.rename(directory / kept)
    return kept


def render_line(
    engine: CascadeEngine,
    samples: np.ndarray,
    piece: Segment,
    cue: Cue | None,
    number: int,
    next_start: float,
    source: str,
    mode: str,
    fastest: float,
    slowest: float,
    video: bool,
    ffmpeg: str | None,
    workdir: Path | None,
    lines_dir: Path | None,
    spoken: str | None = None,
    voice: str | None = None,
    text_key: str | None = None,
    synth=None,
) -> tuple[Line, np.ndarray]:
    voice = voice or (cue.voice if cue is not None else None)
    if synth is None:
        engine_voice = getattr(engine, "voice_path", None)
        select_voice(engine, voice, Path(engine_voice) if engine_voice else None)
    if spoken is None:
        if not source:
            source = engine._transcribe(samples[piece.start : piece.end])
        if not source:
            raise ValueError("nothing was recognised")
        translated = engine._translate(source)
    else:
        source = spoken
        translated = spoken
    if not translated:
        raise ValueError("nothing was translated")
    pace = cue.pace if cue is not None else 1.0
    audio = synth(translated, pace) if synth else speak_for(engine, translated, pace)
    dropped = 0
    if mode == "concise":
        words = translated.split()
        while len(words) > 1 and len(audio) / SAMPLE_RATE > piece.seconds():
            words.pop()
            dropped += 1
            translated = " ".join(words)
            audio = synth(translated, pace) if synth else speak_for(engine, translated, pace)
    start = piece.start / SAMPLE_RATE
    placed = timing.plan(
        mode,
        start,
        piece.end / SAMPLE_RATE,
        next_start,
        len(audio) / SAMPLE_RATE,
        fastest,
        slowest,
        video,
    )
    if abs(placed.tempo - 1.0) >= 0.01:
        if ffmpeg is None or workdir is None:
            raise ValueError("changing the line speed needs ffmpeg and a work directory")
        raw = workdir / f"line-{number}.wav"
        fitted = workdir / f"line-{number}-fit.wav"
        write_wav(raw, audio)
        timing.stretch_wav(ffmpeg, raw, fitted, placed.tempo)
        audio = read_wav(fitted)
    identifier = cue.id if cue is not None else f"auto-{number}"
    name = None
    if lines_dir is not None:
        name = line_file(
            identifier, voice, cue.pace if cue is not None else 1.0, text_key
        )
        keep_take(lines_dir, name)
        write_wav(lines_dir / name, audio)
    return (
        Line(
            start=start,
            end=(piece.start + len(audio)) / SAMPLE_RATE,
            source=source,
            translated=translated,
            id=identifier,
            voice=voice,
            slot_end=piece.end / SAMPLE_RATE,
            file=name,
            tempo=placed.tempo,
            dropped=dropped,
            capped=pinned(placed.tempo, fastest),
        ),
        audio,
    )


def cues_from_lines(lines: list[Line]) -> list[Cue]:
    cues = []
    for number, line in enumerate(lines):
        end = line.slot_end if line.slot_end is not None else line.end
        cues.append(
            Cue(
                id=line.id or f"auto-{number + 1}",
                start=line.start,
                end=max(end, line.start + 0.05),
                source=line.source,
            )
        )
    return cues


def retry_line(
    lines: list[Line],
    index: int,
    cues: list[Cue],
    samples: np.ndarray,
    args,
    engine: CascadeEngine,
    ffmpeg: str,
    video: bool,
    work: Path,
    lines_dir: Path,
    identifier: str,
) -> Line:
    pieces = cue_pieces(cues, len(samples))
    position = next((number for number, (_, cue) in enumerate(pieces) if cue.id == identifier), None)
    if position is None:
        raise SystemExit(f"line {identifier} is not inside the audio")
    piece, cue = pieces[position]
    next_start = (
        pieces[position + 1][0].start / SAMPLE_RATE
        if position + 1 < len(pieces)
        else len(samples) / SAMPLE_RATE
    )
    previous = lines[index]
    try:
        line, _ = render_line(
            engine,
            samples,
            piece,
            cue,
            index + 1,
            next_start,
            cue.source,
            args.timing,
            args.fastest,
            args.slowest,
            video,
            ffmpeg,
            work,
            lines_dir,
        )
        return inspect(line, len(samples) / SAMPLE_RATE)
    except Exception as error:
        if previous.file:
            (lines_dir / previous.file).unlink(missing_ok=True)
        return inspect(
            Line(
                start=previous.start,
                end=previous.start,
                source=previous.source,
                translated=previous.translated,
                id=previous.id,
                voice=previous.voice,
                slot_end=piece.end / SAMPLE_RATE,
                failed=True,
                failure=str(error),
            ),
            len(samples) / SAMPLE_RATE,
        )
