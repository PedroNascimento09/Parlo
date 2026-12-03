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

One thing blocks the cloning half: the voice cloning weights are gated on
Hugging Face. `get_state_for_audio_prompt` with a path of our own answers that
the weights could not be downloaded and asks for `hf auth login` after accepting
the terms at `huggingface.co/kyutai/pocket-tts`. The catalog voices work without
an account, so the engine itself is usable today; a profile from a recording is
not. Accepting those terms is the maintainer's act, not the app's, and no code
path may pretend otherwise.

What that means for the phase: the engine goes in behind the same registry as
the others, with the catalog voices as the default and a card that says the
cloning weights need a Hugging Face login. A machine without that login still
speaks; it just cannot speak with a profile, and the app has to say so where a
profile is played instead of failing at the last moment.

## What comes next in the phase

1. A cloning engine behind the P1 registry, picked on licence, CPU cost and
   language coverage, with its own card and a measured row.
2. Read aloud, dub and the presets list every profile beside the built-in
   voices, and refuse a language the engine does not declare.
3. The app surface: record, play, export and delete from the Models page or a
   Voices page, with the reference checks shown as they fail.
