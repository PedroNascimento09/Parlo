# Dubbing, in batch

## What the reference does

Dubbing opens on a project list, then a single upload area, then the steps of a
job: choose the file, choose the source language, choose the speakers, choose
the target language and its dialect, choose the translator and the quality, then
run. A job is added to a list and the list keeps every job with its own state,
so several files can be handed over without waiting for the first one to finish.
Each row reports its own progress and its own failure, and the finished ones keep
their exports next to them.

The queue is the point: a person loads a folder of episodes, sets one language
pair, and leaves. The reference never asks for a second confirmation per file,
and a failure in one file does not stop the rest.

## What Parlo already has

`pageDubbing` in `crates/parlo-cli/web/src/parts/dubbing.js` takes exactly one
file at a time. `startDubFromPage` refuses a second file while one renders
(`state.dubBusy`), posts the file to `POST /dub` with the language pair and the
background flag in headers, and blocks until the render returns. The finished
render is kept as `state.dubLatest` and drawn in a "Latest render" card, and
subtitle projects appear in a list below.

The route renders synchronously: the request returns when the audio exists, and
its segments carry their own failure field.

## Decision

The single drop area becomes a queue. Dropping files, or choosing several at
once, appends one row per file with the language pair that was set at the time.
Starting the queue renders them one after another, so the machine still runs one
job at a time, but a person does not have to sit through each one. Each row has
its own state: waiting, rendering, done, failed, with the failure sentence on the
row that failed. A failure marks that row and the queue moves on. Finished rows
link to their project, which is where the exports live.

The queue lives in the running page, not on disk: the files are the ones the
person picked, and Parlo never copies them before the render starts. The list
says so in one line instead of pretending the queue survives a restart.
