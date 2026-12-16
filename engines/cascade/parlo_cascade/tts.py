# SPDX-License-Identifier: AGPL-3.0-only
import base64
import collections
import json
import os
import subprocess
import sys
import threading
from pathlib import Path

HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)


class VoiceUnavailable(RuntimeError):
    pass


class _Stopped(VoiceUnavailable):
    pass


def adapter_dir() -> Path:
    override = os.environ.get("PARLO_PIPER_DIR")
    if override:
        return Path(override)
    return Path(__file__).resolve().parent.parent.parent / "tts-piper"


def voice_id(path: Path) -> str:
    return Path(path).stem


def voice_languages(path: Path) -> list[str]:
    prefix = Path(path).stem.split("_")[0].split("-")[0]
    return [prefix] if prefix else []


class PiperVoice:
    engine = "piper"

    def __init__(
        self,
        voice: Path,
        python: str | None = None,
        directory: Path | None = None,
        voices: list[Path] | None = None,
    ):
        self.voice = Path(voice).expanduser().absolute()
        self.voices = [Path(item).expanduser().absolute() for item in (voices or [])]
        if self.voice not in self.voices:
            self.voices.insert(0, self.voice)
        self.directory = Path(directory) if directory else adapter_dir()
        self.python = python or os.environ.get("PARLO_PIPER_PYTHON") or sys.executable
        self._process: subprocess.Popen | None = None
        self._errors: collections.deque[str] = collections.deque(maxlen=4)
        self._drain: threading.Thread | None = None
        self._lock = threading.RLock()
        self._next = 0

    @property
    def script(self) -> Path:
        return self.directory / "serve.py"

    @property
    def default(self) -> str:
        return voice_id(self.voice)

    def installed(self) -> bool:
        return self.script.is_file() and self.voice.is_file()

    def declared(self) -> str:
        entries = [
            {
                "id": voice_id(path),
                "file": path.name,
                "languages": voice_languages(path),
            }
            for path in self.voices
        ]
        return json.dumps(entries)

    def start(self) -> subprocess.Popen:
        with self._lock:
            return self._boot()

    def _boot(self) -> subprocess.Popen:
        if self._process is not None:
            if self._process.poll() is None:
                return self._process
            self.close()
        if not self.script.is_file():
            raise VoiceUnavailable(
                f"the piper adapter is not installed at {self.directory}; "
                "install it with pip install -r engines/tts-piper/requirements.txt"
            )
        if not self.voice.is_file():
            raise VoiceUnavailable(
                f"missing voice model {self.voice.name}; "
                "run engines/cascade/scripts/setup_models.py"
            )
        environment = dict(os.environ)
        environment["PARLO_TTS_MODELS_DIR"] = str(self.voice.parent)
        environment["PARLO_TTS_MODELS"] = self.declared()
        try:
            process = subprocess.Popen(
                [self.python, str(self.script)],
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                cwd=str(self.directory),
                env=environment,
                text=True,
                encoding="utf-8",
                bufsize=1,
                creationflags=HIDDEN,
            )
        except OSError as error:
            raise VoiceUnavailable(f"cannot start the piper adapter: {error}") from error
        self._process = process
        self._errors.clear()
        self._drain = threading.Thread(target=self._collect, args=(process,), daemon=True)
        self._drain.start()
        try:
            response = self._read()
        except VoiceUnavailable:
            self.close()
            raise
        if response.get("op") != "hello":
            self.close()
            raise VoiceUnavailable("the piper adapter did not say hello")
        listed = [
            item.get("id")
            for item in response.get("voices") or []
            if isinstance(item, dict)
        ]
        if self.default not in listed:
            detail = response.get("detail")
            self.close()
            raise VoiceUnavailable(
                str(detail or f"the piper adapter has no voice {self.default}")
            )
        return process

    def synthesize(
        self, text: str, length_scale: float | None = None, voice: str | None = None
    ) -> tuple[bytes, int]:
        try:
            return self._synthesize(text, length_scale, voice)
        except _Stopped:
            return self._synthesize(text, length_scale, voice)

    def _synthesize(
        self, text: str, length_scale: float | None = None, voice: str | None = None
    ) -> tuple[bytes, int]:
        with self._lock:
            self.start()
            self._next += 1
            request = {
                "op": "speak",
                "id": self._next,
                "text": text,
                "voice": voice or self.default,
            }
            if length_scale is not None:
                request["speed"] = 1.0 / length_scale
            self._send(request)
            response = self._read()
            if response.get("op") == "error":
                raise VoiceUnavailable(
                    str(response.get("message") or response.get("code") or "the piper adapter failed")
                )
            if response.get("op") != "speak":
                raise VoiceUnavailable("the piper adapter answered without speaking")
            if response.get("id") != request["id"]:
                raise VoiceUnavailable("the piper adapter answered another request")
            payload = response.get("pcm16")
            if not isinstance(payload, str):
                raise VoiceUnavailable("the piper adapter returned no audio")
            return base64.b64decode(payload), int(response["sample_rate"])

    def close(self) -> None:
        with self._lock:
            self._stop()

    def _stop(self) -> None:
        if self._process is None:
            return
        process, self._process = self._process, None
        thread, self._drain = self._drain, None
        if process.stdin is not None:
            try:
                process.stdin.close()
            except OSError:
                pass
        try:
            process.wait(timeout=2)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
        if thread is not None:
            thread.join(timeout=2)

    def _collect(self, process: subprocess.Popen) -> None:
        if process.stderr is None:
            return
        for line in process.stderr:
            text = line.strip()
            if text:
                self._errors.append(text)

    def _stopped(self, message: str) -> _Stopped:
        process = self._process
        self.close()
        code = process.poll() if process is not None else None
        detail = f", exit {code}" if code not in (None, 0) else ""
        reason = f": {self._errors[-1]}" if self._errors else ""
        return _Stopped(f"{message}{detail}{reason}")

    def _send(self, request: dict) -> None:
        process = self._process
        if process is None or process.stdin is None:
            raise VoiceUnavailable("the piper adapter is not running")
        try:
            process.stdin.write(json.dumps(request) + "\n")
            process.stdin.flush()
        except OSError as error:
            raise self._stopped(f"the piper adapter stopped: {error}") from error

    def _read(self) -> dict:
        process = self._process
        if process is None or process.stdout is None:
            raise VoiceUnavailable("the piper adapter is not running")
        try:
            line = process.stdout.readline()
        except OSError as error:
            raise self._stopped(f"the piper adapter stopped: {error}") from error
        if not line:
            raise self._stopped("the piper adapter stopped without answering")
        try:
            return json.loads(line)
        except json.JSONDecodeError as error:
            raise self._stopped(f"invalid answer from the piper adapter: {error}") from error
