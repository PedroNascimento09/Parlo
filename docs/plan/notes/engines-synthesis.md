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

## Restart and licence, decided 3 December 2026

- A stopped engine restarts after a growing wait: 0, 250 ms, 500 ms, 1 s and
  2 s over five attempts, capped at 8 s, then a failure that says how many
  times it stopped. A sentence that comes back clears the ladder. The
  reference waits 2 s over three attempts because it reloads multi-GB weights;
  a fresh Piper process is cheap, so Parlo can afford one wait per attempt.
- The licence gate lives in `parlo doctor` and reads `SynthSpec.licence`,
  `SynthSpec.commercial` and the `ModelSpec.licence` of every voice the
  engine declares. An engine or voice with no licence fails the gate, so does
  an engine whose licence forbids commercial use while it is the default.

## What the first three engines proved, 3 December 2026

- One process per engine is enough: the Piper process held two voices and
  switched between them at 0.073 real time, and the first call of a process pays
  the model load once (4.63 s for a 63 MB Piper voice, 1.67 s for Kokoro's
  354 MB model, half a second for a 37 MB sherpa-onnx folder).
- A voice id has to be the registry id, not a file stem. sherpa-onnx models are
  folders, and a stem is ambiguous the moment two engines ship a model with the
  same name, which already happens here: Piper and sherpa-onnx both carry a
  Portuguese tugão voice.
- Lazy loading belongs on the reader thread, not the worker. Both `piper` and
  `kokoro-onnx` hang when the import and the model load happen inside the thread
  that then synthesises; loading where the request is read, and synthesising in
  the worker, works for all three.
- sherpa-onnx 2.0 dropped the built-in espeak frontend (`vits-data-dir` is
  deprecated and ignored) and now expects phoneme ids from an external
  phonemiser, so the adapter pins 1.x. A future upgrade is a phonemiser
  dependency, not a version bump.
- The reference's lazy registry exists for a reason we can now measure: import
  and model load are the second and third largest costs after synthesis itself,
  so a client must not start an engine it will not use. Parlo starts the engine
  a voice belongs to and no other.

## Next code step

P1 is closed: `SynthSpec` plus the protocol, the Piper adapter on it, one fake
engine, the seventeen missing manifests, the Models page and the voice
resolution in the four surfaces that cast one all exist since 3 December 2026.
P2 adds the engines, so the next step here is the first of them, sherpa-onnx
TTS, as an adapter directory plus a manifest and a licence row.
