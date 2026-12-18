# Agent rules

These rules apply to every change in this repository, and they are committed with it.

## Code

- Comments are allowed only for the licence line and non-obvious constraints that names and structure cannot carry. Remove comments that only repeat the code.
- All code, identifiers, filenames, logs, and user-facing app strings are written in English.
- Code must be optimized and genuinely good: the smallest change that fully works, no dead code, no speculative abstraction, no dependency for a few lines.
- Never cut input validation, error handling, or privacy guarantees to save lines.

## Git

- Every change, however small, gets its own commit.
- Commit messages are in English and contain between 5 and 10 words.
- Commits go straight to `main`; pushing to `main`, tags included, is allowed at any time.
- Run the relevant check before committing: `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`, or the Python tests for sidecar changes.

## Releases

- A release is a milestone, not a session log. `ROADMAP.md` names milestones (`v0.1`, `v0.2`, ...), but milestones are roadmap labels and never become version numbers on their own: the version advances one step from the last published tag, so after `v0.1.5` the next release is `v0.1.6`, after it `v0.1.7`, and a milestone can close inside any of them.
- Work accumulates under `[Unreleased]` in `CHANGELOG.md`; commits and pushes happen daily, releases happen when the accumulated work is worth someone's download.
- One release per batch of work, and the batch must contain something a person using the app would notice: a capability, a fix, or a change in how it behaves. Documentation, CI and refactors ride along with such a release and never justify one on their own.
- Never publish several releases for the same batch while it is being built. Six releases in one afternoon is the failure this section exists to prevent: it makes the app nag its users and the repository look like it ships noise.
- The version advances one step from the last published tag, whatever the size of the change, because a user should be able to read a version and know what came before it.
- Every release is an annotated tag `vX.Y.Z` on `main` plus a GitHub release, and both carry the same version as the manifests.
- The release title is exactly the version, `vX.Y.Z`, with no words after it and no codename. The tag message may say what the version is; the title never does.
- Release notes are English, short, and always in this order: one paragraph saying what the release is, `Highlights` as single-line bullets, `Measured` with numbers from `docs/BENCHMARKS.md` or a fresh run including the conditions, `Install` or a quick start command, `Known limitations`, and `Licences` when they changed.
- A reader must know in one screen whether the release is for them. State what does not work as plainly as what does, never promise the next version, and never publish a number whose conditions are not written next to it.
- Keep the release body in `docs/releases/vX.Y.Z.md`, commit it with the version bump, and publish with `gh release create --notes-file`.

## Product

- The goal is the maximum number of GitHub stars: a polished README, honest claims, working quick start, and clean repository presentation matter as much as the code.
- Never promise perfect translation, zero latency, or support that does not exist. Publish measured numbers only.
- Audio never leaves the machine in local mode. No telemetry, ever.
- The maintainer does not install every model. Every claim about languages is limited to the models actually installed on the machine under test, and the claim names those languages and the measured result for each. A language is claimed as working perfectly only after a measured run on its own audio with its own installed model, and the Island is checked end to end on that same machine before any such claim.

## App

- `parlo app` is the product surface. A person who has never opened a terminal must be able to translate a sentence with it: one obvious control, plain words, no configuration file in sight.
- Every capability the CLI grows must be reachable in the app, and the app must show the real state: engine, model, microphone, last translation, and any failure, in place and in a sentence a non-programmer understands.
- The interface is English, keyboard accessible, honest about what is running locally, and never leaves the user on a screen without a way forward.
- The app loads nothing from a CDN and makes no request except the ones the product needs. Checking for updates is the only allowed external call, and it carries no audio, no identifiers, and no telemetry.

## Updates

- No user ever uninstalls Parlo to get a new version. Every release is installable over the running one from inside the app, and the app tells the user which version it is on.
- The app checks the latest stable release when it starts, and offers the update with the release notes next to it, never installing without a click.
- A user updates on a release, never on a commit. Nothing is published per push, the app checks the latest tagged release only, and the number it offers is a version a person could read about.

## Local skills

When the local `.skills/` folder exists, use its skills in this order of precedence. That folder is local only, ignored by git, and never committed or pushed.

- `.skills/i-have-adhd/skills/i-have-adhd/SKILL.md` — how a reply is shaped. Lead with the next action, number steps, cap lists at five, put one concrete next step at the end, no preamble and no closer. Code, commits and documents are unaffected; this governs the chat answer.
- `.skills/ui-ux-pro-max-skill/.claude/skills/ui-ux-pro-max/SKILL.md` — read it before any interface work: layout, colour, typography, states, accessibility, and its pre-delivery checklist. Its searchable rules run as `python .skills/ui-ux-pro-max-skill/src/ui-ux-pro-max/scripts/search.py "<query>" --domain style|color|typography|ux|icons`. Its rules apply to `crates/parlo-cli/web`, `crates/parlo-app/ui` and the island.
- `.skills/humanizer/SKILL.md` — read it before writing or committing prose a person reads: `README.md`, `docs/`, release notes, app copy. Remove the AI tells it lists, keep every fact and every number exactly as measured.

## Reference study

Gate: no parity feature starts without reading the method and the note for its
area. For engine and synthesis work that note is
[`docs/plan/notes/engines-synthesis.md`](docs/plan/notes/engines-synthesis.md).
Note first, our code second.

- Method: [`docs/plan/STUDY_METHOD.md`](docs/plan/STUDY_METHOD.md).
- Order and phases: [`docs/plan/ROAD_TO_PARITY.md`](docs/plan/ROAD_TO_PARITY.md).
- Area notes: [`docs/plan/notes/`](docs/plan/notes/), one per area, starting
  with
  [`docs/plan/notes/engines-synthesis.md`](docs/plan/notes/engines-synthesis.md).
  If the note for the area does not exist, writing it is the first task of the
  change; code without a note is not ready.
- Study behaviour, states, limits, formats, protocols and tests. Never copy
  source, comments, user-facing strings, assets or documentation prose from
  another project into this tree, even a single function.
- AGPL and GPL code is read-only reference: read it, note what it does, close
  it, write ours. It is never transcribed into our code, strings, comments or
  assets.
- The reference checkout stays outside the repository, under the maintainer
  control. It is never committed, vendored, imported at runtime or linked from
  the app, and no path to it is written into this repository.
- A note paraphrases and cites paths inside the reference; it never pastes
  source.
