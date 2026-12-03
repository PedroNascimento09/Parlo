# parlo-tts-kokoro

The second speech synthesis adapter. Like the Piper one it is a separate
program: the engine never imports `kokoro`, it starts this process and
exchanges one JSON object per line with it, as
[`docs/ENGINE_PROTOCOL.md`](../../docs/ENGINE_PROTOCOL.md) describes.

## Licence

The Kokoro 82M weights are **Apache-2.0** and `kokoro-onnx` is **MIT**. English
uses the `misaki` phonemiser. Nothing here is legal advice.

## Install

```bash
python -m venv .venv-kokoro
.venv-kokoro/bin/python -m pip install -r engines/tts-kokoro/requirements.txt
python engines/cascade/scripts/setup_models.py --only voice-kokoro-en
```

On Windows use `.venv-kokoro/Scripts/python`. `PARLO_PYTHON` names the
interpreter the engine starts.

## Voices

One English model, `kokoro-v1.0.onnx`, with its speaker pack `voices-v1.0.bin`
beside it in the model folder. This build reads English with the `af_heart`
speaker. The speaker list comes with the voice profiles work, not before.

## Limits

A request cannot be cancelled once the model starts, so the adapter advertises
`speak` and not `cancel`. Quality is not measured by this project.
