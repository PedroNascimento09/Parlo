# SPDX-License-Identifier: AGPL-3.0-only
"""Measures how long a speech engine takes to answer one sentence with audio."""

import argparse
import base64
import json
import math
import os
import platform
import re
import subprocess
import sys
import threading
import time
from datetime import datetime, timezone
from pathlib import Path

PROTOCOL = 1
DEFAULT_TEXT = "The train to Lisbon leaves from platform three at half past eight."
DEFAULT_TIMEOUT = 180.0


class EngineRefused(Exception):
    pass


class Engine:
    def __init__(self, process: subprocess.Popen, timeout: float) -> None:
        self.process = process
        self.timer = threading.Timer(timeout, process.kill)
        self.timer.daemon = True
        self.timer.start()
        try:
            self.hello = self.receive()
            if not isinstance(self.hello, dict) or self.hello.get("op") != "hello":
                raise EngineRefused("the engine did not answer hello")
            if self.hello.get("protocol") != PROTOCOL:
                raise EngineRefused(
                    f"the engine speaks protocol {self.hello.get('protocol')}, not {PROTOCOL}"
                )
        except (EngineRefused, ValueError, OSError):
            self.abort()
            raise

    def send(self, payload: dict) -> None:
        self.process.stdin.write(json.dumps(payload) + "\n")
        self.process.stdin.flush()

    def receive(self) -> dict:
        line = self.process.stdout.readline()
        if not line:
            stderr = self.process.stderr.read().strip() if self.process.stderr else ""
            raise EngineRefused(f"the engine closed the pipe: {stderr or 'no message'}")
        return json.loads(line)

    def speak(self, request_id: int, text: str, voice: str, speed: float | None):
        message = {"op": "speak", "id": request_id, "text": text, "voice": voice}
        if speed is not None:
            message["speed"] = speed
        started = time.perf_counter()
        self.send(message)
        answer = self.receive()
        elapsed = (time.perf_counter() - started) * 1000
        if answer.get("op") == "error" or "pcm16" not in answer:
            reason = answer.get("error") or answer.get("message") or "refused the request"
            raise EngineRefused(str(reason))
        audio = base64.b64decode(answer["pcm16"])
        return elapsed, int(answer.get("sample_rate") or 0), audio

    def abort(self) -> None:
        self.timer.cancel()
        if self.process.poll() is None:
            self.process.kill()
        try:
            self.process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            pass
        self.release()

    def release(self) -> None:
        for stream in (self.process.stdin, self.process.stdout, self.process.stderr):
            try:
                if stream is not None:
                    stream.close()
            except (OSError, ValueError):
                pass

    def close(self) -> None:
        self.timer.cancel()
        try:
            self.send({"op": "bye"})
        except (BrokenPipeError, OSError, ValueError):
            pass
        try:
            self.process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.process.kill()
        self.release()


def voice_spec(voice: str, model: str, language: str, speaker: str) -> dict:
    spec = {"id": voice, "file": model, "languages": [language] if language else []}
    if speaker:
        spec["speaker"] = speaker
    return spec


def interpreter(python: str) -> str:
    path = Path(python)
    return str(path.resolve()) if path.is_file() else python


def start(
    engine_dir: Path, python: str, models_dir: Path, spec: dict, timeout: float
) -> Engine:
    env = dict(os.environ)
    env["PARLO_TTS_MODELS_DIR"] = str(models_dir)
    env["PARLO_TTS_MODELS"] = json.dumps([spec])
    env.setdefault("PYTHONPATH", str(engine_dir))
    process = subprocess.Popen(
        [interpreter(python), str(engine_dir / "serve.py")],
        cwd=str(engine_dir),
        env=env,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
        bufsize=1,
    )
    return Engine(process, timeout)


def percentile(values: list, fraction: float) -> float:
    ordered = sorted(values)
    if not ordered:
        raise ValueError("no readings")
    rank = max(1, math.ceil(fraction * len(ordered)))
    return ordered[rank - 1]


def sentences(text: str) -> list:
    return [part for part in re.split(r"(?<=[.!?])\s+", text.strip()) if part]


def measure(
    engine: Engine, text: str, voice: str, runs: int, warmup: int, split: bool = False
) -> list:
    parts = sentences(text) if split else [text]
    readings = []
    request = 0
    for index in range(warmup + runs):
        first = None
        rate = 0
        audio = b""
        for part in parts:
            request += 1
            elapsed, rate, audio = engine.speak(request, part, voice, None)
            if first is None:
                first = elapsed
        if index < warmup:
            continue
        if rate <= 0:
            raise EngineRefused("the engine answered without a sample rate")
        audio_ms = len(audio) / 2 / rate * 1000
        readings.append(
            {
                "first_audio_ms": round(first, 1),
                "audio_ms": round(audio_ms, 1),
                "sample_rate": rate,
                "bytes": len(audio),
                "realtime_factor": round(first / audio_ms, 4),
            }
        )
    return readings


def summarise(readings: list) -> dict:
    times = [reading["first_audio_ms"] for reading in readings]
    return {
        "runs": len(times),
        "mean_ms": round(sum(times) / len(times), 1),
        "p50_ms": percentile(times, 0.5),
        "p95_ms": percentile(times, 0.95),
        "min_ms": min(times),
        "max_ms": max(times),
    }


def build(args) -> dict:
    engine_dir = Path(args.engine_dir).resolve()
    models_dir = Path(args.models_dir).resolve()
    spec = voice_spec(args.voice, args.file, args.language, args.speaker)
    engine = start(engine_dir, args.python, models_dir, spec, args.timeout)
    try:
        readings = measure(
            engine, args.text, args.voice, args.runs, args.warmup, args.split
        )
        engine_name = engine.hello.get("engine")
    finally:
        engine.close()
    return {
        "engine": engine_name,
        "engine_dir": str(engine_dir),
        "voice": args.voice,
        "file": args.file,
        "language": args.language,
        "text": args.text,
        "warmup": args.warmup,
        "split": args.split,
        "readings": readings,
        "summary": summarise(readings),
        "hardware": platform.platform(),
        "measured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
    }


def parse(argv: list) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Measure time to first audio for one speech engine and voice."
    )
    parser.add_argument("--engine-dir", required=True, help="for example engines/tts-piper")
    parser.add_argument("--voice", required=True, help="the registry voice id")
    parser.add_argument("--file", required=True, help="the voice model inside the models folder")
    parser.add_argument("--language", default="", help="the ISO code the engine is told")
    parser.add_argument("--speaker", default="", help="the speaker inside the pack, when it has one")
    parser.add_argument("--models-dir", default="engines/cascade/models")
    parser.add_argument("--text", default=DEFAULT_TEXT)
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--warmup", type=int, default=1)
    parser.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT)
    parser.add_argument("--python", default=sys.executable)
    parser.add_argument(
        "--split",
        action="store_true",
        help="send one request per sentence, the way the streaming client does",
    )
    parser.add_argument("--out", default="", help="write the reading as JSON to this path")
    args = parser.parse_args(argv)
    if args.runs < 1:
        parser.error("--runs must be at least 1")
    if args.warmup < 0:
        parser.error("--warmup cannot be negative")
    return args


def main(argv: list) -> int:
    args = parse(argv)
    try:
        result = build(args)
    except (EngineRefused, OSError) as error:
        print(f"ttfb: {error}", file=sys.stderr)
        return 1
    summary = result["summary"]
    print(
        f"{result['engine']} {result['voice']}: first audio p50 {summary['p50_ms']} ms, "
        f"p95 {summary['p95_ms']} ms, {summary['runs']} runs"
    )
    if args.out:
        target = Path(args.out)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
        print(f"written to {target}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
