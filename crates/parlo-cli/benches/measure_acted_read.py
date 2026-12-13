"""Times an acted read before and after the warm start and the cache.

Run from the repository root with the built binary:

    python crates/parlo-cli/benches/measure_acted_read.py

It starts Parlo twice in a temporary data folder, so nothing in the person's
own configuration changes, and it prints one line per measurement.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
BINARY = os.path.join(ROOT, "target", "debug", "parlo.exe")
MODELS = os.path.join(ROOT, "engines", "cascade", "models")
VOICE = "voice-kokoro-af-heart"
TEXT = "[excited] Hello there."
LICENCE = (
    "bilibili IndexTTS2 model licence; "
    "https://huggingface.co/IndexTeam/IndexTTS-2/blob/main/LICENSE.txt"
)
PORT = 47300 + (os.getpid() % 300)
LIMIT = 900
OMNIVOICE_LICENCE = "OmniVoice is CC-BY-NC-4.0: it may not be used for commercial purposes, and neither may the audio it generates. Accepting these terms lets you use it for your own non commercial work; it does not make commercial use allowed. You are responsible for how you use it, not the maintainer."
TOKEN = "parlo-bench-token-0001"


def reference() -> str:
    path = os.path.join(tempfile.gettempdir(), "parlo-ref.wav")
    if os.path.isfile(path):
        return path
    script = os.path.join(tempfile.gettempdir(), "parlo-ref.ps1")
    with open(script, "w", encoding="utf-8") as handle:
        handle.write(
            'Add-Type -AssemblyName System.Speech\n'
            '$s = New-Object System.Speech.Synthesis.SpeechSynthesizer\n'
            '$s.SetOutputToWaveFile("%s")\n'
            '$s.Speak("This is my voice, and I am happy to read for you today.")\n'
            '$s.Dispose()\n' % path.replace("\\", "\\\\")
        )
    subprocess.run(
        ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script],
        check=True,
        capture_output=True,
    )
    return path


def prepare(data: str) -> None:
    os.makedirs(data, exist_ok=True)
    references = os.path.join(data, "references")
    os.makedirs(references, exist_ok=True)
    shutil.copyfile(reference(), os.path.join(references, VOICE + ".wav"))
    path = os.path.join(data, "config.json")
    config = {}
    if os.path.isfile(path):
        with open(path, encoding="utf-8") as handle:
            config = json.load(handle)
    config.setdefault("acceptances", {})["indextts"] = {
        "licence": LICENCE,
        "accepted_at": int(time.time()),
    }
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(config, handle, indent=2)
    config["acceptances"]["omnivoice"] = {
        "licence": OMNIVOICE_LICENCE,
        "accepted_at": int(time.time()),
    }


def start(data: str):
    env = dict(os.environ, PARLO_DATA_DIR=data, PARLO_MODELS_DIR=MODELS)
    log = os.path.join(data, "server.log")
    handle = open(log, "w", encoding="utf-8")
    process = subprocess.Popen(
        [BINARY, "serve", "--port", str(PORT)],
        env=env,
        stdout=handle,
        stderr=subprocess.STDOUT,
    )
    deadline = time.time() + 120
    while time.time() < deadline:
        if process.poll() is not None:
            raise SystemExit("the server stopped: %s" % open(log, encoding="utf-8").read()[-400:])
        if os.path.isfile(log):
            with open(log, encoding="utf-8", errors="replace") as reader:
                for line in reader:
                    if line.strip().startswith("token"):
                        token = line.split()[-1]
                        globals()["TOKEN"] = token
                        return process
        time.sleep(0.5)
    process.kill()
    raise SystemExit("the server did not print a token")


def resident() -> bool:
    try:
        request = urllib.request.Request(
            "http://127.0.0.1:%d/engines" % PORT,
            headers={"x-parlo-token": TOKEN},
        )
        with urllib.request.urlopen(request, timeout=5) as answer:
            engines = json.load(answer)["engines"]
    except Exception:
        return False
    return any(engine["id"] == "indextts" and engine["resident"] for engine in engines)


def ask(token: str, path: str, body: dict, timeout: int) -> tuple:
    request = urllib.request.Request(
        "http://127.0.0.1:%d%s" % (PORT, path),
        data=json.dumps(body).encode("utf-8"),
        headers={"content-type": "application/json", "x-parlo-token": token},
        method="POST",
    )
    started = time.time()
    try:
        with urllib.request.urlopen(request, timeout=timeout) as answer:
            payload = answer.read()
    except urllib.error.HTTPError as error:
        raise SystemExit("HTTP %d: %s" % (error.code, error.read().decode("utf-8", "replace")))
    return time.time() - started, payload


def read(token: str, timeout: int, text: str = None) -> float:
    seconds, payload = ask(
        token,
        "/v1/audio/speech",
        {"input": text or TEXT, "voice": VOICE, "language": "en", "response_format": "wav"},
        timeout,
    )
    if len(payload) < 1000:
        raise SystemExit("the read came back with %d bytes" % len(payload))
    return seconds


def stop(process) -> None:
    process.terminate()
    try:
        process.wait(timeout=20)
    except Exception:
        process.kill()


def cold() -> None:
    data = tempfile.mkdtemp(prefix="parlo-cold-")
    prepare(data)
    process = start(data)
    try:
        seconds = read(TOKEN, LIMIT)
        print("RESULT cold_first_read %.1f" % seconds, flush=True)
    finally:
        stop(process)
        shutil.rmtree(data, ignore_errors=True)


def warm_and_cached() -> None:
    data = tempfile.mkdtemp(prefix="parlo-warm-")
    prepare(data)
    process = start(data)
    try:
        answered, _ = ask(TOKEN, "/warm", {"voice": VOICE, "language": "en"}, 30)
        print("RESULT warm_answered %.2f" % answered, flush=True)
        deadline = time.time() + 300
        log = os.path.join(data, "server.log")
        verdict = "unknown"
        while time.time() < deadline:
            if os.path.isfile(log):
                with open(log, encoding="utf-8", errors="replace") as reader:
                    told = reader.read()
                if "first acted read starts at once" in told:
                    verdict = "yes"
                    break
                if "stays cold" in told:
                    verdict = "no: " + told.strip().splitlines()[-1]
                    break
            time.sleep(2)
        print("RESULT warm_loaded %s" % verdict, flush=True)
        first = read(TOKEN, LIMIT)
        print("RESULT cold_first_read %.1f" % first, flush=True)
        other = read(TOKEN, LIMIT, "Good evening everyone, welcome to the show tonight, sit down and make yourself at home. [excited] What a night!")
        print("RESULT mixed_read %.1f" % other, flush=True)
        second = read(TOKEN, LIMIT)
        print("RESULT cached_second_read %.2f" % second, flush=True)
    finally:
        stop(process)
        shutil.rmtree(data, ignore_errors=True)


if __name__ == "__main__":
    print("PLATE none, the CPU reads", flush=True)
    warm_and_cached()
    sys.exit(0)
