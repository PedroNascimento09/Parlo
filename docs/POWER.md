# Power

Parlo keeps models, engines and a window in memory. This page says what each
state allows and when something leaves memory. The code is
[`serve/power.rs`](../crates/parlo-cli/src/serve/power.rs).

## The three states

| State | When | What it means |
|---|---|---|
| `active` | The window is in front and has focus | Models stay warm, so the next sentence starts at once |
| `hidden` | The window lost focus, or it is minimised | Nothing is loaded on purpose; a model unused for three minutes leaves memory |
| `paused` | Five minutes of no input while hidden | A model unused for thirty seconds leaves memory, and one speech engine stays resident at most |

The window reports its state to `POST /power`. The server works out `paused`
by itself: a `hidden` state with no report for five minutes becomes `paused`,
so a window that is closed, crashed or asleep still ends with an empty memory.

A server with no window at all, as `parlo serve` in a script, never reports a
state. It stays `active` and keeps the old thirty-minute idle release, because
those callers want a warm model.

## What leaves memory

- **A model unit** of the pipeline (recognition, translation, voice) leaves
  when its idle time passes the state's limit. A unit that does not report its
  own age borrows the silence since the window last spoke. A pipeline busy with
  a load or a sentence is skipped, because a sweep would stop it halfway.
- **A speech engine** leaves on the same clock. In `paused`, only the most
  recently used engine stays.
- **Nothing** leaves while a job runs. The idle clock already protects a unit
  in use.

`POST /power/free` frees everything at once, whatever the state. Settings,
Data, Power has the button that calls it.

When the window comes back in front, the server warms in the background at
once, and the window also calls `POST /warm` after a short wait, so a window
that was away loads the models while the user reads the screen, not while the
first sentence waits. The warm costs one check if the models are still there.

The dictation pill also calls `POST /warm` the moment it starts listening, so
the load overlaps with the user speaking instead of waiting for the release.

Every job the server runs, dictation, cleanup, embedding and translation,
resets the idle clock, so a model that the atalho just used is not counted as
idle while the window is hidden.

While the window is hidden and nothing has moved for fifteen seconds, the
server loads the speech voice in the background. After a minute, if the voice
is ready and no model is loaded, it also loads the recogniser, so a dictation
is ready too. A user who stays away still loses everything at the three
minute mark like any other model.

## The numbers

- `hidden`: three minutes. Long enough that a glance at another window does
  not pay for a reload.
- `paused`: thirty seconds. The user is not looking, so memory is worth more
  than speed.
- Pause after five minutes without input.
- Speech pre-loads after fifteen seconds of a hidden window.
- The recogniser pre-loads after one minute, only if the voice is ready.
- The window warms about three hundred milliseconds after coming back.
- The janitor looks at the clock every two seconds.
- The window checks its own state every ten seconds.
- Hover or keyboard focus over the window counts as coming back, so the warm starts before the first click.

## What it costs

The state is three atomics. The janitor wakes every two seconds and does
nothing unless the state is quiet, a unit is past its limit and no job runs.

## Start-up

The window answers before the models load. The speech voice is warmed first
only when the window starts visible: `start_hidden` skips it, because a machine
that opens Parlo in the background should not pay for a model nobody asked for.
At start and on return, the voice and the models warm at the same time, on
separate threads, instead of one after the other.

## Not here yet

- The tray has no switch for the state. The window decides it alone.
- A hidden window still loads a model on demand for the global shortcut, and
  pays for it on the first sentence.
