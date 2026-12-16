# Quality measurements

Two harnesses answer the two questions a speech product is judged on and this
repository could not answer with a number: how fast the first audio arrives,
and whether a person likes the voice more than another one.

```bash
python benchmarks/quality/ttfb.py --engine-dir engines/tts-piper \
  --voice voice-pt --file "pt_PT-tugão-medium.onnx" --language pt \
  --runs 5 --out docs/benchmarks/ttfb-piper-pt.json
```

`ttfb.py` starts the real adapter, performs the `hello` handshake, sends one
sentence, and measures the time until the first audio reply. `--warmup` runs are
paid and not reported, because the first sentence after a cold start loads the
model and describes the machine, not the engine. The run writes the readings,
the p50 and p95, the real time factor and the hardware beside the numbers, so a
reading is never separated from the conditions it was taken under.

The measured thing is the engine answering one sentence inside the process. It
is not the time a person waits in the window, which also contains capture,
chunking and playback.

```bash
python benchmarks/quality/panel.py rate --sheet out/panel/sheet.json --rater Ana
python benchmarks/quality/panel.py report --ratings out/panel
```

`panel.py` collects a 1 to 5 rating per clip and reports a mean with a 95 percent
interval. With `--blind` it hides the system name and clip id and shuffles the
order (`--seed` repeats the same order), so a rater never knows which engine
made the clip. The ratings file keeps the system for the report. A system with fewer than five ratings is not reported at all, because
an interval over three scores is arithmetic pretending to be evidence. A sheet
names every clip, the system that made it and its path; a duplicate id, a missing
file or a rating outside 1 to 5 stops the run instead of entering a number the
report would trust.

This is a MOS proxy from a small panel, not ITU-T P.800 MOS, and no release may
call it MOS. It says how one group of listeners ranked these clips on this
machine, and nothing about another language, another voice or a listener who was
not in the room.

```bash
python benchmarks/quality/similarity.py --reference my-voice.wav \
  --cloned clone.wav --models-dir engines/cascade/models \
  --out docs/eval/runs/2026-12-08-clone-similarity.json
```

`similarity.py` measures how much of a speaker a clone kept: the cosine between
CAM++ speaker embeddings of the reference recording and the clone, computed
locally by sherpa-onnx. It needs the 28 MB speaker model (`parlo models add
speakers`), refuses a clip shorter than one second because a second carries no
speaker identity, and writes a run file `parlo eval --run` reads. It measures the
speaker, not the naturalness: a similar take can still be flat, clipped or wrong.

On this machine, one Piper voice against itself across two sentences in two
languages scored 0.590, and the same voice against a different voice scored
0.051, which is the band the number is read against: a clone far below 0.5 did
not keep the speaker. The run is in
`docs/eval/runs/2026-12-08-speaker-similarity-control.json`.

## Measured here

Windows 11, 12 core CPU, no GPU, one warm-up run excluded, five readings each, 8 December 2026. One Portuguese sentence for the Portuguese voice, one English sentence for the English voice, both written for this project.

| Voice | First audio, p50 | p95 | Audio per request | Real time factor |
|---|---|---|---|---|
| Piper, `pt_PT-tugão-medium` | 124.2 ms | 132.9 ms | 2.88 s | 0.042 |
| Kokoro 82M, `af_heart` | 1528.2 ms | 1564.3 ms | 3.61 s | 0.424 |

The gap is the engine, not the machine. Piper returns a whole sentence in about a twenty-fourth of the audio it made; Kokoro takes about 0.42 of it.

The same three-sentence paragraph, asked for as one block and as one request per sentence, which is what a streaming client does:

| Voice | One block | One sentence at a time | Sooner |
|---|---|---|---|
| Piper, `pt_PT-tugão-medium` | 542.4 ms | 411.4 ms | 24 % |
| Kokoro 82M, `af_heart` | 4710.4 ms | 1794.0 ms | 62 % |

A block makes the engine read every sentence before the first one is heard, so the wait grows with the length of the text. The streaming path asks for the first sentence alone, and the wait stops depending on how much follows. `--split` reproduces it.

A process that has just started pays the model load inside the first request: 5.97 s for Piper and 4.38 s for Kokoro here, measured with `--warmup 0`. That is the first read aloud after the app opens, and it is not fixed by any of the numbers above.

Raw readings: `docs/benchmarks/ttfb-piper-pt.json` and `docs/benchmarks/ttfb-kokoro-en.json`.

Both harnesses are offline and need no network and no account.

```bash
python -m unittest discover -s benchmarks/quality
```
