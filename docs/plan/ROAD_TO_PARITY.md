# Road to parity: the order

Tracked with the repository, so every checkout and every agent sees it.
No dates, no deadlines. This file fixes the order and the dependency between
steps, and each phase records its own status below. A step is Done only with
evidence.

## Why they have 22 engines and we have one

The reference project treats a speech engine as a first-class object:

- `docs/features.yaml` lists 22 `tts_engines` ids and 10 `asr_engines`, and a CI
  job fails when the registry, the README and the docs disagree.
- `backend/services/tts_backend.py` keeps a registry with eager and lazy entries.
- `backend/engines/<name>/` holds one adapter per engine, all behind the same
  interface.
- `config/models.yaml` holds the artefacts; the model manager downloads,
  verifies, loads and unloads them; each engine carries its licence and device
  requirement.
- Heavy engines run in their own subprocess, so a crash cannot take the app down.

Adding engine 23 there is four files: adapter, registry entry, model manifest,
UI card. No architecture change.

Parlo is different, and the difference is the boundary, not the model count:

- `registry.rs` has `PIPELINES`: cascade, echo, hibiki, cloud. Those are product
  pipelines, not synthesizers.
- Speech synthesis is stage four *inside* cascade, a single optional sidecar
  (`engines/tts-piper`) started with `PARLO_PIPER_VOICE`, one voice per process.
- Voices are rows in `MODELS`, nineteen of them, and until 3 December 2026
  only three manifests existed in `catalog/manifests`, so most declared voices
  could not even be installed.
- Net: one synthesizer, nineteen declared voices, every one of them installable
  since 3 December 2026, one selectable voice engine.

So the first code step is not "add 21 engines". It is to promote synthesis to a
first-class engine with a registry, a manifest, declared capabilities
(languages, voices, devices, licence) and a process protocol. After that, each
new engine is an adapter plus a manifest, exactly like theirs, and read-aloud,
dubbing, stories and audiobooks all ask the registry for a voice.

## Rules of execution

1. One phase at a time. A later phase may be designed on paper, never merged
   before its dependency lands.
2. Every change gets its own commit, 5 to 10 English words, straight to `main`.
3. The tree compiles and is formatted before the commit. Tests land with the
   change that needs them, not in a final wave.
4. A new engine ships `not measured` until a benchmark row exists. No invented
   numbers, no language claim without a run.
5. The reference is read through `STUDY_METHOD.md`: note first, code second.
6. A phase is Done when its "done when" list is true on this machine, not when
   the files exist.
7. The notes describe behaviour. They never carry copied code or a path to
   the reference checkout into this tree.

## Order at a glance

| Phase | What | Depends on |
|---|---|---|
| P0 | Truth: counts, licences, baseline measurements | — |
| P1 | Engine boundary: first-class synthesis registry and protocol | P0 |
| P2 | Engine breadth: the first four real engines | P1 |
| P3 | Devices: CPU/GPU selection, fallback, memory budget | P1, P2 |
| P4 | Voice identity: profiles, cloning, design, presets | P1, P3 |
| P5 | Dubbing depth: stems, retime, takes, subtitles, translation | P4 |
| P6 | Dictation depth: cleanup, echo, captures, per-app profiles | P1 |
| P7 | Creation surfaces: stories timeline, audiobook import, workflows, tools | P4, P5 |
| P8 | Distribution: one installer, update channels, install smokes | P7 |
| P9 | Quality: eval harness, diagnostics, docs drift, route sweeps | all |

P6 is the only lane that can run beside the engine work: dictation does not need
synthesis. Everything else is strictly ordered.

## P0. Truth

Before code, make the inventory match reality.

- Count what exists: pipelines, adapters, declared voices, installable voices,
  locales, routes, tests.
- Licence map per engine and per voice, in one table, with the commercial flag.
- Baseline on this machine: dictation end of audio to text, live segment mean
  and p95, recogniser RTF, first sound after a dub render. Conditions written
  beside every number.
- Write the gap map: which surfaces are blocked by the engine boundary, and
  which are blocked by a missing feature.
- A note in `docs/plan/notes/inventory.md` records it.

Done when: the numbers in the README, `docs/FEATURES.md`, `catalog/models.json`
and the registry agree, and the licence table has a row for every model the app
can install. This used to name the ledger: `docs/plan/PARITY_LEDGER.md` was
dropped on 3 December 2026, so the checked inventory took its place.

### P0 status, 3 December 2026

Counted in the tree on `68e490b`, after the dubbing and quality lanes merged:

- Counts: 4 pipelines, 4 synthesis engines (piper, sherpa, kokoro, chatterbox),
  24 voices declared in `MODELS`, 27 manifests in `catalog/manifests`, 98
  artefacts in `catalog/models.json`, 40 translation pairs with 2 manifests,
  1 recogniser manifest, 21 locales plus `meta.json`, 6 UI sections, 4 library
  tabs, 4 voice tabs, 9 settings tabs, 848 Rust tests across 17 suites, 14 Node
  test files, 390 Python tests, 32 docs pages and 4 CI workflows.
- Licence map: the four engines and the 24 voices are in `docs/FEATURES.md`,
  and `drift.rs` compares it with the registry in both directions; the
  catalogue carries `license`, `source` and `status` for every artefact, and
  `docs/MODEL_LICENSES.md` now carries a row for the sherpa voices, the
  Kokoro voice and Chatterbox.
- Baseline: the four numbers in the note are measured, with their conditions
  in `docs/BENCHMARKS.md`.
- Gap map: rewritten in `docs/plan/notes/inventory.md`, split between what the
  engine boundary blocks and what a missing feature blocks.

Still open in this phase:

- The three voice rows added on 3 December 2026 are `documented`, not
  `verified`: that is the catalogue's own status, and each upstream card is
  read before one of them becomes a shipped default.
- `python tools/licenses.py check` does not start here: it refuses because
  `sherpa-onnx` is not installed in the cascade environment, so the catalogue
  check itself is not exercised on this machine.
- Not measured, and named as such: synthesis quality, speaker similarity, GPU
  throughput, a long dub, and any engine other than the cascade.


## P1. Engine boundary

The keystone. Everything else multiplies from here.

- `SynthSpec` in the registry: id, name, licence, commercial flag, devices,
  languages, voices (id, language, size, licence), subprocess entry, protocol
  version, default voice. The list becomes the single source of truth, and the
  model cards, the pickers and the docs read from it.
- Synthesis protocol v1 over JSON Lines: `hello` (engine, voices, languages,
  sample rates, licence), `speak` (text, voice, speed, format), `cancel`,
  `bye`, with a declared latency and a bounded reply size. One process per
  engine, not per voice, so switching voice does not restart the model.
- Rust client: discovery by engine directory plus manifest, a launcher per
  engine, no `PARLO_PIPER_VOICE` special case, a restart with backoff, and a
  clear error when a manifest is missing.
- Voice resolution everywhere: read aloud, dub lines, story cast and audiobook
  take `(engine, voice)` from the registry, never a bare path.
- Models page: one row per engine with state, size, licence, languages, voices,
  install and remove; a voice picker grouped by engine and filtered by language.
- Licence gate: an engine whose model forbids commercial use is labelled and is
  never the default; `parlo doctor` reports it.
- Tests: a fake engine sidecar in the suite, a protocol contract test, a voice
  resolution test.
- Ship the Piper manifests already declared but missing (`de`, `fr`, `es`,
  `it`) so the registry stops lying before new engines arrive. **Done on 3
  December 2026 for all seventeen**: every declared voice has a manifest, each
  one carrying the upstream `sha256` and byte size, and
  `every_declared_voice_has_a_manifest` fails when one goes missing.

Done when: the app lists engines from the registry, speaks through the
protocol, switches voice without restarting the process, and a test fails if the
registry and the manifests disagree.

### P1 status, 3 December 2026

Done on this machine:

- Protocol v1 over JSON Lines is documented in `docs/ENGINE_PROTOCOL.md` and
  implemented on both sides: `hello` with the protocol version, the installed
  voices, the capabilities and a one line detail; `speak` with text, voice,
  speed and PCM back; `cancel` that stops a running request; `bye` that waits
  for the job, answers and exits. Protocol errors become readable sentences.
- `crates/parlo-cli/src/synth.rs` is the Rust client: one process per engine,
  hello bounded at 30 s, replies matched by request id, 180 s per speech, 2 s
  for `bye`, and a `Drop` that closes the engine. A killed engine is reported
  as "exited before answering" and the next call starts a new one.
- A fake engine in the suite covers success, an unknown voice, cancellation mid
  request, an engine that dies mid request, a malformed reply and `bye`. Two
  requests for two different voices land on one PID.
- The Piper adapter keeps one process and loads each voice once; it lists the
  `.onnx` models it finds and says `no .onnx voice model is installed` or
  `piper is not installed` instead of failing blind. Tested against the real
  adapter with an empty directory, and end to end on this machine: 84652 bytes
  of PCM at 22050 Hz for a Portuguese sentence.
- Read aloud on the cascade engine now resolves the voice file from the registry
  and sends its stem through the protocol, so that path no longer sets
  `PARLO_CASCADE_VOICE`. `parlo engines` prints `state stopped|running`, the
  installed against declared voices and the protocol version.
- Manifests: `catalog/manifests` now names all twenty Piper voices Parlo
  declares, seventeen of them added on 3 December 2026 with the `sha256` and the
  byte size read from `rhasspy/piper-voices`, and the scheduler of this phase
  cannot declare a voice that has nothing to install: `every_declared_voice_has_a_manifest`
  fails and names it.
- Tests: 514 in `parlo-cli` with seven new for the engine lifecycle, and the
  `parlo-core` suite green.

Done on 3 December 2026 for the Models page: `/models` carries one entry per
synthesis engine with its licence, devices, protocol, languages, the voices
installed out of the voices it declares and the size the whole engine weighs,
the page opens a heading per engine and puts each voice row under it with its
own install, remove, load and policy, and `engine_rows` fails when a declared
voice is missing from its engine.

Done on 3 December 2026 for `(engine, voice)`: `crates/parlo-cli/src/voice.rs`
resolves a pair to one engine, one voice model and one file, and names both
sides when the pair does not exist. The three surfaces that cast a voice read
that one resolution: the story cast stores the engine beside the voice and
`cast` refuses a character the engine cannot speak, the audiobook packages only
a story whose cast passes the same `cast`, and the dub resolves the voice the
target language needs before it starts and records the engine and the voice
every line played in its result.

Done on 3 December 2026 for the restart with backoff: a stopped engine starts
again after a wait of 0, 250 ms, 500 ms, 1 s and 2 s, never past 8 s, every
attempt prints which one it is, five failures in a row stop with a sentence
that says so, and a sentence that comes back clears the ladder.

Done on 3 December 2026 for the licence gate in `parlo doctor`: a line per
engine with its runtime licence and whether commercial use is allowed, and a
failure when an engine names no runtime licence, when a voice it declares
names none, when the catalogue does not name that voice, or when an engine
whose licence forbids commercial use is the default.

Decided for this phase. The reference waits 2 s over three attempts because
it loads multi-GB weights again; Parlo restarts a small process, so it waits
five attempts from 250 ms to 2 s and caps the wait at 8 s. The licence gate
reads `SynthSpec` and the `ModelSpec` of every voice it declares, so a
licence cannot drift from the registry.

P1 is closed: the app lists engines from the registry, speaks through the
protocol, switches voice without restarting the process, resolves a voice in
the four surfaces that cast one, shows the Models page, and refuses an engine
or a voice the catalogue does not license. A test fails when the registry and
the manifests disagree.

What P1 unblocks: P2 can add an engine as an adapter plus a manifest, because
the process boundary, the protocol, the registry entry and the fake engine
already exist; P3 resolves voices through the same registry; the read aloud
path gets cancellation and a bounded start for free; and the models page and
the licence gate read `SynthSpec` as their source of truth.

## P2. Engine breadth

Four real engines, each with a manifest, a card, a licence row and a test.

1. sherpa-onnx TTS: already a dependency of the recogniser path, Apache-2.0,
   VITS/Piper/Matcha models, many languages, CPU. This is engine two.
2. Kokoro ONNX: Apache-2.0, strong English, small, fast on CPU. Engine three.
3. Piper multi-voice: the catalogue already has the voices; make install and
   selection real for every declared language.
4. One expressive engine behind a flag: choose on evidence (licence, CPU cost,
   language coverage), not on a headline.

For each: language validation at synthesis time (refuse with the engine name and
its supported list), a `not measured` badge until the benchmark row exists, and
a voice list in the model card.

Done when: four engines install and speak from the UI, each with a measured
benchmark row and a licence entry, and no surface assumes Piper.

### P2 status, 3 December 2026

Done on this machine:

- `registry.rs` lists four synthesis engines: Piper (GPL-3.0-or-later runtime,
  MIT voices, twenty of them), sherpa-onnx (Apache-2.0 runtime, MIT voices as
  int8 folder models for Portuguese and English, GPL-3.0 espeak-ng data) and
  Kokoro 82M (Apache-2.0 weights, MIT runtime, GPL-3.0 espeak-ng phonemes,
  English). Each carries its licence, its sidecar, its protocol version and its
  voices, and `parlo engines` prints all of it with the state of every process.
- One process per engine, keyed by engine id, each with its own restart ladder:
  `synth::speak_as(engine, text, voice, speed)` starts only the engine a voice
  belongs to and reuses it while the voice changes. The 30 s `hello` bound, the
  180 s request bound, cancellation and `bye` are the ones P1 defined.
- A voice id is the registry id, and each engine receives only the voices it
  declares, with their files and languages, through `PARLO_TTS_MODELS`. No
  surface assumes Piper: read aloud, the comparison, the model cards, the
  licence gate and `parlo engines` all read the same registry.
- Language validation names the engine and the languages it does read: asking
  Kokoro for Portuguese answers `the kokoro speech engine has no voice that
  reads pt; it reads en`.
- Every voice is installable. `setup_models.py --only voice-kokoro-en` fetches
  the two Kokoro files after checking their published digests, and
  `--only voice-sherpa-pt voice-sherpa-en` fetches each archive, verifies its
  `sha256` and unpacks it under `sherpa/`, and `--only voice-chatterbox-en`
  fetches the five Chatterbox files one by one with the same check. Manifests
  for all four engines carry
  upstream digests and sizes, and the suite fails when a declared voice has no
  manifest.
- The fourth engine ships behind `PARLO_TTS_EXPRESSIVE`. Chatterbox was chosen
  on evidence: MIT for weights and code, twenty three languages upstream with
  the built in English voice exposed here, one exaggeration number for emotion,
  3.2 GB of weights over five files, and 9.6 times real time for a 2.48 s
  sentence on this processor. StyleTTS 2 and EmotiVoice were not tried: they
  lose on licence or on the dependency they would add before reaching a
  measurement. Off is the default, `parlo engines` says so, and asking for the
  voice without the switch answers with the name of the variable.
- Measured here and published in `docs/BENCHMARKS.md`: Piper 0.050 real time in
  Portuguese, sherpa-onnx 0.291 in Portuguese and 0.215 in English, Kokoro 0.465
  in English, Chatterbox 9.6 times real time in English, each with its sentence,
  commit and hardware beside it.
- Tests: the pool hands each engine only its own voices, two engines resolve to
  two adapters, an unknown engine lists the ones in the build, voice resolution
  is checked per engine, and two real adapters speak through the Rust client
  when `PARLO_TEST_MODELS` and `PARLO_TEST_SHERPA` name installed models.

Still open in this phase:

- The emotion level travels per request since 4 December 2026: the registry
  declares which engines take one, `speak_emotional` carries it, `speak` sends
  it as a field, the adapter passes it as `exaggeration`, and an engine that
  declares none is refused by name instead of ignoring it. Still open: no
  control in the app picks it (P4 owns that interface) and what a level does to
  the delivery is not measured, because the weights are not installed here.
- Whether an 8 GB machine keeps two engines resident is unmeasured: this
  machine has no second engine installed beside Piper.
- Kokoro declares one English voice. Its 54 speakers and the languages beside
  English are P4 work.

Done on 4 December 2026 for a chapter at a time:

- The client cuts a text longer than the 4000 characters a `speak` takes after
  the last sentence that fits, falls back to the last space, never tears a
  letter, sends one request per part on the same voice and joins the audio with
  180 ms of silence. A part at a different sample rate from the ones before it
  is refused naming both rates, and a failed part names its position.
- Read aloud, dubbing, stories, audiobooks and narration inherit it through
  `speak_as`, and a text that fits is still one request.
- Proven with the fake engine: the part boundaries, the pause in the bytes, the
  word preserving fallback, an accented text, and a rate that changes. Not
  proven against real audio: no engine has its weights installed here.

Done on 4 December 2026 for the pace of a reading:

- `SynthSpec::speed` declares where an engine's pace comes from: native on
  Piper, sherpa-onnx and Kokoro, stretched by the client on Chatterbox and
  XTTS, unsupported for an engine that has neither, which none has today. A
  factor an engine cannot read is refused by name before any process starts,
  and the range is 0.5 to 2.0, checked in the same place.
- Piper's `length_scale` is the inverse of the pace, which it never was: 1.4
  used to read slower. The client now resamples for a stretched engine and
  returns the rate the audio really has, so a header never lies about the pace.
- The parts of a long text keep one pace, a stretched engine is stretched per
  part, and the 180 ms between parts stays 180 ms at the new rate. `/v1/audio/speech` takes `speed` beside `voice` and `emotion`, with `400` and `param: "speed"` for a value out of range or without a voice that names an engine.
- A request without a pace sends none, so an engine keeps the base it was set to
  in `PARLO_TTS_SPEED`; a request with one multiplies that base and clamps the
  product to the range it reads. Proven in Rust (the fake engine receives no
  `speed` when none is asked for, and 1.3 when one is) and in the Piper and
  Kokoro stubs (base alone, base times factor, a base that is not a pace reading
  at 1.0).
- Proven against stubs: the capability, the refusal, the two decimals on the
  wire, the stretch arithmetic, the three together (pace, level, 5 600
  characters), Piper's inverse length scale, Kokoro's pace, and a bad pace that
  leaves the process serving. Not measured: how any of it sounds, because no
  engine has its weights installed here.

Done on 3 December 2026 for several voices in one adapter process: the
Python cascade client speaks protocol v1 again. `parlo_cascade/tts.py` sends
`hello`/`speak` with a voice id and reads the PCM reply, where it still
expected the old `available` handshake the P1 adapter had dropped, so the
Python voice path had been dead since P1. One adapter process now declares
and holds four Piper voices at once and switches by id without a restart:
585.3 MB of resident memory for the four, 620.4 MB across the process tree,
and 22.2 s to load and speak one sentence with each. The rows are in
`docs/BENCHMARKS.md`, `model_memory.py --unit voices` reproduces them, and
`test_tts.py` covers one process with two voices.

What P2 unblocks: P3 can choose a device per engine because the registry already
carries the device list and the doctor prints it; P4 receives `voice-kokoro-en`
as the first model with a speaker list to expose; and a new engine is now an
adapter, a manifest, a catalogue row and a registry entry.

## P3. Devices

- Device detection: CPU, CUDA, ROCm, Vulkan, Metal, with the actual memory
  available, not the marketing number.
- Per-engine device preference, persisted, with a CPU fallback that is chosen
  automatically when the model fails to load.
- Memory budget: load, unload, idle delay, one model resident per device unless
  the budget allows more.
- Performance profiles: a profile is derived from the measured probe, and no
  preset is saved, so a probe before saving is dropped from this phase until
  a saved preset exists.
- `parlo doctor` reports the chosen device, the fallback reason and the budget.

Done when: a GPU machine uses the GPU, a machine without one falls back without
an error dialog, and the doctor explains both.

### P3 status, 3 December 2026

Done:

- Device detection in `crates/parlo-cli/src/devices.rs`: cuda through
  `nvidia-smi`, rocm through `rocm-smi`, metal on macOS, vulkan when only the
  loader answers, the processor always, each carrying the memory the driver
  reports. A card the operating system lists but no installed runtime reports
  stays in the report as not usable, so an AMD owner is told why instead of
  "no GPU". The probe never fails: a missing or broken command contributes no
  card. On this machine it finds an AMD Radeon RX 6500 XT marked not usable,
  and 15.9 GB of memory over 12 cores.
- `parlo doctor` prints every device, the device it picked for each synthesis
  engine with the reason, and the budget: the weight of the voice models
  against the memory available on that device. `devices::pick` is the one
  decision, in the order the plan asks for it: the setting, then a usable card
  the engine declares, then the processor with the reason (no card, or a card
  no runtime reports).
- The `profile` hint reads the same probe, so a machine's memory figure has one
  source.

Done on 3 December 2026 for the per-engine preference: `engine_devices` in the
settings holds one value per engine, the Models page offers a device beside each
engine, and `parlo doctor` prints the reason when the setting cannot be
honoured: the engine does not offer that device, no installed runtime reports
the card, or this machine has none. A value of `auto` leaves the choice to the
setting for every engine, and `check_device` refuses a value that is not a
device, naming the six it accepts.

Decided for this phase. The preset probe is gone: a profile is derived from the
measured probe, no preset is saved, and a check before saving would guard a
file that does not exist. It comes back with the first saved preset.

Blocked on P2:

- The automatic fallback when a model fails to load needs an engine that really
  runs on a card, and this build has none: the only graphics device here is one
  no installed runtime reports. The decision it will read exists
  (`devices::pick`, `Report::available`, the restart ladder), but a test with a
  fake engine would prove our own arithmetic instead of a fallback.

Done on 3 December 2026 for the memory budget: the engine pool enforces the
number the doctor prints. A resident engine carries the weight of its installed
voices, an engine idle for 30 minutes is released, and when the engine about to
start would not fit beside the residents on its device, the one used longest
ago goes first and the release is printed with the budget that caused it. A
machine whose driver reports no memory keeps its engines resident, so a missing
figure never evicts anything. `parlo doctor` states the rule under the budget it
prints for every engine. Five tests cover the decision: oldest first, as many as
the budget needs, idle release with room to spare, no figure and no release, and
an engine that fits. Not run against a real card, because this machine has none,
and not run against a live engine either: the five tests exercise the decision,
not a process being stopped.

## P4. Voice identity

The surface that makes people install a voice app instead of a dictation tool.
It comes after the engine boundary because a cloned voice is useless if the app
can only speak through one hardcoded Piper voice.

- Voice profiles: a reference (10 to 30 s), its transcript, a name, a language, a
  consent record, a licence line, a portrait (optional), created, played,
  exported as synthetic, and deleted with the profile.
- Reference validation before saving: duration, silence, clipping, sample rate,
  mono, speech ratio; a rejection names the failing check.
- Consent: a spoken or written confirmation stored with the profile; export
  carries the synthetic marker.
- Cloning engine behind the same registry as P1, with its licence and device
  requirement visible on the card. Pick by evidence, keep a permissive default.
- Design from text: a small deterministic mapper (age, gender, pace, timbre,
  accent) that produces a starting profile, plus presets, without pretending a
  model exists when it does not.
- Local gallery: profiles and presets on disk, search, favourites, preview.
  No account, no upload, no marketplace.
- Read aloud, dub, stories and audiobook all list every profile beside the
  built-in voices, and refuse a language the engine does not declare.

Done when: a person records a sample, saves a profile, hears it read a sentence
in the app, exports it marked synthetic, and deletes it, all offline.

### P4 status, 4 December 2026

Done:

- A profile is a directory, not a row: `voices/<id>/` holds `profile.json`, the
  reference re-encoded as 16 bit mono PCM, and an optional portrait. Creating,
  listing and forgetting one goes through `parlo voice record`, `parlo voice
  profiles` and `parlo voice forget`, and the profile carries its transcript, its
  licence and the consent of the person who recorded it. The sample is sealed
  and encrypted when asked, an import refuses a revoked voice, and a deletion
  takes the sample with it (`crates/parlo_core/src/voice.rs`,
  `crates/parlo-cli/src/voicefile.rs`).
- The door measures the reference instead of weighing it: one channel, 16 to
  48 kHz, 10 to 30 seconds, under 1% of samples at full scale, no gap over two
  seconds, speech in at least half of the 20 ms frames. `parlo voice check`
  prints the six numbers, and every rejection names its check and the value that
  failed. Ten tests cover the six checks, the store, a duplicate name, a
  missing consent, and a portrait that is not a picture.

- Narration exists: `parlo voice say` reads a sentence or a `--script` file
  through Pocket TTS into a wave file, behind a `narration::Engine` seam so the
  cloning path can land later without touching the call site. The audio is
  measured before it takes its name (0.5 s minimum, a peak above 0.05, a voice
  in 30% of the frames) and a rejected run leaves no file behind. Failures name
  what is missing: no interpreter with `pocket-tts`, no model for the language,
  a voice outside the catalogue, no such profile. Measured here without a
  Hugging Face login: 4.24 s of Portuguese at 24 kHz from 1.78 s of load and
  5.66 s of generation, 1.34 times real time.
- A profile is honoured for the language of the narration, and the command and
  the `.json` beside the wave record whether it cloned or why it was skipped.
- The wave carries the record inside itself: a `LIST`/`INFO` chunk between `fmt `
  and `data` with `INAM`, `ICMT` and `ISFT`, saying it is synthetic narration
  with the engine, the voice and the language, plus the profile and the skipped
  cloning when there was one. Read back on a real run with `ffprobe`, which
  reports the three tags beside `pcm_s16le 24000 Hz mono`; `ffmpeg` decodes the
  file with no error; a copied and renamed file keeps the record. The marker is
  added by `narrate` after the measurement, the bytes are measured again before
  they get the real name, and no engine or call site knows about it.

- Design from words, the part that can be honest without a design engine: age,
  gender, pace, timbre and an optional accent, each with a fixed vocabulary and
  a refusal that names the values it accepts. The mapper picks a declared voice
  for the language, turns the pace into a speed, and stores the words beside the
  pair; a language nothing reads is refused with the list of languages that are.
- `parlo voice design "Warm Ana" --language pt --age older --pace slow` keeps
  the preset in `voice-presets.json` under the data folder, `parlo voice
  presets` lists it and `parlo voice remove` drops it. A duplicate name is
  refused whatever its case, and a file that cannot be read is named instead of
  being replaced.
- The note the command prints separates what was designed from what was written
  down: the pace and the voice are real, the timbre is not, because no engine in
  this build turns words into a timbre.

Done on 4 December 2026 for cloning:

- `parlo voice say --profile "Ana"` picks the first enabled cloning engine
  that reads the profile's language. English goes through Chatterbox (MIT,
  commercial); a profile in any of the other sixteen languages goes through
  XTTS-v2 (CPML, non commercial) once `PARLO_TTS_MULTILINGUAL=1` is set and
  its terms were accepted at install time; a language no cloning engine
  reads falls back to the catalogue voice with a sentence that lists the
  languages cloning does read. The reference stays on this computer.
- The wave says what happened: `ICMT` carries the profile and the engine when
  it cloned, and `cloning=skipped` when it did not, and the `.json` beside
  the wave records the same. A cloned run is measured before it takes its
  name, like every other narration.
- Two adapters: `engines/tts-chatterbox/serve.py` turns a reference into
  `audio_prompt_path` and declares the `clone` capability, and
  `engines/tts-xtts/serve.py` is written against `TTS.api.TTS` for the
  seventeen languages, declaring its CPML licence in its `hello`.
- `setup_models.py --only voice-xtts-multi --accept-non-commercial`
  downloads the 2.1 GB of XTTS-v2 weights from `coqui/XTTS-v2` and checks
  the digest the source publishes for each file, and
  `catalog/manifests/xtts-voice-multi.json` carries those digests beside
  the CPML line.
- Covered by `engines/tts-chatterbox/test_clone.py` with a stub model, which
  proves the reference reaches the model, and by
  `engines/tts-xtts/test_serve.py` on the missing package path. Neither
  engine was run against real weights here, so both stay `not measured` in
  `docs/BENCHMARKS.md`.

Done on 4 December 2026 for the whole Kokoro catalogue:

- The fifty four speakers of Kokoro 82M, over the eight languages the model
  card gives them (American and British English, Spanish, French, Hindi,
  Italian, Japanese, Portuguese, Chinese), are catalogue rows that share the one
  model file, so the budget still counts 353.7 MB once. Each answers to its id,
  the stem of its file and the name the app shows, the first speaker of a
  language leads that language, and a speaker that does not exist is a `400`
  with `param: "voice"`.
- The adapter takes the language of the speaker per request (a to en-us, b to
  en-gb, e to es, f to fr-fr, h to hi, i to it, j to ja, p to pt-br, z to cmn),
  so an English line after a Portuguese one is spoken in English inside the same
  process.
- Proven against a stub model: registry, catalogue, the three names, the per
  language lead, the declared speaker and language, and the protocol reading two
  languages in one process. Not proven: real Kokoro audio, because neither the
  package nor the weights are installed here.

Done on 4 December 2026 for a profile read aloud:

- `/v1/audio/speech` honours `voice`: a voice the build offers, under its id,
  the stem of its file or the name the app shows, or a saved profile as
  `clone-<id>`, its id or its name. A profile is read by the cloning engine
  that takes its language, from the reference kept beside it, unsealed into a
  temporary file for the request and removed after it, and a revoked profile is
  refused by name. The eleven OpenAI voice names keep meaning the configured
  voice, and a name nothing answers to is refused with `400` and
  `param: "voice"` instead of being ignored.
- The engine pool keeps the voice set it declared with each process and restarts
  one whose set changed, which is what lets a catalogue voice and a profile
  alternate without `unknown_voice`.
- Covered by the set decision in `synth.rs`, the name resolution in `voice.rs`
  and the refusal in the route suite. Not measured: a real cloned read aloud,
  because no cloning engine has its weights here.

Still open in this phase:

- No quality number and no real run for a cloned voice: the wiring is covered
  by a stub, and the first run on a machine with the weights is the
  measurement. It stays `not measured` until then.
- The clone surface is the Cloning tab under Voice, which picks a saved voice,
  plays its sample, reads a script and hands back the clip, plus `parlo voice say
  --profile`, `parlo voice setup`, `parlo voice switch` and `POST /voice/clone`;
  the download reports its bytes and resumes where it stopped, and the reference
  can be recorded or uploaded in the tab, with its length and level checked first.
  A stopped weights download is now canceled and resumed from the byte it
  reached, and the tab keeps the clips it made across reloads. What it still
  lacks is a consent recording for a third party's voice, an engine-chosen window
  inside a long reference (Parlo keeps the first thirty seconds), and a way to
  point the clone at weights the user already has.
- Done on 5 December 2026 for a design engine, two of them:

- `voxcpm` (VoxCPM2) and `cosyvoice` (CosyVoice-300M-Instruct) declare the
  `design` capability in the registry and in the protocol: a `speak` carries a
  `design` description instead of a voice id, the engine builds the voice from
  it, and the client checks the capability before the process starts. Both are
  Apache-2.0 on weights and runtime, which is the difference that matters against
  the reference's default design engine: its OmniVoice weights are CC-BY-NC, so
  a voice designed there cannot be sold. Both are off until
  `PARLO_TTS_DESIGN=1`.
- The adapters are `engines/tts-voxcpm/serve.py` and
  `engines/tts-cosyvoice/serve.py`, each refusing a `speak` with no description
  by name, and each proven against a stub model that records what it was asked
  for: the description reaches VoxCPM2 as `(description)text`, and reaches
  CosyVoice as the instruction beside the pace. Neither was run against real
  weights here, so both stay `not measured` in `docs/BENCHMARKS.md`.
- `POST /v1/audio/speech` carries the OpenAI `instructions` field to them.
- A preset is now the words, not only the voice that stands in for them:
  `design::Words` turns the four axes and the accent into one sentence
  ("An older, warm, mid-pitched voice, speaking European Portuguese at a steady
  pace, with a lisbon accent."), the preset carries it as `instruction`, a file
  written before the engines existed gains it when it is read, and
  `--instruction` writes free words of its own up to 600 characters, which is
  the reference's free description. `parlo voice design` prints the sentence it
  will send and whether an engine here can render it; `--say "uma frase" --out
  fala.wav` reads the text through that engine and writes a wave beside a record
  of the words, the engine, the licence and the measured seconds, rate and peak.
  With no design engine on, the render is refused by name with
  `PARLO_TTS_DESIGN=1`, the two Apache-2.0 engines and nothing written; that
  refusal is what this machine exercises, because no weights are installed here,
  so a designed wave stays `not measured`.
- The user's end of it exists: the **Design** tab under Voice lists the presets
  with their sentence, takes free words, sends text and instruction to
  `POST /voice/design`, and plays the wave beside the engine, the seconds and
  the sample rate. `GET /voice/design` carries the presets, the two engines and
  their state. With no design engine on, the refusal names both engines and
  `PARLO_TTS_DESIGN=1` in a block of its own, and the button beside it reads the
  text with the voice whose weights are already installed — on this machine
  Piper, `voice-br`, 3.07 s at 22050 Hz through the page, played to the end in
  the browser. That run is the whole loop, measured from the page and not from a
  unit test; a **designed** wave is still `not measured`, because no design
  weights are installed here.
- The numbers exist too: `parlo eval` with no `--run` reads a fixed corpus
  aloud, hands every wave back to the recogniser, and writes the run file. On
  this machine, 5 December 2026: **0.111** and **0.172** mean word error rate
  in Portuguese over two takes and **0.014** in English through parakeet,
  synthesis at **0.38x to 0.50x** real time and recognition at **0.13x to
  0.16x** once warm, with the first sentence carrying the engine start. The measurements are in
  `docs/eval/runs/2026-12-05-corpus-v2-live*.json`, one line per sentence, so a
  claim about the voice or the ear can be checked instead of believed.
- There is a speech engine of our own, `native`, in `engines/tts-native`: rules
  and resonance, Apache-2.0, no weights, nothing to download, two voices
  (`voice-native-pt`, `voice-native-en`), eleven tests over its protocol. What
  it measures is the honest part — **word error rate 1.000**, an empty
  transcript for every sentence, so it is a floor that always speaks and not a
  voice to choose. Closing that gap needs a model trained on recorded speech
  with permissive data, which this project does not have yet; the harness that
  would measure it the day it exists is `parlo eval`.

The seed, the divergence flag and the locked take the reference keeps around
  a design: they mean nothing until an engine renders a design, so they wait
  for it.
- The gallery: search, favourites and a preview beside the built-in voices, and
  every surface listing a preset.

## P5. Dubbing depth

Parlo already has cast, five timing modes, background keep, QC and retry. What
is missing is the part that decides whether a dub sounds professional.

1. Stems: a real separator (4-stem class) instead of the centre/side trick, with
   a fallback that says why it fell back, and a mono source handled honestly.
2. Retiming: slow the video to fit the speech (bounded), not only speed the
   audio; absorb drift over a long timeline.
3. Second pass: re-recognise the dubbed audio to correct subtitle timings, and
   surface the measured drift per line.
4. Subtitles: styles, dual language, burn-in, and an ASS/karaoke export.
5. Takes: keep more than one render per line, audition them side by side, pick
   one, and re-render only what changed.
6. Translation channels: more than one local engine family (NMT, glossary, a
   translate-reflect-adapt pass) and an OpenAI-compatible endpoint the user
   configures with their own key and model, with the channel named in the
   project and in the export report. The project ships no key and pays for no
   call.
7. Recovery: checkpoints per stage, resume after a crash, a project that can be
   forked before a risky edit, and a mirror delivery option.
8. Scale evidence: one long file (15 minutes or more) rendered end to end, with
   the numbers recorded.

Done when: a long video is dubbed with separated music, fitted timing, styled
subtitles and a second-pass timing check, and the run survives a kill and resume.

### P5 status, 3 December 2026

Done on this machine:

- Stems: `--keep-background` runs `python -m demucs --two-stems vocals -n
  htdemucs` when `demucs` is installed, so the background is the `no_vocals`
  stem of a 4-stem model instead of the centre/side trick. Detection is
  `importlib.util.find_spec`, so a machine without the separator dubs as
  before. The run is bounded at `max(120 s, 6 s per source second)` capped at
  1800 s. Failures, timeouts and a missing separator fall back to the centre
  cut and then to ducking, and the report's `separation_note` names the reason.
  Mono is detected with `ffprobe`, and without a separator a mono source says
  so instead of pretending a centre cut happened.
- Measured: the committed 5.85 s stereo fixture through `demucs` 4.1.0 on the
  CPU took 9.6 s warm; the kept background correlates 0.01 with the voice
  fixture and the separated stem 0.99. The rows are in `docs/BENCHMARKS.md`.
- Licence: the separator's code is MIT, but the weights are not, and the
  maintainer states they are for scientific purposes only. The row in
  `docs/MODEL_LICENSES.md` is marked non-commercial, Parlo ships neither code
  nor weights, and nothing downloads them unless the user installs `demucs`.

Done on 5 December 2026 for retiming and the timing pass:

- `crates/parlo-cli/src/retime.rs` fits every rendered line to the slot the
  timeline gives it with a pace change (ffmpeg `atempo`, chained outside what one
  filter reads), so the cadence and the pitch stay; a second pass measures what
  the first left and closes it. The fitted lines are joined at the samples their
  slots start on, and the picture is kept with the track, cut where the timeline
  ends or holding its last frame when it was shorter. The picture is re-encoded,
  because a copied stream stopped at the packet it reached and made a 2 s timeline
  come out at 2.2 s.
- The dub report carries a `retime` block: the timeline's length, whether there
  is a picture, and per line the slot, the audio the line arrived with, the
  residual drift, the policy (`natural`, `speed`, `stretch`, `hold`) and the pace
  factor. `dub::run` adds it after the engine answers, so the command and the API
  both hand it back.
- A line that still misses the 40 ms tolerance after the correction pass, or
  that would need more than 2.5 times its own pace and stop sounding like a
  person, fails the render with the line, the drift and the tolerance in the
  sentence, instead of leaving a quiet gap in the mix.
- Measured on this machine with synthetic fixtures generated in the tests
  (ffmpeg 9.0.2): a 1300 ms line in a 1000 ms slot came back at a 1.300x pace
  with a residual of +2 ms; an 800 ms line in a 1000 ms slot came back at 0.800x
  with -6 ms; the 440 Hz tone of the first line stayed at 440 Hz, which is what
  proves the pace change was not a resample; and a 2.000 s timeline over a
  3 s picture gave a 2.000 s file that still carries its picture.
- Not measured: real speech (no engine weights here), a 15-minute file, and the
  picture being slowed instead of the audio being fitted.

Not done yet in this phase:

- Slowing the picture itself to fit the speech: the fit is on the audio and the
  picture is cut or held, so a picture that must stretch is still open.
- A second **recognition** pass over the dubbed audio to correct subtitle timings
  from what was actually said: the pass here measures the synthesised timing, not
  a fresh transcript.
- The extra translation channels, per-stage checkpoints and resume after a kill,
  and the 15-minute end-to-end run. All of them are `not measured` and none is
  claimed here.
- 4 of 8 bullets remain; the lane's acceptance line is not true yet.

## P6. Dictation depth

Can run beside P1 to P3. This is the product's core, so it is never blocked by
engine work.

- Cleanup: the deterministic rules as the floor, with the sentence they
  changed shown beside the text so a person can see what was cleaned. A model
  cleaner runs only on the endpoint and key the user brings, and the app says
  which one answered.
- Echo: cancel the far end so dictation works while audio plays, with a switch
  and a measured result.
- Captures: replay, re-transcribe, refine and compare a past capture, not only
  read it.
- Per-program profiles: formatting and punctuation per application, applied
  before insertion, with a visible indicator.
- Insertion: verify end to end on Windows for the three common cases (editor,
  browser field, chat box), and undo the last insertion from the app.
- Text commands: "new line", "comma", "delete that", bounded and documented.

Done when: a person dictates into three programs, with music playing, and every
result lands at the cursor, is undoable, and is honest about what was cleaned.

### P6 status, 3 December 2026

- A build carries the digests of the weights it installs, and enforces them.
  `scripts/catalog_hashes.py` turns the 70 pinned `sha256`/`bytes` entries in
  `catalog/manifests` into `catalog/hashes.json`, which the binary embeds and
  `scripts/catalog_hashes.py --check` keeps current. `parlo models verify` asks
  the catalogue first for every file on disk: a digest or a length that
  disagrees is removed and the command fails naming what the manifest said,
  then the receipt comparison still runs. The installer takes a pin from the
  catalogue when its script has none (`known`), so Kokoro and Chatterbox
  downloads are checked against the manifests rather than a hand written tuple.
  Proven by tests: the catalogue parses and every pin is 64 hex with a length,
  a matching file passes, a wrong digest or length is refused, an unpinned name
  is silent, `reject` deletes the file, the generated catalogue is current and
  every manifest digest appears in it, and a download that disagrees with a pin
  exits with "digest" leaving neither target nor `.part`. Not proven here: a
  real multi-gigabyte download and a verify over a folder of real weights, since
  this machine has neither.
- The release notes of a new version are shown once, in the app. `GET /update`
  now carries `release_notes` (the release body), `notes_url` and `unseen`;
  `update::whats_new` owes them only when the feed's newest release is the
  version on disk, the body is not blank and the version was not dismissed.
  `POST /update/seen` stores `whats_new_seen` in the config, and the Updates
  section shows a "What changed" row with up to eight note lines and a "Got it"
  button in the same style as the other Apply buttons, in all 21 locales. Proven
  by test: the owed/not owed rule for seen, unseen, feed ahead and blank body,
  the config round trip, and the route table now covering the new token route.
  Proven live: `POST /update/seen` answered `{"seen":"0.3.0"}`, wrote the key and
  answered 401 without the token. Not proven here: the panel itself in a
  browser, and a real update whose tag equals the running build.

- A build carries the digests of the weights it installs, and enforces them.
  `scripts/catalog_hashes.py` turns the 70 pinned `sha256`/`bytes` entries in
  `catalog/manifests` into `catalog/hashes.json`, which the binary embeds and
  `scripts/catalog_hashes.py --check` keeps current. `parlo models verify` asks
  the catalogue first for every file on disk: a digest or a length that
  disagrees is removed and the command fails naming what the manifest said,
  then the receipt comparison still runs. The installer takes a pin from the
  catalogue when its script has none (`known`), so Kokoro and Chatterbox
  downloads are checked against the manifests rather than a hand written tuple.
  Proven by tests: the catalogue parses and every pin is 64 hex with a length,
  a matching file passes, a wrong digest or length is refused, an unpinned name
  is silent, `reject` deletes the file, the generated catalogue is current and
  every manifest digest appears in it, and a download that disagrees with a pin
  exits with "digest" leaving neither target nor `.part`. Not proven here: a
  real multi-gigabyte download and a verify over a folder of real weights, since
  this machine has neither.
- The release notes of a new version are shown once, in the app. `GET /update`
  now carries `release_notes` (the release body), `notes_url` and `unseen`;
  `update::whats_new` owes them only when the feed's newest release is the
  version on disk, the body is not blank and the version was not dismissed.
  `POST /update/seen` stores `whats_new_seen` in the config, and the Updates
  section shows a "What changed" row with up to eight note lines and a "Got it"
  button in the same style as the other Apply buttons, in all 21 locales. Proven
  by test: the owed/not owed rule for seen, unseen, feed ahead and blank body,
  the config round trip, and the route table now covering the new token route.
  Proven live: `POST /update/seen` answered `{"seen":"0.3.0"}`, wrote the key and
  answered 401 without the token. Not proven here: the panel itself in a
  browser, and a real update whose tag equals the running build.

- A dictation can choose its microphone, and the microphone can stay open,
  added on 4 December 2026. `microphone` (config, `parlo config --microphone`,
  the Microphone panel) picks the device for the whole app and a profile's
  `input` picks one per program; empty is the system default and `Default` or
  `auto` clear it. The name is trimmed, capped at 120 characters and refuses
  control characters. The island resolves the name in `enumerateDevices` and,
  when the device is gone, says so in one sentence and uses the default.
  `always_on` (config, `parlo config --always-on on|off`, "Always listening")
  opens the microphone when the island loads and keeps one streaming session
  open, with the engine's VAD closing each utterance and the island writing the
  finished text as it goes. A watchdog flushes the utterance in flight through
  `/listen/stream-end` when audio stops for 2.5 s, which is what sleep and a
  closing lid look like from the page, then reopens the device by name. Proven
  by tests: the defaults, the JSON round trip, the profile `input`, the name
  check and its two refusals. Proven live: `GET /settings` answered empty and
  off, `POST /settings` stored and read back a name with `always_on`, a tab in
  the name was refused with 400 and the sentence, and `POST /profiles` stored
  `input: Headset Mic`. Not proven here: real AirPods, a real headset and a
  real lid close; the island's device lookup and sleep watchdog were written
  and syntax checked but not run in a browser, and
  `docs/plan/notes/devices.md` says exactly that.

- The person's own instructions reach the cleanup model, added on 4 December
  2026. `intelligence.prompt` is empty by default and at most six hundred
  characters, set from Settings > The model that tidies your words under
  "Instructions for the model", kept in `config.json` and read through
  `PARLO_INTELLIGENCE_PROMPT` for one run. The engine puts it inside the system
  prompt just before the JSON answer line and below the fixed rules, so it
  changes style and never removes the guard: `validate` still refuses invented
  numbers or names, dropped sentences and free-form answers. Empty sends the
  old prompt word for word. Two Rust tests hold the length and the control
  characters, four Python tests hold the payload, the plain default, the cut
  and the environment, and `POST /intelligence` here saved, read back, refused
  601 characters and cleared the field. Not run: a real provider, because no
  key is configured on this machine.

- A dictation can be written in another language, added on 4 December 2026.
  One `write` value holds the choice (empty is as spoken), set by `parlo config
  --write pt|off`, `POST /settings`, the per-program `Write in` in Settings >
  Programs, and by the Translation box for the pair's other language. The reply
  carries `text`, `translation`, `note` and `write`, and the history keeps both
  texts. The engine loads an Argos pair from `PARLO_MT_PACKS_DIR`, `<models>/mt`,
  `%APPDATA%/argos-translate/packages` or `~/.local/share/argos-translate/packages`,
  caches three translators, and logs `translation: on, en to pt` when one
  starts and `translation: off, because ...; the words stay as spoken` when
  there is none or it fails. A named language without a pack is refused with
  400 and the pair; an inherited pair without a pack stays as spoken with a
  note and the words intact; a pack that exists but does not load is retried
  without translation. Seen here: a three second English recording answered
  `The 8 o'clock train leaves from platform 3.` with `O comboio das 8 horas
  parte da plataforma 3.` in 574 ms, the same recording without translation
  answered the English text and an empty translation, and an empty packs folder
  kept the words with `translation: off, because no translation model for
  en->pt` in the log. `docs/plan/notes/translation.md` records why the pairs
  Argos ships were kept instead of Handy's English-only Whisper task or
  VoiceStudio's NLLB, and what was only read rather than run.

Done:

- A long recording is read in blocks, added on 4 December 2026: past `chunk`
  seconds (ten by default, `0` for one piece, at most 60),
  `crates/parlo-cli/src/chunk.rs` cuts the audio in the longest quiet run of
  the last eight seconds of each block and joins the texts with a tail of
  repeated words removed, and the reply carries `chunks`. The length came from
  a measurement: the parakeet recogniser loses most of a block past about
  fifteen seconds (43 to 59 words of 105 for 30 s, 54 to 84 for 20 s, 94 to 118
  for 6 to 14 s), so ten is the default. A three minute Portuguese take of
  twenty distinct sentences four times came back as 31 blocks with all 80
  sentences in order and `language: pt`, the English take as 24 blocks with all
  80 and `language: en`, and a ten second recording still comes back as one
  block.

- A dictation finds its own language, added on 4 December 2026: with
  `auto_language` on, `POST /dictate` transcribes the first ten seconds, scores
  the function words and letters of each preferred language in
  `crates/parlo-cli/src/language.rs`, and reads the rest with the guess as the
  source, switching the engine pair for that request only. The preferred list
  (`languages`) and the switch are saved from Settings › Languages and by
  `parlo config`, shown by `GET /settings`, and `x-parlo-language` overrides
  them for one request. Three Portuguese piper recordings came back
  `language: pt` with no translation while the pair stayed English to
  Portuguese, three English ones came back `language: en` and translated, and
  the same Portuguese take with `x-parlo-language: en` answered `language: en`.
  The guess reads words, so a short sentence without a function word falls
  back to the configured language; the languages it separates are English,
  Portuguese, Spanish, French, German, Italian and Dutch.

- Cleanup is a fixed floor in `crates/parlo-cli/src/cleanup.rs`, added on
  3 December 2026: hesitations (language-specific, so `um` stays a word in
  Portuguese), English stutters on short function words only, `i` to `I`,
  shouting, doubled and trailing spaces, a space before punctuation (French
  keeps its own), and the closing sentence. It runs on every final transcript
  after the text commands, the snippets, the style and the refinement, records
  every change with its rule and the words around it, and the reply carries
  the list so the island says what it cleaned beside the sentence.
  `a_clean_sentence_is_left_alone_and_the_second_pass_changes_nothing` keeps
  a second run from moving text that is already clean.
- Text commands already exist in `commands.rs` for English, Portuguese,
  Spanish, French and German, are bounded to three words per phrase, and run
  before the cleanup. `docs/plan/notes/dictation.md` documents them.
- Echo: the dictation stream cancels the echo of the far end while audio
  plays. The stream accepts `?aec=1`; every binary frame then carries a
  1-byte tag (0x01 for the playback, anything else for the microphone), the
  microphone frames are cleaned before they reach the pipeline, a far end
  older than 250 ms is passed through, and double talk freezes the
  adaptation. The end of the stream reports the measured result:
  `aec.frames` and `aec.double_talk`. `crates/parlo-core/src/aec.rs` holds
  the canceller and the websocket test covers the switch and the counters.
- The cleaner is a hook the person owns, done on 3 December 2026: an executable
  at `parlo/hooks/transcription`, or the command in `PARLO_CLEAN_HOOK`, reads
  the final text on its input and what it writes lands, minus one trailing
  newline. Thirty seconds is the limit, an empty output pastes nothing, a hook
  that fails or runs past it leaves the text the rules left, and the change is
  recorded beside the others as `hook`.   Five tests cover the rewrite, a failing
  hook, an empty output, a hook killed at the limit, and no hook at all. No key
  and no account take part.
- Captures are opt-in and sealed, done on 3 December 2026: `x-parlo-capture: on`
  on a dictation keeps its 16 kHz mono samples, sealed with
  `parlo_core::crypto::seal` (the same seal the pending recovery uses) in
  `parlo/captures/<id>.pcm` under the data folder; nothing is written when
  the switch is off, and a platform without the seal refuses and says so
  instead of writing plain audio. `GET /history/captures` lists what still has
  audio, `POST /history/retranscribe` runs the stored samples through the same
  pipeline and answers with the text before and after and whether it changed,
  and `POST /history/compare` judges an edit without the engine. A capture
  without audio is refused with a sentence, and deleting or clearing a
  dictation removes its audio. Eight capture tests live in `captures.rs`:
  seven run on Windows, where the seal exists, and five elsewhere. A route
  test covers the list, the comparison and the refusal on every platform, and
  another proves the whole store, re-transcribe, compare and delete flow over
  HTTP on Windows through   the recording engine the suite already uses;
  `cargo test -p parlo-cli` runs 642 tests here. No model is installed in
  the suite, so the parakeet path itself is not exercised without one.

- Per-program profiles, done on 3 December 2026: a profile carries the
  program, the style, the language it writes in and the punctuation
  (`auto` or `off`); `POST /profiles` refuses anything else with a sentence
  that names both, and `GET /profiles` lists it beside the style and the
  language. The program of the window in front picks the profile and its
  punctuation shapes the final text before insertion: `off` keeps the case
  and the end exactly as spoken, `auto` capitalises and closes the sentence.
  The reply carries the profile that applied (`app`, `style`, `write`,
  `punctuation`) and the island shows it under the sentence beside what was
  cleaned. Two settings tests and one cleanup test cover the profile, the
  island test reads the overlay, and the dictation route test asserts it in
  the reply; the whole workspace holds 827 tests here.

Done on 4 December 2026 for a portable copy: a file named `parlo.portable`
beside the executable makes `data_root` answer `parlo-data` in that folder, so
settings, models, history and captures never reach the home folder and the
stick holds one whole copy. `parlo doctor` prints `portable` beside the data
folder it chose. Seen here: a copy of the binary with the marker wrote its
session log into `parlo-data` next to itself, and `doctor` named that folder.

Password fields are refused, done on 4 December 2026. Windows has no Secure
Event Input, so `crates/parlo-cli/src/secure.rs` reads `ES_PASSWORD` from the
style of the focused window and falls back to `UIA_IsPassword` from UI
Automation, cached for 500 ms per foreground window; `GET /state` carries
`secure`, and `POST /dictate/begin`, `/insert`, `/reinsert` and the live
update answer 409 with one sentence instead of writing. The island shows that
sentence, disables the record button and polls `/state` every two seconds, and
the string is in all twenty one locales. Seen here with an `ES_PASSWORD` edit
window in front: `/state` answered `secure: true` and both writing routes
answered 409 with the sentence, while a plain window in front wrote as before.
The UI Automation half is unverified here, since the probes that could come
forward answer `E_INVALIDARG` for that property.

Speech inference asks the machine which backend to use, done on 4 December 2026.
`crates/parlo-cli/src/inference.rs` reads the report of `devices.rs` and the new
`inference` setting and answers `cuda`, `directml`, `vulkan` or `cpu`, then sets
`PARLO_CASCADE_DEVICE` for the engine and prints one line with the reason;
`auto` takes CUDA from an NVIDIA card, DirectML on Windows and Vulkan elsewhere
for any other card, and the processor when there is none. Cargo features
`gpu-cuda`, `gpu-directml`, `gpu-vulkan` and `gpu` decide what a build may ask
for, so an ordinary build answers the processor and names the missing backend in
the reason. The sidecar asks `sherpa-onnx` for the provider (parakeet) or
`faster-whisper` for the device (whisper), refuses a backend the recogniser has
no provider for, and falls back to the processor with one line when a provider
does not open. Twelve tests in `inference.rs` cover NVIDIA, AMD, no card, an
unknown vendor, a card the driver does not report usable, each override and a
build without the features, and eight in `engines/cascade/tests/test_inference.py`
cover the request, the refusal and the fallback with a fake recogniser. Seen here:
`parlo doctor` answered `cpu` with the reason under a `--inference cuda`
override, and a real dictation read on the processor with `inference: cpu for
parakeet because ...` in the log. Not seen: a run on a real card, because this
machine's Radeon is listed by Windows and no installed runtime reports it usable.

Speech detection is chosen and says what it did, done on 4 December 2026.
`engines/cascade/parlo_cascade/vad.py` holds the Silero gate (512-sample frames
with 64 of context, recurrent state, threshold 0.5, gaps under 320 ms joined,
longest utterance kept, 128 ms pad), the volume gate that was already there and
an off switch, behind one `trim`. The engine opens it once, on the first
transcription, and prints one line: `vad: silero, reading
silero_vad_v6.onnx` or `vad: energy, because ...`. The model is found in
`PARLO_VAD_MODEL`, the models folder or inside `faster-whisper`; a missing,
damaged or unknown gate falls back to the volume trim and the words still come
back. `vad` is in the config, `parlo config --vad`, `POST /settings` and
Settings › Speech detection, and a change rebuilds the engine instead of
waiting for a restart. Seen here: a 5.98 s clip with 1.5 s of silence on each
side kept 3.01 s through Silero and 3.20 s through the volume gate, a dictation
through `POST /dictate` returned the sentence with `vad: silero` in the log,
the same dictation fell back to `vad: energy` with the reason when the model
path did not exist, and switching to `energy` in the app answered the next
dictation with `vad: energy`. Fifteen tests in `engines/cascade/tests/test_vad.py`
hold the span, the joining and every fallback. Still open: the 2% difference
with background music the plan asks for, because no such recording exists here.

Done on 4 December 2026 for a recording instead of a microphone: Home
carries a drop card that takes an audio or video file, dropped on it or picked
from disk, decodes it in the page to 16 kHz mono, sends it through the same
`/dictate` pipeline with `x-parlo-source: file`, shows the sentence in a read
only box with a copy button, and keeps it in the history with `file` as its
origin. The file is read in the same blocks as a long dictation, up to thirty
minutes of audio, and a longer one is refused with that number rather than
trimmed. Verified here against the running app:
`engines/tts-piper` spoke an English sentence, the file was dropped on the
page, `O Parlow escreve a frase.` appeared in the box, the history line reads
`mode: file`, and a source other than `dictate` or `file` answers 400. The
five new strings are in all twenty one locales, and the locale guard passes.

Done on 4 December 2026 for the end of a sentence: `trailing_space` leaves one
space after the inserted text and `submit` presses Enter once it lands, both
saved from Settings › How dictation runs, `parlo config --trailing-space` and
`--submit`, and `POST /settings`, and both reported by `/insert` as `sent` and
a sentence when Enter is refused. `finish::compose` is the whole decision and
five unit tests hold it; Enter goes through the same per-platform typing code,
and a password field is checked again before it fires. Not run here: a real
insertion with Enter, because that writes into whatever window is in front.
The reference's choice of chord is not copied: Parlo ships Enter only and says
so in `docs/plan/notes/dictation.md`.

Still open in this phase: insertion verified on Windows from the suite.

### P6 status, 5 December 2026

- The dictation switches the reference had and Parlo did not are settings now,
  not constants: silencing the speakers while the microphone is open, a hold
  threshold with a tap that keeps recording, typing against pasting, opening
  hidden with the sign-in entry, and a list of extra words to drop.
  `mute.rs` swallows the sound through `IAudioEndpointVolume` and restores the
  flag and the level from a `Drop` guard, so a recording that dies still puts
  the speakers back; other platforms answer with a stub instead of pretending.
  The island reads the threshold from the config into an atomic, so a change
  reaches the hook without a restart. `insert_mode` chooses `paste`, which
  copies first and sends the chord, for polish and live text it keeps typing.
  `fillers` takes up to 50 words or phrases, 40 characters each, refused when
  they carry control characters, and each one is dropped as `rule: "filler"`.
  `GET/POST /autostart` tells the panel whether the sign-in entry exists.
  Proven by tests: the tap rule under and over the threshold, a named word and
  a named phrase dropped whole, an empty list changing nothing, the config
  round trip, and the route table covering `/autostart` in both directions.
  Not proven here: that the speakers really come back, which needs sound
  playing on this machine, and the key injection or paste into another window.

## P7. Creation surfaces

- Stories: a real timeline (cast, per-line voice, pacing, music bed), not a fixed
  three-voice list; chapter markers; preview per scene.
- Audiobook: import TXT, Markdown, PDF and EPUB (OCR when scanned), chapter
  detection, per-chapter voice, M4B with tags and cover, resume on a long book.
- Workflows: a small local recipe runner (audio to transcript, change voice,
  normalise, batch narration) with "needs setup" states instead of silent
  failures.
- Tools: vocal isolation, watermark, voice conversion, trim and normalise, each
  as a page with one job.

Done when: a book and a short story are produced end to end from the app, and a
recipe can be saved and run twice with the same result.

### P7 status, 3 December 2026

Done:

- Workflows are a local recipe runner in
  `crates/parlo-cli/src/workflow.rs`, added on 3 December 2026: a recipe is a
  name and a list of steps beside it, each step is `normalise`, `transcribe`
  or `batch`, and `parlo workflow check <recipe.json>` refuses a bad recipe
  by naming the step and what it needs: a name, at least one step, a known
  kind, an input for a source step, a folder and a source step for a batch,
  and a suffix that starts with a dot. `parlo workflow run` runs the steps
  beside the recipe, prints one line per step as `done`, `needs setup` or
  `failed`, then the counts, and a run that is not all `done` ends with the
  first problem and a non zero exit. A normalise step writes the wave at the
  measured peak of 0.89 through `parlo_core::gain::normalize`, a transcribe
  step writes `<name>.txt` with the text and its word count through the
  engine the app installs, and a batch repeats one source step over every
  `*.wav` in a folder in name order. A transcription that cannot run says
  what is missing: the engine's own message lands as `needs setup` instead
  of an empty file. Seven tests cover the refusals, the measured peak, the
  text and the three states, the batch order, a missing folder, and the
  command itself; `docs/plan/notes/workflows.md` records the design.

Still open in this phase: stories, the audiobook import, and the tool pages.

### P7 status, 5 December 2026, second pass

Done:

- A reading streams over `/v1/audio/speech` with `stream: true`: chunked
  transfer, a wave header with placeholder sizes, one chunk per part of the
  text, and the same `speak_each` that the buffered path collects into a whole
  file. A saved profile answers in one piece, because the cloning engine has no
  part boundary to hand over.
- An ElevenLabs shaped surface (`/v1/voices`, `/v1/models`,
  `/v1/text-to-speech/{voice_id}`), three media verbs (`/media/trim`,
  `/media/normalise`, `/media/convert`) and a `provenance.json` beside every file
  they write, marked as generated and hashed, with no network involved.
- Projects as one `.parlo` file per project: files are remembered by path and
  sha256, a check names what is missing or changed, and an export copies the
  files beside the manifest. `/mcp/tools` lists the agent tools as plain JSON for
  discovery.

Done on 5 December 2026 for the book a person already has:
`crates/parlo-cli/src/manuscript.rs` reads txt, markdown, EPUB and text PDF, and
`story::import` uses it, so the CLI and the import route take a book without a
conversion step first. The EPUB is read from its central directory, its pages in
the order the package's spine lists them, its headings become the `#` lines
`story::parse` turns into chapters, and its scripts and styles are dropped. The
PDF has each content stream inflated and the text its operators draw extracted,
with a negative kerning inside a `TJ` array read as a word gap. A scanned PDF is
refused with the word OCR, never guessed at, and an EPUB with no page text is
refused too. Six tests cover the spine order against archive order, the heading
that becomes a chapter, the PDF lines, both refusals and an unknown container.
Not measured: a real published book, because no EPUB or PDF from a store was read
on this machine.

Done on 5 December 2026 for the cast line by line: a story line carries an
optional `voice`, any voice the speaker's engine declares, and the render sends
that stem instead of the character's, so one sentence can be read by another
voice of the same engine without a second character. A voice the engine does not
declare is refused with the engine, the voice and the line in the sentence. Two
tests cover the line's own voice winning over the character's and the refusal.
Still open for the cast: a line cannot yet choose a different **engine**, because
a batch render is one engine per run.

Still open in this phase: the tool pages in the app, and the isolation and
diarization surfaces.

## P8. Distribution

Installing and updating without a certificate authority or a store fee.

- One installer per platform, the one the project already builds, with a
  checksum and a provenance record on every release.
- Update channels: stable and beta, the release notes beside the button, and a
  version that always matches the tag.
- Install smokes in CI: install, first sound, update, uninstall, on each OS.

Done when: a person installs from the release page, updates from inside the app,
and the checksum in the release matches the file.

### P8 status, 3 December 2026, code half

Done on this machine:

- The update channel is `stable` or `beta`. A beta copy follows every
  prerelease and a stable copy never jumps to one; the old `preview` value is
  read as `beta`, so a settings file written before this change keeps working.
  The release notes link sits beside the install button, and the version the
  app reports is the manifest version.
- The release workflow now refuses a tag whose number does not match
  `Cargo.toml`, refuses a release with no `docs/releases/vX.Y.Z.md`, and
  refuses notes without a `Measured` section, before anything is built. A test
  in the suite refuses a version without its notes file.
- `.github/workflows/smoke.yml` installs the published build on Windows, macOS
  and Linux, runs `parlo --version`, writes a first sound with `parlo demo`
  without a microphone or a model, reads the release feed with
  `parlo update --check`, and runs `parlo uninstall` from a copy outside the
  install directory, then fails if the directory is still there.

Blocked, and the owner's act: publishing the release, tagging it, signing it and
running the smoke job against a real release. Nothing here tags, bumps or
publishes a version.

## P9. Quality

Runs continuously, gates every release.

- Evaluation harness: WER per recogniser, speaker similarity per clone, MOS or a
  defensible proxy per synthesiser, drift per dub line. A fixed corpus, versioned.
- Diagnostics: one bundle (logs, versions, devices, model states, last errors)
  that a person can attach to an issue, with audio and text excluded by default.
- Logs page in the app, bounded, with a copy button.
- UI sweeps: every route at two widths, keyboard-only pass, focus order,
  contrast, no console error.
- Docs drift: a check that fails when a feature, engine or voice is in the code
  and not in the docs, and the reverse.

Done on 3 December 2026 for the engine half of docs drift: three tests in
`registry.rs` compare the code with the documents. Every engine in the registry
must be named in `docs/ENGINES.md`, carry a row in `docs/BENCHMARKS.md` and
point at a sidecar folder that exists; every adapter `docs/ENGINES.md` names
must be an engine the registry declares. The comparison is case insensitive,
because the documents write an engine as a name. The rule is deliberately not
triggered by a folder alone: an adapter being written has no registry entry yet,
and a check that reddens the build for a half-added engine would only teach
people to ignore it. A check over `docs/LICENSES.md` was written and dropped,
because that file is generated by `tools/licenses.py` and CI refuses a hand
edit; the per engine licence row is held by the licence gate and the doctor.
The matcher was seen to fail before it was seen to pass: a synthetic document
naming `engines/tts-ghost` is found, and no engine declares it.

Done on 3 December 2026 for features, voices and licences:
`docs/FEATURES.md` is the checked inventory, and
`crates/parlo-cli/src/drift.rs` compares it with the registry in both
directions: every feature with the models that serve it, every synthesis engine
with its licence and voices, every pipeline with its licence, and every voice
model with its licence. `docs/ENGINES.md` gained a table of the four synthesis
engines, and the test compares the licence cell of that table and of the
pipeline table with the code. `README.md`, `docs/ENGINES.md` and
`docs/LICENSES.md` are read for the engine and pipeline they name: any licence
term in that row or clause that the code does not give the named engine fails
the build, which is the check the old name comparison could not make. The root
`LICENSES.md` is not read, and the reason is written in `docs/FEATURES.md`: it
is generated by `tools/licenses.py index` and CI refuses a hand edit, so the
generator is its own check. The matcher was seen to fail before it was seen to
pass: a table row and a sentence that give `echo` MIT are both reported.

Still open for docs drift: whether a document promises a capability the code no
longer has. The inventory lists what exists, not what the prose claims.
- Locales: keep every locale complete as surfaces grow; the test that fails on
  a missing key stays.

Done on 3 December 2026 for the locale guard: the check existed and could not
fail. It compared every language against `strings()`, which starts from English
and lays the translation on top, so a missing key arrived filled in from English
and the missing branch was dead code. The guard now reads each language's own
table and names what is wrong: a key missing, a value empty or whitespace, a key
that English does not have, and a `{placeholder}` the translation dropped or
invented. It was seen to fail before it was seen to pass: deleting `nav.home`
from `pt.json` failed the build with `pt: nav.home is missing`, and the file was
restored byte for byte. The first run of the fixed guard found real drift of its
own: English carried `translating` and `writing` where `app.js` substitutes
`{language}` and all twenty other languages name it, so the English window was
the one that said less.

Still open for locales: a new interface string still needs a person to write it
in twenty one languages; the guard keeps the set complete once someone does, and
it says nothing about whether the words read well.

Done on 3 December 2026 for the diagnostics bundle: `parlo diagnostics
[--out FILE]` writes one text file with seven blocks, `bundle`, `versions`,
`platform`, `devices`, `models`, `engines` and `errors`, the last one the session
log capped at twenty entries of three hundred characters. It reads the device
probe, the model catalogue, the engine pool state and the session log, and it
reads no configuration file, no recording and no transcript; the file states
that in its own last line. The test fails when any block is missing and when a
setting or a key name reaches the text.

Done on 3 December 2026 for the logs page: Settings › Advanced › Logs shows the
last 200 session events from `/logs`, the endpoint caps the count and the page
caps it again, and a copy button puts the text on the clipboard. The page is
covered by `logs-page.test.mjs` in the suite CI runs.

Done on 3 December 2026 for the evaluation harness: `parlo eval --run FILE`
computes word error rate per recogniser, cosine similarity per clone, a
listening-panel proxy per synthesiser with its 95% interval, and mean, p95 and
max drift per dubbed line, against the fixed corpus
`docs/eval/corpus-v1.json`. `docs/BENCHMARKS.md` publishes `not measured` for all
four, because no run exists on this machine, and states the conditions each
number needs beside it.

Done on 3 December 2026 for the part of the sweep the source can prove:
`sweep.test.mjs` checks that every route and settings leaf has a section, that
no positive `tabindex` exists, that `:focus-visible` rules and the `Escape`
handler exist, that every static button has a name, and that ink, muted ink and
accent text reach 7:1 or 4.5:1 in both palettes. The two-width render, the
keyboard-only walk, the focus order after the app moves focus and the console
count are written as blocked in `docs/QA_SWEEP.md`, with the reason: the
repository has no browser driver and CI installs none.

Done when: every release carries its numbers, a failing sweep blocks the merge,
and a stranger can file a useful report from the bundle.

## The loop

Each session takes the first unfinished phase, and inside it the first
unfinished bullet, and stops only when that bullet is true.

1. Read `STUDY_METHOD.md` and the matching note; write the note if missing.
2. Design the smallest change that closes the bullet.
3. Implement with its test.
4. `cargo test`, `clippy -D warnings`, `fmt --check`, and the Python suites that
   the change touches.
5. Commit, 5 to 10 English words, straight to `main`.
6. Update the phase status block with what is now true, and what is still not measured.
7. One line in `CHANGELOG.md` under `[Unreleased]`.
8. Only then start the next bullet.

A bullet that depends on the owner (a model download, hardware, an account the
project does not have) is written as blocked, and the loop moves to the next
independent bullet in the same phase. It never invents a result to look finished.

## Non-goals

- Telephony, a marketplace, a community gallery, sponsorships.
- A 646-language claim that no installed model can back.
- Twenty engines for the count. Every engine ships with a licence row, a
  language list and a measured benchmark, or it does not ship.
- Copying the reference's dark theme, its Electron shell or its Python service
  layer. Parlo stays a small Rust program with a paper-and-yellow window.
- A web surface, a LAN server, a phone app or a remote backend. The product is
  the desktop window on this machine.
- Signing certificates, store accounts, paid tiers and a cloud. Parlo costs the
  maintainer nothing to finish and nothing to run.
- Shipping a key. A user may bring their own model, endpoint and key, and the
  app stores the key on this machine only; the project never holds one and never
  pays for a call.

## First action

P1, bullet one: `docs/plan/notes/engines-synthesis.md`, then `SynthSpec` and the
JSON Lines `hello`/`speak` protocol, with the Piper adapter moved onto it and a
fake engine in the tests. Everything else waits for that boundary.

## Breadth: every area, not only engines

P1 is a dependency, not the theme. Parity is judged across ten areas, and each
one has its own phase and its own evidence. A release that ships twenty engines
and nothing else has not moved on this table.

| Area | What "their level" means here | Phase |
|---|---|---|
| Speech engines | Several engines per task, each with licence, languages, device and a benchmark | P1 to P3 |
| Voice identity | Clone from a sample, design from words, presets, profiles that every surface can use | P4 |
| Dubbing | Stems, retiming, takes, styled subtitles, second-pass timing, more translation channels | P5 |
| Dictation | Validated cleanup, echo cancellation, iterable captures, per-program profiles | P6 |
| Longform | A story timeline and a book pipeline with import, chapters and M4B | P7 |
| Tools | Isolation, watermark, conversion, trim, each a page with one job | P7 |
| Distribution | One installer, update channels, install smokes, checksums | P8 |
| Quality | Evaluation harness, diagnostic bundle, logs, route sweeps, docs drift | P9 |

P6 can run beside P1 to P3 because dictation does not need synthesis. Every
other area waits for the one above it, and no area is closed by another area's
code. Ten areas became eight: the ones about reaching other devices or selling
something are gone from this plan on 3 December 2026, because Parlo is one
desktop app and the plan may not need money to finish.
