# Computer use and screen actions

Skydive is OpenAI's computer-use interface in the ChatGPT desktop app for macOS,
announced on 14 December 2026. This note records what it does, what Parlo keeps
and what Parlo leaves out. Skydive is closed source and runs in the cloud, so
the study uses its public documentation and launch material:

- https://learn.chatgpt.com/docs/features/skydive
- https://openai.com/index/meet-skydive/

No source, strings or assets from the reference are used. Parlo's code is
`crates/parlo-cli/src/screen.rs` and the writer tools under
`crates/parlo-cli/src/writer/`. The method and roadmap files named in
`AGENTS.md` are not in this checkout, so the note follows the shape of the other
notes under `docs/plan/notes/`.

## What the reference does

Skydive runs inside the ChatGPT desktop app for macOS. It receives a live video
stream of the desktop and the microphone as audio tokens, and the model can
click, type and scroll while the person is still speaking. It can draw on the
screen to point at a control. The person can watch, take over or redirect it.

At launch it was available to ChatGPT Pro outside the European Economic Area,
the United Kingdom and Switzerland, and to Business Premium everywhere. Windows
was not supported. It shares the plan allowance with ChatGPT Work and Codex, with
no separate price. OpenAI says it does not save the video feed or train on it.

The speed comes from streaming video and audio to the model in parallel instead
of the older screenshot, act, screenshot loop. OpenAI's own numbers: 17 times
faster than its previous computer use on the default tier and 26 times on the
fastest tier, about 2 minutes per task on OSWorld 2.1 instead of 11, with accuracy
similar to before. OpenAI gives 1.6 hours as the human average on the same
benchmark. These are OpenAI's measurements. Parlo has not run OSWorld.

## What Parlo keeps

1. Act in the window where the dictation started, while the person is there.
2. Read the state before acting, then answer from what was read.
3. Keep the loop short: three tool steps and two actions per request.
4. Stop at anything outbound or irreversible. The person presses send, delete,
   pay, confirm, OK, save and close, and Parlo asks them in the island before
   it does any of it.
5. Keep the data local. The screen text goes to the local writer model and
   nowhere else. The screen tools are off until the person turns them on.

## What Parlo does

Parlo reads the control tree of the captured window with UI Automation, the
Windows accessibility tree, and gives the model text. It captures no screenshots
and no video. `type_text` uses the existing insertion path, and `click_control`
uses the control's Invoke or SelectionItem pattern. `press_key` sends one of
eleven navigation keys, and `scroll` moves the scrollable element the focus is
in. A read also says how far the window is scrolled. The tools, the prompt and
the safety list are described in `docs/WRITER.md`.

## States

| State | Result |
|---|---|
| no captured window | the screen tools refuse and say to start the dictation in the app |
| window no longer in front | refused before reading or pressing |
| app does not answer in 1.5 seconds | `The window did not answer in time.` |
| control missing, ambiguous, disabled or hidden | refused; the message lists visible names |
| name means send, delete, pay, confirm, OK, save, apply, done or a related verb | never pressed on the model's word: the island asks the person, in 25 languages |
| the person confirms | pressed once, in the captured window, while it is still in front |
| the person cancels, or 60 seconds pass | nothing is pressed |
| a key outside the eleven navigation keys | refused, naming what Parlo presses |
| password field | never listed, pressed or typed into |
| focus is not an editable field of the same process | typing refused |
| text has a line break or more than 4000 characters | refused |
| third action in one request | refused; the model must answer with what it has |
| the setting is off or `PARLO_WRITER_ACTIONS=off` | every screen tool refuses |

## Formats

The model calls one tool with a single JSON object, `{"tool":"...","args":{...}}`. Two objects in order are accepted in one answer for a two-action request, and the server executes them in order within the same two-action budget.
`read_screen` returns plain text: `Window: <title>`, an optional
`Focused: <kind> "<name>" value "<value>"`, and one line per control,
`- <kind> "<name>"` with an optional value and a `(focused)` mark. The model can
call another tool with that result. The final answer streams to the island as
before, and the side-effect tools keep their `action` field in the last event.

## Rounds

1. Read the window, press safe controls and type one line on Windows. Done:
   the screen module, the three tools, the tool loop, the refuse list in 25
   languages, the editable focus check, the tests and the ignored live desktop
   read.
2. Read the focused field after `type_text` and report what landed. Done: the
   tool result names the field value when the app exposes it, and says so when
   it cannot read the field back.
3. Confirmation flow for an outbound action the person asks for, with a visible
   confirm step in the island. Done: the island shows the control name with
   Confirm and Cancel, the pending press is bound to the captured window, it
   expires after 60 seconds, it is single use, and `/write/confirm` takes no
   control name. Escape declines it.
4. A switch in the app. Done: Act in the app window in Settings, Dictation,
   Text, off by default. `PARLO_WRITER_ACTIONS=off` stays as a kill switch.
5. Screen context in the prompt when no tool call is needed, so questions about
   the screen answer directly. Done: the prompt carries the window title and
   the focused field with its value, read with two accessibility calls and no
   tree walk. Measured on this machine: "What does the window in front say?"
   answered from the title with no tool call and no step.
6. Move through a window without the pointer: `press_key` presses the eleven
   navigation keys and `scroll` moves the scrollable element the focus is in.
   Done. Enter, Delete, Escape and every shortcut are refused, so a key can
   move the focus but never submit, delete or close anything.

7. Show the control before pressing it. Done: while a confirmation waits, a
   window the size of the control draws a thin box around it, from the
   accessibility rectangle. No screenshot, no video, no pointer movement.
8. Point at a control without pressing it. Done: `show_control` draws the same
   box for six seconds and presses nothing, which is the reference's "circle
   where you should click" without the drawing tools.

## What Parlo never does

Skydive does not speak: it answers with text, drawings and annotations on the
screen. Parlo keeps that. The writer and the screen tools answer with text in
the island or in the field, and never with audio. No read aloud, no sound and no
voice belongs to this flow, and a change that adds one is a change against this
note.

## Boundaries

- Windows only. Other systems refuse every screen tool.
- UI Automation exposes controls in native apps, browsers and Electron apps. A
  canvas, a game or a remote desktop exposes little or nothing.
- Parlo does not move the mouse, click at a coordinate, open apps, switch
  windows or send key shortcuts. It presses navigation keys only.
- Parlo has no measured success rate for screen tasks yet. Publish a number only
  after a run with its conditions written next to it.
- The 4B writer can pick the wrong control or call a screen tool for a writing
  request. The server limits and refusals are the guard; the prompt only
  describes them.
