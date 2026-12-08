# SPDX-License-Identifier: AGPL-3.0-only
import argparse
import contextlib
import json
import os
import sys
import time
import wave

LANGUAGES = {
    "en": "english",
    "pt": "portuguese",
    "fr": "french",
    "de": "german",
    "es": "spanish",
    "it": "italian",
    "nl": "dutch",
}

CATALOGUE = frozenset(
    {
        "alba",
        "anna",
        "azelma",
        "bill_boerst",
        "caro_davy",
        "charles",
        "cosette",
        "daan",
        "eponine",
        "estelle",
        "eve",
        "fantine",
        "george",
        "giovanni",
        "javert",
        "jean",
        "juergen",
        "lola",
        "marius",
        "mary",
        "michael",
        "paul",
        "peter_yearsley",
        "rafael",
        "stuart_bell",
        "vera",
    }
)

OUT = sys.stdout


def respond(payload: dict) -> None:
    OUT.write(json.dumps(payload) + "\n")
    OUT.flush()


def main() -> int:
    parser = argparse.ArgumentParser(add_help=False)
    parser.add_argument("--text-file", required=True)
    parser.add_argument("--language", required=True)
    parser.add_argument("--voice", default="")
    parser.add_argument("--out", required=True)
    parser.add_argument("--reference", default="")
    arguments = parser.parse_args()

    code = arguments.language.strip().lower().replace("_", "-").split("-")[0]
    if arguments.reference:
        respond(
            {
                "error": "cloning_gated",
                "message": "voice cloning needs weights behind an automatic gate on huggingface.co/kyutai/pocket-tts; one free account accepts it once with hf auth login, and Parlo itself holds no account and no token",
            }
        )
        return 1
    if code not in LANGUAGES:
        respond(
            {
                "error": "unknown_language",
                "message": f"Pocket TTS has no model for {arguments.language}; it reads {', '.join(sorted(LANGUAGES))}",
            }
        )
        return 1
    try:
        with open(arguments.text_file, encoding="utf-8") as handle:
            text = handle.read().strip()
    except OSError as error:
        respond({"error": "unreadable_text", "message": f"cannot read the text: {error}"})
        return 1
    if not text:
        respond({"error": "empty_text", "message": "there is no text to read"})
        return 1
    try:
        import numpy
        from pocket_tts import TTSModel
    except Exception as error:
        respond(
            {
                "error": "runtime_missing",
                "message": f"pocket-tts is not installed for this interpreter: {error}",
            }
        )
        return 1

    with contextlib.redirect_stdout(sys.stderr):
        begin = time.perf_counter()
        try:
            model = TTSModel.load_model(language=LANGUAGES[code])
        except Exception as error:
            respond(
                {
                    "error": "model_unavailable",
                    "message": f"cannot load the {LANGUAGES[code]} model, and its weights download on first use: {error}",
                }
            )
            return 1
        loaded = time.perf_counter()
        voice = arguments.voice or default_voice(code)
        if voice not in CATALOGUE:
            respond(
                {
                    "error": "unknown_voice",
                    "message": f"there is no catalogue voice called {voice}; this build offers {', '.join(sorted(CATALOGUE))}",
                }
            )
            return 1
        try:
            state = model.get_state_for_audio_prompt(voice)
        except Exception as error:
            respond({"error": "unknown_voice", "message": f"cannot use the voice {voice}: {error}"})
            return 1
        conditioned = time.perf_counter()
        audio = model.generate_audio(state, text)
        generated = time.perf_counter()
        samples = audio.detach().cpu().numpy().squeeze()
        rate = int(model.sample_rate)

    if samples.ndim != 1 or samples.size == 0:
        respond({"error": "empty_audio", "message": "the model returned no audio"})
        return 1
    pcm = (numpy.clip(samples, -1.0, 1.0) * 32767).astype("<i2").tobytes()
    with wave.open(arguments.out, "wb") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(rate)
        handle.writeframes(pcm)
    respond(
        {
            "load": round(loaded - begin, 3),
            "condition": round(conditioned - loaded, 3),
            "generate": round(generated - conditioned, 3),
            "seconds": round(samples.size / rate, 3),
            "rate": rate,
            "voice": voice,
        }
    )
    return 0


def default_voice(code: str) -> str:
    return {
        "it": "giovanni",
        "es": "lola",
        "de": "juergen",
        "pt": "rafael",
        "fr": "estelle",
        "nl": "daan",
    }.get(code, "alba")


if __name__ == "__main__":
    raise SystemExit(main())
