# SPDX-License-Identifier: AGPL-3.0-only
"""Parlo Native: a voice this project owns, built from rules and resonance.

No model weights, no download, no graphics card and no third-party licence in
the path: the letters of a sentence become a stream of phonemes, a glottal pulse
train and shaped noise go through three formant resonators, and what comes out
is speech. It is a Klatt-shaped synthesiser, not a trained model, so it says
every word without ever being sure how a person would say it.

The point of it is the floor: a machine with no voices installed, no network and
no Python packages still speaks, in Portuguese or English, at 22050 Hz. What it
cannot do is sound like a person; the project's own `parlo eval` measures how
many words a recogniser recovers from it, and that number is published rather
than promised.

The protocol is the same one every speech engine in this build speaks: one JSON
object per line on stdin, one reply per line on stdout.
"""

import base64
import json
import math
import os
import sys
import threading

PROTOCOL = 1
MAX_TEXT = 4_000
MIN_SPEED = 0.5
MAX_SPEED = 2.0
RATE = 22_050
BUSY_WAIT = 2.0
BASE_SPEED_VAR = "PARLO_TTS_SPEED"

# The pitch each voice reads at, and which set of letter rules it uses.
VOICES = {
    "voice-native-pt": ("pt", 124.0),
    "voice-native-en": ("en", 118.0),
}
DEFAULT_VOICE = "voice-native-pt"

# kind, F1, F2, F3, voiced, amplitude, milliseconds
#
# The formants are the ones a vowel is made of; a consonant borrows them so the
# resonator that shapes one segment slides into the next, which is the only
# transition this synthesiser has and the reason it can be understood at all.
SOUNDS = {
    "a": ("v", 700, 1220, 2600, True, 1.00, 108),
    "e": ("v", 430, 2050, 2700, True, 0.92, 98),
    "E": ("v", 550, 1900, 2550, True, 0.95, 104),
    "i": ("v", 300, 2320, 3000, True, 0.88, 96),
    "o": ("v", 420, 820, 2550, True, 0.95, 104),
    "O": ("v", 520, 980, 2450, True, 0.96, 108),
    "u": ("v", 320, 780, 2300, True, 0.85, 98),
    "p": ("s", 300, 900, 2200, False, 0.55, 70),
    "b": ("s", 300, 900, 2200, True, 0.55, 66),
    "t": ("s", 350, 1750, 2600, False, 0.55, 66),
    "d": ("s", 350, 1750, 2600, True, 0.55, 62),
    "k": ("s", 350, 2300, 3000, False, 0.58, 72),
    "g": ("s", 350, 2300, 3000, True, 0.58, 68),
    "f": ("f", 400, 3200, 5200, False, 0.30, 96),
    "v": ("f", 400, 3000, 4200, True, 0.32, 80),
    "s": ("f", 420, 4800, 6800, False, 0.34, 104),
    "z": ("f", 380, 4200, 6000, True, 0.30, 88),
    "S": ("f", 450, 2400, 3800, False, 0.36, 108),  # ch, x
    "Z": ("f", 420, 2200, 3400, True, 0.30, 88),  # j
    "x": ("f", 420, 1300, 2300, False, 0.28, 96),  # rr, grito
    "h": ("f", 500, 1500, 2500, False, 0.20, 76),
    "m": ("n", 280, 1100, 2200, True, 0.62, 82),
    "n": ("n", 280, 1700, 2600, True, 0.62, 78),
    "J": ("n", 280, 2200, 2900, True, 0.60, 84),  # nh
    "l": ("l", 360, 1250, 2700, True, 0.66, 74),
    "L": ("l", 360, 2000, 3000, True, 0.64, 78),  # lh
    "r": ("l", 400, 1350, 2400, True, 0.60, 44),  # tap
    "R": ("l", 400, 1250, 2300, True, 0.62, 92),  # trill
    "w": ("l", 320, 700, 2300, True, 0.70, 54),
    "j": ("l", 300, 2200, 2900, True, 0.68, 54),
    "-": ("p", 500, 1500, 2500, False, 0.0, 36),  # word gap
    ".": ("p", 500, 1500, 2500, False, 0.0, 150),  # sentence gap
}

# Vowels written with an accent are the same sound; the accent only says which
# vowel is stressed, and this synthesiser stresses the first one of a word.
ACCENTS = {
    "á": "a",
    "à": "a",
    "â": "a",
    "ã": "a",
    "é": "E",
    "ê": "e",
    "í": "i",
    "ó": "O",
    "ô": "o",
    "õ": "o",
    "ú": "u",
    "ü": "u",
    "ç": "s",
}

DIGITS = {
    "pt": ["zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove"],
    "en": ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"],
}

VOWELS = {"a", "e", "E", "i", "o", "O", "u"}

write_lock = threading.Lock()
cancel_lock = threading.Lock()


class EngineError(Exception):
    def __init__(self, code: str, message: str) -> None:
        self.code = code
        super().__init__(message)


def reply(payload: dict) -> None:
    with write_lock:
        sys.stdout.write(json.dumps(payload) + "\n")
        sys.stdout.flush()


def base_speed() -> float:
    raw = os.environ.get(BASE_SPEED_VAR)
    if raw is None or not raw.strip():
        return 1.0
    try:
        value = float(raw)
    except ValueError:
        value = math.nan
    if not math.isfinite(value) or not MIN_SPEED <= value <= MAX_SPEED:
        print(
            f"{BASE_SPEED_VAR}={raw} is not a pace between {MIN_SPEED} and {MAX_SPEED};"
            " reading at 1.0",
            file=sys.stderr,
            flush=True,
        )
        return 1.0
    return value


def pace_of(request: dict) -> float:
    pace = base_speed()
    requested = request.get("speed")
    if requested is not None:
        pace *= float(requested)
    return min(max(pace, MIN_SPEED), MAX_SPEED)


# --- letters to sounds ------------------------------------------------------


def words_of(text: str, language: str) -> list:
    """The text as words of phoneme names, punctuation kept as a gap."""
    spoken = []
    word = []
    for character in text:
        lowered = character.lower()
        if lowered in DIGITS[language] and character.isdigit():
            if word:
                spoken.append(word)
                word = []
            spoken.append(list(DIGITS[language][int(character)]))
            continue
        if character.isalnum() or lowered in ACCENTS:
            word.append(ACCENTS.get(lowered, lowered))
            continue
        if word:
            spoken.append(word)
            word = []
        if character in ".!?…":
            spoken.append(["."])
        elif character in ",;:-–—":
            spoken.append(["-"])
    if word:
        spoken.append(word)
    return [item for item in spoken if item]


def syllable_of(word: str) -> list:
    out = []
    index = 0
    length = len(word)
    while index < length:
        pair = word[index : index + 2]
        third = word[index + 2] if index + 2 < length else ""
        if pair == "ch":
            out.append("S")
            index += 2
        elif pair == "nh":
            out.append("J")
            index += 2
        elif pair == "lh":
            out.append("L")
            index += 2
        elif pair == "rr":
            out.append("R")
            index += 2
        elif pair == "ss":
            out.append("s")
            index += 2
        elif pair == "qu" and third in ("e", "E", "i", "é", "ê", "í"):
            out.append("k")
            index += 2
        elif pair == "gu" and third in ("e", "E", "i", "é", "ê", "í"):
            out.append("g")
            index += 2
        elif pair in ("sc", "sç") and third in ("e", "E", "i"):
            out.append("s")
            index += 2
        else:
            out.append(_letter(word, index))
            index += 1
    return [sound for sound in out if sound]


def _letter(word: str, index: int) -> str:
    character = word[index]
    before = word[index - 1] if index > 0 else ""
    after = word[index + 1] if index + 1 < len(word) else ""
    if character in ("a", "e", "i", "o", "u"):
        return character
    if character in ("E", "O"):
        return character
    if character == "c":
        return "s" if after in ("e", "E", "i") else "k"
    if character == "s":
        return "z" if before in VOWELS and after in VOWELS else "s"
    if character == "x":
        return "S"
    if character == "j":
        return "Z"
    if character == "z":
        return "z"
    if character == "h":
        return ""
    if character in ("p", "b", "t", "d", "f", "v", "m", "n", "l", "r"):
        return character
    if character == "g":
        return "g"
    if character == "k":
        return "k"
    if character == "w":
        return "w"
    if character == "y":
        return "i"
    return ""


def english_of(word: str) -> list:
    """English letters to the same sounds. Enough to be recognised, not read."""
    out = []
    index = 0
    length = len(word)
    while index < length:
        pair = word[index : index + 2]
        if pair == "th":
            out.append("t")
            index += 2
        elif pair in ("sh", "ch"):
            out.append("S")
            index += 2
        elif pair == "ph":
            out.append("f")
            index += 2
        elif pair == "ck":
            out.append("k")
            index += 2
        elif pair == "ee" or pair == "ea":
            out.append("i")
            index += 2
        elif pair == "oo":
            out.append("u")
            index += 2
        elif pair == "ou" or pair == "ow":
            out.append("a")
            out.append("u")
            index += 2
        else:
            character = word[index]
            if character in VOWELS:
                out.append(character)
            elif character in ("b", "d", "f", "g", "h", "k", "l", "m", "n", "p", "r",
                               "s", "t", "v", "w", "z"):
                out.append(character)
            elif character == "c":
                out.append("s" if word[index + 1 : index + 2] in ("e", "i", "y") else "k")
            elif character == "j":
                out.append("Z")
            elif character == "x":
                out.append("k")
                out.append("s")
            elif character == "y":
                out.append("i")
            index += 1
    if len(out) > 2 and out[-1] == "e" and out[-2] in ("i", "a", "o", "u"):
        out.pop()
    return out


def phonemes(text: str, language: str) -> list:
    """The text as (sound, stressed) pairs, with the gaps between words."""
    sounds = []
    words = words_of(text, language)
    for index, word in enumerate(words):
        if len(word) == 1 and word[0] in ("-", "."):
            sounds.append((word[0], False))
            continue
        letters = "".join(word)
        spelled = english_of(letters) if language == "en" else syllable_of(letters)
        stressed = False
        for sound in spelled:
            is_stress = not stressed and sound in VOWELS
            stressed = stressed or is_stress
            sounds.append((sound, is_stress))
        if index + 1 < len(words):
            sounds.append(("-", False))
    return sounds


# --- sounds to samples ------------------------------------------------------


class Resonator:
    """One formant: a band pass that passes one frequency and holds the rest.

    A simple two pole ring does not do: its gain changes with the frequency it
    is tuned to, so a low first formant drowned the second and third and every
    vowel came out the same. This is a constant peak gain band pass, so the
    heights of F1, F2 and F3 are the ones written in the table below.
    """

    __slots__ = ("b0", "b2", "a1", "a2", "x1", "x2", "y1", "y2")

    def __init__(self) -> None:
        self.b0 = 0.0
        self.b2 = 0.0
        self.a1 = 0.0
        self.a2 = 0.0
        self.x1 = 0.0
        self.x2 = 0.0
        self.y1 = 0.0
        self.y2 = 0.0

    def tune(self, frequency: float, bandwidth: float) -> None:
        frequency = min(max(frequency, 80.0), RATE * 0.45)
        bandwidth = min(max(bandwidth, 40.0), 3_000.0)
        w0 = 2.0 * math.pi * frequency / RATE
        alpha = math.sin(w0) * bandwidth / (2.0 * frequency)
        a0 = 1.0 + alpha
        self.b0 = alpha / a0
        self.b2 = -alpha / a0
        self.a1 = (-2.0 * math.cos(w0)) / a0
        self.a2 = (1.0 - alpha) / a0

    def tick(self, sample: float) -> float:
        value = (
            self.b0 * sample
            + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2
        )
        self.x2 = self.x1
        self.x1 = sample
        self.y2 = self.y1
        self.y1 = value
        return value


class Noise:
    """White noise that is the same noise every time, so a wave can be tested."""

    __slots__ = ("state",)

    def __init__(self) -> None:
        self.state = 22_269_821

    def next(self) -> float:
        self.state = (1_103_515_245 * self.state + 12_345) & 0x7FFF_FFFF
        return self.state / 0x3FFF_FFFF - 1.0


def formants(name: str) -> tuple:
    held = SOUNDS.get(name)
    if held is None:
        return (500.0, 1500.0, 2500.0, False, 0.0, 0)
    kind, f1, f2, f3, voiced, amp, milliseconds = held
    return (float(f1), float(f2), float(f3), voiced, amp, milliseconds)


def render(text: str, language: str, f0_base: float, pace: float) -> bytes:
    stream = phonemes(text, language)
    if not stream:
        raise EngineError("empty_speech", "the text has no letters to say")
    resonators = [Resonator(), Resonator(), Resonator()]
    gains = (1.0, 0.55, 0.30)
    noise = Noise()
    samples = []
    current = (500.0, 1500.0, 2500.0)
    phase = 0.0
    total = sum(formants(sound)[5] for sound, _ in stream)
    spoken = 0.0
    for sound, stressed in stream:
        f1, f2, f3, voiced, amp, milliseconds = formants(sound)
        duration = milliseconds * (1.22 if stressed else 1.0) / max(pace, 0.01)
        count = max(1, int(RATE * duration / 1000.0))
        start = current
        glide = max(1, min(count, int(RATE * 0.022)))
        kind = SOUNDS[sound][0]
        for step in range(count):
            progress = step / count
            blend = 1.0 if step >= glide else step / glide
            target = (
                start[0] + (f1 - start[0]) * blend,
                start[1] + (f2 - start[1]) * blend,
                start[2] + (f3 - start[2]) * blend,
            )
            if step % 32 == 0:
                widths = (
                    max(60.0, target[0] * 0.06 + 50.0),
                    max(80.0, target[1] * 0.05 + 60.0),
                    max(120.0, target[2] * 0.04 + 90.0),
                )
                for resonator, frequency, bandwidth in zip(resonators, target, widths):
                    resonator.tune(frequency, bandwidth)
            # Where the sentence is, for the fall of the voice.
            overall = (spoken + step) / max(1.0, RATE * total / 1000.0)
            rise = 1.08 if stressed else 1.0
            f0 = f0_base * rise * (1.0 - 0.18 * min(overall, 1.0))
            if kind == "p":
                excitation = 0.0
            elif kind == "s":
                # A stop: closure, then a burst of noise where the mouth opens.
                burst = step > count * 0.72
                excitation = noise.next() * amp if burst else 0.0
            elif voiced:
                if kind == "f" or kind == "n" or kind == "l":
                    excitation = noise.next() * amp * 0.55
                else:
                    excitation = 0.0
                # A glottal pulse once per period; the formants make the vowel.
                phase += f0 / RATE
                if phase >= 1.0:
                    phase -= 1.0
                    excitation += 0.9
            else:
                excitation = noise.next() * amp
            shaped = 0.0
            for resonator, gain in zip(resonators, gains):
                shaped += resonator.tick(excitation) * gain
            envelope = 1.0
            if step < 12:
                envelope = step / 12.0
            elif count - step < 14:
                envelope = (count - step) / 14.0
            samples.append(shaped * amp * envelope)
        current = (f1, f2, f3)
        spoken += milliseconds
    peak = max((abs(sample) for sample in samples), default=0.0)
    if peak <= 1e-9:
        raise EngineError("silence", "the synthesiser produced no sound")
    scale = 0.82 / peak
    pcm = bytearray()
    for sample in samples:
        value = int(max(-1.0, min(1.0, sample * scale)) * 32_767)
        pcm += value.to_bytes(2, "little", signed=True)
    return bytes(pcm)


class Engine:
    def __init__(self) -> None:
        self.synthesize_lock = threading.Lock()
        self.cancelled = set()

    def listed(self) -> list:
        return [
            {"id": voice, "language": language, "installed": True}
            for voice, (language, _) in sorted(VOICES.items())
        ]

    def load(self, voice: str) -> None:
        if voice not in VOICES:
            known = ", ".join(sorted(VOICES))
            raise EngineError(
                "unknown_voice",
                f"the engine has no voice named {voice}; it reads with {known}",
            )

    def speak(self, request_id: int, text: str, voice: str, pace: float) -> tuple:
        self.load(voice)
        if request_id in self.cancelled:
            self.cancelled.discard(request_id)
            raise EngineError("cancelled", "the request was cancelled")
        language, f0 = VOICES[voice]
        return render(text, language, f0, pace), RATE


def speak_job(engine: Engine, request_id: int, text: str, voice: str, pace: float,
              done: threading.Event) -> None:
    try:
        with engine.synthesize_lock:
            pcm16, rate = engine.speak(request_id, text, voice, pace)
        reply(
            {
                "op": "speak",
                "id": request_id,
                "voice": voice,
                "pcm16": base64.b64encode(pcm16).decode("ascii"),
                "sample_rate": rate,
            }
        )
    except EngineError as error:
        reply({"op": "error", "id": request_id, "code": error.code, "message": str(error)})
    except Exception as error:  # noqa: BLE001 - the engine never kills the process
        reply({"op": "error", "id": request_id, "code": "engine_error", "message": str(error)})
    finally:
        done.set()


def request_id(request: dict) -> int:
    value = request.get("id")
    if isinstance(value, bool) or not isinstance(value, int) or value < 1:
        raise EngineError("bad_request", "id must be a positive integer")
    return value


def main() -> int:
    sys.stdin.reconfigure(encoding="utf-8", errors="replace")
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    engine = Engine()
    reply(
        {
            "op": "hello",
            "protocol": PROTOCOL,
            "engine": "native",
            "voices": engine.listed(),
            "capabilities": ["speak", "cancel"],
            "detail": None,
        }
    )
    worker = None
    pending = None
    done = threading.Event()
    done.set()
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
                if worker is not None and worker.is_alive():
                    worker.join(timeout=30)
                reply({"op": "bye"})
                return 0
            if op == "cancel":
                request_id(request)
                with cancel_lock:
                    engine.cancelled.add(request["id"])
                reply({"op": "cancelled", "id": request["id"], "running": True})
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
            speed = request.get("speed")
            if speed is not None and (
                isinstance(speed, bool)
                or not isinstance(speed, (int, float))
                or not math.isfinite(speed)
                or not MIN_SPEED <= float(speed) <= MAX_SPEED
            ):
                raise EngineError("bad_speed", "speed must be a number between 0.5 and 2.0")
            pace = pace_of(request)
            if not done.is_set():
                done.wait(timeout=BUSY_WAIT)
            if not done.is_set():
                raise EngineError("busy", "the engine is still speaking the previous request")
            engine.load(voice)
            done = threading.Event()
            worker = threading.Thread(
                target=speak_job,
                args=(engine, request["id"], text, voice, pace, done),
                daemon=True,
            )
            worker.start()
            pending = request["id"]
            continue
        except EngineError as error:
            reply(
                {
                    "op": "error",
                    "id": request.get("id") if isinstance(request.get("id"), int) else None,
                    "code": error.code,
                    "message": str(error),
                }
            )
            continue
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
