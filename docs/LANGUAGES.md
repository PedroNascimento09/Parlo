# Languages

## Today

Portuguese to English and English to Portuguese run end to end through the cascade: Parakeet hears, an OPUS-MT package translates, and Piper reads the result. Every other pair is listed and blocked, as the table below says.

| Source | Target | State |
|---|---|---|
| Portuguese | English | Ships, measured |
| English | Portuguese | Ships, measured |
| Polish, Swedish, Czech, Danish, Finnish, Greek, Romanian, Hungarian, Turkish, Ukrainian, Catalan | English and back | Downloadable from the Argos index, experimental, quality not measured yet |
| Italian, Dutch, Russian | English | Downloadable from the Argos index, experimental, quality not measured yet |
| Portuguese | German | Measured directly, no published weights, cannot be installed |
| Portuguese | Spanish, French, Italian, Dutch, Russian | Registered, no download manifest, cannot be installed |
| English | Spanish, French, Italian | Registered, no download manifest, cannot be installed |
| German, French, Spanish | English | Registered, no download manifest, cannot be installed |

The app offers 40 translation pairs. Pairs that download from the Argos index are marked experimental until their quality is measured on this machine; they are never called supported before that.

## Why a cascade

The default engine is the universal cascade, not a single end-to-end model, so direction is a policy choice rather than a model limit. Cascades cost roughly one to two seconds of extra latency and use a voice that is close but not identical. They also run on any modern CPU, which is the point.

## Into English only, on a GPU

Hibiki-Zero translates **into English only**, needs an NVIDIA GPU with 8 to 12 GB of VRAM, and its weights are CC BY-NC-SA 4.0, which is non-commercial. It is never the default and never the only way to use Parlo.

## Working out the spoken language

Parakeet writes down every language it knows without saying which one it heard, so Parlo guesses from the first ten seconds of a recording: it transcribes them and scores the function words (`the`, `das`, `em`, `que`) and the letters that belong to one language (`ã`, `ñ`, `ß`) against the preferred list. The guess is made once per dictation, and the rest of the recording is read in it.

The preferred list is `languages` in the config, in priority order, and an empty list follows the pair in use. `auto_language` turns the guess on; both are saved from Settings, Languages, or with `parlo config --languages pt,en --auto-language on`. A request may override the saved choice with `x-parlo-language: auto` for one guess or `x-parlo-language: en` for a language. An explicit language always wins over the guess, and a dictation already in the language the user wants written is not translated.

The guess reads words, not audio: a very short sentence without a function word falls back to the configured language, and the languages it can tell apart are English, Portuguese, Spanish, French, German, Italian and Dutch. It only chooses from the preferred list, so listing `pt, en` never answers Spanish.

## Adding a language

1. Confirm the engine supports the direction, not just the language.
2. Add the pair to the engine and to the registry, with a download manifest.
3. Check the licence and record it in `catalog/models.json`.
4. Measure quality on a fixed sample set and publish it in [BENCHMARKS.md](BENCHMARKS.md).
5. Only then call the pair supported.

A language is supported when a test proves it, never because a model card mentions it.

## Interface languages

`crates/parlo-cli/web/locales/` carries the interface strings, one file per language plus `meta.json` and a test fails when a locale leaves a key out or empty. Interface language and audio language are independent.
