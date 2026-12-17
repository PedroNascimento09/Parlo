# SPDX-License-Identifier: AGPL-3.0-only
import base64
import binascii
import json

from .engine import EngineUnavailable


def hello(engine) -> dict:
    return {
        "op": "hello",
        "engine": engine.id,
        "available": engine.available,
        "sample_rate": engine.sample_rate,
        "target_languages": list(engine.target_languages),
    }


def loaded(engine) -> dict:
    units = getattr(engine, "loaded_units", None)
    return {"op": "loaded", "units": list(units()) if callable(units) else []}


def lifecycle(engine) -> dict:
    report = getattr(engine, "lifecycle", None)
    if not callable(report):
        return {"op": "lifecycle", "manage": True, "units": []}
    state = report()
    return {"op": "lifecycle", "manage": state["manage"], "units": state["units"]}


def switch_unit(request: dict, engine) -> dict:
    unit = request.get("unit")
    if not isinstance(unit, str) or not unit:
        return {"op": "error", "error": "unit must be text"}
    loading = request.get("op") == "load"
    method = getattr(engine, "load_unit" if loading else "unload_unit", None)
    if not callable(method):
        return {"op": "error", "error": "this engine cannot change what it holds"}
    try:
        method(unit)
    except (EngineUnavailable, ValueError) as failure:
        return {"op": "error", "error": str(failure)}
    units = getattr(engine, "loaded_units", None)
    held = callable(units) and unit in units()
    return {"op": "model", "unit": unit, "state": "loaded" if held else "unloaded"}


def switch_pair(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    method = getattr(engine, "set_pair", None)
    if not callable(method):
        return {
            "op": "error",
            "seq": seq,
            "error": "this engine holds one language pair at a time",
        }
    source = request.get("from")
    target = request.get("to")
    if not isinstance(source, str) or not isinstance(target, str):
        return {"op": "error", "seq": seq, "error": "from and to must be text"}
    try:
        method(source, target)
    except (EngineUnavailable, ValueError) as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return {
        "op": "switched",
        "seq": seq,
        "target_languages": list(engine.target_languages),
    }


def handle_line(line: str, engine) -> dict:
    try:
        request = json.loads(line)
    except json.JSONDecodeError:
        return {"op": "error", "error": "invalid json"}

    if not isinstance(request, dict):
        return {"op": "error", "error": "request must be an object"}

    op = request.get("op")
    if op == "hello":
        return hello(engine)
    if op == "loaded":
        return loaded(engine)
    if op == "lifecycle":
        return lifecycle(engine)
    if op == "translate_text":
        return translate_text(request, engine)
    if op in ("load", "unload"):
        return switch_unit(request, engine)
    if op == "remote_config":
        return remote_config(request, engine)
    if op == "pair":
        return switch_pair(request, engine)
    if op == "translate":
        return translate(request, engine)
    if op == "flush":
        return flush(request, engine)
    if op == "translate_file":
        return translate_file(request, engine)
    if op == "dictate":
        return dictate(request, engine)
    if op == "write":
        return write(request, engine)
    if op == "clean":
        return clean_text(request, engine)
    if op == "speak":
        return speak(request, engine)
    if op == "embed":
        return embed(request, engine)
    if op == "diarize":
        return diarize(request, engine)
    if op == "stream":
        return stream(request, engine)
    if op == "stream_close":
        return close_stream(request, engine)
    return {"op": "error", "error": f"unknown op: {op}"}


def remote_config(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    method = getattr(engine, "set_remote_config", None)
    if not callable(method):
        return {"op": "error", "seq": seq, "error": "engine cannot use a remote server"}
    try:
        method(str(request.get("url") or ""), str(request.get("model") or ""), str(request.get("key") or ""))
    except ValueError as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return {"op": "remote_configured", "seq": seq}


def decode_audio(request: dict):
    seq = request.get("seq", 0)
    payload = request.get("pcm16")
    if not isinstance(payload, str):
        return None, {"op": "error", "seq": seq, "error": "pcm16 must be base64 text"}

    try:
        pcm16 = base64.b64decode(payload, validate=True)
    except (binascii.Error, ValueError):
        return None, {"op": "error", "seq": seq, "error": "pcm16 is not valid base64"}

    if len(pcm16) % 2 != 0:
        return None, {"op": "error", "seq": seq, "error": "pcm16 must hold 16 bit samples"}
    return pcm16, None


def translate_text(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    handler = getattr(engine, "translate_text", None)
    if handler is None:
        return {"op": "unsupported", "seq": seq, "error": "engine cannot translate text"}
    try:
        text = handler(
            str(request.get("provider") or ""),
            str(request.get("source") or getattr(engine, "source", "pt")),
            str(request.get("target") or getattr(engine, "target", "en")),
            str(request.get("text") or ""),
            str(request.get("key") or ""),
            str(request.get("url") or ""),
            str(request.get("model") or ""),
        )
    except Exception as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return {"op": "translated_text", "seq": seq, "text": text}


def translate(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    pcm16, error = decode_audio(request)
    if error is not None:
        return error

    try:
        result = engine.translate(pcm16)
    except EngineUnavailable as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}

    return {
        "op": "translated",
        "seq": seq,
        "pcm16": base64.b64encode(result.pcm16).decode("ascii"),
        "text": result.text,
        "latency_ms": result.latency_ms,
    }


def translate_file(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    handler = getattr(engine, "translate_file", None)
    if handler is None:
        return {
            "op": "unsupported",
            "seq": seq,
            "error": "engine cannot translate a whole file",
        }

    pcm16, error = decode_audio(request)
    if error is not None:
        return error

    try:
        result = handler(pcm16)
    except EngineUnavailable as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}

    return {
        "op": "translated",
        "seq": seq,
        "pcm16": base64.b64encode(result.pcm16).decode("ascii"),
        "text": result.text,
        "latency_ms": result.latency_ms,
    }


def flush(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    drain = getattr(engine, "flush", None)
    if drain is None:
        return {"op": "flushed", "seq": seq, "pcm16": "", "text": None, "latency_ms": 0}

    try:
        result = drain()
    except EngineUnavailable as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}

    return {
        "op": "flushed",
        "seq": seq,
        "pcm16": base64.b64encode(result.pcm16).decode("ascii"),
        "text": result.text,
        "latency_ms": result.latency_ms,
    }


def dictate(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    if not hasattr(engine, "transcribe"):
        return {"op": "error", "seq": seq, "error": "engine cannot transcribe on its own"}
    pcm16, error = decode_audio(request)
    if error is not None:
        return error
    try:
        timed = getattr(engine, "transcribe_timed", None)
        if callable(timed):
            text, words = timed(pcm16)
        else:
            text, words = engine.transcribe(pcm16), []
    except EngineUnavailable as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return {"op": "dictated", "seq": seq, "text": text, "words": words}


def write(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    if not hasattr(engine, "write"):
        return {
            "op": "error",
            "seq": seq,
            "error": "engine cannot write in another language",
        }
    pcm16, error = decode_audio(request)
    if error is not None:
        return error
    target = request.get("target")
    clean = request.get("clean")
    try:
        text, translation = engine.write(
            pcm16,
            target if isinstance(target, str) else None,
            clean if isinstance(clean, str) else None,
        )
    except EngineUnavailable as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return {
        "op": "written",
        "seq": seq,
        "text": text,
        "translation": translation,
    }


def clean_text(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    text = request.get("text")
    if not isinstance(text, str) or not text.strip():
        return {"op": "error", "seq": seq, "error": "text must not be empty"}
    method = getattr(engine, "clean_text", None)
    if not callable(method):
        return {"op": "error", "seq": seq, "error": "engine cannot clean text"}
    mode = request.get("clean")
    try:
        edited = method(text, mode if isinstance(mode, str) else None)
    except (EngineUnavailable, ValueError) as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    if not edited.strip():
        return {"op": "error", "seq": seq, "error": "the engine returned no text"}
    return {"op": "cleaned", "seq": seq, "text": edited}


def speak(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    text = request.get("text")
    if not isinstance(text, str) or not text.strip():
        return {"op": "error", "seq": seq, "error": "text must not be empty"}
    method = getattr(engine, "speak", None)
    if not callable(method):
        return {"op": "error", "seq": seq, "error": "engine cannot speak"}
    try:
        audio = method(text.strip())
    except (EngineUnavailable, ValueError) as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return {
        "op": "spoken",
        "seq": seq,
        "pcm16": base64.b64encode(audio).decode("ascii"),
        "sample_rate": getattr(engine, "sample_rate", 16_000),
    }


def embed(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    if not hasattr(engine, "embed"):
        return {"op": "error", "seq": seq, "error": "engine cannot tell voices apart"}
    pcm16, error = decode_audio(request)
    if error is not None:
        return error
    try:
        vector = engine.embed(pcm16)
    except (EngineUnavailable, ValueError) as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return {
        "op": "embedded",
        "seq": seq,
        "embedding": [float(value) for value in vector],
    }


def diarize(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    if not hasattr(engine, "diarize"):
        return {"op": "error", "seq": seq, "error": "engine cannot tell speaker turns"}
    pcm16, error = decode_audio(request)
    if error is not None:
        return error
    speakers = request.get("speakers")
    if speakers is not None and (
        isinstance(speakers, bool) or not isinstance(speakers, int) or not 1 <= speakers <= 20
    ):
        return {"op": "error", "seq": seq, "error": "speakers must be between 1 and 20"}
    try:
        turns = engine.diarize(pcm16, speakers)
    except (RuntimeError, ValueError) as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return {
        "op": "diarised",
        "seq": seq,
        "turns": [
            {
                "start": int(turn.get("start", 0)),
                "end": int(turn.get("end", 0)),
                "speaker": int(turn.get("speaker", 1)),
            }
            for turn in turns
        ],
    }


def stream(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    if not hasattr(engine, "stream"):
        return {"op": "error", "seq": seq, "error": "engine does not stream"}
    pcm16, error = decode_audio(request)
    if error is not None:
        return error
    segment = request.get("segment")
    window = getattr(engine, "stream_window", None)
    try:
        if isinstance(segment, (int, float)) and segment > 0 and callable(window):
            events = window(pcm16, float(segment))
        else:
            events = engine.stream(pcm16)
    except EngineUnavailable as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return stream_response(engine, seq, events)


def close_stream(request: dict, engine) -> dict:
    seq = request.get("seq", 0)
    if not hasattr(engine, "close_stream"):
        return {"op": "error", "seq": seq, "error": "engine does not stream"}
    try:
        events = engine.close_stream()
    except EngineUnavailable as failure:
        return {"op": "error", "seq": seq, "error": str(failure)}
    return stream_response(engine, seq, events)


def stream_response(engine, seq, events) -> dict:
    return {
        "op": "stream",
        "seq": seq,
        "mode": getattr(engine, "stream_mode", "reprocess"),
        "events": [event.as_dict() for event in events],
    }
