# Dubbing a file

Live mode translates while you speak. File mode does the same thing without a clock: it reads a recording, translates every sentence, and writes a new file with a voice in the other language. It needs no virtual microphone, no driver and no NVIDIA card, which makes it the first part of Parlo most people can actually use on a call recording or a video.

Use it when you have the file already, when the result can take minutes instead of seconds, or when you want subtitles as well. Use [the app](APP.md) or `parlo listen` when you need the translation while the conversation happens.

## Commands

```bash
parlo dub video.mp4 --to en
```

That writes `video.en.mp4` next to the input and `video.en.srt` with the translated lines. From a source checkout:

```bash
.venv/bin/python engines/cascade/scripts/dub.py video.mp4 --to en
```

On Windows use `.venv/Scripts/python`. The other direction is `--to pt --from en`.

| Option | Default | Purpose |
|---|---|---|
| `--to` | `en` | Language of the new voice |
| `--from` | `pt` | Language spoken in the file |
| `--out` | the input name with the target language appended | Where the dubbed file goes |
| `--srt` | the output name with `.srt` | Where the subtitles go |
| `--keep-background` | off | Keep the original music and effects. A stem separator removes the original voice when it is installed; without one the stereo centre is cut, and ducking is the last fallback |
| `--clean-voice` | off | Run DeepFilterNet over the source before it is recognised, so noise and music do not reach the recogniser. The written stems keep the audio as recorded |
| `--json` | off | Write every line with its times, source text and translation |

The input can be a video (`mp4`, `mkv`, `mov`, `webm`, `avi`, `m4v`) or an audio file. A file without a video stream produces audio only. The link box in the app accepts a public video page and downloads it with yt-dlp; a direct media link skips that step. Private, age-gated and members-only videos are refused, and Parlo does not read cookies.

In the app, each imported line has a **Pace** choice: Slower, Natural or Faster. It is saved with the project and changes the synthesised line on the next render; the source text and the subtitle timing stay untouched.

## Batch

Library → Batch dubs many files in one pass. Choose the source language, tick one or more target languages, add the files and press **Add files to queue**. Every file becomes one render per target language, up to 100 renders, and the queue keeps its place on disk: closing the app does not lose it, and the next start resumes work that was interrupted.

One render runs at a time, so a batch does not compete with itself for the CPU. Each finished item has its own download; the whole batch ends with one JSON report listing every item, its language, state, output and error. A failed item can be retried without rerunning the rest. The queue uses the same timing, pace, background and subtitle settings as a single dub, and every item writes its own output and `.srt` beside the batch, not next to the source file.

Watched folders sit above the queue. Point one at a folder, choose the source and target languages above, and every supported media file dropped there joins the queue once. The folder is scanned on its interval without a filesystem notification dependency. A file is read only after it has stayed the same across two scans and can be opened without another process holding it, so a half-written copy is left alone. Identity is the volume serial, file index and size: renaming a file does not queue it twice. The claim is written to a journal before the batch is created, and a deterministic batch id lets a restart recover a claim that was interrupted or a journal whose last line was truncated without adding a second item. A folder that cannot be read keeps its claims and shows the error instead of being silently cleared.

## Requirements

- `ffmpeg` and `ffprobe` on `PATH`. They do the decoding, the encoding and the muxing; Parlo does not link a media library.
- The cascade models, installed once:

```bash
.venv/bin/python engines/cascade/scripts/setup_models.py
```

The recognition backend is the same one the live path uses: Parakeet by default, Whisper with `PARLO_CASCADE_STT=whisper` and `PARLO_CASCADE_MODEL`. See [../engines/cascade/README.md](../engines/cascade/README.md).

Optional: a stem separator for `--keep-background`. `pip install demucs` in the same environment adds `htdemucs`, a 4-stem model, and the next dub uses it; without it the dub still finishes. The first separation downloads 83.9 MB of weights into the Hugging Face cache. The code is MIT, but the maintainer states the weights are not covered by that licence and are provided for scientific purposes only, so Parlo ships neither the code nor the weights and never fetches them on its own.

Optional: a voice cleaner for `--clean-voice`. `pip install deepfilternet` puts `deepFilter` beside the Python that runs the cascade, and the first clean render fetches the DeepFilterNet3 weights. Without it the flag reports that the voice was read as recorded and the render carries on. The cleaner is for reading the voice, not for keeping the music: on one mixed file it kept the speech band within 5% and cut the tone-to-speech ratio from 0.1264 to 0.0749, while Demucs cut the tone harder and took half of the speech band with it ([eval/runs/2026-12-08-deepfilter.json](eval/runs/2026-12-08-deepfilter.json)).

## How it works

1. ffmpeg decodes the file to 16 kHz mono, the only format the cascade accepts.
2. The audio is split into sentences on pauses of about 0.28 s, with a 15 s ceiling so a long monologue still fits one recognition call.
3. Each segment is recognised, translated with the OPUS-MT package of the pair, and synthesised with the Piper voice of the target language.
4. Every line is placed at the moment the original sentence started. If the translation does not fit its slot, it is synthesised again up to about 18 percent faster.
5. With `--keep-background` the separator runs first when `demucs` is installed: `htdemucs` splits the track, and everything except the voice is mixed under the new one at 0.55. Without the separator the stereo centre is cut when the two channels differ. Otherwise, and for a mono source, the original is kept and lowered under each line by a ducking envelope built from the line times: 0.55 away from a line, 0.18 inside it, with a 0.15 s fade on each side. The report records which of the three ran and why.
6. ffmpeg copies the video stream unchanged, replaces the audio with the new track, and the translated lines are written as `.srt`.

## Measured

Windows 11, Parakeet TDT 0.6B v3 on 4 threads, one 6.6 s Portuguese clip dubbed to English:

| What | Result |
|---|---|
| Lines produced | 1 |
| Output | MP4, H.264 copied, AAC 192 kbit/s |
| Peak level of the new track | -0.5 dBFS |
| Subtitle | one cue, 00:00:00,040 to 00:00:06,727 |
| Ducking envelope | 1.0 far from a line, 0.18 inside it, 0.317 one fade edge away |

Stem separation, same machine, `demucs` 4.1.0 with `htdemucs` on the CPU, the committed 5.85 s fixture (a synthetic voice at the centre, two tones on the sides):

| What | Result |
|---|---|
| Wall time, weights already downloaded | **9.6 s** for 5.85 s of audio |
| State in the report | `stems` |
| Voice left in the kept background | correlation **0.01** |
| Voice in the separated stem | correlation **0.99** |
| Mono source | `stems` as well, through the same path |
| Without `demucs` | `center` when the channels differ, `ducking` for a mono source or identical channels, and the note names the reason |

A 15-minute file is not measured.

No timing quality metric exists yet: the line starts where the sentence started, and nothing measures whether the dub stays in sync over a long file. No end-to-end duration on a long file has been measured either. The clip above is a synthetic voice, not a person, and one file is not a benchmark.

## Known limitations

- Timing is approximate. Each line starts at the right second, but it is a fresh recording of a different sentence length, so it drifts inside the sentence.
- Fast speech overlaps the next line. If a translation is still longer than its slot after the speed-up, the two lines are audible at once.
- `--keep-background` without the separator keeps the original speech: the original sits at 0.55 between lines and 0.18 while the dub speaks, so the original voice is audible there too. With `demucs` installed the voice is removed, and the 4-stem weights are marked non-commercial in [MODEL_LICENSES.md](MODEL_LICENSES.md).
- The separator is bounded at 1800 s. Above that, or whenever it fails, the run falls back and says why instead of stopping the dub.
- A video page can redirect yt-dlp to a media address on another host. Parlo checks the page address before the download and does not re-check every redirect after it.
- Everything runs on the CPU. A long file takes minutes, and the terminal prints one line per segment while it works.
- Machine translation quality, not human quality. Without the clone engine the voice is a neutral one, not the speaker's; with Chatterbox switched on, each detected speaker is read in a clone of their own audio.
- Portuguese and English only.
- The result is written as AAC in an MP4 container; other containers follow what ffmpeg derives from the output extension.

## Speakers

With the speaker model installed and the Chatterbox engine switched on, a dub
to English separates the voices before it reads: every segment is measured with
`sherpa-onnx` and the campplus 16 kHz embedding, segments whose embeddings agree
at 0.55 cosine or more join the same speaker, and a segment too short to measure
keeps the speaker heard before it. The map is built once, in order of first
speech, and never changes during the render, so a speaker who returns later
keeps the same voice.

Each speaker is cloned from their own audio: up to ten seconds of their
segments are written to a reference file, and Chatterbox reads every translated
line with that reference. The report gains `speaker` per line (`S1`, `S2`, ...)
and the app shows it beside the line.

Measured on 8 December 2026, on the fixture in
`engines/cascade/tests/fixtures/two-speakers.wav` (two Kokoro voices, four turns,
13.5 s, CPU only, weights warm):

- the map stayed `S1, S2, S1, S2` across the render;
- dubbed lines from the same speaker measured 0.676 and 0.731 cosine, the
  highest pair across speakers 0.467;
- each dubbed line sat closer to its own source speaker than to the other, from
  0.546 against 0.201 to 0.605 against 0.335;
- the whole run took about two minutes, and one 2.7 s line took 28.6 s to clone
  on the CPU.

The numbers and the command are in
[`docs/eval/runs/2026-12-08-dub-two-speakers.json`](eval/runs/2026-12-08-dub-two-speakers.json).

Limits: English only, because Chatterbox reads English; two speakers who talk
over each other are measured as one segment and get one voice; the clone costs
about ten seconds of CPU per second of audio; and the speaker model is a
download of its own, so the map appears only when it is installed.

## Troubleshooting

**`ffmpeg is not installed`**: install it and make sure `ffmpeg -version` works in the same terminal. Nothing is bundled, so a build of Parlo does not carry ffmpeg inside it.

**`the file has no audio to dub`**: the input has no audio stream, or ffmpeg could not decode it. Check with `ffprobe video.mp4` and try the file in a player first.

**`nothing was translated` or `no speech was found in the file`**: the file is music, silence, or too quiet for the segmenter at `0.008` RMS. `ffmpeg -i input.mp4 -af volumedetect -f null -` prints the level; if the mean is very low, raise the volume of the file first.

**A line is cut in the middle of a sentence**: the pause threshold found a gap inside the sentence. `--json` shows where every line starts and ends, which is enough to see where the split happened.
