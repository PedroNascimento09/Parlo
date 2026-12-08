# Model licences

Weights, voices and translation packages carry their own licences. None of them follows the licence of the code that loads it, and none of them is shipped in a release archive: the user downloads them from the original source.

The single source of truth is [`catalog/models.json`](../catalog/models.json). This page explains it and records what is still unverified.

## What a catalogue entry says

| Field | Meaning |
|---|---|
| `id` | Stable name used by the code and the notices |
| `kind` | `asr`, `tts`, `mt` or `voice` |
| `version` | The artefact version, or `unversioned` |
| `license` | The licence of the artefact, or `unverified` |
| `status` | `verified` once the licence and the source were read, `unverified` until then |
| `source` | The official distribution URL, never a mirror |
| `attribution` | The sentence the licence requires, empty when none is required |

`python tools/licenses.py check` refuses an entry marked `verified` that lacks a licence or an attribution, and `--strict-models` fails while any entry remains `unverified`.

## The artefacts

| Artefact | Kind | Licence | State | Attribution |
|---|---|---|---|---|
| Parakeet TDT 0.6B v3 | asr | CC-BY-4.0 | Verified | Required: NVIDIA Parakeet TDT 0.6B v3, CC BY 4.0 |
| Whisper large-v3 | asr | MIT | Verified | Not required |
| Kokoro-82M | tts | Apache-2.0 | Verified | Notices only |
| Piper voices (`pt_PT-tugão`, `pt_BR-faber`, `en_US-lessac`) | voice | MIT, as declared by the `rhasspy/piper-voices` repository | Verified | Voice from `rhasspy/piper-voices`, repository declared MIT |
| sherpa voices (`pt`, `en`, int8) | voice | MIT, as declared by `k2-fsa/sherpa-onnx` | Documented | Piper voices exported to int8 by `k2-fsa/sherpa-onnx`, Apache-2.0 |
| `kokoro-voice-en` | voice | Apache-2.0 | Documented | Kokoro 82M weights exported to ONNX by `kokoro-onnx`, MIT |
| `chatterbox-voice-en` | voice | MIT | Documented | Chatterbox, MIT, by Resemble AI, archived as retired research; the Perth watermarker ships with it |
| `xtts-voice-multi` | voice | CPML (Coqui Public Model License) | Documented | Required: XTTS-v2 by Coqui, CPML, non commercial weights and output |
| OPUS-MT `translate-pt_en-1_9` and `translate-en_pt-1_9` | mt | CC-BY-4.0, as the package declares | Verified | Required: Jörg Tiedemann and Santhosh Thottingal, OPUS-MT, CC BY 4.0 |
| Qwen3-ASR 0.6B | asr | Apache-2.0 | Verified, experimental in Parlo | Notices only |
| Hibiki-Zero | tts | CC BY-NC-SA 4.0 | Verified, non commercial | Required, and never the default |

## Commercial, non-commercial and research-only

The catalogue records the licence of each artefact, and the registry goes further: it marks the engines that are non-commercial, because one of those is never a default and never installed without an acceptance.

Two narrow licences deserve separate words. CC-BY-NC-4.0 leaves any use open while it is not primarily intended for commercial advantage or monetary compensation. The Fish Audio Research License is narrower: a use acceptable under CC-BY-NC can still sit outside it. The gate text and the receipt keep the difference instead of folding both into "non commercial", so the OmniVoice and the Fish words are not interchangeable.

OmniVoice also carries a chain. Its tokenizer and a Meta Llama component arrive under their own terms, which makes the stack three licences deep, and the Llama licence adds its monthly active user threshold and attribution in derivatives on top of the non-commercial limit.

While any non-commercial or research-only engine is part of the build, the project stays non-commercial: no paid support, no sponsorship sold against it, no advertising, and no release offered for money. Monetising means removing those engines from the build first and stopping the download of their weights. A person who needs the generated audio for paid work needs a licence from the rights holder; accepting the gate moves the responsibility for the use to them and does not make the use allowed.

## Fine-tuning

A fine-tune follows the licence of the weights it was trained from. Apache-2.0, MIT and CC-BY weights keep their terms, with attribution added for CC-BY. A fine-tune of a non-commercial or research-only model inherits the narrower terms, and the Llama components inside OmniVoice keep their conditions on top of that.

The dataset decides more than the model does. Piper's voice cards name a dataset licence per voice, so a voice is only called commercial after that chain has been walked.

## The optional stem separator

| Artefact | Kind | Licence | State | Attribution |
|---|---|---|---|---|
| Demucs `htdemucs` | stems | Code MIT; weights not MIT, stated by the maintainer as provided for scientific purposes only | Verified, non commercial | Not redistributed: the user installs `demucs` and it downloads its own weights |

Parlo does not ship the separator, does not list it in [`catalog/models.json`](../catalog/models.json) and never fetches it. The user installs `demucs` in the cascade environment, and the 83.9 MB of weights arrive on the first `--keep-background` render into the Hugging Face cache. The separator is never a default: a machine without it dubs exactly as before, with the centre cut or with ducking.

## Rules the code follows

1. No weights, voices or language packages are inside a release archive.
2. Every download comes from the official source and is checked before it is used: against the digest the source publishes when there is one, and otherwise against a structure check plus a SHA-256 recorded beside the installed copy, with the index it came from written into `parlo.json`.
3. An artefact whose licence is not confirmed is not installed silently: the setup script needs an explicit opt in and prints what is unknown.
4. A model that forbids commercial use is never the default engine and is described as such wherever it is offered.

## What is still open

- Packages beyond the two this project installs. The index carries no licence field, so each package's own README is read before it is added to the catalogue; the two here declare CC BY 4.0 and are recorded with their authors.
- The per-voice cards of `rhasspy/piper-voices`. The repository declares MIT and the three voices used here are recorded against that declaration; if one of them ever becomes a shipped default, its own card is read first.
- The training data licences for Parakeet and Whisper are documented by their publishers, not audited here. Redistributing the weights is allowed by the weight licence; the data is a separate question only if the weights are retrained or redistributed as a dataset.

- The three voice rows added on 3 December 2026 (sherpa, Kokoro and
  Chatterbox) are `documented`, not `verified`: the catalogue says so, and
  each upstream card is read before one of them becomes a shipped default.

- CPML adds a notices duty to the non commercial limit: anyone who receives
  an output has to receive the terms or their address. A wave cloned with
  XTTS-v2 carries `CPML 1.0.0, non commercial, https://coqui.ai/cpml` in its
  `ICMT` comment and the `.json` beside it repeats it, so a clip that changes
  hands carries what the licence asks.
- The cloning engines follow the same rule. Chatterbox (MIT) is the
  commercial one and is offered for English; XTTS-v2 is CPML, so it is never
  a default, it stays off behind `PARLO_TTS_MULTILINGUAL=1`, its weights
  arrive only after `setup_models.py --only voice-xtts-multi
  --accept-non-commercial`, and the output of a clone carries the same non
  commercial limit as the weights.

This page is not legal advice.
