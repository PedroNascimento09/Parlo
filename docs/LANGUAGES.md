# Languages

## Today

Eighteen directions run end to end through the cascade and clear the structural gate. Parakeet hears, an OPUS-MT package translates, and a voice reads the result. Seven of them additionally have twenty sentences each with a hand written reference; the rest were measured against their source sentence, which tests numbers, clocks, negations, names and completeness, not whether the sentence reads well. Every other pair is listed and blocked, as the table says.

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

The app offers 40 translation pairs. Pairs that download from the Argos index are marked experimental until their quality is measured on this machine; they are never called supported before that.

## Which pair a level installs

A level used to carry the two Portuguese directions. It now installs the direction the person chose in Settings, with the way back when this build carries it, and the Portuguese pair stays the default only while nothing is chosen. A chosen pair with no package in this build installs no translation model and says so, instead of installing the opposite direction. The level reports the directions it installs in `GET /models/packs` under `directions`.

## How a pair is measured

`scripts/mt_matrix.py` walks every pair the index can serve, installs the package, translates twenty sentences and runs the same checks as `mt_gate.py`. `scripts/mt_gate.py --direction <pair> --pack` measures one pair with a hand written reference. Both write their scores to `out/`, and both refuse to guess: a pair with no package, no sentences in the source language, or no negation word list exits without a number rather than reporting one.

## Why a cascade

The default engine is the universal cascade, not a single end-to-end model, so direction is a policy choice rather than a model limit. Cascades cost roughly one to two seconds of extra latency and use a voice that is close but not identical. They also run on any modern CPU, which is the point.

## One model for every pair, NLLB-200

`facebook/nllb-200-distilled-600M` translates between any two of 24 languages with one set of weights instead of one pack per direction. It is 2,482,655,255 bytes on disk, its licence is CC-BY-NC-4.0, and it does not download until its terms are accepted. It is not the default: the CTranslate2 pairs above stay the path, and `PARLO_CASCADE_MT=nllb` picks this one when its weights are installed.

Measured here on 9 December 2026, CPU only, threads taken from the machine:

| Pair | Sentence | Output | Load | First sentence | Repeat |
|---|---|---|---|---|---|
| pt to en | O comboio das oito parte da plataforma três. | The eight-way train from platform three. | 8.32 s | 3.77 s | 3.38 s |
| en to fr | The invoice must reach the office before Friday. | La facture doit arriver au bureau avant vendredi. | 11.59 s | 6.12 s | 6.77 s |

The Portuguese sentence did not come back complete: the verb *parte* is missing and *das oito* became *eight-way*. The French one is correct. Not measured: every other pair, and any quality number over a corpus. No pair outside these two is claimed.

## Voices

Reading aloud covers every language an installed voice covers. Nine Kokoro voices and the Piper voices cover English, Portuguese, Spanish, French, Italian, Dutch, Japanese, Hindi and Chinese. The rest of the languages translate but are spoken through the voice closest to them, and the app says which voice it used.
