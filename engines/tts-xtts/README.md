# XTTS-v2, seventeen languages behind a licence gate

XTTS-v2 is a Coqui voice model that clones a person from a short reference and
speaks it in seventeen languages. Its weights are **CPML**, the Coqui Public
Model License: non commercial use only, and the output carries the same limit.

It is therefore never a default and never starts until the switch is set:

```bash
python -m pip install -r engines/tts-xtts/requirements.txt
python engines/cascade/scripts/setup_models.py --only voice-xtts-multi --accept-non-commercial
PARLO_TTS_MULTILINGUAL=1 parlo engines
```

Parlo ships neither the code nor the weights: the package comes from PyPI and the
2.1 GB of weights come from `coqui/XTTS-v2` on huggingface.co, after their
published digests are checked.

From the app or the models page, the same download needs
`PARLO_ACCEPT_NONCOMMERCIAL=1` in the environment; without it the installer
answers with the licence and downloads nothing. This engine is never part of
`download remaining`, because no one should pull 2.1 GB of non commercial
weights by accident.

## The voices

This engine only clones. A profile recorded on this computer becomes one voice,
`clone-<profile>`, whose `reference` is the profile's wave; without a reference
there is nothing to offer. The built-in voice is none.

## Environment

| Name | What it does |
|---|---|
| `PARLO_TTS_MODELS_DIR` | the folder that holds `xtts/` |
| `PARLO_TTS_MODELS` | the cloned voices this engine may offer, as JSON |

## Limits

- **Non commercial.** The weights and every output are CPML. A Parlo export made
  through this engine carries the licence line in its wave and in its `.json`.
- No watermark, so the synthetic marker is the only mark Parlo can add.
- No speed control until one is measured: a request with a speed other than 1.0 is
  refused.
- The quality and the speed of this engine are `not measured` on this machine,
  because the package and the weights are not installed here. The adapter answers
  `coqui-tts is not installed` or `no cloned voice is declared` instead of
  failing blind.
- This adapter is written against the documented `TTS.api.TTS` calls for a local
  checkpoint; the first run on a machine that installs it is the measurement, and
  until then `docs/BENCHMARKS.md` says `not measured`.
