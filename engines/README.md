# Engines

Each folder is one speech engine adapter. It speaks the JSON line protocol in `docs/ENGINE_PROTOCOL.md`. A folder with only `serve.py` and no test and no README is wiring, not a measured engine. Numbers live in `docs/BENCHMARKS.md` with their conditions.

English is the primary language for measurement and for engine choice. Spanish, French, German and Italian come next. Other languages follow. Portuguese is supported but is not the focus of new measurement.

## Measured on the maintainer machine

| Engine | What it does | Measured |
|---|---|---|
| `tts-piper` | Fast neural reading, English and Welsh voices | Warm synthesis faster than real time |
| `tts-kokoro` | English, Spanish, French, Italian, Hindi, Japanese, Chinese | Warm synthesis faster than real time in English |
| `tts-phonon` | English, seven Gradium catalog voices, 64 MB q8 | **0.29 to 0.40 real time** on a processor for a full sentence |
| `tts-pocket` | Narration in seven languages, fixed pace | Warm real time factor 0.51 in Portuguese (secondary) |
| `tts-sherpa` | Piper voices through sherpa-onnx | Faster than real time in Portuguese (secondary) |
| `tts-zonos3` | Emotion, whisper, pace in one Apache-2.0 model | Real time factor about 0.86 on CPU |
| `tts-omnivoice` | Voice cloning and voice design | About 13 times real time at 16 steps on CPU |
| `tts-chatterbox` | English cloning, one emotion number | About 9.6 times real time on CPU |
| `tts-indextts` | Emotion through a second engine | About 30 times real time on CPU |
| `tts-xtts` | Cloning in 17 languages, non commercial | Not measured with real weights |
| `tts-cosyvoice` | Voice design from written direction | Not measured with real weights |
| `tts-voxcpm` | Voice design from written direction | Not measured with real weights |
| `tts-fish` | Emotion through a second engine | Not measured on this machine |

## Wiring only

These adapters exist and were not measured with real weights on this machine: `tts-command`, `tts-confucius`, `tts-csm`, `tts-dia`, `tts-dots`, `tts-gpt-sovits`, `tts-kitten`, `tts-melotts`, `tts-ming`, `tts-moss`, `tts-moss-v15`, `tts-outetts`, `tts-qwen`, `tts-supertonic`.

`tts-parlo-v1` and `tts-native` hold no adapter. They stay in the tree as placeholders and must not be counted as engines.

## Rule

A voice enters the catalogue only after it reads on this machine, with the languages and the result named in `docs/BENCHMARKS.md`.
