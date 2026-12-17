# TTS engine rollout

One model per round, wired across the same surfaces: engine sidecar with its
requirements, registry engine entry, voice row, catalogue row, manifest,
installer download unit, library row, docs and the guard lists.

## Rounds

| Round | Model | Engine | Voice | Licence | State |
|---|---|---|---|---|---|
| 1 | MOSS-TTS-Nano | `moss` | `voice-moss-nano` | Apache-2.0 | done |
| 2 | Supertonic-3 | `supertonic` | `voice-supertonic-3` | OpenRAIL-M weights, MIT runtime | done |
| 3 | KittenTTS 2 Mini | `kitten` | `voice-kitten-mini` | Apache-2.0 | done |
| 4 | GPT-SoVITS | `gpt-sovits` | `voice-gpt-sovits-clone` | MIT | done |
| 5 | dots.tts | `dots` | `voice-dots-clone` | Apache-2.0 | done |
| 6 | IndexTTS-2 | `indextts` | `voice-indextts-clone` | bilibili IndexTTS2 model licence | done |
| 7 | Ming-3.0-tts 0.5B | `ming` | `voice-ming-clone` | MIT | done |
| 8 | Confucius4-TTS | `confucius` | `voice-confucius-clone` | Apache-2.0 | done |
| 9 | MOSS-TTS-v1.5 | `moss-v15` | `voice-moss-v15` | Apache-2.0 | done |
| 10 | no new model | - | - | - | the TTS list I quoted was read as exhausted, wrongly, because `mlx-audio` was counted as a runtime only |
| 11 | Dia-1.6B | `dia` | `voice-dia-en` | Apache-2.0 | done |
| 12 | CSM-1B (Sesame) | `csm` | `voice-csm-1b` | Apache-2.0 | done |
| 13 | MeloTTS | `melotts` | `voice-melotts-multi` | MIT | done |
| 14 | OuteTTS 1.0 | `outetts` | `voice-outetts-clone` | CC-BY-NC-SA-4.0 | done |
| 15 | VoxCPM2 voice | `voxcpm` | `voice-voxcpm-clone` | Apache-2.0 | done |
| 16 | Phonon 31M English | `phonon` | `voice-phonon-en` | Apache-2.0 weights, MIT and Apache-2.0 runtime | done, measured in BENCHMARKS |

## Still to wire

None. The list from the VoiceStudio page is now the set the registry declares.

## Notes

- Dia-1.6B reads English only, at 44.1 kHz, with `[S1]` and `[S2]` speaker tags.
  Its upstream package is `dia` from github.com/nari-labs/dia. On Apple
  Silicon the same weights are served by `mlx-audio` as `mlx-community/Dia-1.6B`.
- CSM-1B reads English at 24 kHz through `transformers` 4.52.1 or newer, the
  build Sesame names on its own card. Its weights are gated: the installer
  downloads them only for a signed in account that accepted the card, and it
  skips the duplicate `ckpt.pt` because the transformer build reads the
  safetensors.
- MeloTTS reads English, Spanish, French, Chinese, Japanese and Korean at
  44.1 kHz on the processor. The installer fetches the six official checkpoints,
  not the Apple only `mlx-audio` conversion. Japanese needs
  `python -m unidic download`.
- OuteTTS 1.0 is the 1B Llama checkpoint at 24 kHz, under CC-BY-NC-SA-4.0, so
  the library marks it non commercial and the installer asks for the terms.
  A cloned profile needs a transcript, and the adapter lets the package's
  Whisper reader write it once per reference.
- VoxCPM2 already had a design engine. This round adds the voice it clones from
  a reference, `voice-voxcpm-clone`, so the engine no longer appears with zero
  voices. The design path is unchanged and still needs `PARLO_TTS_DESIGN=1`.
- No engine claims a sample rate or a language that its upstream card does not
  state. A model that needs a reference recording is listed as cloning; a model
  that reads text alone is not.
