# Handy and VoiceStudio: what they do

Read-only behaviour notes, written in Parlo's own words. No code, strings or
assets were taken from either project.

## Handy (MIT, dictation)

A local speech-to-text app: press a shortcut, speak, and the text lands in
whatever field is focused, with no audio leaving the computer. Silence is cut
before transcription by a voice-activity filter. The transcription engine is
the user's choice (Whisper sizes, or a CPU-optimised Parakeet with automatic
language detection). Recording works in press-and-hold and toggle styles.

Two behaviours Parlo does not have yet, and could learn from:

- A text hook: an executable the user places in the app's data folder rewrites
  the transcript in the last moment before it is pasted. The text arrives on
  standard input, the program's standard output is what gets pasted, one
  trailing newline is removed, empty output pastes nothing, and a program that
  fails or runs too long leaves the original text standing. This turns
  dictation into a pipeline for things like script conversion or formatting.
- Remote control flags: a running instance can be told to toggle transcription
  from another process, so other tools can drive dictation.

Known limits it documents honestly: Bluetooth microphones on macOS, admin
windows on Windows escaping the paste, and model downloads behind proxies.

## VoiceStudio (AGPL-3.0, voice studio)

A local voice studio: clone a voice from a reference recording, dub a video
with speech timed to the original, design a voice from words, dictate and
transcribe, narrate stories and audiobooks, and manage local speech models
from one place. The default engine's weights are non-commercial, and the app
says so next to that engine, which is a good pattern for any catalogue.

Its shape worth noting: workspaces per job (cloning, dubbing, design, models)
instead of one long settings page, and automation through a local API, MCP and
watch folders. Everything the free app does stays on the user's hardware; the
paid tiers are optional, not the product.

## What Parlo took from this reading

- The transcription hook, implemented in `crates/parlo-cli/src/transcript_hook.rs`
  and wired after cleanup in the serve session. Parlo's own design, same
  contract: stdin in, stdout out, failure keeps the original.
- The voice catalog already names each voice's licence and engine next to it;
  the model manager and the voice picker follow the same rule.
- Watch folders and remote control flags are noted as candidates, not done.

## How VoiceStudio arranges its model manager

Read from the running app and its screens, not from its source. The manager is
a workspace of its own, split by the job the models do: text to speech, speech
to text, dictation, diarisation, translation. Each job opens one list grouped
by the engine that runs those models. A group header says how many of its
models are on disk, and every model is one dense row: name, the publisher path
it came from, size, a licence badge, a commercial or non-commercial badge, and
the one action that fits its state — install, remove, or nothing when the
engine itself is unavailable. A search field filters the whole list at once,
the model in use is marked, and an engine that cannot run says why in a
sentence instead of disappearing from the list.

The shapes worth taking, in Parlo's own layout:

- A model type is a page with a search field and one group per engine, and each
  group states how many of its models are installed.
- Every row carries size and licence, says "In use" for the model doing the
  work right now and "On disk" for the rest, so the list answers "what is
  running" without opening anything.
- Long lists are rows, because rows scan; cards stay where the list is short,
  which is the chosen mode on the Models page.

## Walking the running app

Its settings are a tree rather than a row of tabs: general, appearance, models,
and under models one entry per job — text to speech, speech to text,
dictation, diarisation, translation, a language model — then pronunciation,
updates, network, sharing, credentials, performance, usage, privacy,
permissions, storage, about, its API, audio tools and logs.

The models page opens with the pack card: the machine it was tuned for, a
segmented level bar, the models of that level with an installed or download
mark and their sizes, a line saying how much is already on disk, and one button
that installs the whole level. Under it sit a previews switch, the job links,
and a download mirror choice with a latency figure per server.

What Parlo adopted from this walk: an engine line per group (devices,
languages, commercial use) beside the installed count, the reason a model
cannot run shown on its own row, and the machine-specific recommendation the
backend already computes, now shown under the mode bar instead of sitting
unused.
