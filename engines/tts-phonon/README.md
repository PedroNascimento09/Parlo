# Phonon 31M engine

Reads English with the Apache-2.0 Phonon 31M model from Gradium, through the
`ptts` runtime on the processor. The q8 weights take 64 MB of memory and load
in under a second. Measured numbers are in `docs/BENCHMARKS.md`.

- Install the runtime: `pip install ptts`.
- Download the weights from Models in the app, or run
  `python engines/cascade/scripts/setup_models.py --only voice-phonon-en`.
- The catalog voices listed in `serve.py` are downloaded with the weights.
- This engine reads English only. Other languages use Supertonic-3, Kokoro,
  Zonos3-Mini or another installed engine.
