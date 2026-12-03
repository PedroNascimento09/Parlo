# parlo-tts-sherpa

The third speech synthesis adapter. It runs the sherpa-onnx runtime in its own
process and answers the same JSON Lines contract as the other engines, described
in [`docs/ENGINE_PROTOCOL.md`](../../docs/ENGINE_PROTOCOL.md).

## Licence

The runtime is **Apache-2.0**; the voices it loads here are Piper VITS models
under **MIT**. The phonemes come from the espeak-ng data the model folder
carries, which is **GPL-3.0**. Nothing here is legal advice.

## Install

```bash
python -m venv .venv-sherpa
.venv-sherpa/bin/python -m pip install -r engines/tts-sherpa/requirements.txt
python engines/cascade/scripts/setup_models.py --only voice-sherpa-pt voice-sherpa-en
```

On Windows use `.venv-sherpa/Scripts/python`.

The runtime is pinned below version 2: from 2.0 sherpa-onnx dropped the built-in
espeak frontend (`vits-data-dir`) and expects phoneme ids from an external
phonemiser, so the versions of this engine that read these model folders are
1.x.

## Models

Each voice is a folder under `sherpa/` in the model directory, holding the ONNX
model, its `tokens.txt` and the espeak-ng data. Two are declared: European
Portuguese (`pt_PT-tugao-medium`, int8) and English (`en_US-amy-low`, int8).

## Limits

A request cannot be cancelled once the model starts, so this adapter advertises
`speak` and not `cancel`. Quality is not measured by this project.
