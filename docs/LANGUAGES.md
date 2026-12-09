# Languages

## Today

Parlo carries three multilingual translators and no per-pair pack. The pair packs that were here until 9 December 2026 were removed, and the forty directions they served are no longer offered; their old scores do not describe the models that replace them. The models below answer any pair between the languages they list, so a person installs one file instead of a pack for each direction.

The models, their licences and the two measured pairs are in the next section.

| Model | Languages | Licence |
|---|---|---|
| M2M100 418M | any two of 100 | MIT |
| NLLB-200 distilled 600M | any two of 24 | CC-BY-NC-4.0, non commercial |
| Opus-MT many to English | 24 into English | CC-BY-4.0 |

### The pair table

These rows describe the pair packs that no longer ship, kept here as a record. They are not claims about the three models above.

| Source | Target | State |
|---|---|---|
| Portuguese | English | Ships, measured on 20 sentences with a reference: numbers, clocks, negations and completeness 1.000, names 0.950 |
| English | Portuguese | Ships, measured on 20 sentences with a reference: numbers, clocks, negations and completeness 1.000, names 0.950 |
| English | Spanish | Ships, measured 7 December 2026 on 20 sentences with a reference: numbers, clocks, negations and completeness 1.000, names 0.950 |
| Portuguese | Spanish | Ships, measured 7 December 2026 on 20 sentences with a reference: numbers, clocks, negations and completeness 1.000, names 0.900 |
| Spanish | Portuguese | Ships, measured 7 December 2026 on 20 sentences with a reference: numbers, clocks, negations and completeness 1.000, names 0.900 |
| English | French | Ships, measured 7 December 2026 on 20 sentences with a reference: every check 1.000 |
| French | English | Ships, measured 7 December 2026 on 20 sentences with a reference: every check 1.000 |
| Spanish | English | Ships, measured 7 December 2026 on 20 English sentences against their Spanish source: numbers and names 0.950, the rest 1.000 |
| English | Italian, Polish, Swedish, Czech, Danish, Greek, Romanian, Hungarian, Turkish, Ukrainian | Ship, measured 7 December 2026 on 20 sentences against the English source: numbers and names 0.950, the rest between 0.950 and 1.000 |
| English | Finnish | Installs, measured 7 December 2026, below the bar: numbers 0.900, which is two sentences of twenty losing a number word |
| English | Catalan | Installs, measured 7 December 2026, below the bar: numbers 0.900, one sentence with mangled digits and one with a dropped name |
| German | English | Installs, not measured: the corpus has no German sentence yet |
| Portuguese | French, Italian, Dutch, Russian | Registered, no download manifest, cannot be installed |
| French | German | Registered, no download manifest, cannot be installed |

## Which translator a mode installs

Rich, Complete and Dubbing install M2M100, one file that answers every pair. Light and Balanced install no translator at all. A language outside the twenty four the app offers is refused with the pair named, before any audio is written.

## How a translator is measured

`scripts/mt_bench.py` loads one model, translates a sentence twice and prints the load, the first answer and the repeat, so a person can compare the three by the same method.

## Why a cascade

The default engine is the universal cascade, not a single end-to-end model, so direction is a policy choice rather than a model limit. Cascades cost roughly one to two seconds of extra latency and use a voice that is close but not identical. They also run on any modern CPU, which is the point.

## Three models for every pair

One model can answer every pair instead of one pack per direction. Parlo carries three, and the modes pick one:

| Model | Size | Licence | Answers | Mode |
|---|---|---|---|---|
| M2M100 418M | 1.9 GB | MIT, commercial use allowed | any two of 100 languages | Rich, Complete, Dubbing |
| NLLB-200 distilled 600M | 2.4 GB | CC-BY-NC-4.0, non commercial | any two of 24 languages | library only |
| Opus-MT many to English | 300 MB | CC-BY-4.0 | 24 languages into English | library only |

M2M100 is the default single model because it is the only one that allows commercial use and covers every language the app lists. The app sets `PARLO_CASCADE_MT` by itself for the model it picks, so a person installs a model and translates. NLLB-200 loads only after its terms are accepted.

Measured here on 9 December 2026, CPU only, threads taken from the machine:

| Model | Pair | Sentence | Output | Load | First | Repeat |
|---|---|---|---|---|---|---|
| M2M100 | pt to en | O comboio das oito parte da plataforma três. | The train of the eight parts of the platform three. | 14.95 s | 2.63 s | 2.29 s |
| M2M100 | en to fr | The invoice must reach the office before Friday. | La facture doit arriver au bureau avant vendredi. | 1.01 s | 2.66 s | 2.46 s |
| Opus-MT many to English | pt to en | the same | the same | 2.05 s | 0.53 s | 0.47 s |
| NLLB-200 | pt to en | the same | The eight-way train from platform three. | 1.94 s | 8.66 s | 3.62 s |
| NLLB-200 | en to fr | the same | La facture doit arriver au bureau avant vendredi. | 11.59 s | 6.12 s | 6.77 s |

Every model cut the Portuguese sentence short: *parte* is missing in all three. The French sentence is correct in both models that translate into French. Opus-MT is five times faster and eight times smaller than M2M100, but it reaches English only, so it is not a mode. Not measured: every other pair, and any quality number over a corpus. No pair outside these two is claimed.

## Voices

Reading aloud covers every language an installed voice covers. Nine Kokoro voices and the Piper voices cover English, Portuguese, Spanish, French, Italian, Dutch, Japanese, Hindi and Chinese. The rest of the languages translate but are spoken through the voice closest to them, and the app says which voice it used.
