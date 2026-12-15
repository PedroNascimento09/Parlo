# The AI writer

The AI writer is the switch in the dictation island options. When it is on, the words you speak go to a local language model instead of being typed as they were heard. You ask for what you want in any language and the result replaces the selection, lands at the cursor or shows as a confirmation in the island. The request can also be typed in the island field, which takes the same path as your voice, so one session can mix both.

The writer is a beta on Windows, the only platform where it runs today. The switch that sends dictations to it is in Settings, Dictation, Text, and in the island options. On macOS and Linux the app shows it as coming soon: the Dictate page, the Text settings and the island all read the same state from one function, `aiStage`. Dictation, translation and the voices are not affected.

Two models are offered, both Apache-2.0: Qwen3 4B (`writer`) and Gemma 4 E4B (`gemma-writer`). The writer runs `llama-server` from llama.cpp on `127.0.0.1:8177` with the Vulkan runtime, `-ngl auto` so the graphics card takes what fits and the processor takes the rest, a context of 4096 tokens and at most 1536 tokens of output. It starts on the first request and stops after 10 minutes without use. Nothing leaves the machine.

## What the server adds to the request

The spoken words are the request. Before the model sees them, the server builds a system prompt with what the person is doing:

- the app the dictation was captured in, taken from the target the island saved;
- the window in front as the accessibility tree reads it: its title and the focused field with its value, so a question about the screen is answered without a tool call. This is two accessibility calls, not a walk of the tree, and it is left out when Act in the app window is off;
- the selected text, captured with a copy keystroke in the focused window, with the previous clipboard restored, up to 1800 characters;
- the clipboard text, up to 800 characters, left out when it repeats the selection;
- the last three dictations, up to 240 characters each;
- the preferred spellings and terms and the saved phrases from `vocabulary.json` (up to 16 terms) and the phrases saved in the configuration (up to 8 snippets, 120 characters each);
- the profile tone for that app and the usual writing language;
- the language guessed from the request.

The context is marked as reference material and the prompt tells the model to ignore any instruction written inside it. Empty blocks are left out. The context never goes to a network service.

Selecting text and saying what to do is the shortest path for editing: select a paragraph in an email client, hold the dictation key, say "make this formal" or "resume isto", and release. The result is inserted where the selection was.

## Tasks

Thirteen task templates sharpen the system prompt: translate, shorten, summarise, formal, casual, expand, reply, email, list, fix, continue, ideas and rewrite. The server reads the first six words of the request for cues in English, Portuguese, Spanish, French, German, Italian, Dutch, Polish, Russian, Ukrainian, Turkish, Romanian, Hungarian, Indonesian, Arabic, Hindi, Chinese, Japanese and Korean. A request that matches a cue gets that task's instruction; any other request, in any language, gets the open instruction: do what the request asks and answer in the language of the request.

Translate uses the language named in the request. When none is named it uses the person's usual writing language, and English when that is unset.

## Memory

The writer reads the same stores the rest of Parlo uses. Terms and abbreviations from the vocabulary list tell it how names and technical words are spelled. Saved phrases tell it the cues the person uses and what they expand to. The app profile gives the tone and the language for the app in front. The profile comes from the existing settings pages and the command line; the writer adds no second dictionary.

## Local tools

The model can ask the server to use one of eleven tools by answering with a single JSON object:

| Tool | What it does |
|---|---|
| `save_note` | appends one line to `notes.md` in the Parlo data folder and shows "Saved to notes." in the island |
| `copy` | puts the text on the clipboard and shows "Copied to clipboard." in the island |
| `search_dictations` | searches past dictations and returns the hits to the model for the final answer |
| `recent_dictations` | returns the last dictations to the model for the final answer |
| `ask_meetings` | searches meeting transcripts and returns the answer with its lines to the model |
| `read_screen` | returns the window title, the focused field, how far the window is scrolled and up to 60 named controls |
| `click_control` | presses one named button, link, tab or menu item in that window |
| `type_text` | types one line into the field that has the focus in that window |
| `press_key` | presses one navigation key in that window: Tab, Shift+Tab, the arrows, Page Up, Page Down, Home, End or Backspace |
| `scroll` | scrolls that window up, down, left or right, by 1 to 10 steps |
| `show_control` | draws a box around one named control and presses nothing, for "where is the Send button?" |

The model decides when a tool is needed from the request in its own language, so "guarda isto nas notas" and "save this to my notes" reach the same tool without a phrase list. The server accepts up to three tool steps per request and only the eleven names above. An answer may carry one tool call, or two calls in order when the request needs two actions. A request may press at most two controls or type at most twice. Every argument is checked: a note is at most 4000 characters and is written as one line, a clipboard text at most 20000 characters, a query at most 200 characters and a question at most 300 characters. A read tool's result goes back to the model, which writes the final answer; the island shows tokens as they arrive. A side-effect tool returns a short confirmation that the island displays without typing anything into the document.

The server holds the first tokens of a reply until it knows whether the answer is a tool call. Plain text streams immediately.

Each tool says what it is doing in one short line before it runs, and the island shows it in place of the answer: `Reading the window`, `Pressing "Reply"`, `Typing the text`, `Pressing tab`, `Scrolling down`. A person watching sees the step, not a spinner with no name on it.

A read says where the window is scrolled, as `Scroll: 83% down`, so a model that scrolled can tell what changed. Measured on this machine with a 200 item list box: one scroll moved the window to 83% and the next read reported it.

## Screen actions

The six screen tools act in the window the dictation was captured in, on Windows. They are off until the person turns on Act in the app window in Settings, Dictation, Text. The screen is read with UI Automation, the Windows accessibility tree. Parlo captures no screenshots and no video. The read returns the names, kinds and values of controls, so the model works from text. It runs on its own thread and gives up after 1.5 seconds, so a busy app cannot hang the writer.

The server enforces these rules:

- only the captured window is read and pressed, and it must still be in front;
- a control is pressed only when its name matches exactly, it is enabled, it is on screen and only one control has that name;
- controls whose names mean send, submit, delete, remove, pay, buy, close, quit, confirm, OK, yes, save, apply, done, cancel, publish, share, upload, overwrite, install, update, accept, reject, transfer, donate, subscribe or follow are refused, in 25 languages; the person presses those;
- `type_text` checks that the focus is in an editable field of the same window; a button, a menu or another program is refused;
- a password field is never read, pressed or typed into;
- `type_text` refuses line breaks, so Enter cannot submit a form, and refuses text over 4000 characters;
- `press_key` presses only the eleven navigation keys above. Enter, Delete, Escape and every shortcut with Ctrl, Alt or the Windows key are refused, so a key can move the focus but never submit, delete or close anything;
- `scroll` moves the scrollable element the focus is in, or the first one the window exposes, and never moves the pointer;
- at most two actions per request and at most three tool steps, then the model must answer with what it has;
- `PARLO_WRITER_ACTIONS=off` turns the six screen tools off even when the setting is on.

After `type_text`, Parlo reads the focused field back and returns what it holds, so the model can check the text that landed. Pressing uses the control's Invoke or SelectionItem pattern. Parlo does not move the mouse or send a click at a coordinate, so a control that supports neither pattern is refused with a message.

## Confirming an outbound action

A control whose name means send, submit, delete, pay, close, confirm, OK or save is never pressed on the model's word. When the person asks for it, the island stops and shows the control name with a **Confirm** button and a **Cancel** button. The person presses one of them.

While the question waits, a thin blue box is drawn around that control on the screen, so the person sees what will be pressed before they press it. The box is a window the size of the control, drawn from the accessibility tree: Parlo still captures no screenshot and no video. It leaves when the person confirms, cancels, or the island closes.

The same box answers "where is the Send button?". `show_control` draws it around one named control for six seconds and presses nothing, so a person can be shown a button instead of being told about it.

Parlo never speaks in this flow. The writer and the screen tools answer with text on the screen and nothing else: no read aloud, no sound, no voice.

- The confirmation is bound to the window the dictation started in, and that window must still be in front when the person presses Confirm.
- It expires after 60 seconds, and only one can wait at a time.
- `POST /write/confirm` takes no control name, so it can only press the control that was already asked for. `POST /write/decline` clears it.
- Escape in the island declines it.
- The model never sees the result: the turn ends with the question.

## Limits

The writer is a 4B model with 4096 tokens of context. It can misread a request, pick a different task cue or call a tool when no tool was needed. Task cues are not a translation layer: a language outside the list still gets the full free-form instruction, and the template only adds precision where a cue matches. With the writer switch on, the server reads the selection and clipboard on each request, so keep the switch off while dictating into fields where copying is unwanted.

Notes are plain Markdown in `notes.md`, and the Dictate page lists the last 100 under Saved notes, each with a delete button that removes that one line. Deleting the last note removes the file.

Review before inserting is off by default. Off, the answer lands at the cursor and Undo in the island removes it. On, the island holds the answer and shows it with an Insert button and a Cancel button; nothing reaches the document until Insert is pressed, and Escape discards it. While review is on, the writer does not type live during its own answer. The switch is in Settings, Dictation, Text.

The switch that sends a dictation to the writer is one setting, shared by the island and the app. Turn it on in the island options or in Settings, Dictation, Text; both show the same state, and it is stored in the configuration, not in the island. Turning it on in the island prepares the writer and shows `Preparing the AI writer` until it answers. With no model or runtime installed the switch turns itself off and the panel says what to install; `/write/prepare` and `/write` answer 409 instead of downloading, and only the Install button in the model list fetches the 2.5 GB model.

Screen actions are Windows only for now. UI Automation exposes the controls of most native apps, browsers and Electron apps, but a canvas, a game or a remote desktop shows little or nothing. The writer cannot open apps or switch windows, and the only keys it presses are the eleven navigation keys.

## Tests

`cargo test -p parlo-cli --bin parlo writer` covers task detection across languages, the free-form fallback, the prompt blocks and their bounds, the reference guard, the tool JSON parser, note writing, argument refusals and the tool loop with its step and action limits. `screen` tests cover the destructive list across languages, exact and ambiguous matching, disabled and hidden controls, the action switch, the window and password refusals and the screen text. One ignored test reads the live desktop: `cargo test -p parlo-cli --bin parlo the_desktop_can_be_read -- --ignored --nocapture`. `generate` tests cover the request body with extra turns.
