# Inventory at the start

Counted in this repository on 3 December 2026, at `68e490b`, after the dubbing
and quality lanes merged: by counting files and rows, not by estimating.

## What exists

| Thing | Count |
|---|---|
| Product pipelines (`PIPELINES`) | 4: cascade, echo, hibiki, cloud |
| Synthesis engines (`SYNTHESIS`) | 4: piper, sherpa, kokoro, chatterbox |
| Voice models declared (`MODELS`) | 24 |
| Voice manifests installable (`catalog/manifests`) | 27 |
| Artefacts in the catalogue (`catalog/models.json`) | 98 |
| Translation pairs declared | 40 |
| Translation manifests | 2 |
| Recogniser manifests | 1 (Parakeet) |
| UI sections | 6: Home, Meetings, Library, Voice, Insights, Settings |
| Library tabs | 4: history, files, batch, stories |
| Voice tabs | 4: voices, compare, packs, pronounce |
| Settings tabs | 9 |
| Locales | 21 plus `meta.json` |
| Rust tests | 848 across 17 suites |
| Node test files | 14 |
| Python test functions | 393 |
| Docs pages | 32 |
| CI workflows | 4: ci, codeql, release, smoke |

## Licence map

| Component | Licence | Commercial |
|---|---|---|
| Parakeet TDT 0.6B v3 | CC-BY-4.0 | yes |
| Opus-MT packages | CC-BY-4.0, as the package declares | yes |
| Piper runtime | GPL-3.0-or-later | yes, copyleft |
| Piper voices | MIT per voice model | yes |
| sherpa-onnx runtime | Apache-2.0 | yes |
| sherpa-onnx voices | MIT, exported to int8 by `k2-fsa/sherpa-onnx` | yes |
| Kokoro 82M | Apache-2.0 weights, MIT runtime | yes |
| Chatterbox | MIT weights and runtime | yes, archived research |
| Whisper | MIT | yes |
| Hibiki-Zero | CC BY-NC-SA 4.0 | no, never the default |
| Demucs `htdemucs` | code MIT, weights non-commercial | no, not shipped |

The four engines and their voices are also in `docs/FEATURES.md`, which
`drift.rs` compares with the registry in both directions.

## Baseline on this machine

From `README.md`, conditions in `docs/BENCHMARKS.md`:

- Dictation, end of audio to text: 379 ms median on a 5 s clip.
- Live segment, recognition to voice: 420.7 ms mean, 485 ms p95, 30 minutes.
- Captions, speech to screen: about 1.6 s in a 1.2 s window.
- Recogniser real-time factor: 0.113.

Not measured: synthetic speech quality, speaker similarity, GPU throughput, a
long dub, and any engine other than the cascade.

## What each gap blocks

Blocked by the engine boundary, not by a missing idea:

- An engine that renders a design from words: the mapper writes down age, pace
  and timbre, but no engine here turns words into a timbre.
- A cloned voice, because the gated weights need an account the project does
  not hold.
- A GPU path in practice: this machine reports one card no runtime can use, so
  a fallback is decided but not exercised.
- Two engines resident on an 8 GB machine, and Piper with several voices in one
  process: both unmeasured.

Blocked by a missing feature, independent of engines:

- Retiming that slows the video, a second recognition pass with per-line drift,
  styled subtitles, takes, more translation channels and recovery (per-stage
  checkpoints, resume after a kill, a fork): only the stems are done.
- Insertion verified end to end on Windows from the suite.
- The stories timeline, the audiobook import, and the tool pages.
- Publishing, signing and install smokes against a real release.
- A route sweep with a browser: the repository has no driver and CI installs
  none.
- New interface strings in 21 languages: a person still has to write them.
- The gallery, presets and the app surface for a profile.

## What this changes in the order

P1 stays first because every surface that speaks needs a voice to name. P6 is
the only lane that can start before P2 lands.
