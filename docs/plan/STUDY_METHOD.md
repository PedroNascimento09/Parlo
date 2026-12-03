# Study method: read the reference, write our own

Tracked with the repository, so every checkout and every agent sees it. It
describes a reference checkout that stays outside the repository.

## Why

The reference project already solved many of the problems this project now faces: engine
selection, model catalogues, dubbing states, recovery, error copy, store
packaging. Reading how they shaped a surface is faster and safer than inventing
it from zero, and it prevents repeating their dead ends.

The licence is not the obstacle people assume. Ideas, behaviour, file formats,
public protocols and user flows are not copyrightable. Source code, comments,
strings, assets and documentation prose are. So the rule is simple: read for
behaviour, reimplement from our own notes, never transcribe.

## Where

- The reference checkout lives outside this repository. The maintainer
  supplies its path for the session; it is never committed, vendored, copied or
  referenced from the app or its build.
- It is read-only. Refresh it from the maintainer archive, never by copying it
  into the project.
- The paths in the table at the end are paths inside that checkout, not this
  repository.

## Hard rules

1. Never paste reference source, comments, strings, assets or docs prose into
   this tree. Not even one function.
2. AGPL, GPL and unknown-licence code is study-only. Read it, note what it does,
   close it, write ours.
3. Formats and protocols that are public (OpenAI API, SRT, VTT, M4B, ASS,
   WebSocket, JSON Lines) are implemented from the public description, not from
   their implementation.
4. A note paraphrases. If a note needs an exact number (a timeout, a limit, a
   bitrate), write the number, not the code around it.
5. Our product is a dictation-first Rust program with a small Python sidecar. A
   reference written in Python/Electron is a shape to learn from, not a design
   to copy: a 148-module service layer is a warning, not a target.
6. If a surface depends on a model whose licence forbids commercial use, the
   engine card says so and the default stays permissive.

## How, per feature

1. Find the owning module in the reference (router, service, adapter, page).
2. Read its tests before its code. Test names list the edge cases and the
   failure copy, which is the part that takes longest to discover alone.
3. Read the doc page and, when present, the ADR and the changelog entry.
4. Write `docs/plan/notes/<area>.md` with: states, transitions, limits,
   failure cases, data kept, what the user sees, what we will do differently.
5. Design the smallest Parlo version that reaches the same user outcome.
6. Implement with our own tests. The reference is not mentioned in code.

## Note template

```
# <area>
Reference read: <paths>
States: <list>
Limits: <numbers>
Failures: <case -> what the user sees>
Data kept: <fields and lifetime>
Our version: <what we build, what we drop>
Open questions: <what the reference does not answer>
```

## Where to look, by area

Every path below is inside the reference checkout, never this repository.

| Area | Reference paths |
|---|---|
| Engine registry and adapters | `backend/services/tts_backend.py`, `backend/services/asr_backend.py`, `backend/engines/*`, `docs/features.yaml` |
| Model catalogue and manager | `config/models.yaml`, `backend/services/model_catalogue.py`, `model_lifecycle.py`, `model_licenses.py` |
| Voice cloning and design | `backend/services/speaker_clone.py`, `voice_design_profiles.py`, `reference_wav.py`, `describe_voice.py`, `docs/electron-voice-design.md` |
| Dubbing pipeline | `backend/services/dub_*.py`, `backend/api/routers/dub_*.py`, `docs/electron-dubbing.md`, `docs/dubbing/` |
| Longform and audiobook | `backend/services/audiobook.py`, `longform_*.py`, `docs/electron-longform.md` |
| Dictation and transcription | `backend/services/dictation_cleanup.py`, `backend/api/routers/dictation.py`, `capture_ws.py`, `docs/features/dictation.md` |
| Jobs, events, recovery | `backend/core/job_queue.py`, `job_store.py`, `event_bus.py`, `run_sentinel.py` |
| Diagnostics and logs | `backend/core/diagnostic_bundle.py`, `error_journal.py`, `crash_diagnostics.py`, `docs/electron-logs.md` |
| API surface | `backend/api/routers/openai_compat.py`, `elevenlabs_compat.py`, `docs/api-auth.md` |
| Packaging and stores | `electron/electron-builder.config.mjs`, `.github/workflows/*store*`, `docs/store-publishing/` |
| UI states and accessibility | `electron/src/renderer/src/features/*`, `electron/tests/`, `docs/electron-parity.md` |
| Evaluation | `tests/probe/judges/`, `omnivoice/eval/`, `docs/evaluation.md` |

## A second reference, for dictation

Dictation has a closer reference than the engine project, and it is read on the
same terms and under the same rules: Handy (MIT, Rust and Tauri, one recogniser
and no cloud), at `cjpais/Handy`. It answers what the engine project answers
badly for a dictation tool: how a hook the user owns replaces an endpoint and a
key, how a model catalogue is checked against upstream in CI, how a language
claim is checked against the models that cover it, and how a shortcut drives an
already running instance. Only behaviour is studied, never its code, strings or
assets, and its checkout stays outside this repository like the first.

## Agent instruction

Every parity task starts by reading this file and the matching note. If the
note does not exist, writing it is the first task of the change. A task that
skips the note is not ready for code.
