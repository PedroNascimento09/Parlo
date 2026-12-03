# Chatterbox, the expressive voice behind a switch

Chatterbox is a Resemble AI speech model with an emotion control: a single
number, from 0 to 1, that decides how far it leans into the delivery of the
sentence. It is MIT licensed, and Resemble archived it in August 2026 as retired
research, so the weights do not move any more.

It ships behind the `PARLO_TTS_EXPRESSIVE` switch because it costs 3.2 GB of
weights and needs torch, and because on a processor it is slow. With the switch
unset the engine never starts and none of its voices resolve.

```bash
python -m pip install -r engines/tts-chatterbox/requirements.txt
PARLO_TTS_EXPRESSIVE=1 parlo engines
```

## The voice

One voice, `voice-chatterbox-en`, English, the built in one that ships in
`conds.pt`. There is no cloning in this build: `serve.py` reads the folder named
by the registry and nothing else.

## Environment

| Name | What it does |
|---|---|
| `PARLO_TTS_MODELS_DIR` | the folder that holds `chatterbox/` |
| `PARLO_TTS_MODELS` | the voices this engine may offer, as JSON |
| `PARLO_TTS_EXAGGERATION` | the emotion number, 0 to 1, 0.5 by default |

`PARLO_TTS_EXAGGERATION=0` reads flat, `1` reads at full stretch of the model.

## Limits

- English only, one voice, no speed control: a request with a speed other than
  1.0 is refused instead of silently ignored.
- The model is autoregressive, so a sentence takes tens of seconds on a
  processor; the published number is in [BENCHMARKS.md](../../docs/BENCHMARKS.md).
- Every sample carries Resemble's Perth watermark, which the engine cannot turn
  off; the card says so.
- The licence is MIT for the weights and the code. The runtime pulls torch
  (BSD-3), torchaudio, librosa and their dependencies, where the other three
  engines need one small wheel each.
- `setuptools<81` is in `requirements.txt` because the perth watermarker still
  imports `pkg_resources`; without it the package imports and leaves its
  watermarker as `None`, which the model then calls.
