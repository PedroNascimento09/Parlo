# SPDX-License-Identifier: AGPL-3.0-only
"""One adapter for speech engines that ship as a command, not as a Python package.

The engine id arrives in PARLO_TTS_ENGINE. Each id names a program, the arguments
that make it write a WAV file, and the voices it offers; nothing else about the
engine lives here. A missing program, a non zero exit, a missing file and a file
that is not WAV all answer with the exact command and the exact error.
"""

import base64
import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
import wave

HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)

PROTOCOL = 1
MAX_TEXT = 4_000
MIN_RATE = 60
MAX_RATE = 450
TIMEOUT = 180
DEFAULT_RATE = 175


def voice(voice_id, language, backend, rate=175):
    return {"id": voice_id, "language": language, "backend": backend, "rate": rate}


ENGINES = {
    "espeak-ng": {
        "program": "espeak-ng",
        "args": ["-v", "{voice}", "-s", "{rate}", "-w", "{out}", "{text}"],
        "voices": [voice("voice-espeak-ng-pt", "pt", "pt")],
    },
    "espeak": {
        "program": "espeak",
        "args": ["-v", "{voice}", "-s", "{rate}", "-w", "{out}", "{text}"],
        "voices": [voice("voice-espeak-en", "en", "en")],
    },
    "flite": {
        "program": "flite",
        "args": ["-voice", "{voice}", "-t", "{text}", "-o", "{out}"],
        "voices": [voice("voice-flite-en", "en", "slt")],
    },
    "festival": {
        "program": "text2wave",
        "args": ["-o", "{out}", "-eval", '(voice_{voice})'],
        "stdin": True,
        "voices": [voice("voice-festival-en", "en", "kal_diphone")],
    },
    "pico2wave": {
        "program": "pico2wave",
        "args": ["-l", "{voice}", "-w", "{out}", "{text}"],
        "voices": [voice("voice-pico-es", "es", "es-ES")],
    },
    "mimic3": {
        "program": "mimic3",
        "args": ["--voice", "{voice}", "--output-wav", "{out}", "{text}"],
        "voices": [voice("voice-mimic3-en", "en", "en_US/vctk_low")],
    },
    "mimic": {
        "program": "mimic",
        "args": ["-t", "{text}", "-o", "{out}"],
        "voices": [voice("voice-mimic-en", "en", "default")],
    },
    "rhvoice": {
        "program": "RHVoice-test",
        "args": ["-p", "{voice}", "-o", "{out}"],
        "stdin": True,
        "voices": [voice("voice-rhvoice-ru", "ru", "Anna")],
    },
    "ekho": {
        "program": "ekho",
        "args": ["-v", "{voice}", "-o", "{out}", "{text}"],
        "voices": [voice("voice-ekho-zh", "zh", "Mandarin")],
    },
    "balcon": {
        "program": "balcon",
        "args": ["-t", "{text}", "-w", "{out}", "-n", "{voice}"],
        "voices": [voice("voice-balcon-en", "en", "Microsoft Zira Desktop")],
    },
    "sapi": {
        "program": "powershell",
        "args": [
            "-NoProfile",
            "-Command",
            (
                "Add-Type -AssemblyName System.Speech; "
                "$s = New-Object System.Speech.Synthesis.SpeechSynthesizer; "
                "$s.SelectVoice('{voice}'); "
                "$s.SetOutputToWaveFile('{out}'); "
                "$s.Speak('{text_single}'); $s.Dispose()"
            ),
        ],
        "voices": [voice("voice-sapi-pt", "pt", "Microsoft Maria Desktop")],
    },
    "say": {
        "program": "say",
        "args": ["-v", "{voice}", "-o", "{out}", "--data-format=LEI16@22050", "{text}"],
        "voices": [voice("voice-say-en", "en", "Samantha")],
    },
    "coqui": {
        "program": "tts",
        "args": ["--text", "{text}", "--out_path", "{out}", "--model_name", "{voice}"],
        "voices": [voice("voice-coqui-en", "en", "tts_models/en/ljspeech/tacotron2-DDC")],
    },
    "kokoro-cli": {
        "program": "kokoro-tts",
        "args": ["{text_file}", "{out}", "--voice", "{voice}"],
        "voices": [voice("voice-kokoro-cli-en", "en", "af_heart")],
    },
    "mbrola": {
        "program": "espeak-ng",
        "args": ["-v", "mb-{voice}", "-s", "{rate}", "-w", "{out}", "{text}"],
        "voices": [voice("voice-mbrola-pt", "pt", "pt1")],
    },
}


def reply(payload):
    sys.stdout.write(json.dumps(payload) + "\n")
    sys.stdout.flush()


def read_utf8(stream):
    try:
        stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass


read_utf8(sys.stdin)
read_utf8(sys.stdout)


class EngineError(Exception):
    def __init__(self, code, message):
        super().__init__(message)
        self.code = code


def engine_id():
    return os.environ.get("PARLO_TTS_ENGINE", "").strip()


def table(engine):
    entry = ENGINES.get(engine)
    if entry is None:
        known = ", ".join(sorted(ENGINES))
        raise EngineError(
            "unknown_engine",
            f"the command adapter has no engine named {engine or '(none)'}; it runs {known}",
        )
    return entry


def program_of(engine, entry):
    override = os.environ.get(f"PARLO_TTS_PROGRAM_{engine.replace('-', '_').upper()}")
    if override:
        return shlex.split(override, posix=True)
    return [entry["program"]]


def voice_of(entry, wanted):
    for offered in entry["voices"]:
        if offered["id"] == wanted:
            return offered
    raise EngineError(
        "unknown_voice",
        f"the {engine_id()} engine has no voice named {wanted}; it offers "
        + ", ".join(offered["id"] for offered in entry["voices"]),
    )


def clamp_rate(requested):
    if requested is None:
        return DEFAULT_RATE
    value = int(requested)
    return min(max(value, MIN_RATE), MAX_RATE)


def command_for(engine, entry, offered, text, rate, out, text_file):
    values = {
        "voice": offered["backend"],
        "rate": str(rate),
        "out": out,
        "text": text,
        "text_single": text.replace("'", "''").replace("\n", " "),
        "text_file": text_file,
    }
    argv = program_of(engine, entry) + [
        part.format(**values) for part in entry["args"]
    ]
    return argv


def read_wav(path):
    if not os.path.isfile(path):
        raise EngineError("no_audio", f"the engine wrote no file at {path}")
    try:
        with wave.open(path, "rb") as audio:
            rate = audio.getframerate()
            channels = audio.getnchannels()
            width = audio.getsampwidth()
            frames = audio.readframes(audio.getnframes())
    except wave.Error as error:
        raise EngineError("not_wav", f"{path} is not a WAV file: {error}")
    if channels != 1 or width != 2:
        raise EngineError(
            "not_pcm16",
            f"{path} is {channels} channel(s) of {width * 8} bit samples; the adapter reads mono 16 bit",
        )
    if not frames:
        raise EngineError("no_audio", f"{path} holds no samples")
    return frames, rate


def synthesize(engine, wanted_voice, text, rate_request):
    entry = table(engine)
    offered = voice_of(entry, wanted_voice)
    rate = clamp_rate(rate_request if rate_request else offered["rate"])
    directory = tempfile.mkdtemp(prefix="parlo-tts-")
    out = os.path.join(directory, "out.wav")
    text_file = os.path.join(directory, "text.txt")
    with open(text_file, "w", encoding="utf-8") as handle:
        handle.write(text)
    argv = command_for(engine, entry, offered, text, rate, out, text_file)
    shown = " ".join(shlex.quote(part) for part in argv)
    try:
        finished = subprocess.run(
            argv,
            input=text if entry.get("stdin") else None,
            stdin=subprocess.PIPE if entry.get("stdin") else subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=TIMEOUT,
            creationflags=HIDDEN,
        )
    except FileNotFoundError:
        raise EngineError(
            "not_installed",
            f"{entry['program']} is not on this computer, so {engine} cannot speak. "
            f"Install {entry['program']} and try again, or choose another voice. "
            f"The adapter tried `{shown}`",
        )
    except subprocess.TimeoutExpired:
        raise EngineError(
            "timeout", f"the {entry['program']} command did not finish within {TIMEOUT} s: `{shown}`"
        )
    if finished.returncode != 0:
        detail = (finished.stderr or finished.stdout or "").strip().splitlines()
        detail = detail[-1] if detail else "no message"
        raise EngineError(
            "command_failed",
            f"the {entry['program']} command answered {finished.returncode}: {detail} (ran `{shown}`)",
        )
    frames, rate = read_wav(out)
    return frames, rate, shown


def speak_job(request_id, engine, text, wanted_voice, rate):
    try:
        frames, sample_rate, shown = synthesize(engine, wanted_voice, text, rate)
        reply(
            {
                "op": "speak",
                "id": request_id,
                "voice": wanted_voice,
                "pcm16": base64.b64encode(frames).decode("ascii"),
                "sample_rate": sample_rate,
                "command": shown,
            }
        )
    except EngineError as error:
        reply({"op": "error", "id": request_id, "code": error.code, "message": str(error)})
    except Exception as error:
        reply({"op": "error", "id": request_id, "code": "adapter_error", "message": str(error)})


def request_id(request):
    value = request.get("id")
    if isinstance(value, bool) or not isinstance(value, int) or value < 1:
        raise EngineError("bad_request", "id must be a positive integer")
    return value


def main():
    engine = engine_id()
    entry = ENGINES.get(engine)
    detail = None
    voices = []
    if entry is None:
        detail = (
            f"PARLO_TTS_ENGINE names {engine or 'no engine'}; this adapter runs "
            + ", ".join(sorted(ENGINES))
        )
    else:
        voices = [
            {"id": offered["id"], "language": offered["language"], "installed": True}
            for offered in entry["voices"]
        ]
        if shutil.which(entry["program"]) is None and not os.environ.get(
            f"PARLO_TTS_PROGRAM_{engine.replace('-', '_').upper()}"
        ):
            detail = (
                f"{entry['program']} is not on this computer, so {engine} stays silent. "
                f"Install {entry['program']} and it starts without a change in Parlo"
            )
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": engine,
            "voices": voices,
            "capabilities": ["speak"],
            "detail": detail,
        }
    )
    worker = None
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            request = json.loads(line)
        except json.JSONDecodeError:
            reply({"op": "error", "code": "bad_json", "message": "the request is not valid JSON"})
            continue
        if not isinstance(request, dict):
            reply({"op": "error", "code": "bad_request", "message": "the request must be an object"})
            continue
        op = request.get("op")
        if op == "bye":
            if worker is not None and worker.is_alive():
                worker.join(timeout=5)
            reply({"op": "bye"})
            return 0
        if op == "cancel":
            reply({"op": "cancelled", "id": request.get("id"), "running": False})
            continue
        if op != "speak":
            reply({"op": "error", "code": "unknown_op", "message": f"unknown op: {op}"})
            continue
        try:
            request_id(request)
            text = request.get("text")
            if not isinstance(text, str) or not text.strip():
                raise EngineError("bad_text", "text must be a non empty string")
            if len(text) > MAX_TEXT:
                raise EngineError("text_too_long", f"text is longer than {MAX_TEXT} characters")
            wanted_voice = request.get("voice")
            if not isinstance(wanted_voice, str) or not wanted_voice:
                raise EngineError("bad_voice", "voice must be a non empty string")
            rate = request.get("rate")
            if rate is not None and (isinstance(rate, bool) or not isinstance(rate, int)):
                raise EngineError("bad_rate", "rate must be an integer")
        except EngineError as error:
            reply({"op": "error", "code": error.code, "message": str(error)})
            continue
        if worker is not None and worker.is_alive():
            worker.join()
        worker = threading.Thread(
            target=speak_job, args=(request["id"], engine, text, wanted_voice, rate)
        )
        worker.start()
    return 0


if __name__ == "__main__":
    sys.exit(main())
