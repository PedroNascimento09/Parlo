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

__all__ = [
    "FRAME_SECONDS",
    "MAX_SEGMENT_SECONDS",
    "MIN_SEGMENT_SECONDS",
    "PAUSE_SECONDS",
    "VOICED_RMS",
    "Cue",
    "Line",
    "SAMPLE_RATE",
    "DUCKING_FLOOR",
    "Segment",
    "ducking",
    "float_to_pcm16",
    "inspect",
    "rebuild",
    "line_document",
    "line_from_document",
    "mux",
    "read_wav",
    "segment",
    "split_long",
    "timestamp",
    "voiced_frames",
    "write_report",
    "write_srt",
    "write_wav",
]

from dub_takes import *
from dub_story import *

def parser() -> argparse.ArgumentParser:
    """The command line, in one place so the flags can be covered by tests."""
    parser = argparse.ArgumentParser(description="Dub a media file offline")
    parser.add_argument("source", type=Path, nargs="?")
    parser.add_argument("--to", default="en")
    parser.add_argument("--from", dest="source_language", default="pt")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--srt", type=Path)
    parser.add_argument("--keep-background", action="store_true")
    parser.add_argument("--clean-voice", action="store_true")
    parser.add_argument("--duck-floor", type=float, default=DUCKING_FLOOR)
    parser.add_argument("--cues", type=Path)
    parser.add_argument("--timing", default="natural")
    parser.add_argument("--fastest", type=float, default=1.25)
    parser.add_argument("--slowest", type=float, default=0.9)
    parser.add_argument("--mp3-bitrate", type=int, default=192)
    parser.add_argument("--json", type=Path)
    parser.add_argument("--track", type=Path)
    parser.add_argument("--lines-dir", type=Path)
    parser.add_argument("--previous", type=Path)
    parser.add_argument("--retry")
    parser.add_argument("--skip")
    parser.add_argument("--work", type=Path)
    parser.add_argument("--speaker-voices")
    parser.add_argument("--clone-speakers", action="store_true")
    parser.add_argument("--render-lines", type=Path)
    return parser


def main() -> int:
    args = parser().parse_args()

    if args.render_lines:
        return render_story(args)
    if args.source is None:
        raise SystemExit("a source file or --render-lines is required")

    if args.retry and args.skip:
        raise SystemExit("retry and skip cannot be used together")
    resume = bool(args.retry or args.skip)
    if resume and (args.previous is None or args.lines_dir is None or args.track is None):
        raise SystemExit("retrying or skipping a line needs --previous, --lines-dir and --track")
    if resume and args.json is None:
        raise SystemExit("retrying or skipping a line needs --json to update the report")
    if not args.source.is_file():
        raise SystemExit(f"{args.source} does not exist")
    if args.source_language == args.to:
        raise SystemExit("the source and target language must differ")
    try:
        timing.check_mode(args.timing)
        timing.check_limits(args.fastest, args.slowest)
    except timing.TimingError as error:
        raise SystemExit(str(error)) from error
    if not 64 <= args.mp3_bitrate <= 320:
        raise SystemExit("the MP3 bitrate must be between 64 and 320")
    if not 0.0 <= args.duck_floor <= 1.0:
        raise SystemExit("the duck floor must be between 0 and 1")

    cues = load_cues(args.cues) if args.cues else None
    chosen = args.speaker_voices or os.environ.get("PARLO_DUB_SPEAKER_VOICES", "")
    speaker_voices = [part.strip() for part in chosen.split(",") if part.strip()] or None

    ffmpeg = require("ffmpeg")
    ffprobe = require("ffprobe")
    video = has_video(ffprobe, args.source)
    video = video and args.source.suffix.lower() in VIDEO_SUFFIXES
    if args.timing == "lip-sync" and not video:
        raise SystemExit("lip sync needs a video file with a picture")

    stem = args.source.with_suffix("")
    suffix = args.source.suffix or ".wav"
    out = args.out or stem.with_name(f"{stem.name}.{args.to}{suffix}")
    srt = args.srt or out.with_suffix(".srt")

    if args.work:
        workspace = contextlib.nullcontext(args.work.resolve())
        args.work.mkdir(parents=True, exist_ok=True)
    else:
        workspace = tempfile.TemporaryDirectory(prefix="parlo-dub-")
    with workspace as directory:
        work = Path(directory)
        extracted = work / "source.wav"
        extract_audio(ffmpeg, args.source, extracted)
        samples = read_wav(extracted)
        if samples.size == 0:
            raise SystemExit("the file has no audio to dub")
        original = samples
        voice_note = "The voice was read as recorded."
        if args.clean_voice:
            cleaned, voice_note = separation.isolate(
                ffmpeg, args.source, work / "clean.wav", work, len(samples) / SAMPLE_RATE
            )
            if cleaned is not None:
                heard = read_wav(cleaned)
                if heard.size < samples.size:
                    heard = np.pad(heard, (0, samples.size - heard.size))
                samples = heard[: samples.size]
        lines_dir = args.lines_dir or work / "lines"
        lines_dir.mkdir(parents=True, exist_ok=True)
        track_path = args.track or work / "dub.wav"
        media = len(samples) / SAMPLE_RATE
        print(
            f"dubbing {args.source.name} ({media:.1f} s, "
            f"{args.source_language} to {args.to})"
        )
        if resume:
            try:
                previous = json.loads(args.previous.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError) as error:
                raise SystemExit(f"cannot read the previous dub report: {error}") from error
            lines = [line_from_document(item) for item in previous.get("lines", [])]
            if cues is None:
                cues = cues_from_lines(lines)
            wanted = [
                part.strip()
                for part in (args.retry or args.skip or "").split(",")
                if part.strip()
            ]
            matches = [number for number, line in enumerate(lines) if line.id in wanted]
            if not matches:
                raise SystemExit(f"line {', '.join(wanted)} is not part of this render")
            engine = CascadeEngine(source=args.source_language, target=args.to)
            if args.retry:
                for index in matches:
                    lines[index] = retry_line(
                        lines,
                        index,
                        cues,
                        samples,
                        args,
                        engine,
                        ffmpeg,
                        video,
                        work,
                        lines_dir,
                        lines[index].id,
                    )
            else:
                index = matches[0]
                previous_line = lines[index]
                if previous_line.file:
                    (lines_dir / previous_line.file).unlink(missing_ok=True)
                lines[index] = inspect(
                    replace(
                        previous_line,
                        skipped=True,
                        failed=False,
                        failure=None,
                        issues=(),
                    ),
                    media,
                )
            track = rebuild(lines, len(samples), lines_dir)
        else:
            engine = CascadeEngine(source=args.source_language, target=args.to)
            track, lines = build(
                engine,
                samples,
                print,
                cues,
                mode=args.timing,
                fastest=args.fastest,
                slowest=args.slowest,
                video=video,
                ffmpeg=ffmpeg,
                workdir=work,
                lines_dir=lines_dir,
                speaker_voices=speaker_voices,
                clone_speakers=args.clone_speakers,
            )
        if not lines:
            raise SystemExit("nothing was translated")
        active = [line for line in lines if not line.failed and not line.skipped]
        voice = track.copy()
        background = None
        separation_mode = "off"
        separation_note = "Background was not requested."
        if args.keep_background:
            background, separation_mode, separation_note = separation.separate(
                ffmpeg, ffprobe, args.source, work / "background.wav", work, media
            )
            if background is not None:
                track = np.clip(track + read_wav(background) * BACKGROUND_GAIN, -1.0, 1.0)
            else:
                track = mix_background(track, samples, active, args.duck_floor)
        write_wav(track_path, track)
        mux(ffmpeg, args.source, track_path, out, video)
        write_srt(srt, lines)
        write_wav(work / "voice.wav", voice)
        write_wav(work / "original.wav", original)
        write_wav(work / "mix.wav", track)
        written = exports.export_all(
            ffmpeg,
            args.source,
            out,
            srt,
            track_path,
            work / "voice.wav",
            work / "original.wav",
            work / "mix.wav",
            lines,
            video,
            args.mp3_bitrate,
            work,
            background,
        )

    if args.json:
        write_report(
            args.json,
            args,
            out,
            srt,
            samples,
            lines,
            written,
            separation_mode,
            separation_note,
        )
    print(f"wrote {out}")
    print(f"wrote {srt}")
    print(f"  lines        {len(active)}")
    print(f"  exports      {len(written)}")
    print(f"  separation   {separation_mode}")
    print(f"  voice        {voice_note}")
    failed = sum(1 for line in lines if line.failed)
    if failed:
        print(f"  failed       {failed} (retry them from the app)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
