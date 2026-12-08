# SPDX-License-Identifier: AGPL-3.0-only
import argparse
import json
import os
import statistics
import sys
import time
import wave
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(Path(__file__).resolve().parent))

from battery import add_noise, word_error_rate
from parlo_cascade import CascadeEngine, float_to_pcm16, pcm16_to_float

CHUNK_MS = 100
DEFAULT_CORPUS = ROOT / "tests" / "corpus" / "pt_pt.txt"


def load_corpus(path: Path) -> list[str]:
    lines = path.read_text(encoding="utf-8").splitlines()
    return [
        line.strip()
        for line in lines
        if line.strip() and not line.strip().startswith("#")
    ]


def load_clips(directory: Path) -> list[tuple[Path, str]]:
    manifest = directory / "reference.jsonl"
    if not manifest.exists():
        raise SystemExit(f"no reference.jsonl in {directory}")
    clips = []
    for line in manifest.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        clips.append((directory / row["audio"], row["text"]))
    return clips


def read_wav(path: Path) -> np.ndarray:
    with wave.open(str(path), "rb") as handle:
        mono = handle.getnchannels() == 1
        rate = handle.getframerate() == 16_000
        width = handle.getsampwidth() == 2
        if not (mono and rate and width):
            raise SystemExit(f"{path.name} is not 16 kHz mono pcm16")
        frames = handle.readframes(handle.getnframes())
    return pcm16_to_float(frames)


def percentile(values: list[float], share: float) -> float | None:
    if not values:
        return None
    ordered = sorted(values)
    index = min(int(round(len(ordered) * share)), len(ordered) - 1)
    return round(ordered[index], 1)


def run(
    engine: CascadeEngine,
    samples: np.ndarray,
    chunk: int,
    lead: int,
    tail: int,
    snr: float | None,
    seed: int,
    request_ms: int = CHUNK_MS,
) -> list[tuple[float, object]]:
    audio = np.concatenate(
        [np.zeros(lead, dtype="float32"), samples, np.zeros(tail, dtype="float32")]
    )
    if snr is not None:
        audio = add_noise(audio, snr, seed)
    started = time.perf_counter()
    events = []
    step = max(int(request_ms * 16_000 / 1000), 1)
    for index in range(0, len(audio), step):
        pcm = float_to_pcm16(audio[index : index + step])
        for event in engine.stream(pcm):
            events.append((time.perf_counter() - started, event))
    for event in engine.close_stream():
        events.append((time.perf_counter() - started, event))
    return events


def write_clips(folder: Path, work) -> int:
    folder.mkdir(parents=True, exist_ok=True)
    rows = []
    for index, (sentence, samples) in enumerate(work):
        name = f"clip-{index:03d}.wav"
        with wave.open(str(folder / name), "wb") as handle:
            handle.setnchannels(1)
            handle.setsampwidth(2)
            handle.setframerate(16_000)
            handle.writeframes(float_to_pcm16(samples))
        rows.append({"audio": name, "text": sentence})
    manifest = "\n".join(json.dumps(row, ensure_ascii=False) for row in rows)
    (folder / "reference.jsonl").write_text(manifest + "\n", encoding="utf-8")
    return len(rows)


def close_kind(event, segment_ms: int, total_audio_ms: int) -> str:
    if event.audio_ms >= total_audio_ms - 10:
        return "end"
    if event.audio_ms >= segment_ms - 20:
        return "cap"
    return "silence"


def growth(values: list[float]) -> float | None:
    if len(values) < 3:
        return None
    share = max(len(values) // 3, 1)
    start = statistics.mean(values[:share])
    end = statistics.mean(values[-share:])
    return round(end / start, 3) if start else None


def drift(rows: list[dict]) -> dict:
    decodes = [row["decode_ms"] for row in rows if row["decode_ms"]]
    factors = [
        row["process_ms"] / max(row["audio_seconds"] * 1000, 1)
        for row in rows
        if row["process_ms"]
    ]
    finals = [row["final_ms"] for row in rows if row["final_ms"]]
    return {
        "decode_growth": growth(decodes),
        "realtime_growth": growth(factors),
        "realtime_mean": round(statistics.mean(factors), 3) if factors else None,
        "first_final_ms": finals[0] if finals else None,
        "last_final_ms": finals[-1] if finals else None,
    }


def summarise(
    reference: str,
    events: list[tuple[float, object]],
    segment_ms: int,
    total_audio_ms: int,
) -> dict:
    partials = [(wall, event) for wall, event in events if event.state == "partial"]
    stables = [(wall, event) for wall, event in events if event.state == "stable"]
    finals = [(wall, event) for wall, event in events if event.state == "final"]
    silent = [
        event
        for _, event in finals
        if close_kind(event, segment_ms, total_audio_ms) == "silence"
    ]
    corrected = [event for _, event in events if event.state == "corrected"]
    partial_text = partials[-1][1].text if partials else ""
    stable_text = " ".join(event.text for _, event in stables).strip()
    final_text = " ".join(event.text for _, event in finals).strip()
    latencies = [event.latency_ms for _, event in events]

    def moment(event):
        return event.audio_ms + event.latency_ms

    return {
        "first_partial_ms": moment(partials[0][1]) if partials else None,
        "first_stable_ms": moment(stables[0][1]) if stables else None,
        "final_ms": moment(finals[0][1]) if finals else None,
        "process_ms": round(events[-1][0] * 1000, 1) if events else None,
        "decode_ms": round(statistics.mean(latencies), 1) if latencies else None,
        "corrections": len(corrected),
        "final_count": len(finals),
        "silence_finals": len(silent),
        "silence_final_latency_ms": (
            round(statistics.mean(event.latency_ms for event in silent), 1)
            if silent
            else None
        ),
        "partial": partial_text,
        "stable": stable_text,
        "final": final_text,
        "partial_wer": round(word_error_rate(reference, partial_text), 3),
        "stable_wer": round(word_error_rate(reference, stable_text), 3),
        "stable_coverage": round(
            len(stable_text.split()) / max(len(reference.split()), 1), 3
        ),
        "final_wer": round(word_error_rate(reference, final_text), 3),
    }


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    parser = argparse.ArgumentParser()
    parser.add_argument("--corpus", default=str(DEFAULT_CORPUS))
    parser.add_argument("--audio-dir", default="")
    parser.add_argument("--stt", choices=["parakeet", "whisper"], default="parakeet")
    parser.add_argument("--model", default="base")
    parser.add_argument("--threads", type=int, default=4)
    parser.add_argument("--decode-every", type=float, default=0.4)
    parser.add_argument("--rounds", type=int, default=2)
    parser.add_argument("--segment", type=float, default=12.0)
    parser.add_argument("--snr", type=float, default=None)
    parser.add_argument("--seed", type=int, default=7)
    parser.add_argument("--request-ms", type=int, default=CHUNK_MS)
    parser.add_argument("--lead", type=float, default=0.0)
    parser.add_argument("--tail", type=float, default=0.8)
    parser.add_argument("--limit", type=int, default=0)
    parser.add_argument("--events", action="store_true")
    parser.add_argument("--voice", default="")
    parser.add_argument("--write-clips", default="")
    parser.add_argument("--out", default="")
    args = parser.parse_args()

    os.environ["PARLO_CASCADE_STT"] = args.stt
    os.environ["PARLO_CASCADE_THREADS"] = str(args.threads)
    if args.stt == "whisper":
        os.environ["PARLO_CASCADE_MODEL"] = args.model

    engine = CascadeEngine(source="pt", target="en")
    if args.voice:
        chosen = Path(args.voice)
        engine.voice_path = chosen if chosen.exists() else ROOT / "models" / args.voice
    if not engine.available:
        raise SystemExit("install the cascade requirements first")
    clips = load_clips(Path(args.audio_dir)) if args.audio_dir else []
    if args.limit > 0:
        clips = clips[: args.limit]
    sentences = [] if args.audio_dir else load_corpus(Path(args.corpus))
    if args.limit > 0:
        sentences = sentences[: args.limit]
    if not clips and not sentences:
        raise SystemExit(f"nothing to read in {args.audio_dir or args.corpus}")
    if not clips and not engine.voice_path.exists():
        raise SystemExit("missing voice model, run scripts/setup_models.py")
    from parlo_cascade.streaming import StreamingSession

    calls = {"count": 0}

    def counted(samples):
        calls["count"] += 1
        return engine._transcribe(samples)

    engine._stream = StreamingSession(
        counted,
        decode_every=args.decode_every,
        segment_seconds=args.segment,
        rounds=args.rounds,
    )
    engine._load_stt()

    chunk = int(CHUNK_MS * 16_000 / 1000)
    lead = int(args.lead * 16_000)
    tail = int(args.tail * 16_000)
    rows = []
    work = (
        [(text, read_wav(path)) for path, text in clips]
        if clips
        else [
            (
                sentence,
                np.asarray(pcm16_to_float(engine._synthesize(sentence)), dtype="float32"),
            )
            for sentence in sentences
        ]
    )
    if args.write_clips:
        written = write_clips(Path(args.write_clips), work)
        print(f"wrote {written} clips to {args.write_clips}")
        return 0
    source = Path(args.audio_dir).name if clips else Path(args.corpus).name
    voice = "recorded" if clips else engine.voice_path.name
    print(
        f"\n{args.stt} | rounds {args.rounds} | decode every {args.decode_every:.2f} s"
        f" | voice {voice} | corpus {source} | {len(work)} sentences"
    )
    for index, (sentence, samples) in enumerate(work):
        audio_seconds = len(samples) / 16_000
        before = calls["count"]
        events = run(
            engine, samples, chunk, lead, tail, args.snr, args.seed + index, args.request_ms
        )
        total_audio_ms = int(round((len(samples) + lead + tail) / 16))
        row = summarise(sentence, events, int(args.segment * 1000), total_audio_ms)
        row["sentence"] = sentence
        row["audio_seconds"] = round(audio_seconds, 2)
        row["decodes"] = calls["count"] - before
        row["total_audio_ms"] = total_audio_ms
        rows.append(row)
        if args.events:
            for _, event in events:
                print(
                    f"      {event.audio_ms:>6d} ms audio  "
                    f"{event.latency_ms:>5d} ms decode  "
                    f"{event.state:<9} {event.text}"
                )
        closing = f"{row['final_count']}f/{row['silence_finals']}s"
        print(
            f"  {row['decodes']:>2d} dec  {closing:<8}  "
            f"{row['first_partial_ms'] or 0:>6.0f} ms  "
            f"{row['first_stable_ms'] or 0:>6.0f} ms  "
            f"{row['final_ms'] or 0:>6.0f} ms  "
            f"WER {row['partial_wer']:.2f} / {row['stable_wer']:.2f} / "
            f"{row['final_wer']:.2f}  {row['final'][:64]}"
        )

    partials = [row["first_partial_ms"] for row in rows if row["first_partial_ms"]]
    stables = [row["first_stable_ms"] for row in rows if row["first_stable_ms"]]
    finals = [row["final_ms"] for row in rows if row["final_ms"]]
    summary = {
        "stt": args.stt,
        "model": args.model if args.stt == "whisper" else "",
        "threads": args.threads,
        "decode_every": args.decode_every,
        "rounds": args.rounds,
        "request_ms": args.request_ms,
        "policy": engine._stream.policy,
        "segment": args.segment,
        "snr": args.snr,
        "seed": args.seed,
        "sentences": len(rows),
        "first_partial_ms": round(statistics.mean(partials), 1) if partials else None,
        "first_stable_ms": round(statistics.mean(stables), 1) if stables else None,
        "final_ms": round(statistics.mean(finals), 1) if finals else None,
        "p95_final_ms": percentile(finals, 0.95),
        "mean_partial_wer": round(statistics.mean(row["partial_wer"] for row in rows), 3),
        "mean_stable_wer": round(statistics.mean(row["stable_wer"] for row in rows), 3),
        "mean_stable_coverage": round(
            statistics.mean(row["stable_coverage"] for row in rows), 3
        ),
        "mean_final_wer": round(statistics.mean(row["final_wer"] for row in rows), 3),
        "mean_decodes": round(statistics.mean(row["decodes"] for row in rows), 2),
        "finals_total": sum(row["final_count"] for row in rows),
        "silence_finals_total": sum(row["silence_finals"] for row in rows),
        "mean_silence_final_latency_ms": (
            round(
                statistics.mean(
                    row["silence_final_latency_ms"]
                    for row in rows
                    if row["silence_final_latency_ms"] is not None
                ),
                1,
            )
            if any(row["silence_final_latency_ms"] is not None for row in rows)
            else None
        ),
        "mean_process_ms": round(
            statistics.mean(row["process_ms"] for row in rows if row["process_ms"]), 1
        ),
        "corrections": sum(row["corrections"] for row in rows),
    }
    summary["drift"] = drift(rows)
    if args.out:
        Path(args.out).write_text(
            json.dumps({"summary": summary, "rows": rows}, indent=2), encoding="utf-8"
        )
        print(f"written {args.out}")
    print("\n" + json.dumps(summary, indent=2))
    print(
        "drift: decode x{decode_growth} | realtime x{realtime_growth}"
        " | final {first_final_ms} to {last_final_ms} ms".format(**summary["drift"])
    )
    growing = summary["drift"]["realtime_growth"]
    falls_behind = growing is not None and growing > 1.25
    return 1 if summary["mean_final_wer"] > 0.35 or falls_behind else 0


if __name__ == "__main__":
    raise SystemExit(main())
