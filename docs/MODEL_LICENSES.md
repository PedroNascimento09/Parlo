# Model licences

Weights, voices and translation packages carry their own licences. None of them follows the licence of the code that loads it, and none of them is shipped in a release archive: the user downloads them from the original source.

The single source of truth is [`catalog/models.json`](../catalog/models.json). This page explains it and records what is still unverified. The app reads the same file for Settings, Credits, so every artefact shows the credit line the catalogue records for it.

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
| Parakeet TDT 0.6B v2 | asr | CC-BY-4.0 | Verified | Required: NVIDIA Parakeet TDT 0.6B v2, CC BY 4.0 |
| Moonshine base | asr | MIT | Verified | Required: Moonshine base, MIT |
| Moonshine tiny | asr | MIT | Verified | Required: Moonshine tiny, MIT |
| SenseVoice Small | asr | FunASR Model License 1.1 | Verified | Required: SenseVoice, FunASR Model License 1.1, attribution required |
| Whisper large-v3 Turbo (PyTorch) | asr | MIT | Verified | Required: Whisper large-v3 Turbo, MIT |
| Whisper large-v3 (PyTorch) | asr | MIT | Verified | Required: Whisper large-v3, MIT |
| WhisperX base | asr | MIT weights, Apache-2.0 alignment | Verified | Required: WhisperX, MIT code; Whisper base, MIT; wav2vec2 alignment, Apache-2.0 |
| whisper.cpp base | asr | MIT | Verified | Required: Whisper base, MIT; whisper.cpp, MIT runtime |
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
| Parlo v1 | voice | CC-BY-NC-4.0, inherited from `k2-fsa/OmniVoice` | Private checkpoint, not distributed | Required: fine-tune of k2-fsa/OmniVoice, CC-BY-NC-4.0, changes made by Parlo |
| OmniVoice | tts | Apache-2.0 code, CC-BY-NC weights | Documented, non commercial | Required: OmniVoice by k2-fsa; the audio tokenizer keeps its own licence |
| Qwen3-TTS 0.6B Base and the CustomVoice presets | voice | Apache-2.0 | Verified | Notices only |
| Fish S2-Pro | voice | Fish Audio Research and Non-Commercial License | Documented, research only | Required: Fish S2-Pro by Fish Audio, no commercial rights granted |
| VoxCPM2 and CosyVoice 2 Instruct | tts | Apache-2.0 | Documented | Notices only |

## Commercial, non-commercial and research-only

The catalogue records the licence of each artefact, and the registry goes further: it marks the engines that are non-commercial, because one of those is never a default and never installed without an acceptance.

Three tiers deserve separate words, because folding them into "non commercial" hides what each one allows.

- **Apache-2.0 and MIT** keep every use open, commercial included, and ask for the notices. Qwen3-TTS, VoxCPM2 and CosyVoice 2 are here: the audio they generate may be sold, and the voice inside it is still a separate question.
- **CC-BY-NC** leaves any use open while it is not primarily intended for commercial advantage or monetary compensation, and asks for attribution. OmniVoice is here.
- **The Fish Audio Research and Non-Commercial License** is narrower than CC-BY-NC. It is non-exclusive, non-transferable, non-sublicensable, revocable and royalty-free, it covers research and other non-commercial use, and any commercial use needs a separate written agreement with Fish Audio. A use a person reads as acceptable under CC-BY-NC can still sit outside it, so the OmniVoice and the Fish words are not interchangeable and the gate shows them as they are.

OmniVoice carries a chain behind its one weight file. The code is Apache-2.0, the pre-trained model is CC-BY-NC because of its training data, the base language model is Qwen3-0.6B under Apache-2.0, and the audio tokenizer ships its own `LICENSE` inside the repository, the Boson Higgs Audio 2 Community License, which carries Meta Llama 3 terms on top. The card states CC-BY-NC without a version; the catalogue records 4.0 because that is the version the licence field names, and a use that depends on the difference reads the pinned card first. The stack is therefore three licences deep, and the narrowest of them decides what the output may be used for.

While any non-commercial or research-only engine is part of the build, the project stays non-commercial: no paid support, no sponsorship sold against it, no advertising, and no release offered for money. Monetising means removing those engines from the build first and stopping the download of their weights. A person who needs the generated audio for paid work needs a licence from the rights holder; accepting the gate moves the responsibility for the use to them and does not make the use allowed.

## Fine-tuning

A fine-tune follows the licence of the weights it was trained from. Apache-2.0, MIT and CC-BY weights keep their terms, with attribution added for CC-BY. A fine-tune of a non-commercial or research-only model inherits the narrower terms, and the tokenizer licence inside OmniVoice keeps its conditions on top of that.

Parlo v1 is that case. It is a fine-tune of OmniVoice, so it inherits CC-BY-NC-4.0: the weights and the audio they generate stay non-commercial, and the attribution is "fine-tune of k2-fsa/OmniVoice, CC-BY-NC-4.0, changes made by Parlo". CC-BY-NC-4.0 has no share-alike clause, so publishing the weights is not required and Parlo keeps the checkpoint private while publishing the recipe in [`FINETUNE.md`](FINETUNE.md). Training clips must carry a compatible licence and a listed source; `engines/finetune/prepare.py` refuses a clip without both. The engine ships behind `PARLO_TTS_PARLO_V1=1` with no voice, so it is never selected by accident, and the project stays non-commercial while it is in the build.

The dataset decides more than the model does. Piper's voice cards name a dataset licence per voice, so a voice is only called commercial after that chain has been walked.

## The optional stem separator

| Artefact | Kind | Licence | State | Attribution |
|---|---|---|---|---|
| Demucs `htdemucs` | stems | Code MIT; weights not MIT, stated by the maintainer as provided for scientific purposes only | Verified, non commercial | Not redistributed: the user installs `demucs` and it downloads its own weights |

Parlo does not ship the separator, does not list it in [`catalog/models.json`](../catalog/models.json) and never fetches it. The user installs `demucs` in the cascade environment, and the 83.9 MB of weights arrive on the first `--keep-background` render into the Hugging Face cache. The separator is never a default: a machine without it dubs exactly as before, with the centre cut or with ducking.

## The optional voice cleaner

| Artefact | Kind | Licence | State | Attribution |
|---|---|---|---|---|
| DeepFilterNet3 | voice enhancement | Code and, as its README states, the model weights are MIT OR Apache-2.0; the `models/` folder carries no separate licence file | Verified, commercial use allowed by the stated terms | Not redistributed: the user installs `deepfilternet` and it fetches its own weights |

The cleaner is never a default. `parlo dub --clean-voice` and the app switch it on for one render, the clean copy is used to read the voice, and the written stems keep the audio as recorded. Measured on one mixed file against Demucs: [eval/runs/2026-12-08-deepfilter.json](eval/runs/2026-12-08-deepfilter.json).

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
- OmniVoice is `documented`: the code, the weights and the tokenizer are three
  different terms, and the weight card states CC-BY-NC without a version. The
  catalogue records 4.0; a redistribution of a derived checkpoint reads the
  pinned card and `audio_tokenizer/LICENSE` first.
- Fish S2-Pro is `documented`: the research licence is pinned by URL and can be
  revised upstream, so it is read again before each release that offers the
  engine.
- Qwen3-TTS and the CustomVoice presets are `verified` as Apache-2.0 weights.
  VoxCPM2 and CosyVoice 2 are `documented` until their cards are read against
  the catalogue; both are Apache-2.0 on weights and runtime according to the
  publishers.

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
