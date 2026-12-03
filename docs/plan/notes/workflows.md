# Workflows

## What the product needs

A person who repeats the same three things every day should write them down
once: audio to transcript, normalise, and the same step over a folder. The
plan asks for a small local recipe runner with "needs setup" states instead
of silent failures, so a missing engine says what it is missing and a step
that cannot run does not look like a step that ran.

## The recipe

A recipe is one JSON file beside its inputs:

```json
{
  "name": "meeting cleanup",
  "steps": [
    { "kind": "normalise", "input": "in/one.wav", "output": "out/one.wav" },
    { "kind": "transcribe", "input": "out/one.wav", "language": "pt" },
    { "kind": "batch", "folder": "in", "step": "normalise", "suffix": ".norm.wav" }
  ]
}
```

- `normalise` reads a wave and writes the same format at full scale, through
  `parlo_core::gain::normalize`, whose target peak is 0.89. The default
  output is `<name>.norm.wav`.
- `transcribe` reads a 16 kHz mono wave, runs it through the engine the app
  has installed, and writes `<name>.txt` with the text and its word count.
  `language` defaults to `pt`.
- `batch` repeats `normalise` or `transcribe` over every `*.wav` in `folder`,
  in name order, and writes each result beside the wave with `suffix`
  (`<name>.norm.wav` or `<name>.txt` by default).
- Every path inside a recipe is relative to the recipe's folder, so a recipe
  moves with its files.

## The refusals

`parlo workflow check` reads the recipe and refuses it before anything runs,
naming the step and what it needs:

- no name, or no steps;
- a kind that is not `normalise`, `transcribe` or `batch`;
- a source step with no input;
- a batch with no folder, a batch whose `step` is not a source step, or a
  suffix that does not start with a dot;
- a file that is not JSON, with the reason serde gives.

`parlo workflow run` runs the steps and prints one line per step:

```
       done  normalise in/one.wav  in/one.norm.wav (gain 3.56)
       done  transcribe in/one.wav  in/one.txt (2 words)
```

A step that cannot use the engine says `needs setup` and carries the engine's
own reason; a step that fails says `failed` with the file and the error. The
run ends with a count of each state, and anything that is not all `done` ends
with the first problem and a non zero exit, so a script can stop on it.

## Our version

- `crates/parlo-cli/src/workflow.rs`, added on 3 December 2026, holds the
  recipe, the check, the runner, the installed engine and the seven tests.
- The normalise step is real on every machine; the transcription step needs
  the engine and the recogniser the app installs, and says so when they are
  missing instead of writing an empty text file.
- Seven tests cover the refusals, the measured peak, the text file, the three
  states, the batch order, a missing folder, and the command itself.

## Open questions

- Whether a recipe may name a voice for the narration step, and what a
  `change voice` step means before the dubbing lane exposes its separator.
- How a long recipe reports progress while it runs, and whether a run should
  write its report beside the recipe as a file.
