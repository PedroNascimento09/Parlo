# Features, voices and licences

The checked inventory. `crates/parlo-cli/src/drift.rs` fails the build when a row here
and the code disagree, in either direction, and when `README.md`, `docs/ENGINES.md` or
`docs/LICENSES.md` attach a licence the code does not give an engine or a pipeline.
The root `LICENSES.md` is not read here: `tools/licenses.py index` writes it and CI fails
a hand edit, so the generator is its own check.

## Features

| Feature | Models |
|---|---|
| Dictation | parakeet, whisper |
| Expressive read aloud | voice-chatterbox-en |
| Meetings | speakers |
| Read aloud | voice-br, voice-ca, voice-cs, voice-da, voice-de, voice-el, voice-en, voice-es, voice-fi, voice-fr, voice-hu, voice-it, voice-kokoro-en, voice-nl, voice-pl, voice-pt, voice-ro, voice-ru, voice-sherpa-en, voice-sherpa-pt, voice-sv, voice-tr, voice-uk, voice-xtts-multi |
| Translation | mt-ca-en, mt-cs-en, mt-da-en, mt-de-en, mt-el-en, mt-en-ca, mt-en-cs, mt-en-da, mt-en-el, mt-en-es, mt-en-fi, mt-en-fr, mt-en-hu, mt-en-it, mt-en-pl, mt-en-pt, mt-en-ro, mt-en-sv, mt-en-tr, mt-en-uk, mt-es-en, mt-es-pt, mt-fi-en, mt-fr-de, mt-fr-pt, mt-hu-en, mt-it-en, mt-nl-en, mt-pl-en, mt-pt-en, mt-pt-es, mt-pt-fr, mt-pt-it, mt-pt-nl, mt-pt-ru, mt-ro-en, mt-ru-en, mt-sv-en, mt-tr-en, mt-uk-en |

## Synthesis engines

| Engine | Licence | Voices |
|---|---|---|
| piper | GPL-3.0-or-later runtime, MIT voices | voice-br, voice-ca, voice-cs, voice-da, voice-de, voice-el, voice-en, voice-es, voice-fi, voice-fr, voice-hu, voice-it, voice-nl, voice-pl, voice-pt, voice-ro, voice-ru, voice-sv, voice-tr, voice-uk |
| sherpa | Apache-2.0 runtime, MIT voices, GPL espeak-ng phonemes | voice-sherpa-en, voice-sherpa-pt |
| kokoro | Apache-2.0 weights, MIT runtime, GPL espeak-ng phonemes | voice-kokoro-en |
| chatterbox | MIT weights and runtime, BSD-3 torch and librosa beside them | voice-chatterbox-en |
| xtts | CPML weights and output, non commercial, MPL-2.0 runtime | voice-xtts-multi |

## Pipelines

| Pipeline | Licence |
|---|---|
| cascade | Apache-2.0, optional GPL voice |
| echo | Apache-2.0 |
| hibiki | CC BY-NC-SA 4.0 |
| cloud | vendor terms |

## Voices

| Voice | Licence |
|---|---|
| voice-br | MIT |
| voice-ca | MIT |
| voice-chatterbox-en | MIT |
| voice-cs | MIT |
| voice-da | MIT |
| voice-de | MIT |
| voice-el | MIT |
| voice-en | MIT |
| voice-es | MIT |
| voice-fi | MIT |
| voice-fr | MIT |
| voice-hu | MIT |
| voice-it | MIT |
| voice-kokoro-en | Apache-2.0 |
| voice-nl | MIT |
| voice-pl | MIT |
| voice-pt | MIT |
| voice-ro | MIT |
| voice-ru | MIT |
| voice-sherpa-en | MIT |
| voice-sherpa-pt | MIT |
| voice-sv | MIT |
| voice-tr | MIT |
| voice-uk | MIT |
| voice-xtts-multi | CPML, non commercial weights and output; MPL-2.0 runtime |
