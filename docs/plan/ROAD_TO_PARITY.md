# Road to parity: the order

Tracked with the repository, so every checkout and every agent sees it.
No dates, no deadlines. This file fixes the order and the dependency between
steps. `docs/plan/PARITY_LEDGER.md` records status; a row is Done only with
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
| P8 | Reach: web UI, LAN, phone, remote backend | P2, P7 |
| P9 | Distribution: signing, stores, update channels, install smokes | P8 |
| P10 | Quality: eval harness, diagnostics, docs drift, route sweeps | all |
| P11 | Business: site, Pro, cloud | P9 |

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

Done when: the numbers in the README, the ledger and the registry agree, and
the licence table has a row for every model the app can install.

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

## P3. Devices

- Device detection: CPU, CUDA, ROCm, Vulkan, Metal, with the actual memory
  available, not the marketing number.
- Per-engine device preference, persisted, with a CPU fallback that is chosen
  automatically when the model fails to load.
- Memory budget: load, unload, idle delay, one model resident per device unless
  the budget allows more.
- Performance profiles: a preset is validated by a short offline probe before it
  is saved, so a broken runtime never becomes the default.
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

Still open in this phase, and why:

- A per-engine preference. The setting is one choice for every engine, so
  naming a device per engine needs a field in the settings and a control in the
  window.
- The automatic fallback when a model fails to load, and one resident model per
  device unless the budget allows more. Both need an engine that can actually
  run on a card; the first is P2's, so the decision they read (`devices::pick`
  and `Report::available`) exists and waits for a caller.
- The preset probe. It exists to refuse a broken runtime before it becomes the
  default, and no preset is saved today, so it would guard nothing yet.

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
6. Translation channels: more than one engine family (local NMT, LLM with a key,
   glossary, a translate-reflect-adapt pass) with the channel named in the
   project and in the export report.
7. Recovery: checkpoints per stage, resume after a crash, a project that can be
   forked before a risky edit, and a mirror delivery option.
8. Scale evidence: one long file (15 minutes or more) rendered end to end, with
   the numbers recorded.

Done when: a long video is dubbed with separated music, fitted timing, styled
subtitles and a second-pass timing check, and the run survives a kill and resume.

## P6. Dictation depth

Can run beside P1 to P3. This is the product's core, so it is never blocked by
engine work.

- Cleanup: validate a provider call for real (one measured sentence per
  provider), then keep the deterministic rules as the floor. Cost and latency
  shown honestly, or not shown at all.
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

## P8. Reach

- Web UI: the same app served by `parlo serve` on loopback, no build step, with
  the token gate and a clear "this is your computer" banner. It already embeds
  the page; make it a supported surface.
- LAN share: opt-in, PIN, HTTPS or a documented trust boundary, a device list,
  and a revoke that closes the port at once.
- Phone: a thin companion (Android first) that records, dictates into the phone
  keyboard path it can support, and views meetings; heavy work stays on the
  computer. No models on the phone in the first version.
- Remote backend: the desktop as a thin client of a computer on the tailnet,
  with short-lived session tickets, never a long-lived key in a URL.

Done when: a second device on the same network uses Parlo with the PIN, and
revoking access closes it immediately.

## P9. Distribution

- Windows signing (Authenticode), macOS signing and notarisation, both with the
  policy already written in `docs/CODE_SIGNING_POLICY.md`.
- One store first: winget (already in review), then Microsoft Store; then the
  channels whose manifests already exist.
- Update channels: stable and beta, a signed feed, the release notes beside the
  button, and a version that always matches the tag.
- Install smokes in CI: install, first sound, update, uninstall, on each OS.
- No release without a checksum and a provenance record.

Done when: a person installs from a store or the signed installer, updates from
inside the app, and no SmartScreen wall appears.

## P10. Quality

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
- Locales: keep every locale complete as surfaces grow; the test that fails on a
  missing key stays.

Done when: every release carries its numbers, a failing sweep blocks the merge,
and a stranger can file a useful report from the bundle.

## P11. Business

A decision gate, not a default.

- A site that says what Parlo is in one screen, with the honest limits.
- A paid tier only if it buys something real (multi-device, commercial licence,
  remote GPU), never to unlock local features.
- A cloud only if it can be private by design. If not, say no and keep the story
  simple: local, free, no account.

Done when: the decision is written down with its reasons, and the app copy
matches it.

## The loop

Each session takes the first unfinished phase, and inside it the first
unfinished bullet, and stops only when that bullet is true.

1. Read `STUDY_METHOD.md` and the matching note; write the note if missing.
2. Design the smallest change that closes the bullet.
3. Implement with its test.
4. `cargo test`, `clippy -D warnings`, `fmt --check`, and the Python suites that
   the change touches.
5. Commit, 5 to 10 English words, straight to `main`.
6. Update the ledger row with what is now true, and what is still not measured.
7. One line in `CHANGELOG.md` under `[Unreleased]`.
8. Only then start the next bullet.

A bullet that depends on the owner (a certificate, a store account, a model
download, hardware) is written as blocked, and the loop moves to the next
independent bullet in the same phase. It never invents a result to look finished.

## Non-goals

- Telephony, a marketplace, a community gallery, sponsorships.
- A 646-language claim that no installed model can back.
- Twenty engines for the count. Every engine ships with a licence row, a
  language list and a measured benchmark, or it does not ship.
- Copying the reference's dark theme, its Electron shell or its Python service
  layer. Parlo stays a small Rust program with a paper-and-yellow window.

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
| Reach | Web surface, LAN share, phone companion, remote backend | P8 |
| Distribution | Signing, one store, update channels, install smokes | P9 |
| Quality | Evaluation harness, diagnostic bundle, logs, route sweeps, docs drift | P10 |
| Business | Site, paid tier and cloud only if they buy something real | P11 |

P6 can run beside P1 to P3 because dictation does not need synthesis. Every
other area waits for the one above it, and no area is closed by another area's
code.
