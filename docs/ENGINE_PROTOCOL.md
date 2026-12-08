# The speech engine protocol

Synthesis engines speak JSON Lines over stdin and stdout: one object per line,
one request id per reply. The client is `crates/parlo-cli/src/synth.rs`; the
Piper adapter is `engines/tts-piper/serve.py`; the tests drive a fake engine
that implements the same contract.

The protocol version is `1`. A client refuses an engine that answers with a
different version, so an adapter and the app cannot drift apart silently.

## Lifecycle

One process serves one engine, not one voice. The voice travels in every
`speak` request, so switching voice reuses the process and the models already
loaded in it. The client keeps one process per engine — piper, kokoro and the
rest can run side by side — and closes each one with `bye`.

## How an engine finds its voices

The client starts the engine with two variables, and the registry stays the
single source of truth:

- `PARLO_TTS_MODELS_DIR` is the model folder.
- `PARLO_TTS_MODELS` is a JSON array of the voices that engine declares, each
  one `{"id": "voice-pt", "file": "pt_PT-tugão-medium.onnx", "languages":
  ["pt"]}`. A `file` is relative to the model folder and may point inside a
  subfolder for an engine whose model is a directory.

An engine lists only the declared voices whose file is present, so `hello`
reports what can speak now and `detail` explains what is missing in one
sentence. A voice the client sends that is not in that list is refused with
`unknown_voice` and the installed ids.

## `hello`

The engine sends it before reading any request.

```json
{"op": "hello", "protocol": 1, "engine": "piper",
 "voices": [{"id": "voice-br", "language": "pt", "installed": true}],
 "capabilities": ["speak", "cancel"],
 "detail": null}
```

A voice id is the one the registry uses (`voice-pt`, `voice-kokoro-en`), never
a file name, so the engine, the picker and the model card speak about the same
thing. The language is the ISO code the registry declares.

`voices` is what the engine can serve now, read from the voice models that are
installed, not from a catalogue. `detail` explains an empty or partial list in
one sentence, and the client shows it instead of a generic failure. `capabilities`
says which operations are meaningful; a client that needs `speak` refuses an
engine that does not advertise it.

## `speak`

```json
{"op": "speak", "id": 7, "text": "Ola.", "voice": "voice-pt", "speed": 1.0}
```

`text` is non empty and at most 4000 characters. `speed` is the pace, a number
between 0.5 and 2.0 sent to two decimals. Whether an engine reads at another
pace itself is a declared capability, not a guess: the registry marks every
engine `Speed::Native` when its model takes the factor, `Speed::Stretched` when
it does not and the client changes the rate instead, and `Speed::Unsupported`
when neither is possible. A capability the engine does not have is refused by
name before any process starts, and an engine is never handed a factor it
cannot read.

`speed` is optional, and leaving it out means something: the client then sends
no `speed` field, and the adapter reads at the base pace it was set to in
`PARLO_TTS_SPEED` (0.5 to 2.0, default 1.0, reported on stderr and replaced by
1.0 when the value is not a pace). A request that carries a factor multiplies
that base, and the product is clamped to 0.5–2.0: a base of 1.2 read at 1.5 is
1.8, and 1.5 read at 2.0 is 2.0. The base belongs to the adapter and only to an
engine with a native pace; an engine the client stretches does not read
`PARLO_TTS_SPEED`, because its model would ignore it. When the client stretches, it resamples the audio to
`sample_rate * factor` and returns that larger rate, so the short audio really
is at that rate and a WAV written from it carries the truth; the pause between
the parts of a long text stays 180 ms whatever the pace, and every part carries
the same factor. An engine that is sent a factor it cannot read answers
`bad_speed` on that request and keeps serving. `emotion` is optional: a number from 0.0 to 2.0, two decimals, sent only to
the engines whose `hello` advertises `emotion`; the client shapes the level of
the reading by itself for every other engine, so nothing is sent to them. The engine answers on
the same id with base64 PCM:

```json
{"op": "speak", "id": 7, "voice": "voice-pt",
 "pcm16": "AAAA...", "sample_rate": 22050}
```

The engine may work on the request while it keeps reading stdin, which is what
makes `cancel` reachable during synthesis. It serves one `speak` at a time; a
second request while the first runs is answered with `busy` rather than queued
silently.

A text longer than the bound is the client's problem, not the engine's: the
client cuts it after the last sentence that fits (a sentence end is `.`, `!`,
`?`, `;` or the CJK and ellipsis forms, followed by a space or the end), falls
back to the last space when a run carries no sentence end, and never cuts a
letter in half. It sends one `speak` per part, in order, on the same voice, and
joins the audio with 180 ms of silence between parts, so a chapter, a page or a
subtitle track is read instead of refused. A part that comes back at a
different sample rate from the ones before it is an error naming both rates,
because silence of the wrong length would be spliced in; the reply of each part
is bounded as usual and `cancel` still reaches the part that is running.

## `cancel`

```json
{"op": "cancel", "id": 7}
```

The engine records the id, the running job stops at its next chunk boundary,
and the request ends with `cancelled` on that id. Cancelling an id that is not
running is not an error. The process stays alive and the next `speak` works.

## `bye`

```json
{"op": "bye"}
```

The engine finishes an in-flight job up to a bounded wait, cancels it if it is
still running, answers `{"op": "bye"}`, and exits with status 0. The client reads
that answer, waits two seconds for the process to end, and kills it only if it
does not. Dropping the client also closes the engine, so no orphan process
survives a page reload.

## Errors

An error is a reply with the request id, a stable code and a readable sentence:

```json
{"op": "error", "id": 7, "code": "unknown_voice",
 "message": "the engine has no voice named x; installed voices: voice-pt"}
```

Codes: `bad_json`, `bad_request`, `bad_text`, `text_too_long`, `bad_voice`,
`bad_speed`, `unknown_op`, `unknown_voice`, `voice_unreadable`, `piper_missing`,
`busy`, `cancelled`, `engine_error`. The client turns them into the same
sentence it would show for a local failure, and a malformed line or a closed
pipe is reported as an engine error, never as a panic or an endless wait.
