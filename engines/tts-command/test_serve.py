# SPDX-License-Identifier: AGPL-3.0-only
import json
import os
import struct
import subprocess
import sys
import textwrap
import wave
from pathlib import Path

import pytest

HERE = Path(__file__).parent
HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)
SERVE = HERE / "serve.py"

FAKE = textwrap.dedent(
    """
    import struct
    import sys
    import wave
    from pathlib import Path

    out = None
    text = "text"
    argv = sys.argv[1:]
    index = 0
    while index < len(argv):
        part = argv[index]
        if part == "-w":
            out = argv[index + 1]
            index += 2
            continue
        if not part.startswith("-"):
            text = part
        index += 1
    if out is None:
        sys.stderr.write("the fake program needs -w PATH")
        sys.exit(2)
    if "FAIL" in text:
        sys.stderr.write("the fake program refused the text")
        sys.exit(3)
    if "NOTWAV" in text:
        Path(out).write_bytes(b"this is not a wav file")
        sys.exit(0)
    with wave.open(out, "wb") as audio:
        audio.setnchannels(1)
        audio.setsampwidth(2)
        audio.setframerate(22050)
        samples = text.encode("utf-8")
        audio.writeframes(b"".join(struct.pack("<h", 100) for _ in range(len(samples) * 8)))
    """
)


def fake_program(tmp_path):
    script = tmp_path / "fake_tts.py"
    script.write_text(FAKE, encoding="utf-8")
    return f'"{sys.executable}" "{script}"'


def start(tmp_path, engine, program=None, extra=None):
    env = dict(os.environ)
    env["PARLO_TTS_ENGINE"] = engine
    key = "PARLO_TTS_PROGRAM_" + engine.replace("-", "_").upper()
    env.pop(key, None)
    if program:
        env[key] = program
    if extra:
        env.update(extra)
    process = subprocess.Popen(
        [sys.executable, str(SERVE)],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        env=env,
        creationflags=HIDDEN,
    )
    hello = json.loads(process.stdout.readline())
    return process, hello


def ask(process, payload):
    process.stdin.write(json.dumps(payload) + "\n")
    process.stdin.flush()
    return json.loads(process.stdout.readline())


def stop(process):
    ask(process, {"op": "bye"})
    process.wait(timeout=10)


def test_the_adapter_names_the_engine_and_its_voice(tmp_path):
    process, hello = start(tmp_path, "espeak-ng", fake_program(tmp_path))
    assert hello["op"] == "hello"
    assert hello["protocol"] == 1
    assert hello["engine"] == "espeak-ng"
    assert [voice["id"] for voice in hello["voices"]] == ["voice-espeak-ng-pt"]
    assert hello["detail"] is None
    stop(process)


def test_a_speak_returns_pcm16_from_the_program_to_wav(tmp_path):
    process, _hello = start(tmp_path, "espeak-ng", fake_program(tmp_path))
    answer = ask(process, {"op": "speak", "id": 1, "text": "bom dia", "voice": "voice-espeak-ng-pt"})
    assert answer["op"] == "speak", answer
    assert answer["sample_rate"] == 22050
    assert len(answer["pcm16"]) > 8
    assert "espeak-ng" in answer["command"] or "fake_tts" in answer["command"]
    stop(process)


def test_a_missing_program_says_which_command_it_would_run(tmp_path):
    process, hello = start(tmp_path, "espeak")
    assert "is not on this computer" in hello["detail"]
    answer = ask(process, {"op": "speak", "id": 1, "text": "hello", "voice": "voice-espeak-en"})
    assert answer["op"] == "error"
    assert answer["code"] == "not_installed"
    assert "Install espeak" in answer["message"]
    assert "The adapter tried" in answer["message"]
    stop(process)


def test_a_program_that_fails_answers_with_its_message(tmp_path):
    process, _hello = start(tmp_path, "espeak-ng", fake_program(tmp_path))
    answer = ask(process, {"op": "speak", "id": 2, "text": "FAIL now", "voice": "voice-espeak-ng-pt"})
    assert answer["op"] == "error"
    assert answer["code"] == "command_failed"
    assert "the fake program refused the text" in answer["message"]
    stop(process)


def test_a_file_that_is_not_wav_is_refused(tmp_path):
    process, _hello = start(tmp_path, "espeak-ng", fake_program(tmp_path))
    answer = ask(process, {"op": "speak", "id": 3, "text": "NOTWAV", "voice": "voice-espeak-ng-pt"})
    assert answer["op"] == "error"
    assert answer["code"] == "not_wav"
    assert "not a WAV file" in answer["message"]
    stop(process)


def test_an_unknown_voice_is_named_with_what_the_engine_offers(tmp_path):
    process, _hello = start(tmp_path, "espeak-ng", fake_program(tmp_path))
    answer = ask(process, {"op": "speak", "id": 4, "text": "hello", "voice": "voice-nope"})
    assert answer["op"] == "error"
    assert answer["code"] == "unknown_voice"
    assert "voice-espeak-ng-pt" in answer["message"]
    stop(process)


def test_every_engine_in_the_table_declares_a_voice_and_a_program(tmp_path):
    process, hello = start(tmp_path, "no-such-engine")
    assert hello["voices"] == []
    assert "this adapter runs" in hello["detail"]
    stop(process)
    sys.path.insert(0, str(HERE))
    import serve as adapter

    assert len(adapter.ENGINES) >= 15
    for engine, entry in adapter.ENGINES.items():
        assert entry["voices"], f"{engine} declares no voice"
        assert entry["program"], f"{engine} names no program"
        for offered in entry["voices"]:
            assert offered["id"].startswith("voice-"), offered["id"]
            assert offered["backend"], offered["id"]
