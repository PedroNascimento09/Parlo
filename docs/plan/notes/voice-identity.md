# Voice identity

Reference read: `backend/core/describe_voice.py`,
`backend/services/voice_design_profiles.py`,
`backend/api/routers/describe_voice.py`,
`tests/test_voice_design_profile_and_capability.py`, and the sample set under
`backend/assets/samples/voice_design`.

## What the reference does

- Two ways into a voice, kept apart on purpose: a clone profile carries a
  reference recording and its transcript, a design profile carries words.
- A design is a short instruction phrase plus a seed. The phrase is built from
  fixed vocabularies with rules per axis: gender, age, pitch and an English
  accent, so the same picks always produce the same sentence for the engine.
- A saved design keeps the audio it first rendered. While the instruction and
  the seed are unchanged, a later render reuses that audio; change either and
  the design is made again from the words and the profile is marked as having
  diverged. A take the user locked wins over any seed, and editing the
  instruction releases the lock.
- Whether an engine can design at all is a declared capability on the
  catalogue. An engine without it answers a design request with a refusal that
  names the limit, and the call is not made, instead of quietly falling back to
  plain speech. The same rule covers a saved design sample: an engine that
  cannot take reference audio refuses a clone of it.
- Derived descriptions of a voice (age, pitch, accent read from a sample) exist
  as their own pass, so a person can see what was measured about a recording
  before committing to it.

## Limits and numbers

- The design phrase is sanitised against a tag vocabulary, so a free-form
  sentence cannot reach an engine that expects tags.
- A saved sample is reused only while both the instruction and the seed match.
- A malformed or legacy recipe is dropped rather than guessed at, and the
  profile keeps its validated tags alone.

## Failures

- Engine cannot design: a refusal naming the capability, no call, no silent
  fallback to plain speech.
- Engine cannot clone: the same shape of refusal for reference audio.
- A design profile with no sample still refuses a clone request.

## Data kept

- Profile row: label, language, kind of profile (clone or design), the
  instruction tags, the seed, whether it diverged, whether a take is locked,
  and the reference audio path when one exists.

## Our version

- Profiles already exist in `crates/parlo_core/src/voice.rs`: a label, a
  language, a consent record with purpose, scope, notice version and a
  revocation time, an optional encrypted sample, and artefacts. Export writes
  the synthetic marker and import refuses a revoked profile.
- Design from words lands as `crates/parlo-cli/src/design.rs` on 3 December
  2026: age, gender, pace, timbre and an optional accent, each with a fixed
  vocabulary and a refusal that names the allowed values. The mapper picks a
  declared voice for the language and a speed for the pace, and it stores the
  words beside them.
- It does not pretend. Pace is real because the engine takes a speed; the voice
  is real because it comes from the registry; the timbre is not, because this
  build has no engine that designs a voice from words, and the note the preset
  carries says exactly that.
- Presets live in `voice-presets.json` under the data folder, refusing a
  duplicate name, a corrupt file and an unknown value by name.
- We drop the seed, the divergence flag and the locked take until an engine
  exists that would make them mean something. We keep the reference's
  distinction between clone and design, because a preset with no sample and a
  profile with one are different promises.

## Open questions

- Which design engine to adopt, under which licence, and whether it runs on a
  processor at all. Until one is measured here, design stays a starting preset.
- Whether the words should reach a reader of the sample, which would need the
  derived description pass the reference has and this build does not.
