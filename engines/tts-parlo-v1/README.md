# Parlo v1

Parlo v1 is a fine-tune of [OmniVoice](https://huggingface.co/k2-fsa/OmniVoice).
The weights are not published: they inherit CC-BY-NC-4.0 from the base model and
the recipe is in [`docs/FINETUNE.md`](../../docs/FINETUNE.md).

This folder holds no server yet, because there is no checkpoint to serve. The
engine row in `crates/parlo-cli/src/registry.rs` names this protocol so the
adapter has a home when a checkpoint exists:

- Protocol 1, JSON lines on stdin and stdout, as every other `engines/tts-*`
  sidecar.
- Model directory `voice-parlo-v1`, read from `PARLO_TTS_MODELS_DIR`.
- PCM signed 16-bit little endian, 24 kHz, mono, one JSON object per line.

Until then the engine stays behind `PARLO_TTS_PARLO_V1=1` and has no voice, so
nothing selects it by accident.
