# Inventory at the start

Measured on commit `8e753d2`, by counting files and rows in this repository,
not by estimating. The manifest count was taken again on 3 December 2026.

## What exists

| Thing | Count |
|---|---|
| Product pipelines (`PIPELINES`) | 4: cascade, echo, hibiki, cloud |
| Synthesis engines (`SYNTHESIS`) | 1: piper |
| Voice models declared (`MODELS`) | 19 |
| Voice manifests installable (`catalog/manifests`) | 20 |
| Translation pairs declared | 40 |
| Translation manifests | 2 |
| Recogniser manifests | 1 (Parakeet) |
| UI sections | 6: Home, Meetings, Library, Voice, Insights, Settings |
| Library tabs | 4: history, files, batch, stories |
| Voice tabs | 4: voices, compare, packs, pronounce |
| Settings tabs | 9 |
| Locales | 21 plus `meta.json` |
| Rust tests | 719 |
| Node test files | 13 |
| Python test functions | 413 |
| Docs pages | 32 |
| CI workflows | 3: ci, codeql, release |

## Licence map

| Component | Licence | Commercial |
|---|---|---|
| Parakeet TDT 0.6B v3 | CC-BY-4.0 | yes |
| Opus-MT packages | Apache-2.0 | yes |
| Argos Translate runtime | MIT | yes |
| Piper runtime | GPL-3.0-or-later | yes, copyleft |
| Piper voices | MIT per voice model | yes |
| Whisper | MIT | yes |
| Hibiki-Zero | CC BY-NC-SA 4.0 | no, never the default |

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

- Choosing a voice per language beyond the 19 declared Piper rows, of which 3
  can be installed today.
- A dub cast that can use a voice other than Piper.
- Stories and audiobook voices outside the three Portuguese Piper voices.
- Any expressive or cloned voice, because there is no engine to host it.

Blocked by a missing feature, independent of engines:

- Voice cloning, voice design, presets, a local gallery.
- Stems, video retiming, second-pass timing, styled subtitles, takes.
- A validated provider call for cleanup, echo cancellation, iterable captures.
- Web surface, LAN share, phone companion, remote backend.
- Signing, stores, update channels, install smokes.
- Evaluation harness, diagnostic bundle, logs page, route sweeps, docs drift.

## What this changes in the order

P1 stays first because every surface that speaks needs a voice to name. P6 is
the only lane that can start before P2 lands.
