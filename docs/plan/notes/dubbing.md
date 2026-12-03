# Dubbing depth

Reference read: the method names `backend/services/dub_*.py`,
`backend/api/routers/dub_*.py`, `docs/electron-dubbing.md` and `docs/dubbing/` as
the owning surface. That checkout was not mounted on this machine during this
session, so nothing below is taken from it. Every state, number and failure in
this note comes from our own code, our own tests and the public descriptions of
SRT, WebVTT, ASS and the OpenAI-compatible API. The questions that cannot be
answered without the checkout are listed at the end and stay open.

## States

A dub run reports one separation state, written to the report and to the app:

| State | Meaning |
|---|---|
| `off` | Background was not requested. |
| `stems` | A 4-stem separator ran and returned everything except the voice. |
| `center` | The separator was not available or failed; the stereo centre was cut. |
| `ducking` | Neither worked; the original track is kept and lowered under each line. |

A line has its own states: rendered, cached, skipped, failed, overlong and
clipped. The timing mode is one of `natural`, `concise`, `smart-fit`, `stretch`
and `lip-sync`.

## Limits

- Segmentation: a pause of 0.28 s splits, a segment is at most 15 s and at least
  0.8 s, and a frame counts as voiced above 0.008 RMS.
- Timing: `--fastest` is 1 to 4 and `--slowest` is 0.25 to 1; the defaults are
  1.25 and 0.9. `atempo` is chained so that no stage leaves 0.5 to 2.0.
- Ducking: 0.55 between lines, 0.18 under a line, 0.15 s fade on each edge.
- Centre cut: refused below 0.004 RMS on the side channel, and below 5 percent
  of the mid level, because below that the two channels carry one signal and a
  cut removes the music with the voice.
- Separator: a bounded run, `max(120 s, 6 s per source second)` capped at
  1800 s. A 15-minute source reaches the cap at 1800 s, and so does a two-hour
  one.
- Subtitle export: SRT, WebVTT, ASS and karaoke ASS carry the same line times;
  the burned variant re-encodes the picture.

## Failures

| Case | What the user sees |
|---|---|
| Separator not installed | `center` when the stereo channels differ, `ducking` otherwise, and the note says the separator is not installed. |
| Separator exits non-zero | The fallback state, with the last line of the separator output. |
| Separator exceeds its timeout | The fallback state, with the timeout in seconds. |
| Separator returns no background stem | The fallback state, saying no background track came back. |
| Mono source | `ducking` when no separator is installed, and the note says the source is mono. With the separator installed a mono source is separated like any other. |
| Identical stereo channels | `ducking`, saying a centre cut would remove the music too. |
| `--keep-background` off | `off`, and the new track only. |

## Data kept

The report keeps, per line: start, end, source, translated, id, voice, slot end,
file name, issues, failure, skipped and cached. The run keeps its separation
state and note, the timing mode and its two limits, the export list and the
media duration. Line audio stays in the lines directory so a single line can be
re-rendered without touching the rest.

## Our version

### Stems

The separator is optional and runs in the same interpreter as the dub, as
`python -m demucs --two-stems vocals -n htdemucs`. `htdemucs` is a 4-stem model;
asking it for the vocal split returns `no_vocals`, which is the background. The
input is decoded once at 44.1 kHz stereo for the separator and once at 16 kHz
for the centre cut, so the fallback keeps its old cost. Detection is
`importlib.util.find_spec("demucs")`, so a machine without it dubs exactly as
before. The separator is never required for a dub to finish.

The licence row is in [../../MODEL_LICENSES.md](../../MODEL_LICENSES.md) and the
weights are fetched once, by the separator itself, into its own cache. Parlo
does not ship them and does not need an account to fetch them. The code is MIT
and the weights are not: the maintainer states they are provided for scientific
purposes only, so the row is marked non-commercial and the separator is never a
default.

Measured on this machine on 3 December 2026, `demucs` 4.1.0 with `htdemucs` on
the CPU, the committed 5.85 s fixture (synthetic voice at the centre, two tones
on the sides): 9.6 s wall with warm weights, the kept background correlates 0.01
with the voice fixture and the separated stem 0.99, and a mono source goes
through the same path. The fixture is synthetic, so this is not a music quality
score, and a 15-minute file is not measured.


### Retiming, second pass, subtitles, takes, channels, recovery, scale

Open. Each is written here when its own change lands, with the number that
proves it, or `not measured` when no run exists.

## Open questions

- Whether the reference chains a video retime with an audio retime, and what
  bound it puts on the picture slowdown. Needs the checkout.
- How the reference stores takes and whether it keeps the losing renders.
- Whether a second recognition pass is run on the dubbed track or on the
  original with the translation aligned to it.
- What the reference reports as measured drift per line, and against which
  reference times.
- The separator timeout that fits a 15-minute file on a 4-thread CPU without a
  graphics card. The current 6 s per source second is a bound, not a
  measurement.
