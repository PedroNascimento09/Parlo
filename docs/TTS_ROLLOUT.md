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

## Still to wire

| Model | Where it sits | Note |
|---|---|---|
| CSM-1B (Sesame) | `mlx-audio` key `csm`, weights `mlx-community/csm-1b-8bit` | English; voice cloning |
| MeloTTS | `mlx-audio` key `melotts`, weights `mlx-community/MeloTTS-English-v3-MLX` | English; lightweight VITS |
| OuteTTS | `mlx-audio` key `outetts`, weights `mlx-community/Llama-OuteTTS-1.0-1B-4bit` | cloning needs a Whisper reader |
| VoxCPM2 voice | engine `voxcpm` exists | the engine declares no voice row yet |

## Notes

- Dia-1.6B reads English only, at 44.1 kHz, with `[S1]` and `[S2]` speaker tags.
  Its upstream package is `dia` from github.com/nari-labs/dia. On Apple
  Silicon the same weights are served by `mlx-audio` as `mlx-community/Dia-1.6B`.
- No engine claims a sample rate or a language that its upstream card does not
  state. A model that needs a reference recording is listed as cloning; a model
  that reads text alone is not.
