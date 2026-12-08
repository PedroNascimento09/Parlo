# Parlo Native

A speech engine this project owns end to end: no model weights, no download, no
graphics card and no third-party code or licence anywhere in the path.

## What it is

The letters of a sentence become phonemes through Portuguese and English letter
rules; a glottal pulse train and shaped noise go through three band pass
resonators tuned to the formants of each phoneme; a falling pitch, a stress on
the first vowel of each word and a gap at each pause make the contour. It is a
Klatt-shaped formant synthesiser, written here, about 400 lines of Python with
nothing outside the standard library.

```bash
parlo engines                                  # native is one of the engines
parlo eval --voice voice-native-pt             # read a corpus and measure it
python engines/tts-native/serve.py             # the protocol itself: one JSON line in, one out
python -m unittest discover engines/tts-native  # eleven tests over that protocol
```

Voices: `voice-native-pt` and `voice-native-en`. Both are 22050 Hz mono PCM16,
built into the binary as code rather than shipped as a file, so `parlo models`
reports them installed on every machine.

## What it measured

`parlo eval --voice voice-native-pt` on 5 December 2026, six fixed Portuguese
sentences, read back by parakeet int8:

| | Result |
|---|---|
| Mean word error rate | **1.000** |
| Transcript for every sentence | empty |
| Synthesis | 0.09x to 0.30x of real audio |
| The same wave twice | byte for byte the same |

Every sentence came back as silence: the recogniser recovers **no word** from
what this engine says. The wave is not silent — its root mean square is 0.078
of full scale, its pitch and formants move, and Parlo's own voice gate counts
the frames as voiced — but a machine that hears people every day hears no
speech in it. The run is committed in
[`docs/eval/runs/2026-12-05-native-pt.json`](../../docs/eval/runs/2026-12-05-native-pt.json)
and the numbers are in [`docs/BENCHMARKS.md`](../../docs/BENCHMARKS.md).

That is the honest state of a synthesiser made of rules: it can always speak,
it never downloads anything, and it is not yet a voice anyone would choose. A
model trained on recorded speech is what closes that gap, and this project does
not have one of its own.

## Licence

AGPL-3.0-only, the same as Parlo, from the repository's [`LICENSE`](../../LICENSE).
There are no weights to license and nothing to accept: the voice is this code.
