# SPDX-License-Identifier: AGPL-3.0-only
import atexit
import base64
import json
import math
import os
import socket
import struct
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request

HIDDEN = getattr(subprocess, "CREATE_NO_WINDOW", 0)

PROTOCOL = 1
MAX_TEXT = 1500
RATE = 44100
BUSY_WAIT = 2.0

LANGUAGES = {
    "en": "en_us",
    "en-us": "en_us",
    "en-gb": "en_gb",
    "fr": "fr_fr",
    "de": "de",
    "es": "es",
    "it": "it",
    "pt": "pt_br",
    "pt-br": "pt_br",
    "ja": "ja",
    "zh": "cmn",
    "cmn": "cmn",
    "ko": "ko",
    "ar": "ar",
    "bn": "bn",
    "bg": "bg",
    "cs": "cs",
    "da": "da",
    "nl": "nl",
    "fi": "fi",
    "ka": "ka",
    "el": "el",
    "gu": "gu",
    "he": "he",
    "hi": "hi",
    "hu": "hu",
    "id": "id",
    "kn": "kn",
    "ms": "ms",
    "ml": "ml",
    "mr": "mr",
    "no": "no",
    "or": "or",
    "pl": "pl",
    "pa": "pa",
    "ro": "ro",
    "ru": "ru",
    "sk": "sk",
    "sv": "sv",
    "tl": "tl",
    "ta": "ta",
    "te": "te",
    "th": "th",
    "tr": "tr",
    "uk": "uk",
    "ur": "ur",
    "vi": "vi",
}

TONES = {
    "excited": {"emotions.happy": 2.0, "mood.arousal": 1.5},
    "happy": {"emotions.happy": 2.0},
    "bright": {"emotions.happy": 2.0, "mood.valence": 1.5},
    "warm": {"emotions.content": 2.0, "mood.valence": 1.0},
    "friendly": {"emotions.content": 2.0, "mood.valence": 1.0},
    "tender": {"emotions.content": 2.0, "delivery.whisper": 1.0},
    "playful": {"emotions.happy": 2.0, "mood.arousal": 1.0},
    "angry": {"emotions.angry": 2.0, "mood.arousal": 1.0},
    "sad": {"emotions.sad": 2.0},
    "calm": {"emotions.serene": 4.0},
    "serious": {"emotions.interested": 2.0, "mood.arousal": -1.0},
    "confident": {"emotions.proud": 3.0, "mood.arousal": 1.0},
    "dramatic": {"emotions.surprised": 1.5, "mood.arousal": 1.0},
    "tired": {"emotions.sad": 3.0, "delivery.whisper": 1.0, "mood.arousal": -1.5},
    "surprised": {"emotions.surprised": 2.0, "mood.arousal": 1.0},
    "confused": {"emotions.confused": 2.0},
    "scared": {"emotions.scared": 6.0, "mood.arousal": 1.0},
}

DOSES = {
    "angry": 4.0,
    "happy": 4.0,
    "sad": 6.0,
    "calm": 4.0,
    "scared": 12.0,
    "confused": 3.0,
}


def language_of(request):
    raw = request.get("language") or "en"
    if not isinstance(raw, str):
        raise EngineError("bad_language", "language must be a string")
    code = LANGUAGES.get(raw.strip().lower().replace("_", "-"))
    if code is None:
        raise EngineError(
            "unknown_language",
            f'"{raw}" is not a language Zonos3-Mini reads; it reads '
            + ", ".join(sorted(set(LANGUAGES.values()))),
        )
    return code


def controls_of(request):
    controls = {}
    tone = request.get("tone")
    if tone is not None:
        if not isinstance(tone, str):
            raise EngineError("bad_tone", "tone must be a string")
        name = tone.strip().lower()
        if name:
            if name not in TONES:
                known = ", ".join(sorted(TONES))
                raise EngineError(
                    "unknown_tone", f'"{tone}" is not an emotion this engine knows; it acts {known}'
                )
            controls.update(TONES[name])
    emotion = request.get("emotion")
    if emotion is not None:
        if isinstance(emotion, bool) or not isinstance(emotion, (int, float)):
            raise EngineError("bad_emotion", "emotion must be a number")
        if not math.isfinite(emotion) or not 0.0 <= float(emotion) <= 2.0:
            raise EngineError("bad_emotion", "emotion must be between 0.0 and 2.0")
        level = float(emotion)
        controls["mood.arousal"] = round((level - 1.0) * 3.0, 3)
        controls["mood.valence"] = round((level - 1.0) * 2.0, 3)
    speed = request.get("speed")
    if speed is not None:
        if isinstance(speed, bool) or not isinstance(speed, (int, float)):
            raise EngineError("bad_speed", "speed must be a number")
        if not math.isfinite(speed) or not 0.5 <= float(speed) <= 2.0:
            raise EngineError("bad_speed", "speed must be between 0.5 and 2.0")
        pace = float(speed)
        if abs(pace - 1.0) > 0.01:
            controls["delivery.tempo"] = round((pace - 1.0) * 8.0, 3)
    if not controls and tone is None and emotion is None:
        controls.update({"emotions.content": 1.0, "mood.valence": 0.5})
    return controls


def read_utf8(stream):
    try:
        stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass


read_utf8(sys.stdin)
read_utf8(sys.stdout)

write_lock = threading.Lock()


def reply(payload):
    with write_lock:
        sys.stdout.write(json.dumps(payload) + "\n")
        sys.stdout.flush()


class EngineError(Exception):
    def __init__(self, code, message):
        super().__init__(message)
        self.code = code


def declared():
    raw = os.environ.get("PARLO_TTS_MODELS")
    if not raw:
        return []
    try:
        entries = json.loads(raw)
    except json.JSONDecodeError:
        return []
    if not isinstance(entries, list):
        return []
    return [e for e in entries if isinstance(e, dict) and e.get("id") and e.get("file")]


class Server:
    def __init__(self, directory):
        self.directory = directory
        self.process = None
        self.base = None
        self.detail = None
        self.voices = {}
        self._scan()

    def _scan(self):
        self.voices = {}
        for entry in declared():
            name = entry["file"]
            if not name.endswith(".gguf"):
                continue
            if os.path.isfile(os.path.join(self.directory, name)):
                languages = entry.get("languages") or []
                self.voices[entry["id"]] = {
                    "speaker": entry.get("speaker"),
                    "language": languages[0] if languages else "und",
                }

    def listed(self):
        return [
            {"id": voice, "language": info["language"], "installed": True}
            for voice, info in sorted(self.voices.items())
        ]

    def _free_port(self):
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
            sock.bind(("127.0.0.1", 0))
            return sock.getsockname()[1]

    def _binary(self):
        candidates = [
            os.environ.get("PARLO_ZONOS3_SERVER"),
            os.path.join(self.directory, "zonos3", "zonos3-server.exe"),
            os.path.join(self.directory, "zonos3", "zonos3-server"),
            os.path.join(os.path.dirname(os.path.abspath(__file__)), "zonos3-server.exe"),
            os.path.join(os.path.dirname(os.path.abspath(__file__)), "zonos3-server"),
        ]
        for candidate in candidates:
            if candidate and os.path.isfile(candidate):
                return candidate
        return None

    def _weights(self):
        wanted = ["backbone-ptq.gguf", "zac-keep2.gguf", "spk-encoder.gguf", "steer.gguf"]
        found = {}
        folder = os.path.join(self.directory, "zonos3")
        for name in wanted:
            path = os.path.join(folder, name)
            if os.path.isfile(path):
                found[name] = path
        return found

    def start(self):
        if self.process is not None and self.process.poll() is None:
            return
        weights = self._weights()
        missing = [n for n in ("backbone-ptq.gguf", "zac-keep2.gguf") if n not in weights]
        if missing:
            self.detail = (
                "the Zonos3-Mini weights are not in "
                + os.path.join(self.directory, "zonos3")
                + " (missing "
                + ", ".join(missing)
                + "); install the Zonos3-Mini model in Models"
            )
            return
        binary = self._binary()
        if binary is None:
            self.detail = (
                "zonos3-server is not beside the models; put zonos3-server.exe in "
                + os.path.join(self.directory, "zonos3")
            )
            return
        port = self._free_port()
        command = [binary, weights["backbone-ptq.gguf"]]
        if "spk-encoder.gguf" in weights:
            command += ["--spk-encoder", weights["spk-encoder.gguf"]]
        if "steer.gguf" in weights:
            command += ["--steer", weights["steer.gguf"]]
        voices = os.path.join(self.directory, "zonos3", "voices")
        if os.path.isdir(voices):
            command += ["--tts-default-voices-dir", voices]
        command += ["--port", str(port)]
        try:
            self.process = subprocess.Popen(
                command,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                creationflags=HIDDEN,
            )
        except OSError as error:
            self.detail = f"zonos3-server could not start: {error}"
            return
        self.base = f"http://127.0.0.1:{port}"
        deadline = time.time() + 90
        while time.time() < deadline:
            if self.process.poll() is not None:
                self.detail = "zonos3-server stopped during startup"
                self.process = None
                return
            try:
                self._get("/v2/capabilities")
                self.detail = None
                return
            except Exception:
                time.sleep(0.5)
        self.detail = "zonos3-server did not answer within 90 seconds"

    def stop(self):
        if self.process is not None:
            self.process.terminate()
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.process.kill()
            self.process = None

    def _get(self, path):
        with urllib.request.urlopen(self.base + path, timeout=30) as response:
            return json.loads(response.read().decode("utf-8"))

    def _post(self, path, body):
        data = json.dumps(body).encode("utf-8")
        request = urllib.request.Request(
            self.base + path,
            data=data,
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        try:
            with urllib.request.urlopen(request, timeout=1800) as response:
                return response.read()
        except urllib.error.HTTPError as error:
            payload = error.read().decode("utf-8", "replace")[:500]
            raise EngineError(
                "server_error", f"zonos3-server answered {error.code}: {payload}"
            )
        except urllib.error.URLError as error:
            raise EngineError("server_unreachable", f"zonos3-server is not answering: {error.reason}")

    def speaker_for(self, voice):
        info = self.voices.get(voice)
        if info is None:
            known = ", ".join(sorted(self.voices)) or "none"
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; installed voices: {known}",
            )
        speaker = info.get("speaker")
        if speaker:
            try:
                speakers = self._get("/v2/speakers").get("speakers", [])
            except Exception:
                speakers = []
            for entry in speakers:
                if entry.get("original_name") == speaker or entry.get("id") == speaker:
                    return entry["id"]
            if speakers:
                return speaker
        try:
            speakers = self._get("/v2/speakers").get("speakers", [])
        except Exception:
            speakers = []
        language = (info.get("language") or "").split("-")[0].lower()
        for entry in speakers:
            label = (entry.get("label") or "").lower()
            if language and language in label:
                return entry["id"]
        if speakers:
            return speakers[0]["id"]
        raise EngineError("no_speaker", "zonos3-server lists no default voice")

    def speak(self, text, voice, request):
        self.start()
        if self.detail:
            raise EngineError("server_missing", self.detail)
        speaker = self.speaker_for(voice)
        body = {
            "text": text,
            "language": language_of(request),
            "stream": False,
            "format": "wav",
            "seed": 1,
            "speaker_embedding_id": speaker,
            "text_normalization": True,
        }
        controls = controls_of(request)
        if controls:
            body["controls"] = controls
        raw = self._post("/v2/generate", body)
        if len(raw) < 44 or raw[:4] != b"RIFF":
            raise EngineError("bad_audio", "zonos3-server returned no wave")
        data = raw[44:]
        if len(data) % 2:
            data = data[:-1]
        return data, RATE


ENGINE = None


def engine():
    global ENGINE
    if ENGINE is None:
        directory = (
            os.environ.get("PARLO_TTS_MODELS_DIR")
            or os.environ.get("PARLO_PIPER_VOICES")
            or ""
        )
        ENGINE = Server(directory)
    return ENGINE


def request_id(request):
    value = request.get("id")
    if isinstance(value, bool) or not isinstance(value, int) or value < 1:
        raise EngineError("bad_request", "id must be a positive integer")
    return value


def main():
    engine().start()
    atexit.register(lambda: engine().stop())
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "zonos3",
            "voices": engine().listed(),
            "capabilities": ["speak", "cancel", "load"],
            "detail": engine().detail,
        }
    )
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
        try:
            if op == "bye":
                engine().stop()
                reply({"op": "bye"})
                return 0
            if op == "cancel":
                request_id(request)
                reply({"op": "cancelled", "id": request["id"], "running": True})
                continue
            if op == "load":
                request_id(request)
                engine().start()
                if engine().detail:
                    raise EngineError("server_missing", engine().detail)
                reply({"op": "load", "id": request["id"], "ready": True})
                continue
            if op != "speak":
                raise EngineError("unknown_op", f"unknown op: {op}")
            request_id(request)
            text = request.get("text")
            if not isinstance(text, str) or not text.strip():
                raise EngineError("bad_text", "text must be a non empty string")
            if len(text) > MAX_TEXT:
                raise EngineError("text_too_long", f"text is longer than {MAX_TEXT} characters")
            voice = request.get("voice")
            if not isinstance(voice, str) or not voice:
                raise EngineError("bad_voice", "voice must be a non empty string")
            pcm16, rate = engine().speak(text.strip(), voice, request)
            reply(
                {
                    "op": "speak",
                    "id": request["id"],
                    "voice": voice,
                    "pcm16": base64.b64encode(pcm16).decode("ascii"),
                    "sample_rate": rate,
                }
            )
        except EngineError as error:
            reply(
                {
                    "op": "error",
                    "id": request.get("id") if isinstance(request.get("id"), int) else None,
                    "code": error.code,
                    "message": str(error),
                }
            )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
