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

## The voices

One built in voice, `voice-chatterbox-en`, English, the one that ships in
`conds.pt`, and one voice for every saved profile. A profile entry carries its
`reference` wave, and `serve.py` hands it to the model as `audio_prompt_path`,
so the sentence is read with the voice of the person who recorded it. Without a
reference the engine speaks its built in voice exactly as before.

```bash
parlo voice say "Hello." --profile "Ana"
```

The `hello` reply adds the `clone` capability when a reference is declared, and
every cloned voice says `cloned: true`. The reference never leaves this
computer: the adapter reads the file, the model conditions on it, and nothing is
uploaded.

## Environment

| Name | What it does |
|---|---|
| `PARLO_TTS_MODELS_DIR` | the folder that holds `chatterbox/` |
| `PARLO_TTS_MODELS` | the voices this engine may offer, as JSON |
| `PARLO_TTS_EXAGGERATION` | the emotion number, 0 to 1, 0.5 by default |

`PARLO_TTS_EXAGGERATION=0` reads flat, `1` reads at full stretch of the model.

## Limits

- English only, no speed control: a request with a speed other than 1.0 is
  refused instead of silently ignored.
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
