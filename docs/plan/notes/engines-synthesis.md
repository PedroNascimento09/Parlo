# Engine registry and synthesis adapters

Reference read: `backend/services/tts_backend.py`, `backend/engines/*`,
`docs/features.yaml`, `config/models.yaml`, `backend/services/model_catalogue.py`.

## What the reference does

- One ABC, `TTSBackend`, with a single generation method that returns mono audio
  plus its sample rate. Streaming is explicitly out of scope for v1.
- A dict of id to class, `_REGISTRY`, plus `_LAZY_REGISTRY` mapping an id to
  `(module, attribute)`. The lazy layer keeps import time and RAM low: only the
  selected engine is imported, and an id resolves on first access.
- Every adapter lives in the same module (5,000+ lines) as a class. Availability
  is a tuple `(bool, message)`; the message doubles as the install hint, and a
  separate list endpoint flattens registry, availability, reason and hint.
- Selection is one environment variable with a default, resolved through a
  `get_*_backend()` helper. Callers never import a concrete class.
- Secrets in failure messages are masked at the boundary before serialization.
- A known transient download failure is retried once with a fresh client.
- Unknown id raises an error that lists the known ids.
- `features.yaml` is the inventory; CI fails when registry, README and docs
  disagree.

## Numbers and limits that matter

- One model resident per process, chosen by env; a switch means a new process.
- The catalogue is separate from the adapters: artefacts, sizes and licences
  live in `config/models.yaml`, not in code.
- Engine availability is data, never an exception at import time.

## What we will do differently

- One small module per engine under `engines/tts-<name>/`, not one 5,000-line
  file. The adapter stays readable and a broken engine is one directory.
- The registry is `registry.rs`, not Python, so the app, the CLI, the pickers and
  the doctor read one source of truth without a round trip.
- The protocol is JSON Lines over stdio with `hello`/`speak`/`cancel`/`bye`, one
  process per engine and several voices loaded per process. Parlo today starts
  one Piper process per voice through `PARLO_PIPER_VOICE`; that restart is the
  thing this boundary removes.
- Voices are registry data `(engine, voice, language, bytes, licence)`, so the
  model cards, the language validation and the dub cast cannot drift.
- No torch, no global client, no lazy import trick: a missing model is a state,
  not an exception.

## Open questions

- How many voices a single Piper process can hold before memory is a problem on
  a 8 GB machine. Needs a measurement, not a guess.
- Whether sherpa-onnx TTS loads models per voice or per family, and the cost of
  switching. Measure before promising a number.
- The exact reply cap for one `speak`: a 30 s line at 22 kHz mono PCM16 is about
  1.3 MB, so the protocol needs a documented ceiling and a streaming variant
  before an audiobook chapter is synthesised in one call.

## Next code step

`SynthSpec` plus the protocol, the Piper adapter moved onto it, and one fake
engine in the test suite; all three exist since 3 December 2026. The manifests
that were missing for de/fr/es/it exist too, for seventeen voices, with the
upstream `sha256` and byte size, so the registry no longer declares a voice that
nothing can install. What is next is the Models page: one row per engine with
its state, size, licence, languages and voices, grouped by engine and filtered
by language.
