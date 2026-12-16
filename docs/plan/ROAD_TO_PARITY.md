# Road to parity

Order and phases for reaching parity with the reference on speech, in this tree.

## Phase 1. Honest base

- Dictation works end to end on Windows and the README says so only when measured.
- Every engine in `engines/` is listed in `engines/README.md` with what was measured and what was not.
- No release note exists without its tag.

## Phase 2. Speed on normal PCs

- Default engines run faster than real time on a 4 core CPU without a GPU, measured on that hardware.
- First audio of a sentence arrives before the audio ends, by sentence streaming or by cache.
- Clone and emotion engines stay behind a switch until they pass the same gate.

## Phase 3. Realism and emotion

- A listener panel of at least five raters per voice judges naturalness, in `docs/BENCHMARKS.md` with the sentences used.
- Speaker similarity is measured on the person's own reference before a clone is offered.
- PT-PT has a neural voice beyond the small Piper one, or a measured clone, before any claim of European Portuguese quality.

## Phase 4. Product surface

- Every CLI capability is reachable in `parlo app` with the real state shown in plain words.
- The installer is signed, or the unsigned warning is the only click a new user pays.
- Updates install over the running app from inside the app, on a tagged release only.

## Gate

No phase starts without its area note in `docs/plan/notes/` and the method in `docs/plan/STUDY_METHOD.md`. A phase is done when its numbers are in `docs/BENCHMARKS.md`, not when its code compiles.
