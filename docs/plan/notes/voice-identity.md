# Voice profiles and the cloning boundary

Reference read: `backend/api/routers/profiles.py`,
`backend/migrations/versions/0003_voice_profile_consent.py`,
`backend/migrations/versions/0002_voice_profile_demo_fields.py`,
`backend/services/audio_quality.py`, `backend/services/pockettts/__init__.py`.

## What the reference does

- Profiles live in a SQLite table with an alembic migration per change, and the
  reference audio sits in a voices directory beside the database. A profile
  carries a name, a language, the reference file name, a demo transcript, and a
  portrait path.
- Consent is four columns rather than a policy: a flag, the statement that was
  read aloud, the file name of that recording, and when it was recorded. The
  flag gates the features that share a voice, never plain local synthesis, and
  revoking it deletes the recording.
- Reference quality is a byte floor: a reference under a thousand bytes is
  refused as empty or too short, and a consent recording has the same floor.
  There is no measurement of silence, level, channel count or sample rate at the
  door; a bad reference is discovered later, by ear.
- The profile endpoints are a large router: create from an upload, list, read,
  update, delete, clone from another voice, and several sync and export paths.
  Deletion cascades to the files.
- Synthesis by profile goes through the engine registry, so a cloned voice is
  one entry beside the built-in ones.

## Numbers and limits that matter

- A reference is expected to be a handful of seconds of clean speech; the floor
  is expressed in bytes, which says nothing about whether a voice is in the file.
- The consent statement is provenance, not a licence. A profile without it is
  still usable locally.
- The database is the only index; without it, the files are not a library.

## What we will do differently

- A profile is a directory, not a row: `voices/<id>/profile.json`,
  `reference.wav` and an optional `portrait.png`. Removing the profile removes
  the directory, and a corrupt `profile.json` is named rather than overwritten.
  Nothing else in the app needs a database, and a library a person can copy to
  another machine is worth more here than a schema.
- The door measures the reference rather than weighing it. Six checks in
  `crates/parlo-cli/src/profiles.rs`, each naming itself when it fails: one
  channel, a sample rate between 16 and 48 kHz, a duration between 10 and 30
  seconds, under 1% of samples at full scale, no gap longer than 2 seconds, and
  speech in at least half of the 20 ms frames. The report prints the numbers it
  measured, so a person can see why a take was accepted.
- The stored reference is re-encoded as 16 bit mono PCM from the parsed wave, so
  every profile holds the same format whatever the recorder produced.
- Consent is required, and it is text stored with the profile. There is no
  synthetic marker in the file itself yet: the export path that carries it lands
  with the cloning engine, which is the next piece of this phase.
- No upload, no account, no marketplace. A profile never leaves the machine.

## Engine evidence, 3 December 2026

Pocket TTS (Kyutai) is the candidate worth the measurement: MIT for the Python
side, Apache-2.0 for the Rust backend, CC-BY-4.0 for the weights with an
attribution requirement, about 100 million parameters, and seven languages
including Portuguese. Measured here with `pocket-tts` 4.0.1 on Python 3.12,
Windows 11, 12 cores, no GPU: the Portuguese model loads in 1.54 s, a built in
catalog voice is conditioned in 3.27 s, and 2.24 s of speech came back in 5.50 s,
a real time factor of 2.456 at 24 kHz. That is far past Chatterbox's 9.6 and
close enough to Piper's 0.05 to be a real voice for read aloud.

One thing blocks the cloning half, and it is not the maintainer's account: the
voice cloning weights sit behind an automatic gate (`gated: auto` in the public
API, and an unauthenticated `resolve/main` answers 401).
`get_state_for_audio_prompt` with a path of our own answers that the weights
could not be downloaded and asks for `hf auth login` at
`huggingface.co/kyutai/pocket-tts`. Acceptance is one click on a free account,
taken by the person who wants a profile, and the project holds no account and
no token for it. Every other weight is a plain HTTPS read of `resolve/main`
with the published digest and no login, which is the path `setup_models.py`
already takes for the Parakeet files, the twenty Piper voices and the
translation packages; a mirror that serves a gated file without its gate is not
one of those paths, because it would break the terms the licence ships with.
The catalog voices work without an account, so the engine itself is usable
today; a profile from a recording is not. No code path may pretend otherwise.

What that means for the phase: the engine goes in behind the same registry as
the others, with the catalog voices as the default and a card that says the
cloning weights need a Hugging Face login. A machine without that login still
speaks; it just cannot speak with a profile, and the app has to say so where a
profile is played instead of failing at the last moment.

## Narration, 3 December 2026

`parlo voice say` reads text or a `--script` file into a wave file through
Pocket TTS with one of the catalogue voices, and the engine sits behind
`narration::Engine` so the gated cloning path can be added without touching the
call site. The trait takes a `Request` (text, language, optional voice, optional
profile, optional reference) and writes to the path it is given; `narrate` owns
the guarantees around it: it writes to a hidden part file, parses what came back,
measuring it before it is allowed to take the real name, and removes the part
file on any rejection. The Python bridge (`engines/tts-pocket/say.py`) answers
one JSON line with the timings and the voice it used, or one with an error code
and a sentence.

What the run does and says:

- The language comes from `--language`, or from the profile when `--profile`
  names one; the voice is the catalogue default for that language (rafael for
  Portuguese, estelle for French, giovanni for Italian, lola for Spanish,
  juergen for German, daan for Dutch, alba otherwise) unless `--voice` overrides
  it.
- The produced audio is measured, not assumed: at least 0.5 s, no longer than an
  hour, a peak of at least 0.05, and a voice in at least 30% of the 20 ms frames.
  A failure there deletes the part file and writes nothing under the name asked
  for.
- Every rejection names what is missing: no interpreter with `pocket-tts`, no
  model for that language, a voice outside the catalogue, no such profile.
- A profile that asked for cloning says so: the command prints, and writes into
  the `.json` beside the wave, that the voice cloning weights are gated on
  `huggingface.co/kyutai/pocket-tts` and were not accepted, so a catalogue voice
  read the text instead.

Measured here on Windows 11, 12 cores, no GPU, `pocket-tts` 4.0.1, the Portuguese
model, no Hugging Face login:

| Run | Text | Model load | Generate | Audio | Real time factor |
|---|---|---|---|---|---|
| 1 | 71 characters, Portuguese | 1.78 s | 5.66 s | 4.24 s | 1.34 |
| 2 | the same text through a profile | 1.45 s | 4.26 s | 2.40 s | 1.78 |
| 3 | 70 characters from `--script`, no `--language` so the configured English was used, first English run | 16.05 s | 8.15 s | 4.72 s | 1.73 |
| 4 | 54 characters, Portuguese | 1.71 s | 5.83 s | 3.28 s | 1.78 |

The audio is 24 kHz mono, the loudest sample between 0.28 and 0.48, and speech in
70 to 79% of the frames. Conditioning a catalogue voice costs almost nothing
(0.002 s) because its state ships with the model; the standalone probe that took
3.27 s was paying for a download.

## The marker inside the wave, 3 December 2026

A wave that says nothing about itself is indistinguishable from a recording of a
person, so every file `parlo voice say` writes now carries its own record inside
the RIFF container. The chunk is a `LIST` of type `INFO` between `fmt ` and
`data`, with three of the standard fields: `INAM` for the title, `ICMT` for the
record itself and `ISFT` for the tool. The record reads, for example:

```
synthetic narration; engine=Pocket TTS; voice=rafael; language=pt; written=1796331270
```

and, when a profile was named, it adds `profile=Ana; cloning=skipped`. Nothing
is appended after the `data` chunk, the RIFF size is patched to include the new
chunk, and a player that does not know `INFO` skips it exactly as it skips any
chunk it does not know. Copying or renaming the file keeps it, because it is
inside the file.

The write stays as it was: the engine renders to a hidden part file, `narrate`
measures the audio, builds the marked bytes from the measured wave, reads them
back and measures them again, and only then renames. A rejection at any point
removes the part file.

Verified against tools that do not share our code, on a real run of the
Portuguese sentence (1.94 s load, 0.09 s to condition, 6.69 s to generate,
4.24 s of audio at 24 kHz, loudest sample 0.34, speech in 80% of the frames):

- `ffprobe -show_entries format_tags` returns `title=Parlo synthetic narration`,
  the `comment` above and `encoder=Parlo 0.3.0`, beside
  `pcm_s16le 24000 Hz mono 4.240000 s`.
- `ffmpeg -i marked.wav -f null -` decodes the whole file with no error.
- `cp marked.wav renamed.wav` and the comment is still there.
- The profile run adds `profile=Ana; cloning=skipped` to the same field.
- An unknown voice, a missing runtime and an unknown profile each exit non-zero
  with a sentence naming the gap, and leave no wave behind.

The marker is written by `narrate`, not by the engine, so a cloning engine that
lands later inherits it without touching a call site: the seam still takes a
request and writes audio, and the record is what the path adds on the way out.

Deliberately deferred: cloning. It needs the maintainer to accept the terms on
Hugging Face and log in, and `say.py` refuses a reference with a sentence that
says exactly that instead of pretending. There is no synthetic marker in the
wave file itself and no app surface yet; both belong with the cloning path.

## What comes next in the phase

1. A cloning engine behind the P1 registry, picked on licence, CPU cost and
   language coverage, with its own card and a measured row.
2. Read aloud, dub and the presets list every profile beside the built-in
   voices, and refuse a language the engine does not declare.
3. The app surface: record, play, export and delete from the Models page or a
   Voices page, with the reference checks shown as they fail.
