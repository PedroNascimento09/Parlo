# Study method

This is the method every parity feature follows before code. It is short on purpose.

## 1. Read the area note first

Each area has one note in `docs/plan/notes/`. Start with `engines-synthesis.md` for engine and synthesis work. If the note for an area does not exist, writing it is the first task of the change. Code without a note is not ready.

## 2. Study behaviour, not source

Read how the reference behaves: states, limits, formats, protocols and tests. Paraphrase what you find and cite paths inside the reference. Never paste source, comments, user-facing strings, assets or documentation prose from another project into this tree.

## 3. AGPL and GPL code is read-only

Read it, note what it does, close it, write ours. It is never transcribed into our code, strings, comments or assets.

## 4. Measure on this machine

Every claim needs a measured run on the maintainer machine with the conditions written next to the number, in `docs/BENCHMARKS.md`. A number without conditions does not enter the docs. A claim about a language is limited to the models actually installed on that machine.

## 5. Reference checkout stays outside

The reference checkout stays outside this repository, under maintainer control. It is never committed, vendored, imported at runtime or linked from the app, and no path to it is written into this repository.
