# Changelog

All notable changes are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows [Semantic Versioning](https://semver.org).

## [Unreleased]

### Fixed
- Share mode now speaks HTTPS with a self-signed certificate generated on first use and kept with private permissions, requires an eight digit PIN and hides the PIN from the settings state. Repeated wrong tokens lock the local and remote listeners for one minute like the share PIN.
- A settings request is validated completely and saved once, so an invalid field later in the same request no longer leaves earlier fields saved.
- The updater unpacks archives in Rust, keeps the previous payload in `parlo.previous` and adds `parlo update --rollback`. The CLI no longer exposes the `--engine sidecar` reference adapter.
- File dictation keeps the history id it just stored instead of reading the latest entry again.
- The local server policy now allows the inline styles, data images, blob audio and blob audio worklets the interface uses, and the theme boot script is an external file, so the window styles, sound previews and microphone recording work under the policy.
- Security headers, including the content security policy, are sent on file downloads, named exports, audio replies, NDJSON translation streams and server-sent events, not only JSON replies.
- Updates download the archive with the Rust HTTPS client, verify its SHA-256 in Rust, wait for the restart button instead of replacing files during the download, close the app window cleanly when the server exits for a restart, and keep the update staged until the user presses Restart.
- The release workflow writes the release note body from `docs/releases/vX.Y.Z.md` and puts `parlo-engine-rs` in the Windows installer payload.
- Share mode serves only pages, translation, speech, live audio and the OpenAI compatible routes, and locks the share port for one minute after eight wrong PINs. Private routes require a token in local mode too, and the websocket stream validates its query token or ticket without a double check.
- The remote speech server address must use HTTPS unless it points at this computer, so the key and audio do not go in plain HTTP to a public host.
- The configuration and address files are written with owner-only permissions on Unix, the app passes the server token in its environment instead of the command line, and the app token comes from the operating system random source.
- The app checks the complete settings request before saving, saves once, and now persists the locale setting and reports every recogniser in the settings state.
- JSON strings escape every control character, multipart parsing matches the exact boundary, the sidecar checks the sequence number and waits longer for long jobs, file dictations keep their mode, and the locale setting no longer restarts the engine.
- The shell installer checks the Linux architecture, links the CLI too, and both installers unpack into a staging folder before replacing an existing install.
- The Rust engine answers every wire operation the app sends. `flush`, `translate_file`, `clean`, `embed`, `diarize`, `load`, `unload` and `lifecycle` no longer return `unknown op`, so ending a dictation, cleaning text, voice matching and speaker turns fail with a clear sentence instead of a protocol error, and whole file translation falls back to chunked frames.
- The sidecar waits at most 90 seconds for an answer and skips stray non JSON lines, so a wedged engine fails with a reason instead of hanging the dictation.
- An unknown target language no longer reads aloud in an English voice. The engine says no voice is installed and the app shows it.
- Home shows whether the microphone opened, retries while the server has not answered, and labels the facts by field instead of by position.
- The island no longer announces every control through a live region, hides its closed panel from the tab order, escapes model names, reports failed installs, and stops waiting for the writer when the person presses Escape.
- Dialogs trap the Tab key in the top layer, Escape closes through the dialog's own path and stops there, and a confirm button waits for its action with the error shown in place.
- The Updates page reads the channel from settings and shows Restart to finish whenever a download is ready, even if the last feed check failed.
- The release feed is fetched over Rust HTTP with a 15 second timeout and a 2 MB cap, instead of spawning PowerShell or curl.
- The local server sends a strict content security policy, `nosniff` and `frame-ancestors 'none'` on every response.
- The README now matches the app: four rail destinations with the rest under More, Settings as five groups, six welcome steps, and the recorded 375 ms dictation figure.
- The island becomes focusable while its options are open, so the switches and the type field can be reached from the keyboard. Each welcome step moves focus to its heading.
- The remote server address, model and key travel to the engine over the pipe instead of the child process environment, and the cascade and Rust engines answer the new `remote_config` operation.

### Added
- Phonon 31M joins read aloud as the first engine for English: 64 MB of Apache-2.0 weights, seven voices from the Gradium catalog, and 0.29 to 0.40 real time on a processor. English now starts with Phonon, then Supertonic-3 for its 31 languages, then Zonos3-Mini for emotion and cloning; the person can still switch voices and engines.
- The listening panel can run blind: `panel.py rate --blind` hides the system and clip id and shuffles the clips, and `--seed` repeats the same order. A rating file keeps the system for the report.
- Meetings takes audio and video recordings. The Meetings page has a composer
  with a title, a language hint and a speaker count, and a queue where each job
  shows four steps with a percentage. Stop keeps the file for Try again, a
  failed job shows why and keeps Try again, and removing a job leaves the
  meeting. A finished recording opens with its transcript, a player that seeks
  from any time in the transcript, and exports in Markdown, SRT, VTT and HTML.
- Meetings also takes a pasted transcript, including SRT and VTT cues, and asks
  the local model for a follow-up email when one is configured. An upload left on
  Auto reads the language from the first seconds of the audio. The summary now
  lists questions raised, plays the recording from any time, copies the recap,
  renders a local model's Markdown answer, and shows the reason when a local
  model fails and the rules answer instead.
- A live meeting keeps one WAV recording that mixes the microphone and what the
  computer plays, with the same synced player as an uploaded recording. Lines
  take the moment their sound starts, and the call ends without waiting for a
  slow system transcription.
- Ask across every meeting uses the local model when one is set, with a bounded
  excerpt of up to four transcripts and a byline naming the model. Without a
  model, Catch up lists both the decisions and the next steps.
- Decisions, tasks and questions can be added by hand to the summary, marked
  done or removed, and appear in the follow-up, the exports and the shared page.
- A live call now sends a dictation frame that is still in flight before it
  closes, waiting at most 1.5 seconds, and ignores a late answer. The recording
  player has a Download button that saves the WAV with the meeting title.
- Exports list the questions raised, and SRT and VTT cues end at the next line
  with at least one second on screen.
- Review before inserting is a setting for the AI writer, off by default.
  Turned on, the island holds the writer's answer and shows it with an
  Insert button and a Cancel button; Escape discards it and nothing reaches
  the document until Insert is pressed. Typed, simulated runs on the island
  page covered the hold, the Insert and the discard.
- Saved notes can be deleted from the Dictate page. `POST /notes/delete`
  removes one line by its text, answers 404 for an unknown note, and removes
  the file when the last note goes.
- Measured writer latency is published in `docs/BENCHMARKS.md`: 0.06 to
  0.13 s to the first token and 0.58 to 0.93 s in total on a warm Qwen3 4B on
  this machine, with the answers and the misses written next to the numbers.
- The AI writer switch is one setting now. It was stored only in the island
  overlay, so the app could not show or change it. It lives in the
  configuration and the island reads it, so Settings, Dictation, Text and the
  island show the same state.
- Saved notes have a screen. The Dictate page lists the notes the writer
  saves, newest first, from `GET /notes`; up to 100 are read.
- The AI writer says where it stands. On Windows it carries a Beta tag in
  the Dictate page, in Settings, Dictation, Text, and in the island, where
  the switch reads "AI writer Beta". On macOS and Linux the same places read
  "Coming soon", the writer switches are off, and a sentence says that
  dictation, translation and the voices work there now. The state comes from
  one function, `aiStage`, so the three places cannot drift apart.
- Parlo points at a control without touching it. `show_control` draws the same
  box the confirmation uses around one named control for six seconds and
  presses nothing, so "where is the Send button?" is answered on the screen.
- A question about the window is answered without a tool call: the prompt
  carries the title of the window in front and the focused field with its
  value, read with two accessibility calls and no tree walk. Measured on this
  machine: "What does the window in front say?" answered from the title with no
  step and no tool call.
- A screen read says how far the window is scrolled, as `Scroll: 83% down`, so
  a model that scrolled can tell what changed. Measured on this machine with a
  200 item list box: one scroll moved it to 83% and the next read reported it.
- The island says what the writer is doing while it does it: `Reading the
  window`, `Pressing "Reply"`, `Typing the text`, `Pressing tab`,
  `Scrolling down`. Before, a request that used a tool showed a spinner with no
  name on it until the answer arrived.
- A confirmation draws a thin box around the control it is about to press, so
  the person sees the target before they press **Confirm**. The box is a window
  the size of the control, taken from the accessibility rectangle: no
  screenshot, no video, and it leaves when the question is answered.
- The island takes a typed request. The field beside **Start** sends what you
  type through the same path as your voice: with the AI writer on it is a
  request to the writer, and with it off the text is written where the dictation
  would land. One session can mix speaking and typing, and a sentence you would
  rather not say out loud never reaches the microphone.
- An outbound action is the person's decision, and Parlo asks them. When the
  request is to send, submit, delete, pay, close, confirm, OK or save, the
  island stops on the control name with a **Confirm** and a **Cancel** button
  instead of refusing. The pending press belongs to the window the dictation
  started in, expires after 60 seconds, is used once, and `/write/confirm`
  takes no control name, so it can only press what was already asked for.
  Escape declines it.
- The AI writer moves through a window without the pointer. `press_key` presses
  Tab, Shift+Tab, the arrows, Page Up, Page Down, Home, End and Backspace, so a
  form is filled field by field, and `scroll` moves the scrollable element the
  focus is in. Enter, Delete, Escape and every shortcut are refused, so a key
  moves the focus but never submits, deletes or closes anything.
- The AI writer can read the window it was started in and press safe controls.
  Three tools (`read_screen`, `click_control`, `type_text`) use the Windows
  accessibility tree and capture no screenshots. Outbound, destructive and
  confirmation controls such as OK, Yes and Save are never pressed on the
  model's word in 25 languages, password fields are never touched, typing needs
  an editable field in focus, it is
  one line at a time, and a request may act twice at most; when the model writes
  two tool calls in one answer they run in order within that same limit. After typing, Parlo
  reads the field back and tells the model what is in it. The tools stay off
  until Act in the app window is turned on in Settings, Dictation, Text.
- Zonos3-Mini reads aloud with an emotion, a whisper and a pace in one
  Apache-2.0 model, in 43 languages, with nine voices and no licence gate.
  A read aloud tag becomes a control the model acts, so `[warm]` or `[sad]`
  changes the delivery and not the speaker. The model is 1.1 GB and runs on
  the processor; the server binary is built from the Zyphra sources and sits
  beside the weights.
-   The island can write what you ask instead of what you say: with the writer
  switch on, the spoken words go to a local language model (Qwen3 4B through
  llama.cpp, downloaded once) and the words it writes land in the field as
  they are made. Pressing the AI writer title opens the model menu: the two
  writers on offer (Qwen3 4B and Gemma 4 E4B, both Apache-2.0), each with
  its size, an install button for a model that is not on disk yet, a turning
  border while it downloads, and a Use button once it is ready.
- The AI writer reads the app in front, the selected text, the clipboard and
  the last three dictations, and uses the vocabulary terms, saved phrases and
  the profile tone on the same machine. Thirteen task templates (translate,
  shorten, summarise, formal, casual, expand, reply, email, list, fix,
  continue, ideas, rewrite) pick their instruction from cues in nineteen
  languages, and every other language keeps the free-form prompt. Five local
  tools let it save a note, copy the result, search past dictations or
  meetings and answer from them; the island shows the note or copy
  confirmation without typing it into the document.
- A read that asks for an emotion still plays when the emotion engine cannot
  load: the voice reads the words and the app says why the emotion is missing,
  in place of an error with no audio. Measured here with IndexTTS-2 on a 15.9 GB
  machine: 200 in 58.7 s, with the reason in `x-parlo-emotion-note`.
- Every voice in the catalogue acts an emotion. The emotion engine used to
  refuse a voice it had no recording of, so a tag on a Kokoro or a Piper voice
  was dropped without a word; the voice now reads one short sample of itself,
  keeps it beside the voice, and the tag lands on the voice a person chose.
- A designed voice reads at the step count under Voice settings, and a read
  that was made before comes back from the cache. Measured here: 64.0 s for two
  sentences at 32 steps, 8.1 s for one at 8, and 0.026 s for the same text
  again.
- The Voices page says how many voices a licence keeps hidden: 1 098 for
  OmniVoice, so a blocked engine is a number to unlock instead of a silence.
- A designed voice whose engine cannot run says why, in one sentence about the
  licence, the switch or the weights, instead of reading in a different voice.
- The Home page shows what the machine is doing right now: whether the engine
  is ready, which engine and speech model answer, the chosen microphone and the
  last line. It keeps asking until the engine is ready, so a start that takes a
  few seconds no longer leaves the page saying it is still loading.
- A cloned voice reads over a stream and shows in the voice list. A saved
  profile is handed over in one piece, because the cloning engine has no part
  boundary, so `/v1/text-to-speech/<clone-id>/stream` and `/v1/audio/speech`
  answer for a profile instead of refusing to. `GET /v1/voices` lists each
  usable profile with its language and `installed: true`, so a client can
  discover a cloned voice the same way it discovers a catalogue one.
- A cloned voice carries how hard it follows its reference (guidance, 0 to 3,
  default 2.0), how much it may depart from its most likely sound (variety,
  0 to 1, default the model's own choice) and how a long text is cut into
  blocks (0 keeps it in one piece). Under Voice settings, beside the step
  count. A request may set any of them itself, and what it asks wins.
- `wav_44100` is a writer in `/v1/text-to-speech`: the audio is resampled to
  44.1 kHz before it is wrapped. `wav_16000` and `pcm_16000` now also carry
  the rate their name promises, instead of the engine's.
- Speak tags reach a cloned voice now. `[slow]`, `[fast]` and the level tags
  set the pace and the loudness of a profile read, which used to be read at
  one fixed pace with no shaping. The engine's inline tags (`[laughter]`,
  `[sigh]`) already reached it.
- A cloned read without a language is told the language the voice was
  declared with, instead of leaving the model to guess.
- The cloning wizard shows the verdict the server measured for the reference:
  clipping and silence, which the window could not know, now decide the
  words it shows.
- A cloned voice is read at a step count the person chooses, 8, 16, 24 or 32,
  under Voice settings. The engine is declared with that count, so the voice
  keeps it and an engine that has no steps ignores it. 32 is the default and
  keeps the most of the voice; 16 reads about twice as fast and keeps less.
- The OmniVoice engine writes the time each stage takes to its log: the model
  load, the clone prompt, every take of a read and the encoding. A slow read is
  now a number per stage instead of one total.
- Warming a cloned voice builds the prompt of the voice that was asked for and
  no other, so a start no longer transcribes every installed reference.
- A take says the step count it was read at, so the clips of one voice can be
  compared by what made them. `POST /voice/match` writes it, and the Voices page
  lists the measurements with their similarity and a play button.
- The same measurement can clean the reference first: `denoise: true` gates the
  room noise out of the reference before the read, so one voice is measured with
  and without a cleaned reference instead of trusting a guess.
- `trim_silence` works with `stream: true`: each part loses the engine's own
  silence at its head and tail, so a streamed read no longer answers 400.
- A voice is measured against its reference at a chosen step count: `POST
  /voice/match` reads one short sentence at 4 to 64 steps and answers the
  speaker similarity, the time it took and the take. The Voices page shows the
  number beside 8, 16, 24 and 32 steps, so the price of a faster read is a
  measurement on the person's own reference.
- A pause says how long it is: `[pause 500ms]`, `[pause 1.5s]` or `[pause 250]`,
  up to ten seconds, and a longer one stays as text instead of swallowing the
  rest of the line. A bare `[pause]` keeps its 400 ms.
- A request can set the paragraph gap with `paragraph_gap_ms` (0 to 5000, by
  default 600) and cut the engine's own silence at the head and tail of the
  read with `trim_silence`. Both speak on `/v1/audio/speech` and on
  `/v1/text-to-speech/{voice}`.
- A blank line is a paragraph. It gets 600 ms of silence, and each paragraph
  opens neutral, so a mood set in one never runs into the next by accident.
- A tag can close: `[slow]…[/slow]`, `[fast]…[/fast]` and
  `[emphasis]…[/emphasis]`, so one phrase slows down and the next one does not.
  Scopes stack and unwind, and an unclosed one simply ends with the text.
- `[spell]…[/spell]` reads a word letter by letter, for a code, a name or a
  serial number that a voice would otherwise swallow.
- Every reaction the OmniVoice tokenizer reads is a tag: `[sigh]` and
  `[laughter]`, then `[confirmation-en]`, `[question-en]`, `[question-ah]`,
  `[question-oh]`, `[question-ei]`, `[question-yi]`, `[surprise-ah]`,
  `[surprise-oh]`, `[surprise-wa]`, `[surprise-yo]` and
  `[dissatisfaction-hnn]`. The tag is the token, so the model receives exactly
  what it was trained to read, and the tag menu offers the six that carry their
  weight in English.
- OmniVoice reads in full precision on a processor and in half precision on a
  card, picks CUDA, Metal, XPU or DirectML, and takes one thread per physical
  core. Full precision read the same sentence 7.4 times faster than bfloat16 on
  a Ryzen 5 3600, which has no bfloat16 arithmetic, so a processor no longer
  pays for arithmetic done in software.
- OmniVoice keeps the model's own 32 steps. Cutting them made the read faster
  and the clone worse: the same sentence kept a speaker similarity of 0.72 at 32
  steps, 0.58 at 16, 0.13 at 8 and 0.06 at 4, measured against the reference
  with the cascade speaker model. `PARLO_OMNIVOICE_STEPS` still sets a number
  for a machine that prefers the speed.
- The clone prompt of a voice is kept beside its reference and read from there,
  and a reference that cannot be transcribed still gets a prompt, so a small
  machine adds a voice instead of reporting a paging file error.
- OmniVoice is warmed by `/warm` and answers `load`, so the model and the clone
  prompt of the chosen voice are ready before the first read.
- Listen reads the recap out loud with a voice installed on this computer, so a
  person can hear the meeting while walking or driving. Nothing is sent away.
- Share page writes the meeting as one clean page: the recap, the decisions, the
  tasks that are done and the transcript. It opens in any browser and prints, and
  the person's own notes stay out of it.
- A task can be closed from the meeting page. The row turns to `Done`, the count
  says how many of how many, and the card in the list says the same.
- The first meeting list offers an example call. One press writes a short call to
  the folder, so a person sees the recap, the decisions, the tasks and the
  transcript before recording anything. It deletes like any other meeting.
- Ask all your meetings: one box on the Meetings page reads every transcript on
  this computer and answers with the lines that carry the answer, each one a
  link to the meeting it came from. No model is needed.
- A meeting can be searched while you read it: the field beside Copy all keeps
  the lines that carry the word and says how many of them do.
- The meeting island takes a note while the call runs: press `Note`, type,
  press Enter, and the line lands in My thoughts with its moment. The button that
  wrote the words `Marked here.` into the transcript is gone.
- A meeting says when no model is set, on the meeting page and on the Meetings
  page, in one sentence a person can act on: what the rules still do, what a
  local model would add, and one link that opens the page that sets it up.
- A finished meeting names itself from its first decision. A meeting that ended
  as `Meeting` becomes `To launch on fourteen days.`, and a name the person
  typed is never replaced.
- An answer that finds nothing offers one way forward: `Show what the meeting
  settled` opens the Summary screen.
- A meeting keeps the sound of each line on this computer. The Transcript
  shows a play button on a line that has sound, and the sound leaves with the
  meeting when it is deleted.
- Ask answers in the words of a local model when one is set: the question and
  the transcript go to the model on this computer, and the answer arrives with
  the lines that support it. A model that does not answer leaves the answer from
  the transcript and says so in one sentence.
- The main window shows a pill while a meeting records: `Recording Weekly
  pricing sync · 0:09 · Open pad`. It opens the pad, it counts the minutes, and
  it leaves when the meeting ends or when the pad stops answering.
- The five meeting tabs answer the arrow keys and name the screen they open,
  so a keyboard reaches Follow-up without tabbing through every tab.
- The meeting island says when the microphone or the recogniser does not answer,
  and points at the settings that fix it. Before, a missing microphone wrote a
  line into the transcript under the name Parlo, and a silent failure looked
  like a call nobody spoke in.
- A meeting is found by what was said in it. The search on the Meetings page
  reads the title and the whole transcript, so a word from the conversation
  opens the call it came from.
- The name on a line of the transcript is a control. It opens one field, and the
  real name replaces `Speaker 2` on every line of that voice; the guess Parlo
  makes never overwrites a name a person gave.
- The answer to a question can be kept as one of your own notes with one click,
  so the sentence that mattered lands in My thoughts and stays out of the
  follow-up.
- A meeting hears what the computer plays, not only the microphone: the engine
  records the sound of the call, keeps only the parts that carry speech, and
  transcribes them as their own speakers, so a Zoom or a Teams call leaves the
  whole conversation. Windows only, and nothing leaves the machine.
- A meeting opens on three tabs, as the reference does. Summary holds the recap,
  the decisions and the actions; My thoughts holds the words you type during the
  call, in a tab of their own, out of the follow-up and apart in the export;
  Transcript
  holds the conversation as bubbles with one control that copies all of it.
- The meetings list has a search by title and shows the first decision under
  each meeting, so the right note is found without opening it.
- The meeting island notices a call: when Discord, Zoom, Teams, Meet, Webex,
  Skype, Slack or Whereby is on screen it says so under `Start a meeting`, and
  the meeting it starts takes the name of the application.
- Catch up, in the meeting island: one press reads the call so far and shows
  what was decided and what is still to do, without leaving the call.
- A meeting writes its follow-up: the Follow-up button on the meeting page puts
  the decisions and the next steps into a short email, in a subject and a body,
  and copies it. No model is needed.
- Write while I speak, under Settings, Dictation, Text: with it on, the words
  land in the field as the recogniser hears them, and the finished sentence
  replaces them when the recording stops. It needs the Type or Paste mode.
- Translation has a box of its own: type or paste a sentence, press Translate,
  and read it in the other language through the translator the modes install.
  The page also tests a local translator in place, next to its row.
- Voices and Models carry Refresh. It reads the folders on disk again and says
  what it found, so a model copied onto the machine by hand appears without a
  restart.
- Every voice card reads a line written for that voice, in its own language and
  with its own character: an old man remembers the road he grew up on, a child
  talks about the cat on the table, and eleven languages, Portuguese of Brazil
  and of Portugal included, each get their own line.
- Switching mode compares the two modes and lists the models only the old one
  uses, with their size, before it installs the new ones. A model both modes
  share is never offered for removal, and the app reloads when the download
  ends so the new mode is usable at once.
- Parlo knows three states and acts on them. With the window in front it is
  active and keeps the models warm. When the window loses focus it is hidden,
  and a model unused for three minutes leaves memory. Five minutes of no input
  while hidden makes it paused: a model unused for thirty seconds leaves, one
  speech engine stays at most, and the next sentence loads what it needs. A
  window that closes or crashes still ends paused, because the server counts
  the silence itself.
- Settings, Data, Power shows the state, the models and the speech engines in
  memory, how long since the last input, and a button that frees everything at
  once.
- The window answers before the models load: the speech voice is warmed first
  only when it starts visible, so a copy that opens in the background pays for
  no model until someone asks for one.
- Settings gains Credits, under Rules. Every model Parlo offers sits on a
  card with the source it comes from, the licence line that source asks to
  be repeated, whether that licence keeps commercial use open, and a link to
  the page it came from. The cards filter by what the model does, and one
  button copies the whole list, licences included.
- Every speaker in a Dialogue has a panel of its own: the same voice menu
  as Read, its own speed and voice style sliders, and a Hear button. The
  page sliders stay as the default for a new speaker, and the server reads
  each turn at its own pace and style.
- A meeting shows who spoke, and why that name is on the voice. A panel lists
  each speaker with line counts and the sentence that proved the name, and a
  name given by hand survives a rename. Renaming from a bubble sends the
  raw voice label, so a second rename no longer fails.
- A meeting lists its key moments: each decision and task with its moment,
  and Find jumps to that line in the transcript.
- A meeting's follow-up is editable on the page. Write follow-up fills the
  subject and body, Copy copies them, and Open in mail opens the mail app
  with both filled in. Nothing is sent by Parlo itself.
- A meeting can be translated in place. Translate reads the transcript in
  chunks under the translator limit through the translator in use, and says
  so when no translator is installed.
- The meeting search reads titles, transcripts, speakers, decisions and
  tasks, so a name or an owner opens the meeting it came from.
- A meeting without a real title suggests one from its first decision, and
  Use title saves it through the title route.
- A meeting filters its transcript by speaker: All and each shown name
  filter the lines, beside the word search.
- Numbers, money, times and weekdays are highlighted in the transcript, so
  a price or a deadline is seen without reading the whole line.
- A meeting carries three guides, Standup, 1:1 and Review. Pick one and it
  lists the questions to close the meeting; it writes nothing.
- A transcript line can be edited. Edit saves through `/meeting/edit`,
  and decisions, tasks and the summary are read again from the new words.
- Names come from the conversation: a line that calls someone by name and the
  answer that follows give that speaker their name, and so does an introduction
  (`sou o Bruno`, `I'm Ana`). Every line of that person takes it, the island shows
  it as it happens, and the evidence is kept.
- The meeting pad is a small island over the call, not a sidebar: it shows the
  clock and the last lines, and its `End` button, or the same shortcut again,
  closes it and opens the meeting in Parlo.
- A new book is made in four steps instead of one crowded page: the file or the
  text, the chapters Parlo found, the voice of each person, and the words the
  book says its own way. A bar fills as the steps pass, every step is a chip you
  can return to, and nothing is written until the last button, so a cancelled
  book leaves nothing behind. The shelf is now one button and the books it holds.
- A folder is chosen, never typed: the models folder opens the system file window
  with a Choose button. The book step dropped its path box, so a book is dropped or
  picked in the same window.
- A book comes in from a file you drop on the page or pick from a file chooser, and
  Parlo reads it at once: the chapters, the lines and the people it found show on
  the next step, with the first lines there to read. An EPUB keeps the title and
  the author its package names.
- A book keeps the audio it already has when it is saved. A line holds its take,
  its takes and its times while the engine would read the same words in the same
  voice at the same pace, so changing the cast, a paragraph or the cover of the
  book no longer throws a rendered book away. A paragraph that changed is read
  again; the rest is reused.
- A book is big enough for a real book: 2,500 lines, 200 chapters and 32
  characters. A paragraph over 1,000 characters is read in parts at the end of a
  sentence, and a heading the book numbers itself, `2.1 Modelo de Dados`, becomes
  a chapter instead of staying inside the one before it.
- A chapter is renamed, moved with two buttons or deleted with the audio of its
  lines, and a book is deleted from the shelf with its render. While a book
  reads, the page says how many lines have audio; when a line fails, the page
  says how many and asks for a fix. Moving to another line saves the paragraph
  on screen first.
- The `.m4b` is leveled at -18 LUFS and -2 dBTP instead of keeping the level of
  its loudest chapter, its tag says what was measured and what was applied, and
  the file carries the title of the book.
- A line can be read by a voice of its own, chosen beside its speaker, and the
  speaker is now the character's name rather than its id.
- Voice Creation replaces Cloning in the sidebar. It opens with two cards,
  Cloning and Design, and Cloning runs in four steps: terms, name, samples,
  consent. A voice takes several WAV files; each is checked for type, size and
  length, and the page shows the total seconds and whether the set is enough.
  Saved voices play from the list. The terms need a tick before the flow moves
  on, and a summary line keeps the name, the language and the clips in view.
  Design adds ten quick choices for tone, age, pace and accent, a speed slider,
  and a Keep it button. A saved brief keeps its description, language and speed,
  and each brief is a card with a play button. Design runs in three steps: the
  brief, listen, saved briefs. Recording starts from a sentence in the chosen
  language, and the cards say that more seconds give a better clone. The quality
  bar counts up to ninety seconds, which is the longest sample Parlo takes, and
  the recording screen shows a full script with its own language picker, and the flow ends on a Voice ready panel with
  the sample and a way to start again. Design
  keeps the last three takes
  with a play and a download. Each cloning sample can be played before it is
  used, and a clearly noisy take gets a soft note that it still works.
- Voice Design opens with four sample briefs: one click fills the line and the
  description. A saved brief has Use next to Hear it. Cloning shows its four
  steps as chips, so you can jump back to a step or forward to one you finished.
- Dubbing starts from a pasted link or a file. The languages come from a
  searchable list with flags, and one dub is queued for each language chosen. A
  ten-step Speaker similarity control decides whether Parlo cleans the source
  accent before it reads. Previous dubs sit in a table with their language, line
  count and file format.
- A book keeps a pronunciation list of its own: the word as written and how it
  sounds. A rule covers the whole word only, so `SELECT` reads as `select` and
  never touches `selection`. The rules change the text the engine reads alone,
  so the line, the EPUB and every take keep the words the author wrote.
- The Cast group edits the people of a book, not only their voices: type a name
  in place, add a character on a voice nobody else has, and remove one so its
  lines move to the Narrator. A paragraph names its speaker from the same cast,
  and the chapter list shows the character name instead of `c1`.
- Setup is six pages with a progress bar that fills as you go. One page asks
  before it reads the memory, the threads and the free disk, then recommends a
  mode for that computer. A bar slides between the five modes and the page shows
  the models the chosen mode installs; Change opens the models for that job
  inside the setup, so the app cannot be reached by accident.
- Every voice has its own mark: a bright geometric shape, a circle, square,
  triangle, diamond, hexagon, star, heart or drop, in one of ten colours, with a
  gloss, a rim and a drop shadow. The flag beside each voice covers forty-six
  countries. Cards lead with the shape and the name, and close on one round
  white play button.
- The Read page picks its voice in a window of its own: a language list and
  chips for voice, age and accent on the left, a search field and the installed
  voices on the right, with a preview button on every row. Each row shows the
  name, the character, the language and the flag.
- Two more translators join the library, so one model answers every pair: M2M100
  418M, 1.9 GB under MIT, and Opus-MT many to English, 300 MB under CC-BY-4.0,
  beside NLLB-200. The Complete and Dubbing modes install M2M100, the app sets
  `PARLO_CASCADE_MT` by itself, and each model has its own terms sheet with the
  licence and the links.
- The window shows a brand mark before the engine answers: the bars breathe
  one after another under a moving line, and the same `p` tile is the icon in
  the taskbar and the shortcut.
- A voice card leads with its character, such as `Warm, Female` or `Deep, Male`,
  above the language, the engine and the size, so the file names stay out of
  the way. The Kokoro voices carry that label; the rest say their language.
- The Voices page narrows its list with one Filter button instead of four rows
  of language, engine, accent and gender chips, and hides the basic system
  voices until the switch asks for them.
- The Activity page opens on an Overview that draws a year as a grid, one
  square per day, shaded by what Parlo did that day: lines dictated or read,
  meetings, dubs and books. Two arrows move the year, the busiest days are
  darker, and a side card counts where the work came from. `GET /history` takes
  `all=1` and answers every line that retention still keeps.
- `POST /v1/audio/speech` takes `direction`, five optional words — tone,
  pacing, emotion, character and context — that every voice in the build
  carries out: the pace and the level reach the engine as before, and the
  pauses between sentences plus a 320 Hz shelf are applied to the whole read,
  so a voice trained for none of these still reads slower, softer or brighter.
- The Read page carries the five directions beside the voice and one tag
  menu that groups its tags: pauses (`[pause]`, `[long pause]`, `[short pause]`,
  `[sigh]`), volume, delivery (`[whispering]`, `[shouting]`, `[excited]`,
  `[calm]`, `[sad]`, `[angry]`, `[laughing]`), pace (`[very slow]`, `[slow]`,
  `[fast]`) and tone (`[warm]`, `[bright]`, `[serious]`, `[playful]`,
  `[surprised]`, `[tender]`, `[confident]`, `[dramatic]`, `[tired]`), with
  Portuguese names for the new tags and one example that shows them.
- `parlo dub --clean-voice`, and a switch on the dubbing page, run DeepFilterNet
  over the source before it is recognised, so noise and music do not reach the
  recogniser. The written stems keep the audio as recorded, and a machine without
  the cleaner reads the voice as it always did. Measured against Demucs on one
  mixed file in `docs/eval/runs/2026-12-08-deepfilter.json`.
- `POST /v1/audio/transcriptions` with `response_format=verbose_json` answers the
  start and end of every word, taken from the recogniser's own token times; the
  measured run is in `docs/eval/runs/2026-12-08-word-times.json`.
- A dub to English separates the speakers with the campplus speaker model and reads
  each one in a clone of their own audio, when the Chatterbox engine is switched on
  and both models are installed. The map is fixed before the render starts, and the
  report and the app carry the speaker of every line.
- `scripts/mt_matrix.py` measures every pair the package index can serve, and
  `docs/LANGUAGES.md` now carries the result: eighteen directions pass the
  structural gate, two are published below it with the sentence that fails, and
  the six pairs with no published weights say so instead of hiding behind an
  “experimental” label.
- Five more translation pairs install and are measured: English to Spanish,
  Portuguese to Spanish, Spanish to Portuguese, English to French and French to
  English. Each one was run through `mt_gate.py` over twenty sentences of its own
  corpus and cleared with numbers, clocks, negations and completeness at 1.000 and
  names between 0.900 and 1.000, on Windows 11 with four threads. The references
  are the project's own and no native speaker has read them, which
  `docs/BENCHMARKS.md` states next to each table.
- `POST /models/download` and `POST /models/download/<id>` accept any model the
  registry carries instead of six hard coded ids, so every voice and every
  translation pair the app lists can be downloaded from the window. `voice-br`,
  the Brazilian voice, also reaches the installer: it was missing from the
  choices, so asking for it failed before any byte moved.
- The README carries a screenshot of the window again, taken from the running
  build rather than drawn.
- Voices are a list again, sorted into language groups: a plain colour orb, the
  name, a readable descriptor (`Female · British English · Kokoro 82M`), a play
  button and **Use**. The descriptor is derived from the voice id and the
  catalogue, so it says what the voice is instead of repeating `CC-BY-4.0` on
  every row; licences and their acceptance receipts stay in Engines and Licences.
- The rail's icons sit in small tinted tiles, one colour per section, and the
  collapsed rail keeps the brand mark, the voice orb and the expand toggle
  visible at narrow widths too. The voice block in the rail now shows the same
  colour orb as the Voices page.
- Hearing a voice no longer spills text out of its round play button: the busy
  state is a spinning icon there, and popovers are clamped to the viewport.
- Previews no longer pay the synthesis price twice: the first render of a voice
  is written to `previews/` in the data folder and every later request answers from the file.
  On this machine a Kokoro Chinese preview took 3.6 s the first time and 0.065 s
  from the cache, same bytes; the Voices page also prefetches a card when the
  pointer or the keyboard focus reaches it, and the button says **Hearing…**
  while it waits instead of looking dead.
- Home is rebuilt around three illustrated cards (Read, Dictate, Clone) with flat
  vector scenes in tinted panels instead of the metallic spheres, the duplicate
  format grid is gone, and the palette gained violet, coral, mint, amber, sky and
  rose tokens for both themes. Section blocks no longer carry 120 px of padding
  each, which is what left the page looking half empty.
- Home is reorganised like a creation hub: a time-of-day greeting, taller
  illustration panels, quick links to the tools, recent activity on the left,
  and the voice in use with its play button next to the first-steps checklist
  on the right.
- Copy that still described the product as Portuguese and English is gone from
  the model packs and the app guide: translation and dubbing are the two
  Portuguese and English pairs, while reading aloud covers every language an
  installed voice covers, eight on the reference machine.
- Pocket TTS is a reading engine now, not only a narration one: twenty six
  neural voices speak Portuguese, English, French, Italian, Spanish, German
  and Dutch at 24 kHz on the processor — `Parlo Rafael` in Portuguese,
  `Parlo Alba` in English, `Parlo Estelle` in French, `Parlo Giovanni` in
  Italian, `Parlo Lola` in Spanish, `Parlo Juergen` in German, `Parlo Daan` in
  Dutch, and a further nineteen speakers in Portuguese, each checked to
  generate audio here. Read aloud takes them in German and Dutch, where no
  other neural engine here reads, and offers them second in Portuguese, because
  the model reads Portuguese with a Brazilian accent and Piper keeps the
  European voice first. Measured warm on this machine, the Portuguese voice
  reads 4.24 s of audio in 2.17 s (real time factor 0.51) with a one time
  1.60 s model load; the data and its conditions are in `docs/BENCHMARKS.md`.
  The weights download on first use under CC-BY-4.0.
- Numbers, hours and percentages are words before a Pocket voice reads them:
  `12 euros` is `doze euros` and `8:30` is `oito e meia`, in Portuguese and
  English, because the model read the digits badly. The expansion lives in
  `engines/tts-pocket/spoken.py` and both the engine and the listening sheet
  use it; the other five languages still receive the digits as written.
- `parlo eval` now measures the shape of a voice, not only its words: peak,
  clipped share, silence share and how much the energy moves between frames,
  per sentence and as a `voice quality` summary, and `tools/voice_sheet.py`
  writes a listening sheet for the twenty Portuguese Pocket voices whose
  1 to 5 ratings feed the same report, so naturalness has a way to be
  measured instead of guessed.
- The welcome screen plays the product before asking anything: **Hear Parlo now**
  reads one sample sentence per language (the computer's language, the
  configured one, and English) with the best voice already installed, so a new
  install hears a voice without a model download. The button reports
  **Reading…**, names the voice that speaks, and turns a missing engine into a
  sentence with a link to Models; **Skip setup** is untouched.
- Home shows a **First steps** checklist until setup is done, a sentence has
  been read, and a voice of your own has a sample. Each line reads real state
  (the onboarding answer, a local receipt from a finished read, the voice
  profiles), survives a reload, and the panel disappears at three of three.
- Ctrl and K is now a command palette and not a list of links: **Read what I
  copied** speaks the clipboard, **Open Read with what I copied** carries it to
  Read, and Dictate and Dubbing open from it. Arrows, Enter and Esc work, the
  input keeps its caret and reports the active row to screen readers, an empty
  clipboard says so, and a refused clipboard asks for Ctrl and V instead of
  failing silently.
- A Read page (`#/read`): paste anything, pick an installed voice, set the pace,
  insert a tag (`[pause]`, `[louder]`, `[whispering]`), and read it or download
  the WAV. The voice list is grouped by language with this language first and
  the engine's recommended voice marked, and Ctrl and Enter starts the reading.
  It is the front door the product was missing: until now text to speech was
  reachable only through a sample, a book or a translation.
- The Voices page filters by language and by engine, sorts the recommended voice
  for each language first with a **Best** badge, and keeps the caret in the
  search field while the list redraws.
- Every voice now carries a Parlo name in the app and the API: the fifty four
  Kokoro speakers are `Parlo Ava`, `Parlo Bella`, `Parlo Inês`, `Parlo Mei`,
  and the Piper voices are `Parlo Portugal`, `Parlo English`, `Parlo Español`
  and so on, with the British and Brazilian accents stated in the name. The
  engine, the speaker inside the pack and the licence stay beside each voice,
  and `docs/VOICES.md` maps every Parlo name to its speaker, because a name the
  product chooses is not a claim that the product trained the voice. The old
  ids and the speakers (`af_bella`, `voice-kokoro-af-bella`) still resolve, so
  nothing a client already sends breaks.
- Read-aloud now chooses the best installed voice for the language instead of
  the default engine: Kokoro 82M first, then sherpa-onnx, then Piper, and
  Portuguese keeps Piper first because Kokoro's Portuguese voices are
  Brazilian. Measured on this machine with the project's fixed sentences:
  word error 0.000 in English, 0.026 in Spanish, 0.033 in Italian, 0.163 in
  French and 0.064 in Brazilian Portuguese, at 1.3 to 1.6 times real time on
  a CPU, against Piper's 0.262 in Portuguese on the same sentences. A build
  without the Kokoro weights behaves exactly as before.
- `parlo voice setup` now installs any engine that ships a requirements file,
  not only the two cloning engines, so `parlo voice setup kokoro` fetches the
  `kokoro-onnx` packages and the 310 MB model in one command and says there is
  nothing to switch on afterwards. Before this, a fresh machine that installed
  the Kokoro weights still answered "kokoro-onnx is not installed" with no way
  forward in the app.
- The voice catalogue the app reads now lists every installed voice from every
  reading engine, with the engine that reads it beside each one, instead of
  only the chosen engine's voices, and answers `best` per language. The Voices
  page and the "in use" mark follow that answer, so the card shown as in use
  is the voice the server actually picks.
- The speech engines a sidecar runs now use the project's virtualenv when it
  exists, instead of whatever `python` is on the path. Before this, an engine
  installed in the repository virtualenv was reported as missing.
- Speech takes direction inside the text. Square bracket tags next to the words
  they change (`[whispering]`, `[excited]`, `[sad]`, `[calm]`, `[shouting]`,
  `[angry]`, `[laughing]`, `[slow]`, `[fast]`, `[pause]`, `[sigh]`, and the
  Portuguese forms) set the pace or the level of expression of the words that
  follow and are never spoken; a bracket that names no known tag stays as
  text. The same tags work on the client shaped speech routes, streamed or
  buffered, and `voice_settings.style_exaggeration` carries the level.
- A dialogue answers in one file. `POST /v1/text-to-dialogue` takes a list of
  turns, each with its own text and voice, reads every turn in order with its
  own tags applied, and answers one audio file. A turn with no text or no
  voice, or a voice this build does not offer, answers `400` naming the turn.
- A Python client for the API lives in `clients/python/`: one file, standard
  library only, with speak, dialogue, preview, transcribe and denoise, and
  seven tests against a fake local server. It is the same API, in a language
  the scripters already speak.
- Square-bracket volume tags now reach the audio on every voice: `[louder]`,
  `[quieter]`, `[normal]` and `[mais alto]`/`[mais baixo]`, and `[whispering]`
  and `[shouting]` carry their own volume too. The gain is applied to the
  samples themselves, clamped so it can never clip.
- Recordings can be cleaned before they are searched, translated or dubbed:
  `POST /media/denoise` takes the background noise out with an adaptive
  filter, the voice isolator lite, and it says in the answer that it is a
  filter rather than a model. What two voice tools do well was read in the
  project's own words (`docs/plan/notes/handy-voicestudio.md`); nothing was
  copied from either.
- Dictation can be rewritten in the last moment before it is pasted: an
  executable at `hooks/transcription` in the data folder receives the cleaned
  text on its input, its output is what gets pasted, and one that is missing,
  fails or runs too long leaves the original text standing.
- The tags and the previews now speak the world's languages, not two. The
  square bracket directions read in 17 language groups (English, Portuguese,
  Spanish, French, German, Italian, Dutch, Swedish, Danish, Finnish, Polish,
  Czech, Turkish, Greek, Russian, Ukrainian, Romanian, Hungarian and
  Catalan), and every installed voice previews in its own language.
- A voice can be heard before it is chosen, streamed, and placed somewhere.
  `GET /v1/voices/{voice_id}/preview` reads a short sentence in that voice,
  `POST /v1/text-to-speech/{voice_id}/stream` answers chunked, and `effects`
  (or `audio_effects`) applies one of `phone`, `radio`, `hall` or `distance`
  with ffmpeg before the answer is written; an unknown effect answers `400`
  with the options. A tag that asks for expression on a voice whose engine
  takes none keeps its pace and drops the expression instead of failing.
- The voice list answers questions. `GET /v1/voices` now names the engine, the
  language and whether the voice is installed for every voice, `?search=`
  filters by id, name or language, and `GET /v1/voices/{voice_id}` answers
  one voice.   `voice_settings.stability` and `voice_settings.similarity` are
  accepted for client compatibility and documented as not changing the audio,
  because no local engine here has a counterpart for them. The MCP server
  gained `list_voices`, which names every voice with its engine, language and
  installed state, so an agent chooses a voice the same way a client does.
- Parlo now has a first run instead of a wall of settings. `GET /onboarding` answers whether this is the first time, the five features a person can pick (dictation, read aloud, translate, meetings, cloning), what each needs, and what is already installed; `POST /onboarding/features` saves the choice and returns the exact plan; `POST /onboarding/start` downloads only that plan's units, `skip` and `finish` end the flow, and `reset` puts it back for a second run. Skipping keeps a banner on Home that names what is still missing.
- The setup is a sheet over the app with five steps: welcome, what Parlo should do, the licence of a non commercial engine, the download with one row per model and real progress, and a done step. Declining the licence removes the features that need it, says the engine stays off and lets the rest of the setup continue; accepting turns the engine on. Home gained the eight capability cards that lead to the section that owns each one.
- The setup routes are covered by `serve::tests::onboarding`: first run detected, features offered, choosing dictation plans `recognition` and `whisper-tiny` only, skip and resume, finish, reset and an unknown feature refused.
- The app wears a monochrome identity: warm off-white canvas, white surfaces, near-black ink, pills for the actions that matter, 12 and 18 px corners, a flat background instead of gradient washes, a rail that marks the open section in ink instead of blue, and motion that rises 6 px in 240 ms, lifts a card by 1 px on hover, presses a button to 97.5%, and honours `prefers-reduced-motion`. No CDN, no new font, no colour that is not in the token file.
- A non commercial engine now asks for its licence in the app, not in a terminal. Choosing one answers 403 with `licence_required` and the exact terms, the Engines page opens a modal with the terms and two buttons, **Accept and turn it on** writes the receipt through `POST /voices/engines/licence` and selects the engine, and **Decline** or Escape cancels: nothing is accepted, the engine stays off, and the note says so.
- An **API** section in the rail with four pages that describe and drive the
  server. **Endpoints** lists every route the server answers from the route table
  the tests hold it to, with method, path, whether a token is needed and what the
  part is for, and a filter over path, group and method. **Tokens** creates named
  tokens (`POST /api/tokens`), lists them masked with their creation moment, last
  use and request count, and revokes them (`POST /api/tokens/revoke`); the secret
  is stored as a SHA-256 digest, shown once when it is created, and accepted by
  the same gate as the master token. **Requests** is the real log of what the
  server answered, filled by the response writer: method, path, status,
  duration, caller and request id, with a 2xx/4xx/5xx filter and a clear on a
  second click. **Diagnostics** reports what the server says about itself (version,
  port, uptime, data folder, route count, installed models, queue, transcripts,
  tokens, recorded requests) and its test button sends a real `POST /api/ping`
  whose round trip is shown and which then appears in Requests. Tested with a
  token created, used against `/api/diagnostics` and revoked until the same
  request answers 401; a request log holding a 200 and a 401 that the clear
  removes; the endpoint list compared to the route table; and page tests that
  demand every control, every empty state and every failure line. The token
  store lives in the data folder in release builds and in a temporary file under
  test, so the suite never touches the tokens of the machine running it.
- An **Activity** section in the rail with four pages, all of them reading the
  server rather than a story about it. **Downloads** lists every model the
  registry declares, what is on this machine and what is missing, shows the live
  progress and error of the download job the server is running, starts the same
  job the welcome screen starts (`POST /activity/downloads/start`) and stops it
  through the queue (`POST /activity/downloads/cancel`). **Jobs** reads the
  queue, with state, stage, progress, error and a Stop for anything unfinished
  (`POST /activity/jobs/cancel`). **Sessions** lists what was heard and written
  with where it came from and how long it took, opens one in full
  (`POST /activity/sessions/open`) and clears the list on a second click
  (`POST /activity/sessions/clear`). **Errors** reads the crashes the engine
  recorded in its session log, with the message and the file and line that saw
  it, and clears the log the same way (`POST /activity/errors/clear`). Tested
  with a held job driven from running to cancelled through the routes, a
  download that reports 40 percent and then fails with its own sentence, the
  builders for sessions and errors fed by fixtures, and a page test that demands
  every control, every empty state and every failure line. Starting a download
  submits the real job: no weight is fetched by the test suite, and the test
  build has no download runner, so only the refusal of a download already
  running is proved there.
- A **Live** section in the rail with three pages that work, not three placeholders.
  **Translate while speaking** records a 2.5 second window, posts it to
  `/live/translate` with the pair from Settings and shows the words beside their
  translation; **Virtual microphone** asks `/live/device` what this computer has
  and either names the cable and the `parlo listen --play --speaker N` command
  that feeds it, or says which cable to install and that Parlo installs no
  driver by itself; **Live captions** posts each window to `/live/captions` and
  paints the partial the recogniser still holds before the finished phrase
  replaces it. The three routes answer with the recogniser the settings hold,
  refuse a pair with no model before the engine runs, and say what failed in a
  sentence. Tested with a recording engine and a streaming engine, so the
  partial path is proved without weights or a microphone, plus a page test for
  the sections, controls and states. The virtual microphone itself still needs
  a cable installed on the machine: that is measured, named and explained on
  the page, not papered over.
- Eleven recognisers, and two of them stream. `whisper-large-v2`,
  `whisper-large-v3-turbo` and `whisper-distil-large-v3` join the five sizes the
  build already had, and `sherpa-stream-en` and `sherpa-stream-zh-en` are the
  first recognisers that decode while the audio arrives instead of reading the
  whole buffer again every window: `PARLO_CASCADE_STT=stream` starts an
  `OnlineRecognizer` over the int8 streaming zipformer, `OnlineSession` reports
  the words it holds as partials and only finishes a phrase on silence, a
  segment limit or the end of the recording, and `PARLO_CASCADE_STREAM_MODEL`
  names the folder (`en` or `zh-en`) the weights are read from. The chosen
  recogniser reaches the engine for every family now, including the live
  captions path, which used to leave the engine on its own default. A streaming
  adapter test drives a fake recogniser, so the partial path is proved without
  downloading 72 MB of weights; the weights themselves were never run here,
  and Portuguese has no streaming model upstream, so streaming is English (and
  Chinese–English) only.
- Five recognisers instead of one Whisper size. `whisper-tiny`, `whisper-small`,
  `whisper-medium` and `whisper-large-v3` are rows of the model list now, beside
  Parakeet and the Whisper base the build already offered, each with its own
  weight size, its catalogue row, its licence and its own entry in
  Settings › Recogniser. The size is what actually loads: the chosen recogniser
  used to live only in the settings file, and the engine was always started with
  its own default, so picking Whisper changed the label and not the ear. The
  engine now receives `PARLO_CASCADE_STT` and `PARLO_CASCADE_MODEL` at start,
  and the installer hands `--whisper <size>` to the download script, so a size
  that is chosen is a size that is fetched, loaded and measured. Not proved
  here: audio from any of the four new sizes, because their weights are not
  installed on this machine.
- A speech engine of our own. **Parlo Native** (`native`) turns letters into
  phonemes with Portuguese and English rules, drives a glottal pulse train and
  shaped noise through three band pass resonators tuned to each phoneme's
  formants, and reads `voice-native-pt` or `voice-native-en` at 22050 Hz. It is
  Apache-2.0 code in `engines/tts-native`, carries **no model weights**, needs
  no packages, no download and no graphics card, and reports as installed on
  every machine because the voice is the build. It is measured, not claimed:
  `parlo eval --voice voice-native-pt` scores a mean word error rate of **1.000**
  with an empty transcript for all six sentences, so it is a floor that always
  speaks rather than a voice to choose. The run is committed and the number is
  in `docs/BENCHMARKS.md`.
- `parlo eval` measures instead of only reading. With no `--run` it reads a
  fixed corpus out loud with the voice installed here, hands every wave back to
  the recogniser, and prints the word error rate of each sentence beside the
  time each side took relative to the audio — then writes the run file that
  `parlo eval --run` already knew how to print. `--voice`, `--language`,
  `--stt` and `--out` choose the voice, which corpus (pt, en, es, fr, de),
  which recogniser and where the run lands. The first sentence carries the
  engine start, and the report says so instead of hiding it.
- A recording can be pulled into its voice and its background.
  `POST /media/separate` runs the separator once and answers both files, with a
  note and provenance. It is **off by default and says why**: the separator's
  code is MIT but its weights are not, so the route refuses with the licence in
  the message until `PARLO_SEPARATOR_LICENCE=accept-research-only` is set, and
  that use is not cleared for commercial work.
- A **Design** tab in the Voice studio closes the circuit: it lists the
  presets with the sentence each one sends, takes words of your own, reads the
  text through VoxCPM2 or CosyVoice, and plays the wave with its engine, length
  and sample rate beside it. When no design engine is switched on, the page says
  so — the engine names and `PARLO_TTS_DESIGN=1` — and offers the installed
  voice instead, so the tab still reads your text with Piper. The reading comes
  back from `POST /voice/design` as a wave and its record; `GET /voice/design`
  carries the presets, both engines and which voice stands in.
- A voice preset is words now, not only the voice that stands in for them.
  `parlo voice design` turns age, gender, pace, timbre and accent into one
  sentence ("An older, warm, mid-pitched voice, speaking European Portuguese at
  a steady pace, with a lisbon accent."), keeps it in the preset, prints it, and
  takes `--instruction` for free words of your own. `--say "uma frase" --out
  fala.wav` reads the text through VoxCPM2 or CosyVoice and writes the wave
  beside a record of the words, the engine and the licence; a preset file from
  before the design engines gains its sentence when it is read. Without a design
  engine switched on the render is refused by name, and nothing is written.
- Two engines build a voice from words, under a licence that allows selling
  it. **VoxCPM2** (`voxcpm`) reads a description in parentheses before the text
  and speaks in that voice; **CosyVoice-300M-Instruct** (`cosyvoice`) reads an
  instruction instead. Both are Apache-2.0 on weights and runtime, both declare
  the `design` capability and no voice of their own, and both are off until
  `PARLO_TTS_DESIGN=1`. `POST /v1/audio/speech` takes the OpenAI `instructions`
  field and hands it to them, refusing a long instruction, a stream beside one,
  and a build with no design engine (a `409` that names both engines and the
  switch).
- A dub comes back retimed. Every rendered line is fitted to its slot with a
  pace change, a second pass measures and closes what the first left, and the
  picture lasts the timeline: cut where it ends, or its last frame held when it
  was shorter. The report carries a `retime` block with the slot, the audio the
  line arrived with, the residual drift and the policy per line, and a line that
  cannot close inside 40 ms fails the render naming the line and the drift.
- A book arrives as the file a person already has. `POST /stories/import`
  reads txt, markdown, **EPUB** and **text PDF**: the EPUB in the spine order its
  package lists, its headings as chapters, without scripts or styles; the PDF as
  the text its pages draw, with word gaps where the page kerns one. A scanned PDF
  is refused with the word OCR rather than saved empty, and a Word file still
  names the extension it cannot read.
- A story line can name the voice that reads it. `"voice"` on a line takes
  any voice its speaker's engine declares, so a cast is set line by line and a
  character no longer needs a twin for one sentence; a voice the engine lacks is
  refused with the engine, the voice and the line in the message.
- A story exports as an EPUB. `GET /stories/{id}/epub` writes the chapters as
  XHTML with a navigation page and the metadata a reader shows, in an archive a
  reader opens without an extra library: the mimetype comes first and stored, and
  each entry carries its checksum.
- Models come in packs. `GET /models/packs` lists three curated sets
  (reading, dictation, dubbing) with what is installed and what is missing, and
  `POST /models/packs/{id}` starts the download of exactly the missing ones, so
  a working combination is one choice instead of eleven.
- An imported manuscript brings its cast. `POST /stories/import` now reads
  `ANA: ...` and `**Ana:** ...` as the person speaking that paragraph, gives
  every name a character and a voice of its own for the story language, and
  leaves the rest to the narrator, so a play or a dialogue-heavy book arrives
  ready to render instead of read in one voice. A lowercase sentence with a
  colon is prose and stays with the narrator.
- A dubbing keeps the floor it was made with. `x-parlo-duck-floor` on
  `POST /dub` is saved in the run's manifest and handed to every later render,
  so resuming does not quietly fall back to the old fixed floor; a run saved
  before the field still opens and renders as it did.
- A re-rendered line keeps the reading it replaces. The old audio becomes
  `<line>-take-N.wav`, `GET /dub/{id}/lines/{line}/takes` lists every reading
  with the one in the mix first and marked active, and `POST .../take/N` promotes
  one, so a person can hear both and keep the better.
- The dub says how far the music drops. `parlo dub --duck-floor 0.15` sets the
  floor the background goes to while a line speaks (`0.35` was the only value
  before), and the render keeps that floor smooth rather than pumping.
- A reading can stream. `/v1/audio/speech` with `stream: true` and a `wav` or
  `pcm` format answers chunked: the wave header leaves with the first part and
  every later part follows as it is read, so playback starts before the last
  sentence is made. The same read is used for both paths, so a streamed chapter
  and a buffered one hold the same audio.
- ElevenLabs shaped speech, media tools, projects and provenance. `GET /v1/voices`
  and `GET /v1/models` plus `POST /v1/text-to-speech/{voice_id}` let a client
  written for ElevenLabs speak here, with `output_format` and
  `voice_settings.speed` honoured and a voice that names nothing refused with the
  list. `/media/trim`, `/media/normalise` and `/media/convert` do the three verbs
  with ffmpeg and refuse by name. A project is one `.parlo` file that remembers
  each file by path and hash, so opening it says what is missing or changed, and
  exporting copies the files beside the manifest. Every file the media tools write
  gets a `provenance.json` beside it: operation, source, bytes, sha256, time,
  tool and version, marked as generated, made offline.
- Five dictation switches are yours to set. Silence mutes the speakers for the
  length of a recording and puts the level back from a guard that runs even
  when the recording fails; other platforms answer that they have no way to do
  it rather than pretending. A hold threshold sets how long a press must last
  before it records, and a short tap can either open the panel or start and
  keep recording until the next press. Insertion is either typed key by key or
  pasted in one go, which is the difference between a field that takes fast
  text and one that drops it. A window opened at sign-in can open hidden, the
  panel reads and turns the sign-in entry without the terminal, and up to fifty
  extra words or short phrases are dropped from the transcript like `um` and
  `er`, each in the note that says what was cleaned. Proved by tests: the tap
  rule at and around the threshold, a named word and a named phrase going
  whole, an empty list changing nothing, and `/autostart` in both directions.
  Not proved here: that the speakers come back, which needs sound on this
  machine, and the paste or the key presses landing in another window.
- Speed is a parameter per request. The registry says where an engine's pace
  comes from, native on Piper, sherpa-onnx and Kokoro, stretched by the client on
  Chatterbox and XTTS, and a factor an engine cannot read is refused by name
  before a model is loaded. Piper's length scale, which is the inverse of the
  pace, is no longer sent backwards: 1.4 used to read slower. A stretched engine
  resamples and returns the rate its audio really has, long text keeps one pace
  with an unstretched pause between parts, and `/v1/audio/speech` takes `speed`
  beside `voice` and `emotion`. A request that names no pace sends none, so an
  engine reads at the base it was set to in `PARLO_TTS_SPEED`, and a factor is
  applied over that base instead of replacing it. Not measured: how any pace
  sounds, because no engine weights are installed on this machine.
- An expressive engine takes a level per request. The registry says which
  engines take one, `speak` carries an optional `emotion` from 0.0 to 2.0, and
  Chatterbox passes it to the model as `exaggeration`, so one process can read a
  calm line and then an excited one. A level for an engine that declares none is
  refused by name instead of being ignored, and a level out of range is refused
  before any model is loaded.
- A chapter is read, not refused. A text longer than the 4000 characters one
  `speak` takes is cut after the last sentence that fits, sent as one request
  per part on the same voice, and joined with 180 ms of silence, so read aloud,
  dubbing, stories, audiobooks and narration all take a page or a subtitle
  track instead of answering that the text is too long. A cut never lands inside
  a letter, and a part that comes back at a different sample rate is refused
  naming both rates.
- Kokoro speaks with every voice it ships. The fifty four speakers of Kokoro
  82M, over the eight languages the model reads, are catalogue rows now, each
  answering to its id, its stem such as `af_bella` and the name the app shows,
  with the model file counted once so the engine still weighs 353.7 MB. The
  adapter takes the language of the speaker per request, so a Portuguese line
  after an English one is not read in the previous language. Declared from the
  model card and the reference; no audio was measured here, because the weights
  are not installed on this machine.
- A dictation can end the way the program needs. Two switches under
  Settings › How dictation runs: one leaves a space after the sentence so the
  next one does not stick to it, the other presses Enter once the text lands,
  which sends a chat message or runs a command. Both are saved from the window,
  `parlo config` and `POST /settings`, and Enter is delivered natively on
  Windows, X11 and macOS, with a sentence instead of a keystroke when the
  platform refuses.
- Read aloud speaks the voice it was asked for. `/v1/audio/speech` takes a voice
  id, the stem of its file, the name the app shows, or a saved profile as
  `clone-<id>`, its id or its name, and reads a profile through the cloning
  engine that takes its language; the eleven OpenAI voice names still mean the
  configured voice, and a name nothing answers to is refused with `400` and
  `param: "voice"` instead of being ignored. An engine declares its voices when
  it starts, so the pool restarts one whose set changed, which is what lets a
  catalogue voice and a profile alternate.
- The weights Parlo installs are checked against digests the build carries.
  Every manifest's `sha256` and length feed `catalog/hashes.json`, the binary
  embeds it, `parlo models verify` removes a file the catalogue disagrees with
  and says what the manifest expected, and the installer takes a pin from the
  catalogue when it has none of its own.
- A portable install finds its engines wherever it is unpacked. The cascade
  folder is looked up beside the executable when the working folder has none, so
  starting the app from another directory no longer ends in "cannot start python
  in engines/cascade", and a portable install keeps its models in its own data
  folder instead of inheriting a dev checkout's.
- `parlo models verify` answers on an empty install instead of failing: with no
  models folder it says nothing is installed yet and exits successfully, and its
  walk follows junctions so weights that live elsewhere are still checked.
- A new version says what changed, once. The release notes arrive with the
  update check, appear in the Updates section as a short list with a "Got it"
  button, and the dismissal is remembered so a launch stays quiet.
- Home walks a new install through the first minutes. A "Get set up" card
  lists the three things that make dictation work — the model download, a
  microphone that hears you, and one dictated sentence — reads their real
  state, points each one at the place that fixes it, ticks its own rows as
  they are done, and stops showing itself once all three are done or the
  person dismisses it. It waits while the welcome banner is on screen, so a new
  install is asked one thing at a time.
- A dictation can use a chosen microphone, and the microphone can stay open.
  The Microphone panel picks the device for the whole app, a program profile
  can name its own, and "Always listening" keeps one session open so each
  utterance is written as it ends instead of one press per sentence. A name
  that is no longer plugged in is reported in one sentence and the default is
  used, and a sleep or a closing lid finishes the utterance in flight before
  the microphone is reopened.
- The words that tidy a dictation can follow your own instructions. Settings >
  The model that tidies your words has an "Instructions for the model" field,
  up to six hundred characters, saved with the rest of the panel and applied to
  the next dictation. The fixed rules and the checks that refuse invented
  numbers or names still run first and last, so an instruction changes style
  and never loosens them. Empty is exactly what was there before.
- A dictation can be written in another language. `parlo config --write pt`,
  `POST /settings` or the per-program `Write in` pick the language, the
  Translation box falls back to the pair's other side, and the reply and the
  history keep both the words and the translation. A missing or broken pack
  leaves the words as spoken and says why in one log line, so nothing that
  works today stops working. Seen here: `The 8 o'clock train leaves from
  platform 3.` came back with `O comboio das 8 horas parte da plataforma 3.`
  in 574 ms with `translation: on, en to pt` in the log.
- A dictation is cut to the words before it is read. `vad` picks what cuts it:
  `silero` runs the speech model (Settings › Speech detection, `parlo config
  --vad` or `POST /settings`), `energy` keeps the volume trim that was there,
  and `off` reads everything. A missing or damaged model falls back to the
  volume trim with one line saying why, so nothing that works today stops
  working. Seen here: silence around a sentence was dropped, a dictation came
  back word for word with `vad: silero` in the log, and pointing the model at a
  missing file fell back to `vad: energy` with the reason.
- Speech recognition picks its backend instead of assuming the processor.
  `inference` (`auto`, `cuda`, `directml`, `vulkan`, `cpu`, under Settings ›
  Read speech on) and the cards the machine reports decide it once at start, `parlo doctor` prints the choice with
  the reason, and the build decides what it may ask for: `--features gpu-cuda`,
  `--features gpu-directml` or `--features gpu-vulkan`. A backend that cannot
  open falls back to the processor with one line on the error stream, so a
  machine without a card runs exactly as before. Seen on the processor here;
  no card was available to run the accelerated paths.
- A password field in front stops the dictation. Parlo reads the field that
  holds the focus, from the window style and from UI Automation, and refuses
  instead of typing: `GET /state` carries `secure`, `/dictate/begin`,
  `/insert`, `/reinsert` and the live update answer 409 with one sentence, and
  the island shows it with the record button disabled. Seen against a native
  password box here.
- A long dictation is written down to its last word. Past ten seconds Parlo
  cuts the recording in the pauses between sentences, reads each block and
  joins them without repeating the seam, so a five minute thought is no longer
  cut short: the recogniser reads about fifteen seconds at its best and had
  been dropping most of anything longer. `chunk` in Settings › Dictation (or
  `parlo config --chunk 20`) sets the block length, `0` reads a recording in
  one piece, anything past 60 answers 400 with the limit, and the reply carries
  `chunks`. A three minute Portuguese recording of twenty sentences four times
  came back with all eighty in order and ten seconds of speech still read as
  one block.
- A dictation finds its own language. `auto_language` with a preferred list
  (`languages`, saved in Settings › Languages or `parlo config --languages
  pt,en --auto-language on`) makes Parlo read the first ten seconds, guess the
  language from their words and letters, and write the rest in it, so a
  Portuguese sentence lands in Portuguese while Settings still says the pair is
  English to Portuguese. The reply carries `language` and `detected`, the
  history stores the language that was used, `POST /dictate` takes
  `x-parlo-language: auto` or a language Parlo writes down to override the
  saved choice for one request, and a code it cannot serve (or a pair it has no
  model for) answers 400 with the reason instead of reaching the engine.
- The recogniser has its first measured row: `python tools/corpus_run.py` reads
  the fixed six sentences of `docs/eval/corpus-v1.json` aloud through piper,
  transcribes them through a running Parlo and writes the run file all four
  `parlo eval` metrics read. On this machine Parakeet scored 0.077 word error
  rate in English and 0.111 on a Portuguese take (0.222 on the next one, since
  piper reads a fresh noise each time); both conditions are beside the row in
  `docs/BENCHMARKS.md`.
- Parlo can run from a stick: a file named `parlo.portable` beside the
  executable keeps settings, models, history and recordings in `parlo-data`
  next to it, so the home folder is never written to and the whole copy moves
  with the drive. `parlo doctor` prints `portable` with the folder it chose.
- A recording can be written down without a microphone: Home takes an audio or
  video file dropped on it or picked from disk, runs it through the same
  dictation pipeline, shows the sentence with a copy button, and keeps it in
  the history with `file` as its origin, read in the same blocks as a long
  dictation, up to thirty minutes of audio.
- Dictation speaks for itself: a short tone when the island starts listening, a
  higher one when the text has landed, and a low one when it failed, at the
  volume set in Settings. `sounds` and `sound_volume` carry the choice, and
  turning it off leaves the island as the only signal.
- `parlo models verify` hashes every weight on disk and compares it with the
  receipt written the first time each file was seen, so a download that
  stopped halfway or a file someone replaced is named instead of silently
  used. `--record` takes a new receipt.
- The history can be capped by count as well as by days: `history_keep` in the
  settings keeps the newest N dictations and drops the oldest as you dictate,
  and `Keep at most` sits beside `Keep for` in the history tools.
- The Cloning tab opens with the three steps of a first run when no weights are
  here, and `Cancel the download` stops the packages install as well as the
  weights.
- A long reference is cut where the engine learns from it: the page may send up
  to ninety seconds, and the cloning engine that will read the voice decides
  how much is kept and from where, because Chatterbox learns from the head of
  a recording and XTTS-v2 from its busiest stretch. The profile keeps the
  window it was given, and the Cloning tab says which part of the recording
  was used.
- A third party's voice can keep the permission read out loud, as a wav beside
  the sample with the date on the profile (`POST /voice/consent`).
- A clone can be read at `0.85` or `1.15` of its pace, each take keeps the speed
  it was made with, and `Read again` repeats it with that voice, script and
  speed.
- Each take carries the numbers of its audio (peak, clipped share, silence
  share) and the Cloning tab prints them under the player, with a word when the
  clip is clipped or mostly silence.
- A weights download can be stopped from the Cloning tab and started again; the
  bytes already here survive the folder being set aside, so the next attempt
  resumes from them instead of starting over.
- `Clips you made here` keeps the clips a clone produced, on this computer and
  across reloads, each one with a player, a wav download and a delete.
- A reference longer than the thirty seconds a profile keeps is trimmed to its
  first thirty instead of being turned away, and the tab says how much of the
  recording it kept.
- A voice can now be added from the Cloning tab itself: record ten seconds in the
  page or pick a wav, see what was measured (length, and a warning when it is too
  quiet), name it, and use it straight away. A third party's voice still needs the
  permission box, and the recorder and the two requests are shared with the voices
  page instead of written twice.
- Voice → Cloning is now the whole cloning flow, like a studio: pick one of the
  voices you kept, hear its sample, write the script, and get the clip with a
  player and a download; the engines and their licences sit underneath, and a
  voice whose engine is off says so before the request leaves the page.
- The Cloning tab and its download line now speak the interface language: the
  twenty-eight new lines ship in all twenty-one locales, the tab redraws when the
  language changes, and a web test plus the locale test fail if a locale loses one
  or copies the English.
- The cloning install now says how far it has got: the downloader prints the
  percentage and the bytes every two seconds, leaves the same numbers in
  `models/.setup-progress.json`, and the Cloning tab follows them through
  `GET /voice/setup` until the weights are in place.
- Voice → Cloning in the window lists the engines that clone with their licence,
  languages and switch, offers Install, and asks for the non commercial licence
  before it records anything; answering No changes nothing. The switch stays
  off until it is turned on, and the list reads the same state the commands do.
- `parlo voice switch on|off|accept` keeps a cloning engine's switch and its
  licence receipt in the settings file, so cloning no longer needs an
  environment variable. A non commercial engine refuses to switch on until the
  licence is accepted, the receipt pins the exact terms with the time, and a
  later release that changes those terms asks again. `GET /voice/engines`,
  `POST /voice/switch` and `POST /voice/accept` give the window the same flow.
- A wave cloned through XTTS-v2 now carries the CPML address in its comment and
  the `.json` beside it records the engine that spoke and the licence, because
  those terms ask that anyone who receives an output also receives them.
- A saved voice can be cloned. `parlo voice say --profile "Ana"` reads the
  text with the voice of the profile through the first cloning engine that
  reads its language: Chatterbox for English, MIT and commercial, and
  XTTS-v2 for the other sixteen languages, CPML and non commercial, behind
  `PARLO_TTS_MULTILINGUAL=1` and its accepted terms. The reference never
  leaves this computer, the wave names the profile and the engine in its
  `ICMT`, and `POST /voice/clone` answers the same over HTTP. The XTTS-v2
  weights download only with `PARLO_ACCEPT_NONCOMMERCIAL=1` and are never
  part of `download remaining`; both engines stay `not measured` in the
  benchmarks until a run with real weights.
- `parlo voice setup` lists the engines that clone and installs one in a
  single command: the Python packages into the interpreter Parlo runs with, the
  weights with their published digests, and the line that turns the engine on.
  The XTTS-v2 weights still wait for `--accept-non-commercial`, and
  `POST /voice/setup` gives a window the same flow, refusing with the licence
  text until the acceptance is sent.
- `parlo diagnostics` writes one file with the versions, the platform, the
  devices, the model and engine states and the last errors, and it says in the
  file that no audio, no transcript, no setting and no key was read. A stranger
  can attach it to an issue.
- `parlo eval --run FILE` prints word error rate per recogniser, the cosine
  between reference and cloned speaker embeddings, the listening proxy per
  synthesiser with its interval, and the drift per dubbed line, against the
  versioned corpus in `docs/eval/corpus-v1.json`. A section with no measurement
  prints `not measured`, and the conditions come from the run file.
- Settings › Advanced › Logs lists the last 200 session events, bounded by the
  endpoint and by the page, with a copy button; the log keeps starts, clean
  exits and crash locations, never a recording or a transcript.
- `docs/FEATURES.md` is the checked inventory of features, synthesis engines,
  pipelines and voice licences. A build fails when it and the registry disagree,
  and when `README.md`, `docs/ENGINES.md` or `docs/LICENSES.md` gives an engine
  or a pipeline a licence the code does not.
- The update channel is stable or beta, a beta copy follows every prerelease
  while a stable copy never jumps to one, the release workflow refuses a tag
  that does not match the manifest, and an install smoke workflow installs the
  published build, writes a first sound, checks the update feed and uninstalls
  on each operating system.
- The final dictation can be handed to a hook the person owns instead of an
  endpoint: an executable at `parlo/hooks/transcription`, or the command in
  `PARLO_CLEAN_HOOK`, reads the text on its input and what it writes lands,
  minus one trailing newline. Thirty seconds is the limit, an empty output
  pastes nothing, and a hook that fails or runs past it leaves the text the
  rules left; the island records the change beside the others.
- `parlo workflow` runs a local recipe of steps beside its file: `normalise`
  writes a wave at the measured peak of 0.89, `transcribe` writes the text
  and its word count through the engine the app installs, and `batch`
  repeats one of them over every `*.wav` in a folder in name order.
  `parlo workflow check` refuses a bad recipe by naming the step and what it
  needs, and a step that cannot run says `needs setup` with the engine's own
  reason instead of failing silently; a run that is not all done exits non
  zero with the first problem.
- A profile now shapes the punctuation of the program it names: `POST
  /profiles` accepts `punctuation` as `auto` or `off` and refuses anything
  else, `GET /profiles` lists it, and the dictation applies it before
  insertion, so a chat box can keep the punctuation exactly as it was spoken
  while an editor still closes the sentence. The reply carries the profile
  that applied and the island shows it under the sentence beside what was
  cleaned.
- A dictation can keep its audio when the request asks for it with
  `x-parlo-capture: on`, and nothing is written otherwise: the 16 kHz mono
  samples are sealed with the same seal the pending recovery uses and land in
  `parlo/captures/<id>.pcm`, so another platform refuses the capture and says
  so instead of writing plain audio. `GET /history/captures` lists what still
  has audio, `POST /history/retranscribe` runs the sealed samples through the
  same pipeline and answers with the text before and after and whether it
  changed, and `POST /history/compare` compares a stored line with a text so an
  edit is judged without the engine. A capture without audio is refused with a
  sentence, and deleting or clearing a dictation removes its audio.
- `parlo voice say` reads a sentence or a `--script` file aloud into a wave file
  through Pocket TTS, which needs no account and runs on the processor: 4.24 s of
  Portuguese at 24 kHz from 1.78 s of load and 5.66 s of generation on this
  machine. The audio is measured before it takes its name, a rejected run leaves
  no file behind, and a failure names what is missing. With `--profile` the
  profile chooses the language and the command records that cloning was skipped
  because its weights are gated on Hugging Face. The wave itself says what it is:
  a `LIST`/`INFO` chunk carries the title, the engine, the voice, the language
  and the skipped cloning, so `ffprobe` reads it back and a copied file keeps it.
- `parlo voice record` keeps a voice profile from a recording instead of a
  database: the reference is measured before it is saved (one channel, 16 to
  48 kHz, 10 to 30 seconds, no more than 1% of samples at full scale, no gap
  over 2 seconds, speech in at least half the frames) and a rejection says which
  check failed and what it measured. `parlo voice check`, `parlo voice profiles`
  and `parlo voice forget` go with it, and a profile carries its transcript, its
  licence and the consent of the person who recorded it.
- A voice can start from words. `parlo voice design "Warm Ana" --language pt
  --age older --pace slow` picks a declared voice for the language, sets the
  pace this build can honour, and keeps the words beside it; `parlo voice
  presets` lists them and `parlo voice remove` drops one. The note it prints
  says what was designed and what was only written down, because no engine here
  turns words into a timbre.
- The speech engines stay inside the memory the machine reports. An engine idle
  for 30 minutes is released, and when the engine about to speak would not fit
  beside the ones already loaded on its device, the one used longest ago goes
  first and the release says which budget it made room for. `parlo doctor`
  prints the rule under the budget it already showed. The five tests cover the
  decision; no real card was available here to try it against.
- An expressive voice sits behind a switch. Chatterbox, MIT and retired by its
  author, installs as 3.2 GB of weights and reads English with a single
  exaggeration number for emotion; it stays off until `PARLO_TTS_EXPRESSIVE=1`
  is set, refuses a speed it cannot honour, and costs 9.6 times real time on
  this processor, which the card and the benchmark table both say.
- `parlo doctor` shows what the machine can accelerate on. It names every
  graphics device it finds with the memory the driver reports, marks a card no
  installed runtime can use instead of hiding it, and prints the device each
  speech engine would run on with the reason, beside the weight of its voice
  models against the memory available there.
- A third engine reads Portuguese and English through sherpa-onnx. Both voices
  install from the Models page as a folder with the model, its tokens and the
  espeak-ng data, the runtime is pinned below 2.0 because that release dropped
  the frontend these models need, and the engine speaks at 0.29 of real time in
  Portuguese and 0.22 in English on this machine.
- Parlo speaks with a second engine. Kokoro 82M installs from the Models page
  like any other model, reads English at 0.47 of real time on this machine, and
  runs beside Piper in its own process; the engine carries its Apache-2.0
  licence, its model card and a manifest with the published digests, so the app
  can offer a second voice without touching the Piper one already installed.
- A final dictation is cleaned by fixed rules before it lands. Hesitations,
  English stutters, a lowercase `i`, shouting, doubled spaces and a space
  before punctuation are fixed without a model, and the island says what it
  cleaned beside the sentence.
- The dictation stream cancels the echo of the far end while audio plays.
  With `?aec=1` the stream accepts binary frames tagged as playback (0x01)
  or microphone (0x00), the microphone is cleaned before it reaches the
  pipeline, a far end older than 250 ms is passed through and double talk
  freezes the adaptation; the end of the stream reports how many frames
  were processed and how many were held back for double talk.
- One speech engine can pick its own device. The Models page offers a device
  beside each engine, the choice is stored per engine, and the doctor says why
  a choice cannot be honoured: the engine does not offer that device, no
  runtime reports the card, or the machine has none. The setting for every
  engine still applies when one engine has no choice of its own.
- Each speech engine runs as its own process. The client keeps one engine per
  sidecar, starts only the engine a voice belongs to, and asks every engine for
  the voice ids the registry declares, so a second synthesizer can be installed
  beside Piper without either one restarting the other's model.
- The dub says what spoke. Every line of the report carries the engine that
  rendered it, a run names the engine and the voices it used, and a project
  keeps the voice each line was dubbed with.
- Every voice Parlo declares can now be installed. Seventeen Piper manifests
  join the catalogue, each with the upstream `sha256` and byte size for its model
  and its config, and a test fails when the registry declares a voice that has
  no manifest behind it.
- Speech now leaves the app through a documented engine protocol. One process
  per engine answers `hello`, `speak`, `cancel` and `bye` over JSON Lines, keeps
  the loaded voice between requests, and reports a missing piper runtime, a
  missing voice model or a dead engine as a sentence instead of a crash. Read
  aloud on the cascade engine goes through it, and `parlo engines` shows the
  measured state: protocol version, declared voices and how many are installed.
- `parlo engines` lists the synthesis engines beside the pipelines, with the
  runtime licence, the declared voices, the device, the sidecar and the
  protocol version, so the one synthesizer Parlo ships is visible instead of
  implied.
- A dub run now says which lines came out wrong. The report marks a line the fitter had to cut short and a line pinned at the fastest speed, read from the timing Parlo already records while it renders, so judging a take costs no second pass and no guesswork.
- One button renders the flagged lines again. **Retry flagged lines (n)** under the Dub page re-renders only those lines from the existing run and updates the report in place, and it stays off with the reason written beside it when there is no run or nothing to retry.
- The quality labels speak every language Parlo ships. The issue names, the retry action, its three reasons and the menu's accessible name exist in all 21 locales, so a Portuguese or Japanese window no longer falls back to English there.
- Every page says its name when you arrive. A polite live region carries the visible heading of the page and the main region takes the focus, so a screen reader reports where the navigation landed instead of leaving the cursor on the link.
- Dictation drops the recogniser's loops. A word said six times in a row, or a syllable repeated without spaces, is written once; anything shorter or ordinary is left exactly as it was.
- The catalogue says why a model cannot be downloaded. The button carries the reason, and a model that would not fit on this disk stays off with the numbers in its tooltip, instead of starting a download that fails halfway.
- `catalog/features.json` lists each feature beside the file that proves it, and a test fails when the README stops mentioning one of them, so the promise and the tree no longer drift apart.
- The icon ships at every size Windows asks for. The mark is now rendered at 16, 24, 32, 48, 64, 128 and 256 pixels, and the `.ico` carries all of them, so the taskbar, the Start menu and the Alt-Tab switcher no longer borrow one bitmap and blur it.
- Dubbing keeps the music without the original voice when a stem separator is installed. `--keep-background` now runs `htdemucs` when `demucs` is present, and falls back to the stereo centre cut and then to ducking with the reason written into the report, so a machine without the separator dubs as before.

### Changed
- Dubbing has a new flow. A pasted link or chosen file is checked first and
  enters a queue with one item per target language. The source list holds the
  languages of the configured speech model and the target list holds the
  languages of the speech engine, both with search and multi-select. Each
  render shows four steps with a percentage, a failed item keeps its link for
  Try again or Remove, and a finished project opens with every export, an
  editable line with Save line, and Render again.
- The dictation island is a short bar again. Its row holds the typed request
  field, **Start**, the language button and an options button; the AI writer
  switch, the model list, Post-processing and Press Enter twice moved to a
  rounded panel that opens above the bar. The window is 380x360 instead of
  640x200, and long text in the Done and Confirm states shortens with an
  ellipsis instead of leaving the window.
- Seven cloning voices no longer claim to speak on their own. XTTS-v2,
  IndexTTS-2, MOSS-TTS-Nano, GPT-SoVITS, dots, Ming and Confucius dropped
  their false `speak` capability, so automatic reading never picks them and
  fails at runtime with no reference recording. MOSS-TTS-Nano left both
  reading lists; OuteTTS, whose adapter reads with a built in speaker and
  no reference, joined the general list behind its licence gate.
- Licence no longer ranks engines, it only gates them. Reading and cloning
  now prefer the most expressive voice that speaks the language, Zonos3-Mini
  first and Piper last, and a non commercial engine is used only after the
  user reads and accepts its terms. Engines without a switch of their own
  (IndexTTS, OuteTTS, MBROLA, MOSS, GPT-SoVITS, dots, Ming, Confucius) wait
  behind one now, and the automatic read never picks a cloning-only voice
  over a speaking one.
- Read aloud now leads with the expressive engines. Zonos3-Mini is the first
  choice in every language, Qwen3-TTS the second, and Kokoro, Pocket,
  sherpa-onnx and Piper stay as fallbacks when no expressive engine is
  installed. Measured here on a CPU (Ryzen 5 3600, no usable GPU): Zonos3-Mini
  warmed reads at 0.79 to 0.97 of real time across en, es, fr and de, at
  44.1 kHz. The five install modes now carry Zonos3-Mini instead of the
  non commercial OmniVoice, which stays available for cloning. A plain
  Zonos3 read with no tone also carries a light warm touch, and the
  per-language pick prefers a voice that speaks alone in that language over
  the generic multilingual one.
- The Home page offers translation beside dictation and reading, so the three
  things the app does are one click from the start instead of one behind a tile.
- The Updates page says what a restart does. It used to claim the installer is
  signed, which is not true: the download is checked against the SHA-256
  published with it, and the swap replaces `parlo`, `parlo-app` and
  `parlo-engine`.
- Restarting after an update closes the window. The swap script waits for the
  process to end before it replaces the programs, so a window that stayed open
  held the files it had to replace.
- A failed dictation says why it failed, and the notice stays four seconds
  instead of 2.4, which was too short to read.
- A cloned read sends the sentence as it was written. The engine used to drop
  the closing full stop, and to turn the full stop of a short opening into an
  exclamation, so every sentence reached the model without its ending. Measured
  on the same reference and sentence, the full stop adds no trailing silence
  (0.114 s against 0.113 s), which is the reason the rewrite existed.
- A meeting is five short screens instead of one long page: Summary holds the
  recap, the decisions and the tasks; Transcript holds the words, the speaker
  filter and the line editor; Ask holds the question box on its own; Follow-up
  holds the email; My thoughts holds the person's notes. Tabs sit under the
  title and wrap on a narrow window.
- The recap made by the rules is folded under `What the rules read`, because it
  repeated the decisions and the tasks listed beside it. A recap written by a
  local model stays open.
- The "Who spoke" panel and the translation of the transcript are folded into
  the Transcript screen, and the separate "Key moments" panel is gone: every
  decision and task now has a time that opens its line in the transcript.
- The Meetings page drops the three explanatory cards under the list, so the
  page is the meetings, the search and one question box.
- The meeting list shows every note instead of the newest 24, so the search
  reaches an old meeting and a note never hides from its own list.
- Every card on a meeting screen is spaced by one shared gap, so no summary,
  transcript panel or folded section sits against its neighbour.
- A part of a read is cut at the engine's own text limit, so OmniVoice reads a
  paragraph instead of refusing anything past 400 characters.
- A read without a tag comes from the cache too, and an acted read is written
  and cached one sentence at a time, so a repeated read costs nothing.
- A voice keeps one reference recording at one path, so an engine no longer
  restarts and rebuilds the clone prompt on every read of a profile.
- The mode list runs from the lightest to the fullest: Light, Balanced, Rich,
  Complete, Studio.
- The app turns on the OmniVoice design engine, so a voice built from words can
  take over from the fallback, and the mode sheet points to Voice Creation
  instead of naming the fallback voice.
- The dictation island is a see-through pill at the bottom centre of the
  screen, with no title bar, no window buttons and no window behind it. One
  click opens its options: post-processing, a globe that opens the spoken
  language in Settings, and Start. Holding the shortcut records at once. While
  it listens the pill holds nothing but the live wave of the sound it hears,
  drawn in black: the bars follow the microphone volume and a silent
  microphone is a single line.
  While the words are written it shows a turning ring, then the sentence it
  wrote. The post-processing choice and the language stay as they were left.
- The island window is the size of the pill it draws. Before, an invisible
  window of 420 by 120 sat over the bottom of the screen and took every click
  near the pill.
- The models folder is read where the models are: the app folder, a `models`
  folder beside the executable, the checkout the app belongs to, and the folder
  set in Settings. A configured folder that holds nothing no longer reports an
  empty machine.
- While the window is hidden and nothing moved for thirty seconds, the server loads the speech voice in the background, so coming back finds it ready; the voice still leaves at the three minute mark when nobody returns. Hover or keyboard focus wakes the warm before the first click, and the voice and the models load at the same time instead of one after the other.
- Library stops being one list with two tabs. It opens on a shelf of six
  cards — Lines, Clips, Books, Dubs, Meetings and Projects — each with its
  count and the time of its newest item. Every card, and a strip of chips on
  every screen, opens a section of its own: the lines with their filters, the
  clips with a player, the books as covers, the dubs with their exports, the
  meetings with their speakers, and the projects with how many lines each one
  keeps. A Recent list puts the last six items from every section together,
  and an empty library says what fills it.
- Library moves down the rail, below Voice Creation.
- Voices loses the Workbench and Tools tabs. Compare, pronunciation, voice
  packs and Move are sections of the Voices page, one scroll below the
  grid, so every tool keeps one place to live.
- The mode slider in the menu is easier to grab: a bigger thumb, a thicker
  track and a taller hit area, and the thumb grows as the pointer presses
  it.
- Dictation settings split into three short pages: Dictation (keys,
  language, on/off), Text (how text arrives, cleaning, listening) and Words
  (snippets, vocabulary, try a phrase), each with a back link to Dictation.
- The Dubbing page drops the version tag and fills the screen with project
  counts, the four steps of a dub, and the facts worth knowing: files stay
  on this computer, one file can go to several languages, and a failed
  segment stays editable on the project page.
- The Translation library lists the three models that answer every pair, M2M100
  418M, NLLB-200 and Opus-MT many to English. The forty per-pair packs are gone,
  so Rich, Complete and Dubbing install M2M100 instead of two directions.
- A licence sheet paints every forbidden use in red: the summary bar and the
  `You cannot` card carry it, so a use that stays outside the licence is the
  first thing a person sees.
- A mode lists a few good models and one voice file: Light asks for two,
  Balanced three, Rich five and Complete six, where Complete used to ask for
  sixteen files with five readers and six duplicates. Every mode reads with the
  same Kokoro pack, so the voices never multiply the download. The mode cards
  show the models again, which the object shaped pack list had hidden.
- All 54 Kokoro speakers carry a character label, such as `Warm, Female`,
  `Deep, Male`, `Bright, Male` or `Calm, Female`, so the list reads like a
  catalogue of voices instead of a list of file names.
- Every page change fades in from a short lift in 160 ms, links warm their
  routes on press and on focus, and Settings keeps its menu when `Keys` is
  open. Below 1100 px the Settings menu turns into one row of tabs, so nothing
  overlaps in a narrow window.
- A voice that needs a program the computer lacks says which program to
  install and which voice to pick instead, instead of printing the command it
  would have run.
- The Dubbing page sets a card beside the form that says what the new file
  carries, names the installed voices for the target language, keeps the chosen
  pair while files queue, and counts the projects, the dubbed lines and the
  languages. The Audiobooks page puts the file import beside the new book,
  counts the books, chapters, lines and lines read, and shows each book as a
  shelf card with its initials, author and chapter count.
- The mode sheet names its four modes in English — Light, Balanced, Rich and
  Complete — and lists only the models that the chosen mode carries, with the
  real name of each and whether it is ready, instead of six rows that said a
  model was not in the mode.
- The Dictate page shows the microphone, the language, how the text arrives and
  the hands-free key beside the shortcut, then the last five dictations with
  their time, and the place the Island takes in the flow.
- The Meetings page opens with the count of meetings, the lines kept, the time
  listened, the speakers and the last call, and closes with what happens after
  a call: who spoke, the decisions and owners, and the questions the page
  answers. The list of meetings carries the length of each one.
- The Read page shows the chosen voice as a round portrait above a taller
  picker, and the directions as sliders: tone from Warm to Bright, pacing from
  Slow to Brisk, emotion from Soft to Strong, with character and context as two
  choices beside each other, each with a small question mark that explains what
  it changes in a popup. The tags loaded from one menu under the text, and the
  old pace menu is gone because the pacing slider is the pace.
- The window wears paper and ink: the rail keeps its labels, a bottom bar
  carries five destinations on a phone, and the home opens on a greeting, a lead
  card in ink with two beside it, then six tool cards with a tinted icon. Each
  large card carries one line drawing, and the shortcut is drawn as a keycap. The
  rail groups its links under Workspace, Tools and Preferences, and New dictation
  is its filled action. The home has no dark card any more: three equal feature
  cards in one family with a shared line-and-fill illustration set, four quick
  actions, the six tools, and an empty recent state until real work appears.
  Light is paper `#F6F1E6` with cards at `#FEFBF3`, dark is graphite `#131210`
  with cards at `#1B1916`, and a 3 to 6 percent grain sits over both. The
  wordmark is inlined in the stylesheet, so the shell asks for no image at all.
- The server starts loading the speech voice before it builds the rest of the
  session, so readiness is the load and not the load plus the setup: 6.9 to 8.8 s
  instead of 8.1 to 9.7 s on the reference machine. The load itself is 5.1 s of
  `onnxruntime.InferenceSession` that no session option, thread count or model
  format this project tried moves, measured in
  `docs/eval/runs/2026-12-08-voice-load.json`.
- The app polls `/health` and shows "Getting the voice ready" while the speech
  voice loads, holding the sentence it was asked for until `ready` is true, so a
  click in the first seconds reports that state instead of waiting silently.
- The server loads the speech voice for the configured target language before
  it writes `address.json` and prints its URL, so the first voice request after
  readiness costs 0.17 s instead of 6.4 s; `/health` answers during the load and
  carries `ready` for it. Readiness moved from about 1.6 s to 8.1 to 9.7 s on the
  reference machine, measured in `docs/eval/runs/2026-12-08-voice-warm.json`.
- Every speech request used to ask the machine for its hardware to decide the
  engine memory budget, which cost 1.09 s on the reference machine however short
  the text. The report is now reused for 30 s: a warm request answers in 0.16 s
  instead of 1.3 s, measured in `docs/eval/runs/2026-12-08-tts-latency.json`.
- `POST /v1/text-to-speech/{voice_id}/stream` asks for one sentence at a time, so
  a paragraph starts playing after the first sentence: 0.07 s to the first audio
  against 0.71 s for the whole read, same machine and voice.
- The player changes speed (1x, 1.25x, 1.5x, 0.75x), takes Space and the arrow keys
  once it has focus, and keeps its button label honest when a clip ends. The command
  palette lists the last four places it opened.
- The interface test holds primary ink to 7:1 and every other text colour to 4.5:1 in
  both palettes, and `docs/QA_SWEEP.md` names the checks that exist instead of a
  sweep file that does not.
- The project is AGPL-3.0-only. `LICENSE` carries the official text unmodified, every
  Rust and Python file starts with `SPDX-License-Identifier: AGPL-3.0-only`, and the
  installer, the winget manifest, the AUR recipe, the Homebrew formula and the
  citation name the same licence. A modified Parlo offered as a network service now
  has to offer its source to the people using that service. Earlier releases keep the
  text they were published with, and model weights keep their own terms.
- The app wears a neutral interface with one accent. The system font stack replaces every serif page heading (serif survives only in the Home greeting and empty-state headlines), the six pastel illustration colours are gone with their drawings and their route, and the warm off-white canvas, hairline dividers and 8px controls carry every page. The accent is now a single signal orange used for the brand dot and live states, never for a primary button; a primary action is ink on ink.
- One sidebar instead of two. The brand, the menu search and the section list live in the rail, and a section that has pages under it grows one quieter contextual column beside it; before, both columns were painted on top of each other and the Settings title collided with the page under it.
- Home is a feed, not a brochure. The greeting in serif, one line under it, four compact entry tiles, the recent dictations as rows with a Library link, and the readiness column with the microphone check; the illustrated "what would you like to do" cards, the "Explore Parlo" pill row and the second copy of the privacy promise are gone.
- Dictation is a tool. The page opens with a large text area, a real microphone level strip and a Start dictating button that records from the microphone, posts the wave to `POST /dictate` and writes the words into the box; the inspector shows the installed model, the language pair and the three shortcuts, and `Esc` stops a recording.
- Audio & Media lists its four tasks as rows with one line each instead of four illustrated cards, and keeps the ffmpeg, model and audio prerequisites as rows under the list.
- Voice Studio is a workbench. The script sits in one boxed editor with a toolbar under it, the voice picker moved into a 320 px inspector with the links that lead out of it, the takes and the voice profile form became flat sections under the workbench, and the page title lost its serif along with the duplicate privacy chip.
- Voice Library, Live, Activity, Settings, API and Library share one header, one row and one list style: sentence-case 26 px titles, hairline rows instead of a card per setting, muted monospace status lines, list rows in place of bordered cards, and one accent focus ring.
- The contextual column is hidden where the page already has its own tabs, a settings change that is not pending no longer floats a bar over every page, and the open section in the rail is marked with an ink bar instead of an orange one.
- The plan's inventory is counted again at four engines, twenty-four
  voices, twenty-seven manifests and 848 tests, and its licence rows name
  the four engines; `docs/plan/notes/inventory.md` records the gap map.
- The build fails when an engine drifts out of its own documentation. Every
  engine in the registry must be named in `docs/ENGINES.md`, carry a row in
  `docs/BENCHMARKS.md` and point at an adapter folder that exists, and every
  adapter the document names must be an engine the registry declares, so the
  engine list and the documents cannot claim different things.
- Stories, audiobooks and dubbing choose a voice by engine and voice instead of
  by name alone. A voice no engine declares is refused before a render starts,
  with the engine and the voice in the sentence, and the Brazilian Piper voice
  is now declared, so a Brazilian cast can use it.
- The Models page is grouped by engine. Each engine is a heading with its
  runtime licence, its languages, the voices installed out of the voices it
  declares and the size of the whole set, and its voices sit under it, so a
  person choosing a voice for another language reads one section instead of
  nineteen rows in a flat list.
- The Dub page speaks the chosen language. The status while a file renders, the elapsed clock, the completion sentence, the line and project actions, the cue editor's fields, the summary under the result and the errors the page raises itself now come from the dictionary in all 21 locales instead of English literals in the script; only the transcript being dubbed stays in its own language.
- The dubbing check sits below the controls instead of inside the result, so it is on screen before the first run and can say why it cannot be used yet.
- The menu buttons say what they do. Open and close have their own accessible names, `aria-controls` points at the tree, and with the drawer open the page behind it leaves the tab order until it closes.
- Every stored preference survives a locked profile. Route, theme, style, microphone state and the guide flag go through one guarded write, so a browser that blocks storage no longer breaks navigation.
- The catalogue search keeps what you typed when you move to another tab and come back, and it says so when nothing matches instead of showing an empty grid.
- The dark theme sits on graphite instead of black. The page is a warm `#19181b`, the cards lift to `#232226` with a visible edge, the masthead drops to `#0e0e10` so it reads as its own bar, and the key chips stay ink in both themes instead of turning cream at night.
- The window lines up. Both cards on Home share the same padding, border and height, the readiness column no longer stretches its rows into empty space, and the first tab in Settings starts on the same edge as the card under it.
- Nothing in Parlo is rounded. The window, the buttons, the chips, the toggles, the caption bar and the floating bar all end in right angles, and the icon is a square of ink with the bars in highlighter yellow, drawn from `tools/make-icon.py` at every size Windows asks for.
- The bars in the dictation bar are the microphone. Each of the seven is a band of the live input, read from an analyser on the same stream that is being recorded, so they rise with your voice and stay flat in silence; the fixed peak profile and its weights are gone.
- The wordmark in the masthead is twice the size it was and stays in the highlighter yellow, so the bar reads as Parlo from across the room instead of carrying a speck of yellow.
- Home breathes. The page opens 88 pixels under the bar instead of 132, the greeting and lede keep their rhythm, the two cards share one line at top and bottom, and the readiness column takes a little more width so its rows stop crowding the right edge.
- Two notes say what they mean. "Same model, without the shortcut." under the record button, and "Say hello. The bar moves when the microphone hears you." under the meter, both shorter than the sentences they replace. The line under the card now reads **English → Portuguese · translating** instead of repeating the language twice.
- The masthead carries the mark and nothing else.
- The Meetings page fits on one screen.
- Recording a meeting now happens in the pad alone.
- The beta notice is a page of its own now, Settings › Advanced › Beta, with what works, what is still moving and what "not in this build" means. It no longer takes a band off the top of every screen; the BETA badge in the sidebar goes there.
- Meeting summaries list the nine local summarisers beside the speaker model, so the Meetings tab in the model library has ten choices instead of one, and the library has a search box over names, purposes and languages.
- The voice studio is two columns on a wide window: the script and its controls on the left, the recent takes and the "Your voices" form on the right, instead of one long scroll.
- Parlo now has six sections in the rail — Home, Meetings, Voice, Library, Insights and Settings — so the voice studio and the numbers about what you dictated are one click away instead of buried under Library. Alt+1 to Alt+6 follow the rail, the old `#library/voice` links keep working, and the wordmark now sits in the page header so the app is named outside the menu too.
- A short early-beta notice at the top of every page says the app is still moving and that nothing leaves the computer; it can be hidden and stays hidden.
- The fold arrow moved out of the icon column's corner and into its own row above the icons, so nothing overlaps the home button any more.
- Under 960 px the menu could not be closed: a leftover rule put the rail and the column back on screen once they were hidden, so the switch did nothing and the hamburger landed on top of the logo. The drawer now slides off, closes on Escape, on the scrim and on any link, and keeps the four section icons on a 56 px rail when it is folded on a wide window.
- The tree is grouped with hairlines (dictation and languages, writing and vocabulary, models, then the rest), settings gain their own separators, and three vague names became Transcripts, Dubbing and Your details. Routes fade in, icons scale on hover and the whole motion layer turns itself off under prefers-reduced-motion.
- Every Opus-MT row in the model library now says what it is and which way it goes, the `pt-de→direct` row that read like a filename is fixed, and the translation tab has a language picker so the English and Portuguese pairs stop crowding out Spanish, French, German, Italian, Dutch, Russian, Polish, Swedish, Czech, Danish, Finnish, Greek, Romanian, Hungarian, Turkish, Ukrainian and Catalan.
- The four sections are a rail of icons on the far left — a house, two people, a list and sliders — each with its name on hover and Alt+1 to Alt+4. The tree of the section you are in sits beside it under a small heading, so the menu reads as two columns instead of one long list. On Home and Meetings, which have no tree, the menu folds down to the icons alone and the page gets the width back. The arrow at the bottom of the rail hides it, and the same arrow sits in the same place whatever page you are on.
- The menu is a tree now. Under each section it lists that section's tabs, and under a tab the pages that used to be sub-tabs hidden inside it: Library › Voice opens **Voices**, **Compare voices**, **Voice packs** and **Pronunciation** as real addresses, Settings › Writing holds **Style** and **Programs**, Settings › Models holds **Installed** and **Library**, and Settings › Advanced holds **Updates**, **Cleanup**, **Provider**, **Privacy** and **About**. Groups fold with the arrow beside their name, deep links keep all three levels, and a path line above the page says where you are.
- The menu is a column on the left instead of a row on top. It holds the four sections and the tabs of the section you are in, so the pages themselves no longer spend their first row on buttons. The arrow folds it away, Alt+B brings it back, and the choice is remembered.
- Settings was one long page per tab: dictation held the microphone check, the writing style, the memory limits, updates and sharing. It is now nine tabs — dictation, languages, writing, vocabulary, models, microphone, shortcuts, you, advanced — and each holds one kind of decision. Programs moved in with the writing style, and the memory limits moved in with the models.
- Library tabs now say what they do: **History · Dub · Voice · Batch · Stories**, each translated in all 21 languages. The voice studio (voices, compare, packs, pronunciation) was a page of its own reachable only from a link inside Settings → Languages; it is the **Voice** tab now, and the old `#voice` link still lands there. The meeting pad shortcut sits with the other capture keys instead of after undo.
- Settings now starts where people start: **Dictation**, then Languages, Models, Shortcuts, Vocabulary, You, Advanced. The Meetings page keeps the reading tools together at the top and puts everything that adds or prunes meetings at the bottom, in one place. Importing a transcript opens the meeting it just created, and renaming happens in a field under the title instead of a browser prompt — which the desktop window does not show.
- Library opens on **History**, the list people come back to, with the three studio tools after it. Searching every transcript works again (it was asking without the token, so it always came back empty) and a hit opens the meeting it came from. The Meetings line says where to change the pad shortcut. The Meetings page is the archive: search, ask, import, one compact card per meeting, and the rare tools folded away. The in-app recorder that duplicated the pad is gone, except for **Record this computer's sound**, kept for calls in another window. Cards open a meeting page with what was agreed, the speakers, the whole conversation, a rename and a delete, and a chat that answers from that meeting with the line and time it came from. Home shows the meeting that is recording now, or the last one, with a link straight to it, and the pad's **Read the meeting** lands there. `/meeting/title` names a meeting. The four-link subnav, the **Voices** field and the separate headings are gone; the shortcut line lives under the title, the record controls sit in a single row, and importing a transcript and the retention rules fold away until they are needed. The **Models** tab shows one line per model, with licence, caveats and measured numbers behind a **Details** disclosure, and the folder and engine list are under **Where the models live**.
- Meetings start where the meeting is. `Ctrl+Alt+Shift+M` opens a meeting pad on the right edge of the screen over whatever you are doing: name it, press **Start meeting**, and each line lands in the pad with its time and speaker while you keep working in the other window. The same key hides the pad without stopping the recording, and the transcript is in Parlo under Meetings when you are done. The pad shortcut is in Settings, next to the others, and the Meetings page points at it.
- Home no longer offers a **Record a sentence** button. Parlo is a background tool: you hold the shortcut and the words land in whatever program you are already writing in, so recording into the app taught the wrong habit and needed a copy button to be useful at all. The card now leads with the shortcut and lists the last three sentences the shortcut wrote, with the time and the program each one landed in. The white **Parlo** wordmark beside it is gone, leaving the yellow bars as the only signature, and narrow windows keep the bar on one row with the four sections in a swipeable strip instead of stacking a second row.
- The dictate bar is a piece of the same identity. The floating window you get from the shortcut is now an ink chip with the yellow Parlo bars breathing while it waits, monospaced state and labels, a yellow **Stop** and **Record**, square toggles and the transcript in the interface face; the serif line and the green accents are gone.
- While it listens, the bar shrinks to the bars alone: a 77 by 44 pixel chip with nothing to read and nothing to click, which grows back to the full bar when it pauses, fails or waits for a key. The screen you were writing in stays the screen you see.
- The caption and live windows wear the same ink shell, with monospaced headings and outlined controls, so every window Parlo puts on screen looks like the same program.
- The window has a new art direction. A solid ink masthead, paper surfaces, hairline rules, square corners and hard offset shadows replace the soft cards and indigo accents; highlighter yellow marks the one action that matters, Bahnschrift sets the headings, monospaced labels and keys carry the technical detail, and the tab strip is underlined rather than pill-shaped. It reads like a printed studio tool, not a dashboard.
- Keys are chips, not boxes. `Ctrl+Alt+D` and `Ctrl+Alt+Z` are solid ink rectangles with paper text, in the dictation line, under it and in the footer, so the shortcut is the loudest object in the card.
- Desktop windows use their width. Readiness sits beside the dictation card on Home, the greeting and the prompt grow with the window, the three writing styles sit side by side, and the tab strip spans the content instead of floating as a small block on the left.
- The setup guide offers one way forward per step. The three extra **Skip** buttons that duplicated **Skip the guide** are gone, an empty name field no longer blocks the first step, and the step counter shares its row with the way out of the guide.

### Fixed
- The README lists read-aloud in the order the build chooses, Zonos3-Mini first and Piper last, instead of the older Kokoro-first order.
- The automatic checks pass again: the manifest validator accepts recent external models, `catalog/hashes.json` pins the Zonos3 and Fish files, the licence gate accepts the documented, built in and private checkpoint statuses with refreshed notices and index, and the route sweep removes its temporary profile after the browser exits.
- The documentation states one consistent model size and licence: the badge names AGPL-3.0, the first dictation download is about 800 MB and translation adds about 1.9 GB, the app guide lists the 24 languages and 23 recognisers the build offers, and the language status matches docs/LANGUAGES.md.
- Speech engines no longer open terminal windows on Windows. The adapters and
  the dubbing scripts now start ffmpeg, ffprobe, whisper.cpp, denoisers and
  local voice servers with a hidden console, so a test run or a dub no longer
  flashes a Windows Terminal window for each child process. The Zonos voice
  server also stops when its adapter exits, so no hidden server stays in
  memory after a test run or a voice change.
- A dub started from a link now saves a project. It appears under Previous
  dubs and opens with its exports, editable lines and Render again. Before,
  only subtitle imports created a project, so a finished link dub left no row
  in Previous dubs, and the project page showed no export buttons even when
  the files were there.
- The island no longer disappears a few seconds after it opens. A background
  watcher hid the window after three quiet polls of the engine state, and the
  engine state stays `idle` while the island shows its options, so the panel
  closed on its own; the island page now decides when the window hides, and
  the watcher only updates the tray tooltip. The open options panel also
  keeps the island up: the 25 second rest timer hid the window while the panel
  was still open, and it also left an older timer armed when the shortcut
  opened the options twice, which closed the island about 25 seconds after
  turning the AI writer on. A new rest timer now clears the old one, and while
  the panel is open no rest timer runs; it starts again when the panel closes.
- Turning the AI writer on in the island shows **Preparing the AI writer**
  while the model loads and then returns to the panel it came from. Before,
  the switch painted an empty pill with no style, the window hid, and the
  island stayed hidden. If no model or runtime is installed, the switch turns
  itself off and the panel says what to install.
- The tray icon installs again. It was read from `parlo.ico`, which Tauri does
  not decode, so the tray failed on every start with `The image format Ico is
  not supported`; it now reads the 32 px PNG.
- The AI writer no longer downloads its model or runtime on its own.
  `POST /write/prepare` and `POST /write` refused nothing when the model was
  missing and started a 2.5 GB download in the background; they answer 409
  now, and only the install button in the model list asks.
- Settings page titles read Text, Words, Startup, API and Engines & packs
  instead of the URL names Dictation-text, Dictation-words, System, Api and
  Voice-library.
- The update check works on Windows again. PowerShell wrote the release feed
  in the console code page, so the arrow in the release notes arrived as a
  control byte, the JSON read failed, and `GET /update` answered 502 on every
  start. The command now writes UTF-8, and `GET /update` answers 200 with
  `available: false` when this build is the latest release.
- The Home page no longer shows a Transcribe tile that led to Page not found.
  `#/transcribe` was never a page.
- The Dictate page opens from its old address. `#/dictate` renamed to
  `#/speak` left saved and bookmarked hashes on Page not found, and the
  startup restore read the last visited hash without checking it, so an old
  hash could land a fresh start on the 404 page. `#/dictate` is an alias for
  `#/speak` now, and the restore only reopens a hash whose page exists.
- The dictation island shows the words while they are spoken, and holding the
  key goes straight to listening without the options menu. A tap still opens
  the menu, the language button now reports when it cannot open, and the
  level animation is quieter. Live audio is fed to the recogniser once,
  per new samples, and the stream session resets before every dictation.
- Asking an unrelated question no longer answers with a line from someone whose
  name sits inside another word. `quantum banana zebra` held `ana`, so every
  line by Ana came back as the answer; a name now matches only as a whole word.
- A local model that answers in chunks is read to the end. The reply used to
  stop at the size line and the person saw `the model answered with something
  else`.
- Write asks before it replaces a follow-up the person edited by hand.
- A note is no longer written twice in the exported notes. It sits under
  `## Notes`, and the transcript holds only the words someone said.
- The sound of the computer is timed from the start of the meeting. Its lines
  carried the wall clock as a moment, so a five minute call read as half a
  million hours in the transcript, in the export and in the length of the
  meeting.
- A filler word is no longer taken for a name: `Agreed, we ship on Monday` left
  the speaker called Agreed, and the answer after it took the same name.
- An action that opens with an agreement no longer takes that word as the
  owner: `Yes, I will review it` now belongs to the speaker.
- The window that feeds a live meeting sent its audio as four byte numbers
  where the recogniser reads two, so every line came back empty. It also left
  the words and the speaker without quotes, so the answer was not a JSON
  document. A test now holds both.
- On very narrow windows, cards in Credits and Voices spilled past the edge,
  and header buttons could push out of the page. Those grids now fit the
  window, and Dubbing keeps the timecode beside the segment text.
- Live translation follows the language pair it is asked for, not the pair in
  Settings, and answers in a sentence when no installed model covers that pair.
  Before, any other pair came back in the language it was spoken.
- Translation listed Argos as ready, but the app never ran it and had no way to
  download its packs. The row is gone, and M2M100 is the default.
- On a narrow window, long model names, buttons and translation test results
  left their rows or pushed the text out of the box. The rows now stack and
  wrap, and the mode list keeps more room between cards.
- Translation left out the translator that Rich and Complete install and use,
  so no engine showed as in use. M2M100 418M now sits in the list with its
  size and licence.
- The Dubbing page cut the text of its four steps, and the Translation page
  stacked each engine's chips above its buttons with a gap twice the row's.
  The steps now wrap, and the chips and buttons share one line.
- A server that restarted under an open page answered "wrong token" on every
  request. The page now says Parlo restarted and asks for a reopen, and the
  API table lists the log route that was missing from it.
- The first start picked a mode for the user: the welcome showed the
  recommendation as chosen, installed it, and saved no choice, so the next
  launch had no mode. The welcome now asks for a pick, saves it, and the chosen
  mode loads only its own models.
- No child process opens a terminal window of its own: the speech engines,
  the example client, the benchmark tools and the probes start hidden, so a
  check or a run leaves one window and no terminals.
- The Clipboard choice under how text arrives pasted the sentence at the
  cursor, the same as Paste. It now leaves the sentence on the clipboard and
  writes nothing, so it can be pasted where the user wants it.
- Choosing a mode that was already downloaded did nothing: the button read
  "In place" and stayed disabled, and the sidebar still said "Not chosen".
  Picking a complete mode now saves it, loads its models, frees the other
  models and speech engines, and the app reloads its voices with it.
- The chosen mode lived only in the window, and every launch opens a new
  address, so it vanished on the next start. The server now keeps the mode
  with the rest of the settings and the sidebar reads it back.
- The desktop app keeps one address between launches, so the theme, the
  sidebar width, the chosen voice and the last page survive a restart.
- The mode sheet updates in place: dragging the slider no longer stops after
  one step, and clicking a tick keeps the focus on that tick.
- The default voice prefers the engine the mode chose, so a mode does not
  wake another speech engine when it has voices of its own.
- The Models page shows the machine recommendation above the modes instead
  of under them, and the brand popover counts every installed model, not
  only Piper.
- The sidebar says Switching while a mode loads, and a second request says
  that one is already running.
- The mode sheet says when its voice engine has no voices, names the voice
  Parlo reads with, and links to Voice Creation.
- A mode that is still downloading no longer shows as chosen: the sidebar
  says Downloading, and a failed download leaves the old mode in place.
- The Voices page names the voice Parlo reads with, even when its card is on
  another page.
- Closing the mode sheet cancels the two second switch.
- The mode slider tells a screen reader the mode name.
- The packaged engine could not import numpy, so every dictation in the
  installed app ended in "argument docstring of add_docstring should be a
  str". The bundle now ships numpy as source files, and the engine reads the
  sentence again.
- The Brasil voice showed the Portuguese flag. Every voice now carries the flag
  of the country its own model file names, so Brazilian voices show Brazil.
- The voice marks lost the white ring and the centre dot, and the library rows
  and the page heads gained the vertical room they were missing.
- Switching page in Voices no longer lifts the screen: pages scroll to the
  top at once instead of gliding, a tab change in the same section does not
  replay the entrance animation, and the page buttons keep the grid where it
  was.
- Voice Design no longer reads a line with a different installed voice when
  no design engine is installed: the error says so, and the cloning steps
  warn that cloning on this computer takes about ten times the length of
  the sentence.
- Voice design gains pitch and whisper words, so a brief can ask for a very
  low pitch or a soft whisper; design engines now read weights only from
  the models folder, never from a remote download at load time.
- A narrow window keeps every section: the bottom bar gains a More button
  that opens all sections and the mode picker, and the Settings menu flattens
  into wrapping tabs instead of clipping its groups, so nothing disappears
  at any window size.
- The window's starting screen now shows the Parlo wordmark building letter by
  letter with an elapsed timer, a progress bar and status lines, and waits until
  the speech voice is ready before the app opens, so the app is never entered half
  loaded.
- All nine translators now exist. Microsoft, Google Cloud, Google Translate,
  Amazon and an OpenAI compatible language model join DeepL and MyMemory, and
  the Translation page shows a key field for the ones that need it. MyMemory
  and the free Google endpoint were run here against their real servers.
- Opening Parlo opens one window and no terminal. The engine's helper
  processes run without a console window, and a second launch lifts the
  window that is already open instead of starting a second copy and a second
  engine.
- Translation has a page of its own: the nine engines the reference lists,
  each saying whether it runs here or online, what it needs, and the one
  action that fits. DeepL and MyMemory translate over the network once the
  switch is on, the key stays on this computer, and the page says that text
  leaves it before a key is saved.
- The app icon is three solid bars of increasing height on a white tile,
  in the ElevenLabs style of strokes. It is the same at every size from the
  taskbar to the installer.
- Settings pages drop the duplicate back link, use plain names in the sidebar,
  and keep the dictation switches with the card they belong to.
- Settings use a grouped sidebar with a filter, and every section shows fewer,
  better-sized cards instead of thin panels with empty space.
- A sentence that starts with first, then second, becomes a numbered list
  without a command.
- Dictation understands four spoken commands: new line, new paragraph,
  scratch that and make it a list. The command words leave the text.
- The Island shows the words as you speak them, in a wider pill, so you can
  see the sentence before you let go.
- A conversation pasted with `[00:09] Ana: …` keeps its speaker and its time
  instead of reading the timestamp as the speaker.
- A meeting that heard nothing is no longer saved: stopping the pad says so
  instead of leaving a file the list hides and nothing can delete.
- Clear all appears whenever the meetings folder holds anything, so meetings
  left by an accidental start can be removed.
- The Audiobooks shelf no longer fails once it holds a book: the four counts
  above the list are drawn again.
- A dub whose source is an MP3 writes its own MP3 again: the mux asked for AAC
  inside an MP3 container and ffmpeg refused, so the encoder now follows the
  container (`libmp3lame` for mp3, PCM for wav, AAC elsewhere). A line that lands
  exactly on the 40 ms tolerance is accepted rather than refused, because the fit
  loop and the check after it now round the drift the same way.
- The licence drift check reads `CC-BY-NC-4.0` on the OmniVoice row as the terms
  of the weights it is, so `docs/LICENSES.md` can name the engine code Apache-2.0
  and its weights non commercial without the check calling either one a lie.
- Packages that ship `bpe.model` instead of `sentencepiece.model` install now, and
  the ones that carry it — Spanish to English, English to Polish, Czech, Danish
  and Hungarian — read correctly. `bpe.model` is a subword model, so the engine
  has a BPE reader with Moses style pre-tokenisation, `@@` continuation markers
  and a detokeniser that keeps `1,250.50`, `don't` and `15:30` in one piece. Those
  packages also come out as noise under `int8` quantisation, so they run in
  `float32`: the same package returns `mainstre@@Tajik@@Miscell@@` in int8 and
  “The meeting is at 3.30 pm.” in float32.
- Spanish to English no longer says “in the morning” over a 24 hour clock, and no
  longer answers with an HTML entity for an apostrophe.
- The translation gate measured the wrong language in three places: it looked for
  the negation words of the row's target rather than of the direction under test,
  it compared European and American decimals as strings, and it read the Greek
  question mark as a missing full stop. Each one reported a working pair as
  broken; `docs/BENCHMARKS.md` records the scores before and after.
- The write-language test read a table from the interface folder that no longer
  exists, so four Python tests failed on a clean tree. It now reads the pair list
  the engine itself offers, which is the source those tests describe.
- Thirteen unreachable match patterns in the speech directive parser failed
  `clippy -D warnings` and stopped the release build. The tag list is one
  deduplicated constant now, with the same 208 accepted words.
- Eleven sidecars name themselves in the hello, so MOSS, CSM, Dia, Dots,
  Kitten, MeloTTS, Ming, OuteTTS, Supertonic, Confucius and GPT-SoVITS start
  instead of failing with `missing field engine`.
- A wav length is read from its own chunks, so a recording whose format block
  is 18 bytes long is accepted; before, a 10.3 s sample read as 87572 s.
- `[louder]`, `[quieter]` and `[sigh]` act in a streamed read, and a read that
  carries a tag is no longer killed at 180 seconds by an engine that needs
  longer than that.
- A warmed read warms the engine that will read it, not only an emotion engine,
  so `/warm` with a saved profile loads the voice it will use.
- The Python cascade path speaks to the piper adapter again, on the
  protocol v1 the P1 adapter already speaks; one adapter process can hold
  and switch several voices, measured at 585 MB for four.
- A language can no longer lose a key without the build saying so. The guard
  compared each language against the English defaults already merged under it,
  so a missing translation was filled in silently and the check could never
  fail; it now reads each language's own file and names the missing key, the
  empty value, the extra key and any `{placeholder}` a translation dropped.
  English itself had lost `{language}` in the two mode sentences, so an English
  window said "translating" where every other language named the language, and
  the new guard caught it.
- The menu button names itself in the chosen language. Its label is written again once the translations arrive, so the drawer is no longer called "Open the menu" in a Portuguese window, and "Keep music and background" and the cookies hint are translated too.
- The retry count reads **Retry flagged lines (1)** instead of "Retry 1 flagged lines", and the summary reads **Lines to check: 1**, so one flagged line no longer drags a plural with it.
- Opening the window on Settings, Library or Meetings no longer leaves the page empty. A microphone variable was read before it existed, which stopped the script at startup and left the checkboxes unticked, the name blank and the device list missing; the state now exists before the first route runs, and a test keeps that order.
- A deep link no longer hides the tab strip behind the header. The browser anchors the page to `#settings` before the script settles, which scrolled the tabs under the masthead; the window turns off scroll restoration and returns to the top when the section changes.
- A microphone that never starts no longer freezes Parlo. Windows can refuse to open a capture stream at all, and every command that records waited forever with no message and no way out; opening the stream now has five seconds before it reports that the microphone did not start, so `parlo record`, `parlo listen`, `parlo captions` and the window's own recorder stay usable.
- `parlo doctor` no longer calls a machine that can dictate "not ready". It asked for all 62 models in the catalogue before it would pass; it now asks for the ones the configured first session uses, the recogniser and the language pair, and it points at the **Download models** button the window carries instead of an **Install models** button that never existed.
- `parlo doctor` now opens the microphone before it calls the machine ready. It reported "ready for a first session" on a computer whose capture device never starts, which is the one thing that stops dictation from working; it now names the microphone failure and what to check.
- The footer no longer promises `Alt+5`. The rail carries four sections, and the hint reads `Alt+1 to Alt+4` in English and in every translation.
- `#library/dub` opens the dubbing tab again instead of falling back to the transcripts, and the tree marks the current page as current even through an old link.
- The interface is never served stale. The embedded page, script, styles and JSON carry `Cache-Control: no-cache`, so an update appears on the next load instead of after the browser's cached copy expires.

### Removed
- The two voices Parlo wrote itself, Parlo's own Portuguese voice and Parlo's
  own English voice, and the rule based engine behind them, which no recogniser
  could understand, are gone from the app and from the tree.
- The app is gone. Every page, script, stylesheet and locale table the browser loaded is deleted with the routes that served them, along with the desktop window markup; the engines, the CLI, the server and its JSON endpoints are untouched.
- Home no longer repeats itself. The privacy chip under the dictation card said what the lede above it and the footer below it already say, and it took the place of the one thing that belongs there; the styles that only it used are gone with it. The old brand generator, which still painted the beige and rust marketing images, is gone too.
## [0.3.0] - 21 November 2026

### Added

- The window dictates on its own. Home carries a **Record a sentence** button: press it, speak, press Stop, and the sentence appears in the window and on the clipboard, from the same recogniser the shortcut uses. The global shortcut is no longer the only way in, which also gives macOS and Linux a working dictation surface while their shortcuts are missing.

### Changed

- Home is one action instead of three. The three-step guide that repeated what the first-run walkthrough already says is gone, and the dictation card now carries the one control a person needs.
- The first run is four steps instead of six: name, language pair, microphone, then the first sentence. The writing-style and shortcut screens are gone, because both settings live in Settings and neither produced anything the person could use; the microphone step now moves on after a refusal, and the last step opens the app with the reason written beside it when the microphone or the engine is missing. The progress line counts the steps that exist.
- The rail lists four destinations instead of six. **Voice** and **Insights** moved into Settings, under Sections, and the `Alt` number keys now follow the order the rail shows; `Alt+2` opens Meetings, which it never did.

### Fixed

- A microphone that never answers no longer stops the first run. Every guided capture waits twelve seconds, then says the microphone did not answer and leaves the way forward enabled, instead of waiting with a disabled button for a call that never returns.

## [0.2.12] - 17 November 2026

### Added

- Parlo now offers the small dictation model first. The first-run button downloads Whisper base, starts dictating when it lands, and keeps Parakeet downloading in the background; when Parakeet arrives Parlo switches back to it. The first sentence no longer waits for the 671 MB model.
- The update button replaces every program the release ships, not only the command line binary: the window, both engines, the WebView2 loader and the CLI, and it starts again whichever program was running.

### Fixed

- A dictation no longer vanishes from the history when another write lands at the same moment. Every change to the history now takes a lock, so a sentence dictated in the window and one dictated from a terminal no longer overwrite each other.
- `--only` now downloads only what was asked for. Choosing the Whisper model used to pull the Portuguese and English voices first, 121 MB that dictation never reads.
- The updater works on macOS and Linux: it writes a shell script that waits for the process to exit, swaps the files and starts Parlo again. Only a Windows batch script existed before, so the button failed elsewhere.

## [0.2.11] - 16 November 2026

### Added

- Start at login: the tray menu carries a **Start at login** item, and `parlo autostart on`, `off` or `status` do the same from a terminal. The entry points at the Parlo window, so the dictation shortcut is available from the first minute after signing in, and the window starts hidden instead of opening on every boot.
- `parlo doctor` reports whether Parlo starts at login and where the entry points.

### Fixed

- The licence notices and the licence index are current again. The release workflow regenerates both and refuses to continue when the committed copy differs, so every release since v0.2.8 stopped at that check and shipped without downloadable assets.
- A release now attaches the Windows installer from the Windows job alone, and a final job fails the run when an expected asset is missing or the release is still a draft, so a tag cannot go live with nothing to download.

## [0.2.10] - 15 November 2026

### Fixed

- The licence gate now accepts the catalogue's `experimental` status. The gate only knew `verified` and `unverified`, so the release workflow failed at the licence step and the previous releases shipped without assets; the downloadable pairs stay marked experimental and unmeasured either way.

### Changed

- Interface strings now live one file per language under `crates/parlo-cli/web/locales/` instead of a single 2.4 MB table, so editing one language no longer rewrites every other, and the server parses only the language it serves.
- The pending dictation recovery is now sealed with Windows account protection at rest instead of stored as plain text; older plain rows still open.
- The native window now carries a content security policy instead of allowing any script.
- `docs/README.md` now indexes every guide, so nothing in the folder is orphaned.
- A test gate now fails when production Rust gains an `.unwrap()` outside tests, and the interface test scaffolding is no longer compiled into the release binary.
- The sidecar protocol now has tests for malformed responses and non-finite samples, so a bad engine answer fails as an error instead of a panic.
- The README now carries a CI badge beside the release and licence badges.
- The README now points at the package manager manifests and asks readers to star the repository.
- The stale `claims-match-the-build` branch is removed: its README draft claimed an end-to-end Windows validation and five settings groups that the current build does not have, and its language table predates the downloadable pairs; the CI badge and packaging pointer were salvaged into `main`.
- `docs/ARCHITECTURE.md` now records why the `app.js` split is planned but not started, and the order it will take when a browser pass exists.

### Added

- Undo for the last dictation: Parlo remembers what it typed, and the undo shortcut (Ctrl+Alt+Z by default) deletes exactly that text from the window it went to, on Windows, X11 and macOS. The tray menu and the settings carry the same control.
- Snippets expand anywhere inside a dictation, not only as the whole sentence. The longest matching cue wins and a snippet keeps its own case and punctuation.
- A "delete last word" voice command in English, Portuguese, Spanish, French and German, so a slip can be fixed without touching the keyboard.
- `parlo undo` on the command line removes the last dictation through the running server, which now writes its port and token to `address.json` in the data folder.
- Turning Polish on now actually swaps the typed sentence for the cleaned one, and the target route reports a captured field as insertable instead of always refusing.
- Dictation now writes live: partial transcripts appear in the field as you speak, each update replacing the previous fragment instead of duplicating it, and the final transcript replaces that fragment once when recording stops. Undo removes exactly the text Parlo inserted, and writing stops rather than stealing focus when the target window is no longer in front.

## [0.2.9] - 11 November 2026

### Added

- Guided first-run onboarding in the island: a six-step Gate checks the microphone with a live meter, lets the person test the shortcut, and asks for a first dictated sentence that is written out and copied. Progress is kept in the browser, the whole guide can be skipped, and Settings can replay it at any time.
- Complete interface translations in 21 languages. Every locale now carries all 1366 interface strings with zero fallbacks to English: Spanish, French, German, Italian, Dutch, Polish, Russian, Swedish, Danish, Finnish, Norwegian Bokmal, Czech, Romanian, Turkish, Ukrainian, Japanese, Korean, Chinese (Simplified) and Arabic join English and Portuguese.

## [0.2.8] - 11 November 2026

### Added

- Dictation inserts at the cursor: the window captured on the shortcut is typed into when it is still in front on stop, with the clipboard as the fallback, on Windows, X11 and macOS.
- Command Mode: the selection in the captured window can be copied and changed by a spoken command, with local text transforms only. The commands are make it formal, make it casual, make it excited, make it uppercase, make it lowercase, title case, make it shorter and bullets. The island shortcut for this is Ctrl+Alt+M.
- Whisper mode: a switch in the island that forces the microphone gain to 4x from the first block, so the recogniser gets signal instead of silence at whisper level. The automatic quiet detection stays for unforced quiet; the forced gain is off until the user turns it on.

- Eleven more languages: Polish, Swedish, Czech, Danish, Finnish, Greek, Romanian, Hungarian, Turkish, Ukrainian and Catalan, each with a translation pack in both directions with English, a text-to-speech voice, and Italian, Dutch and Russian to English. The packs download on demand from the Argos index (Apache-2.0, OPUS-MT) and are marked experimental until measured here; dictation hears nine of them with Parakeet and Turkish and Catalan with Whisper.

- `parlo bench dictate` measures the dictation path end to end on a fixed speech clip, with the synthetic tone kept for comparison, and compares the median with the recorded baseline.
- Numbered lists: "numbered list" starts one and "next number" counts up, in English, Portuguese, Spanish, French and German.
- Correcting a dictation in the history keeps those word pairs in the vocabulary by itself, so the next dictation writes them that way.

### Changed

- Dictation types the sentence into the window captured when the dictation started, at the cursor, only while that window is still in front. When the window moved, the text goes to the clipboard and the bar says so. Live replacement and Parlo's undo remain unavailable until the previous text and cursor can be verified.
- Home gives the dictation shortcut more room, and the island's language choices show a clear keyboard focus ring.
- Letting go of the key reuses the sentence the stream already closed on silence instead of transcribing the audio again: the text lands in 2 ms with Polish off, against 362 ms on the audio path, measured on a 2.8 s clip through the app's own server.
- Polish never holds the text: the raw sentence is written first and the cleaned one replaces it when it arrives, within a 400 ms grace. A model that answers in 150 ms fills in behind a 2 ms insertion; a model that takes 1.2 s is dropped and the raw text stands.
- The cleanup stage is warmed when the server starts, so the first dictation of a session no longer pays the polish model's load.
- The island says so during that first dictation, in a small note, so a slow first sentence is not read as the app being bad.
- Replacing the raw sentence with the cleaned one now happens inside the server, behind an insert sink that records every write, so the swap is measured end to end instead of assumed.
- The first dictation after start no longer waits for the recogniser: the model loads while the person is speaking, and letting go costs the same 5 ms as any later dictation instead of 8.7 s.
- The island asks for a partial every 300 ms instead of every 600 ms: on 20 rendered clips the first provisional text arrives 150.6 ms sooner and the finished sentence 149.7 ms sooner after the key is released, at the cost of one extra decode every three sentences and 180.1 ms before the first confirmed words.
- A streamed sentence now closes after about half a second of silence instead of waiting for the segment cap, so the words are already in the field while the person is still holding the key.
- The island streams in three second windows instead of six, so every partial re-decodes at most three seconds of audio and the wait stops growing as the sentence goes on.
- A sentence that closes on silence reuses the words the last partial already decoded, instead of running the recogniser again over audio it has already read: the close costs 0 ms of decoding instead of 285.4 ms, with the same final text and the same WER, measured on 20 rendered clips at a 3 s window.
- `stream_bench` says how every sentence closed (silence, segment or end of audio) and how many decodes it took, can render its clips once so two builds are measured on identical audio, and takes `--request-ms` to reproduce the island's request cadence.
- `cargo test -p parlo-cli --test dictation_latency -- --ignored` starts a real `parlo serve` and measures the release to text interval with cleanup off and on, so the dictation speed is read from the app instead of estimated.
- Warmup loads the recogniser, the translator and the voice one at a time and lets go of the engine between them, so a dictation that arrives while the rest warms up no longer waits for all three.
- A clip that is only silence never reaches the recogniser: nothing said, or a pause with the key held, answers in microseconds without loading the model.
- The cleanup model has 1.5 s to answer (`PARLO_INTELLIGENCE_DEADLINE_MS`, clamped between 200 ms and 5 s); past it the deterministic text is written and the reason is recorded, so a slow provider no longer holds the dictation.
- With cleanup on, letting go of the key cleans the sentence the streaming already heard instead of transcribing the audio again, so the text lands in a few tens of milliseconds; if that transcript is missing or the cleanup fails, Parlo falls back to the full transcription for that dictation.
- With cleanup on, the island shows the waveform while you speak and the cleaned sentence when you stop, instead of a live draft that held the recogniser: on a six second clip the text lands in about 1.0 s instead of 2.8 s after the key is released.
- Dictation trims the silence before the recogniser, so the same sentence reaches the text field about a third sooner: 375 ms instead of 570 ms from the end of the audio on the reference machine, with the cleaning stage measured at 0.9 ms.
- The island is a compact bar now: a live waveform, the sentence as it is spoken, and only the controls the current state needs.
- The server loads the dictation model when it starts, so the first dictation no longer waits for it.
- Every dictation records how long it took from the key release to the text landing in the field, in the log and beside the history entry.
- Dictation writes each recognised phrase into the focused field while you speak; Polish waits and writes the cleaned sentence when you stop.
- The insertion target stays available for the whole dictation, so the final sentence replaces the live text without a second target capture.
- The dictation timer is gone.
- The microphone opens with automatic gain and noise suppression, and the island resumes its audio context before capturing.
- The language menu opens to the left of its button and the island uses a solid surface instead of a blurred backdrop.

### Fixed

- Cleanup rejects model edits that remove, add or repeat digit sequences, keeping the deterministic text instead.
- A model configured as local cannot send dictation to a remote HTTPS address; local model endpoints must be on loopback.
- The app-managed server no longer writes its session token into the engine log.
- Standalone server tokens and one-use streaming tickets now use cryptographic randomness; a failure to generate one stops the request instead of issuing a predictable token.
- Updates check the downloaded archive against the checksum from the selected release before extracting it. A missing or mismatched checksum stops the update.
- Spoken commands now follow the language being spoken, so a command from another language no longer changes an ordinary word. French and Spanish commands with accents are recognised.
- The cleaner no longer deletes the start of a sentence: a clarification marker at the beginning ("Isto é uma prova") was read as a self-correction and removed the words before it, so a polished dictation lost its opening.
- With cleanup off, a configured polish model is no longer called at all: the deterministic route ignored the `original` mode and asked the local server on every dictation, so Polish off waited for a model it was not supposed to use.
- Accented text survives the round trip through the engine: the cascade sidecar read and wrote its protocol lines in the console encoding, so a cleaned dictation turned `é` into `Ã©`.
- `stream_bench` writes its JSON before printing the summary, so a Windows console that cannot encode a sentence no longer loses a finished run.
- A dictation no longer falls back to the clipboard and a manual Ctrl+V; the island restores the target and writes there.
- The sentence stays visible while you speak instead of being hidden until the dictation ends.
- Escape closes the island even when the field you are dictating into keeps the keyboard focus; the close button still works.
- The hands-free shortcut toggles the session instead of starting a second one.
- Releasing the dictation key while the island is opening no longer leaves a recording running.
- The spoken-language menu now grows the island window instead of being cut off at the bottom.
- Right-clicking the island no longer opens the browser menu.

## [0.2.7] - 8 November 2026

### Added

- Snippets: `parlo snippet add "my address" "12 Rua das Flores"` types the saved phrase whenever you say the cue on its own.
- "bullet point" and "marcador" start a list line, in the same command layer as commas and periods.
- The island shows your words while you speak, so the sentence is readable before you stop.
- Quiet rooms are lifted: the first second of audio sets the input gain for the dictation.
- `docs/TESTING.md` holds the manual Notepad, Chrome and VS Code matrix every release runs.

### Fixed

- Writing into another application failed when Windows refused to raise its window; the foreground handoff now attaches to the target thread first.
- The language menu was clipped by the island window and is now fully readable and scrollable.
- The island stays until the text is written and then hides itself.
- The dictation key records from the moment it is pressed instead of one second later, so a short phrase is no longer dropped and the first word of a longer one is kept.
- Dictation writes into the window it was opened from again: showing the island no longer makes Parlo refuse its own captured target.
- The dictation state walks through insertion, so the tray stops being stuck on processing and a second dictation is accepted.
- The island sits at the bottom of the monitor under the cursor instead of the middle of another screen.
- Dictation pastes the sentence instead of typing it character by character, so long text and Electron windows keep every letter; the clipboard you had comes back on its own after the paste.
- A paste that cannot land leaves the sentence on the clipboard and says "Press Ctrl+V where you want it" instead of a clipboard lease countdown.
- The keyboard hook no longer waits on the engine before showing the island, so a busy dictation cannot freeze typing system wide.

## [0.2.6] - 7 November 2026

- The installers now check the published SHA-256 before they unpack anything: both `scripts/install.ps1` and `scripts/install.sh` read `SHA256SUMS.txt` from the release, compare the archive they just downloaded and stop with a sentence that names the file when the hash does not match, so a truncated or replaced download no longer installs.

- The language table and the README now describe the build that ships: `docs/LANGUAGES.md` lists only the pairs the catalog carries and says which directions run through English, the recogniser download is the 640 MB measured on disk instead of an invented 800 MB, and the three cleanup levels carry the names the window uses.

- CI now asserts what `parlo doctor` promises instead of demanding success: the smoke step accepts the documented exit code 1 on a machine without models and still fails when the first-session line disappears, and the benchmark check compares a state only when the local run measured one.

- The repository root no longer carries nineteen screenshots and a stale `sbom.cdx.json`; the README shows one real capture of the bar instead.

## [0.2.5] - 6 November 2026

- Parlo now recommends a model per language instead of leaving people with Portuguese and English: choosing a language in Settings shows the voice that reads it, the recogniser that hears it and the translation pack that starts from it, for the twenty-one languages the app presents, and any of those picks can still be replaced by another model the person installs.

- Read aloud now covers every language Parlo translates to: Spanish (davefx), Italian (paola), Dutch (MLS) and Russian (irina) voices join the four already on offer, the engine speaks with the voice the request names instead of borrowing Portuguese, and a language without a voice is refused with a sentence that says so.

- Speech now uses the voice the request names: `/v1/audio/speech` reads `model` and `voice`, builds the engine for that language and respells every name in it, so a Portuguese sentence is read by the Portuguese voice instead of an English one; the repository keeps a 3.67 s recording of `Hoje está um dia bonito em Lisboa e apetece passear à beira do rio.` with the transcript beside it, and a test fails when the file stops being readable audio or loses its transcript.
- The cascade engine now measures on this machine with Parakeet 0.6B v3 installed: 0.23 real time and 0.64 s for a 2.5 s sentence at the cpu, and the first partial arrives at a median of 122 ms over twenty Portuguese sentences.
- The parity plan now counts one machine: engine breadth, GPU selection, a second device, signed installers and a tester programme are rejected, so the remaining rows are the ones a Windows PC can finish.
- Meetings: every action item and every decision is now proven to name its speaker and the minute it was said at, by a test that fails when either one leaves the output.
- A pronunciation dictionary now lives in the repository: fourteen names with a respelling, an IPA form and a CMU form, applied to the whole sentence in `Pipeline::speak` before any engine hears it, shown by `parlo pronounce [word] [--text TEXT]`, and guarded by tests for word boundaries, digits, case, punctuation and a recorder engine that hears `PAR-loh reads JAY-son`.
- Every engine now has a row on disk for every device, measured or refused in words: `parlo bench --json` writes the hardware, the commit and the reason, the run of this machine lives in `docs/benchmarks/machine-2026-11-06.json`, the echo row measured 0.0026 real time with 6.4 ms for the 2.5 s sentence while the cascade row says it needs Parakeet v3, and a test fails when a row claims a number it did not measure.
- Parlo can now measure its own stability: `parlo soak --seconds N --interval S` starts the server, samples its memory every interval, stops it and reads the session log back, and the first run on this machine measured 184 s with 11.8 MB first, 11.7 MB last and 11.8 MB peak over 12 samples, one session and no crash; the two-hour window beside the app is still missing.
- Parlo now keeps a record of its own runs: `sessions.jsonl` in the data folder gains one line per start, a clean end, and every panic with its message and the file and line, `parlo doctor` prints the sessions recorded, the clean and crashed counts, the last session and the crash-free rate, and a first run with no file says so in one line; the log is appended in one write, keeps the newest 400 lines and ignores a truncated file instead of failing to start.
- Parlo can now serve its API from a container: `packaging/docker/Dockerfile` starts from the published Linux archive, checks the hash from `SHA256SUMS.txt` before unpacking it, runs as an unprivileged user and starts `parlo serve` on 8787, and `cargo test -p parlo-cli --test packaging` fails when the recipe drifts from the release, the checksum, the user or the port; no image has been built here, so the channel stays Partial.
- Parlo now carries a manifest for every package channel it promises: winget, Homebrew, AUR, Snap, DEB, AppImage and Nix live under `packaging/` and repack the published downloads with their real checksums, `packaging/README.md` gives each install command with its honest Partial state, and `cargo test -p parlo-cli --test packaging` fails when a manifest drifts from `Cargo.toml` or names an archive the release does not attach.
- The app now speaks 21 languages: `parlo config --locale pt` or the language field in Settings stores the choice, every labelled control is replaced from `crates/parlo-cli/web/locales.json` through `GET /locale`, and a test fails when a locale leaves a key out or leaves it empty.
- A desktop can now serve Parlo to another machine over HTTPS: `parlo serve --tls-cert cert.pem --tls-key key.pem` binds the network and answers plain HTTP with 426, `parlo config --remote-url https://desk:8788 --remote-token …` stores the address, `parlo remote file.wav` posts to it over rustls with the machine's own certificates or `--remote-ca`, and a certificate the client does not trust is refused before anything is sent.
- Sharing with another device is now a switch you control: `parlo config --share on --pin 4821` or the Sharing field in the app opens a network port only when you ask, every request on it needs the PIN, and the port stays closed while sharing is off.
- Parlo now updates on the channel you choose: the Updates field in the app and `parlo config --channel preview` keep the choice, a preview build sees prereleases and still moves to a newer stable when one ships, and a stable build never installs a preview.
- Vocal separation is now proven on a committed stereo fixture: the centred voice leaves the background, the lateral music stays, and the suite fails if either stops being true.
- `parlo bench` now measures the cascade engine itself, running the sidecar benchmark on a committed sentence with this machine's models folder, and keeps saying what is missing when they are not on disk.
- Dubbing a link now takes an optional cookies file: paste the path in the window and Parlo hands it to yt-dlp, so a video behind a sign-in can be dubbed, while a missing or foreign file is refused before anything is downloaded.
- Every dubbing timing mode now carries a rendered fixture of real speech in `engines/cascade/tests/fixtures/timing/`, and the suite fails when a mode's tempo, cut or length drifts from what it promises.
- `docs/START.md` is the five-minute path from a fresh computer to a dictated sentence, linked from the README beside [benchmarks](docs/BENCHMARKS.md) and [privacy](docs/PRIVACY.md), and a test now fails when a documented command, flag or page link no longer matches the binary.
- Importing a voice pack now downloads the voices it names before it is saved, so a pack is ready in one action; a pack that cannot install, or a manifest that does not validate, writes nothing and leaves the store as it was.
- Revoking a voice deletes its recorded sample from disk and playback no longer fails: the voice falls back to the default, the profile keeps the revocation on record, and the other voices keep their samples.
- A corrected line keeps every version it went through: each edit stores the text it replaced, the line in use stays apart from the ones behind it, a second correction no longer erases the first, older projects open unchanged, and the project view lists the versions oldest first.
- The licence gate now covers every model, not only the crates: a model offered in the app must name a catalogue row with the same licence and a source, and a catalogue row must name a model the app offers.
- The published benchmark table can no longer drift from the run that made it: the suite compares `docs/BENCHMARKS.md` with `docs/benchmarks.json`, and every row must name its cores and a commit the repository actually holds.
- Every route the server serves now has a test: a table names all 90 route rows, a sweep proves each one refuses a wrong token, the behaviour tests answer the pages and the data routes, and the suite fails when a route arrives without a row.
- Every public endpoint has a runnable example: `examples/openai_client.py` calls models, transcriptions, translations and speech against a running server, `docs/API.md` shows the request and the real response for each, and the suite fails when a `/v1` route arrives without one.
- Voice packs are local files: `POST /voice/packs` keeps a named pack of two to eight voices on this computer, `GET /voice/packs` lists them, a pack refills both voices of the comparison, and a pack naming an unknown or revoked voice is refused before anything is written.
- Agents see the packs through the fifteenth MCP tool, `list_voice_packs`.
- Two voices read the same sentence back to back: the voice page takes the sentence and the two voices, `/voice/compare` returns one WAV with the readings in the order chosen and their labels, languages and times, and an unknown or revoked voice is refused before any audio.
- An MCP client that says its name when it connects can bind one of the voices on this computer: the binding is kept in `agents.json`, and `bind_voice` and `agent_voice` resolve it for every later call from that client.
- Settings has a processor switch, the computer decides or the processor only. `/engine` names the device and the reason, and forcing the processor lowers the profile honestly instead of claiming a graphics card.
- A voice moves between machines as one file: the export imports on another machine with its consent record, and a revoked, foreign or sample-less file is refused.
- MCP carries 14 tools: the voice binding pair joins the 12 that serve the library and the meetings.
- A meeting can be told how many voices to expect: the count is kept with the transcript, caps the speaker separation at that many, and the meeting screen now has the field.
- The meeting transcript redraws after every five-second window, so the lines appear while the meeting is still running.
- Every release runs a network audit: the suite fails if a page or the CLI reaches any host besides the release check and the model registry.
- The local API hands out a single-use ticket for the streaming socket: `POST /ticket` returns one that opens exactly one WebSocket within 30 seconds and is refused on replay.
- Every model card states its licence before the download, in the app and in `/models`.
- A meeting summary names what wrote it: the local model when it answers, the local rules when it cannot, with the reason on screen.
- A dictation can be paused without ending it: the clock and the wave freeze, the pause adds no silence to the audio, and resuming continues the same take, so the sentence still arrives whole.
- Copying a translation no longer wipes the clipboard when it held something Parlo cannot read: copied text and images come back, and files or formatted text stay where they were.
- MCP serves its 12 tools over both transports: the running server answers `/mcp`, and `parlo mcp` speaks JSON-RPC on stdio with the same tool list and error results.
- The OpenAI-compatible speech, translation and models endpoints answer with their documented shapes: speech returns WAV audio, translation returns transcript JSON, and `/v1/models` lists the model cards.
- The local API streams partial, stable and final transcript events over `/v1/audio/transcriptions/stream`, and `/.well-known/parlo` now lists the engines and request limits.
- The OpenAI-compatible `/v1/audio/transcriptions` endpoint accepts SDK-style multipart audio with a model, sends the decoded PCM through the dictation pipeline, and returns the transcript; an unsupported model is refused with a 400.
- Batch can watch folders: a media file dropped in one is queued once, its file identity survives a rename, and the folder's interval and state stay visible in the app.
- Library has a Batch tab: many files and several target languages share one persistent queue, run one render at a time, and finish with one JSON report.
- Stories with a cast: each character owns a voice, each chapter keeps its lines, and a render writes one audio file with the voice of the speaker on every line. Changing one voice re-renders only that character's lines, and an interrupted render resumes from the lines already on disk.
- A finished story downloads as an M4B audiobook: its chapters become player markers, a deterministic cover is attached as artwork, the file carries the audiobook media type and M4B brand, and both QuickTime and ffmpeg readers see the same chapter list.
- An M4B now carries the loudness measured from its audio, integrated LUFS, true peak and LRA, together with the story's author, year, series and comment in the file's tags.
- A dubbing line can be set to Slower, Natural or Faster; the pace is saved with the project and reaches Piper as a length scale on the next render.
- Correcting a subtitle line keeps the original text beside the current one in the editor, and the note survives a restart. Returning the line to its original clears the note.
- A public video page can be dubbed from its link: yt-dlp downloads it locally, direct media links still skip yt-dlp, and private, age-gated or members-only videos are refused without reading cookies.
- The Windows installer is 40.2 MB instead of 45.0 MB and puts 159 MB on disk instead of 215 MB: the engine bundle no longer carries packages nothing imports, the CUDA libraries, the model conversion code of ctranslate2, the source files PyInstaller also compiles into its archive, the link-time libraries, or a voice activity asset the engine never enables, and the setup ships the Python engine alone.
- Changing language no longer restarts the engine: the session keeps the recogniser loaded, swaps the translator and the voice in place, and keeps the previous dictation language warm, so a new pair arrives without a process start.
- The optional Rust engine can read aloud with Piper voices, translates PT to EN, and is selected with `PARLO_ENGINE=rust`; the Python engine stays the default and the fallback, and the Windows installer ships the Python engine alone.
- Parlo's mark is built from the wordmark itself: white bars on a black tile, the bowl left open the way the letters are drawn, so the window, the tray, the installer and every shortcut look like the app they open.
- The Windows installer is three pages: what Parlo does, install, finish. The licence wall and the all-users prompt are gone, and the panel carries the wordmark with one line, stays on this computer.
- Every release ships a `SHA256SUMS.txt` and a build provenance attestation, so a downloaded installer can be checked against the workflow and commit that built it.
## [0.2.4] - 4 November 2026

- The voice page is the form a clone needs, name, language and whose voice it is, and nothing else: the purpose field and the unused sealing switch are gone.
- The app has a visual system of its own: a pill navigation, a two column Home, cards for every surface, readable dictation cards and one button hierarchy, in light and dark.

- The tray menu and a global shortcut take the last dictation back, so undo no longer needs a terminal; the key sits in Settings with the other three.
- A snippet fills `{{date}}`, `{{time}}` and `{{name}}` when it is written, and the name in the app is now kept where the engine can read it.
- History saves as Markdown, and dictations can be kept for 7, 30, 90 or 365 days, or forever.
- Words and snippets export and import as one tab separated file, so the list moves to another computer without being retyped.

- Insights became its own section and Settings kept only what configures dictation: six tabs left, with Programs sitting under Dictation and the section cap read in a serif headline of its own.

- A correction offers the word it changed, with one button that keeps it in the vocabulary.
- Settings has a Programs tab: each program gets its own writing style and language, and a Forget button takes it back.

- A correction in the history proposes the words that changed, and one of them can be saved into the vocabulary as a term, so the recogniser stops missing the name.
- A program profile now carries the language to write as well as the style, and a profile saved before this change still reads.

- Spoken commands turn words into text: "comma", "period", "new line" and "scratch that" are applied before the style, in English and Portuguese.
- The last dictation can be taken back: `POST /undo`, `parlo undo`, and it refuses when the window it wrote into is not in front or the sentence is older than five minutes.
- The history has a search over what was said, what was written and the program it landed in, and a line can be rewritten in another style without speaking again.
- A program can carry its own writing style, so the dictation into a chat window is shaped differently from the one into an email.
- Settings has a You tab that changes the name Parlo greets you with.

- The window reads as one editorial column: a masthead replaces the sidebar, each settings pane is a hairline section instead of a card, and the palette is warm paper with a single green signal, set in Sitka with Segoe beside it.

- The dictation island shows the sentence first, says "Cleaning up" while the words are polished, and keeps one pill in every state.

- Home shows the writing style next to the live state, and one click there changes it without opening Settings.

- The writing style is saved beside the app, not only in the browser, so dictation from the shortcut or the tray uses it too; the API refuses a style it does not know with 400.

- Settings reach the engine again: the local API used to spawn the bundled recogniser for anything that was not a dictation, so every save answered `unknown op`, and now it runs the engine module directly with the folder it lives in. Snippets and names can be saved from the app.

- Three snippet examples sit under the vocabulary form: pressing one fills the kind, the phrase and the text, with the sign-off carrying the name you gave Parlo.

- The writing style picked on first open shapes what Parlo writes: formal closes sentences and capitalises them, casual drops the first capital and the final stop, excited keeps the exclamation.

- First open asks for a name and a writing style in one card, with a serif display face across headings, and Home drops the download card for a quieter greeting with totals.

- Snippets join terms and short forms: a spoken phrase can become a long piece of text such as a URL, and the Insights pane now lists the words you reach for most.

- A first open asks for a name, kept on this computer only, and Home greets you by it with total words, words per minute and the current streak in place of the transcript list.

- Settings gained an Insights pane: words written, minutes spoken, words per minute, where the text landed and a four-week strip, all counted from the dictations on this computer.

- Home is only the welcome card: the language pair, the microphone and the shortcut moved to a Setup tab in Settings, and the four running totals became one quiet line above the recent results.

- The library no longer shows the wrong-words and MMLU figures: those numbers came from a Portuguese test run and from published English benchmarks, so they measured something other than what the card implied. Cards say what a publisher states and what this machine can hold.
- Home is one card: the greeting, the talk control and a quiet strip of running totals, instead of three stacked blocks.

- Every model card now compares published figures instead of only what this machine happened to measure. Nineteen entries carry a word error rate, an MMLU score or a relative speed with the table it came from written under the bar, so the Whisper sizes, Parakeet, the Qwen and Llama and Gemma models all have bars before anything is installed; four entries still say they have no published figure. Languages start with English and read as **EN + 98 more**, with an **info** button that opens the whole list on the card. Translation cards name the model, **Opus-MT**, show the direction as **PT → EN**, and the catalogue grew from 28 to 52 entries with light text models from 0.5B, one more Whisper, four more voices and eleven more translation pairs. **Status: opened in this window's own server; the bars, the pair chips and the language list were read off the page, and the figures themselves are the publishers' own tables, not a run here.**
- Tidy is a choice per dictation, and it does something. The island's switch sends `x-parlo-clean: on` or `off` with each recording; `on` applies the cleanup amount set in Settings and `off` writes the words as they were heard. A value other than those two is refused with 400 before any engine work, and the cleanup now runs on the dictation path at all, which it did not before. **Status: the refusal and the pass-through were checked with a request to this build; the cleanup itself needs a staged engine, which this machine does not have.**

- The island is a pill that grows. While the shortcut is held it shows only seven bars that rise with the level of your voice, measured from the microphone block by block; on a tap it becomes a panel with a **Tidy** switch that slides a knob and a **Record** button, and nothing else. The words, the clock and the old hints are gone from the listening state. **Status: opened in this window's own server, where the switch reported `aria-checked` true and false on a click; the bars were not seen moving, because no microphone reached this page.**

- Parlo starts in the language of this machine. A fresh install reads the Windows display language and takes it as the language you speak, paired with English when the machine is not English; nothing needs typing. **Status: the lookup and the pairing have tests; this machine reports `pt` and pairs it with `en`, and the change only affects a config that does not exist yet.**
- The model library is a catalogue of cards, one tab per category: **Dictation**, **Voice**, **Translation** and **Text**. Each card carries the name, the licence, what the model does, the languages, the size on disk and the memory it takes, two bars that compare speed and accuracy against the best measured model in the same category, a note, and a button that never moves: **Download**, **On disk**, or **Not in this build** when there is nothing to fetch. The catalogue grew from 16 to 28 entries, with every Whisper size, Moonshine, two more Piper voices, two more Opus pairs and three text models for summaries and questions; the twelve new entries are visible choices and none of them can be downloaded from this build yet. **Status: opened in this window's own server, where 28 entries became four tabs, 11 dictation cards and the bars rendered at 88% and 64% for Whisper base; the download button was not pressed and the twelve new entries were not fetched.**
- The dictation shortcut has two gestures. A tap opens the island as a panel with two controls, **Translate** on or off and **Record**; holding the key for a second records straight away and releasing it writes the words down, so the panel never stands between you and a sentence you already started. The panel reports `armed`, so it stays on screen until something is chosen, and the translate choice survives a restart. Hands free keeps its own shortcut. **Status: the panel, its two controls and the toggle were opened in this window's own server, and the island measures 60 px inside its 96 px window with no overflow; the tap and the one second hold were compiled and linted but no keypress was sent through the Tauri app here.**
- Parlo can record what the computer plays. `parlo record --system` captures the default speakers through WASAPI loopback and writes the same mono 16 kHz WAV the microphone path writes, so a call or a video can be transcribed without pointing a microphone at the speakers. `--list` and `--probe` are refused with `--system`, and a run that only heard silence prints what to check. **Status: run here, on Windows, with a 440 Hz tone played to the default speakers: the file measured -3.1 dBFS peak, and a second run with nothing playing measured -120.0 dBFS.** macOS and Linux have no system audio capture yet; the command says so.
- The first start offers the dictation model in one line: the button carries the size it costs, and **More models** beside it opens Library, Models, where every other component is one press away. **Status: built and served; the download itself was not started here.**

- The voice card starts with a name already in it, keeps the origin and the permission in front of you, and the button says **Create the profile**; the language, the purpose and the sealing stay behind **More options**. **Status: the page is built and served; the flow was not exercised against a microphone here.**

- Home says one thing. The three-feature download plan with its sizes, memory figures and speed per model is gone: the first start offers **Download the dictation model**, and everything else waits in Library, Models. The microphone, engine, last translation and model count left the Home card and now sit at the bottom of Settings, Dictation, where they belong. **Status: built and opened in light mode; the buttons still call the same endpoints.**

- A meeting shows the day it happened. The page multiplied a timestamp that is already in milliseconds by a thousand, so the list and the search results printed years like 58807; both now read the stored value as it is. **Status: the fix is a number on screen, checked against the meeting file on this computer.**

- Settings has four sections instead of eight: **Dictation**, **Languages**, **Shortcuts**, and **Advanced**, which holds the cleanup engine, the cloud provider, the privacy statement and the version together. Voice creation keeps the name, the origin and the permission in front of you and moves the language, the purpose and the sealing behind **More options**; the paragraph above it no longer repeats the same sentence twice. **Status: built and opened at 1000 px in light and dark; the buttons still call the same endpoints, so no behaviour changed.**

- The window reads as an application, not a page. A 232 px sidebar holds the wordmark, the five sections and a footer that says nothing leaves this computer; the content sits in a flat workspace with 14 px body type, 34 px controls, hairline panels and no drop shadows; the palette moved from beige and terracotta to a warm paper with a deep olive accent and lime only for state, and dark mode is a green-tinted black. Sections are Home, Meetings, Voice, Library and Settings, and Alt+1 to Alt+5 follow that order. **Status: seen in this window's own server at one width; the narrow layout collapses the sidebar to a row and was not opened below 720 px.**

- The window offers to record a call instead of asking for a transcript. `GET /call` names a call application found among the visible windows (Discord, Zoom, Teams, Google Meet, Webex, Skype, Whereby, Jitsi, Slack), the Meetings screen shows that offer with **Record this meeting** and **Not now**, and pasting a transcript moved behind **Import a transcript instead** at the bottom of the same screen. **Status: three tests on the title match, and the endpoint answers `{"app":null}` on this machine; no call application was open, so the offer itself was not seen.**

- A voice sample is refused before a profile is built on it. Past the length window and the silent recording, `POST /voice/sample` now measures how many samples clip, the level in dBFS and how much of the recording carries speech, and answers with the number that failed: a sample that clips, sits under -40 dBFS, or spends more than two thirds of its time in pauses is refused with what to change. **Status: six tests on synthetic buffers; not run against a real microphone here.**

- The window's type scale, measure and states were lifted: a larger display and title size, 42 px fields, one focus colour on every control, hover and press feedback on the recent and history lists, and the reduced-motion list extended to both. **Status: checked in this window's own server on Home; the other sections share the same rules and were not opened.**

## [0.2.3] - 3 November 2026

- Meetings can expire. `parlo retention --days 30` counts the meetings older than that window and stops, and only `--apply` deletes them; a window of 0 days is refused instead of wiping the folder, the library is left alone because it already keeps the last 200 entries, and nothing runs on a timer, so no file disappears without someone typing the command. **Status: covered by tests; the dry run was run here, nothing was deleted.**
- The virtual microphone now has a Windows path. `parlo mic status` and `parlo mic setup` list the output devices, recognise a signed virtual cable (VB-CABLE, VoiceMeeter, Scream), name the index to pass to `parlo listen --play --speaker N`, and say which of the cable's two sides the calling app must pick; without a cable they name what to install instead of failing, and `parlo mic remove` says Parlo installed no driver. **Status: matching and wording are covered by tests; nothing was routed into a real cable here, because Windows needs a signed kernel driver that Parlo does not ship.**
- Other programs can read Parlo. `parlo mcp` speaks the Model Context Protocol over stdio and offers four tools: **list_meetings** (id, title, line count, speakers), **ask_meetings** (a question answered from the transcripts, quoting the lines with meeting, speaker and minute), **meeting_notes** (one meeting as Markdown) and **recent_dictations** (the library, newest first). Every answer comes from files on this computer and nothing leaves it; a bad question or an unknown id comes back as an error result instead of a crash. **Status: the protocol and the four tools are covered by tests; no MCP client was connected here.**
- A meeting becomes a file. `GET /meetings/<id>/markdown` answers a Markdown document with the title, the decisions in the order they were taken (naming the one a later decision replaced), the action items with their owner and the due phrase each line used, the notes, and the transcript line by line with who spoke, so a meeting leaves the app as something a person can read, mail or commit. The file name follows the title. **Status: covered by tests; the download was not opened from the page here.**
- A meeting keeps its decisions, and a later one replaces an earlier one on the same topic. A line that closes a decision ("combinado", "decidimos", "aprovado", "agreed") is kept with its speaker; when a later line shares a content word with it, the later line is the decision and the page says which one it replaced, so a meeting that changes its mind reads as one decision instead of two. A hedge ("talvez", "acho que", "maybe") is not a decision. **Status: deterministic rules with tests; it judges wording, not meaning.**
- A meeting names its action items. Every line of a transcript is read for a promise ("vou", "fica de", "envio", "I'll", "will send" and the rest of a fixed table), the owner is the speaker or the person named right before the verb, and the due phrase is the one the line used ("amanhã", "sexta", "até dia 5", "tomorrow"), shown beside the meeting with no date invented. A denial ("não vou") is not a promise, and the same sentence is kept once. **Status: deterministic rules with tests, no model and no reading of the meeting; it is not on the level of a human summary.**

- A moved model folder is adopted only when every file matches byte for byte. The comparison used names and sizes, so a file of the same length but different content counted as a copy; it now reads both files in 64 KB blocks and refuses at the first difference, and an empty file never counts as a match, so a truncated copy is copied again instead of adopted.

- A translation pair exported to a folder now installs from the command line. `parlo pair <folder> --from pt --to de` checks the seven files the direct export needs, names the ones that are missing instead of failing inside the decoder, copies them into `models/mt/pt-de-onnx` and refuses a destination that already holds a pair. **Status: the check and the copy are covered by tests; no export is published, so nothing here was run against real weights.**

- An interrupted model download resumes where it stopped. The bytes already on disk stay in the `.part` file and the next run asks the server for the rest with `Range: bytes=<n>-`, hashes the whole file again and only then installs it; a server that ignores the range starts the file over, a part larger than the published size is dropped, and a part that already holds every byte is checked without a request. A downloaded file that ends short of the published size is still refused and deleted, so a wrong total never looks like a resume.

- The island shows the words while they are being said. Every 800 ms it sends the audio captured since the last window to `POST /listen/stream`, which feeds the engine's streaming session and answers with `partial`, `stable` and `final` pieces, so the line under **Listening** grows instead of staying empty; stopping or cancelling closes the session through `/listen/stream-end`. **Status: wired end to end, not run against a microphone here.**

- Dictation can write into another window on Linux and macOS. On X11 the text goes through `xdotool type` after checking that the same window is still in front, on macOS through System Events after checking that the same program is still frontmost, and Wayland refuses with a sentence that puts the text on the clipboard instead of pretending. **Status: implemented, not verified on either system here; the clipboard fallback is unchanged.**

- A failed translation no longer loses the sentence. When the translation stage cannot run, the engine keeps the words it heard and answers with them as the text and an empty translation, so the island inserts what was said instead of reporting an error and dropping it; the reason goes to the engine log. **Status: covered by a test, not run against a live translation failure here.**

- The window is reachable from the keyboard alone: **Alt+1** to **Alt+5** open Home, Library, Meetings, Voice and Settings, **Alt+Left** goes back within the app, the rail names each shortcut to a screen reader, and the section someone was on is remembered, so reopening the window returns there instead of starting at Home.

- Every dictation in **Library, History** can be acted on. **Favourite** marks an entry and a **Favourites only** filter keeps the marked ones, **Correct** replaces the sentence Parlo wrote down, and **Delete** removes that entry alone after asking; each entry carries an id the local server knows, including lines written before ids existed, each row also names how long the audio was, and every change stays in the history file on this computer. Home lists the last five results with a link to the rest, and names how many models are installed, their size, the space left on the disk that holds them and a **manage** link.

- Recording a meeting captures audio. The page fed the recogniser only while a dictation or a voice sample ran, so a meeting kept no lines at all; it now captures for as long as the meeting runs, and the same screen gained the middle of its lifecycle: **Pause** stops what is written down without ending the transcript, **Resume** carries on with the same meeting, every line's timestamp leaves the paused time out, and a **Note** typed while recording is kept at that moment, listed under the meeting and carried into search, questions and the Markdown copy. **Status: implemented, not yet run against a microphone on this machine.**

- Read aloud speaks German and French: the German and French voices are in the library with their own Download button, the engine picks the voice by the language it is reading, and the download fetches that voice alone. A German translation is now spoken in German instead of falling back to the Portuguese voice. **Status: wired end to end, audio not heard here.** The files, units and mapping are tested; nobody has listened to the two voices on this machine yet.
- `docs/MODEL_MANAGER.md` lays out the folder an exported pair needs, its tag table and its refusals, and points at `engines/cascade/scripts/export_pair.py`, so the German pair is reachable on a machine that builds it. The status is written beside it: implemented, not verified in an installed build.
- The engine can load a direct ONNX pair. A folder named `<source>-<target>-onnx` under `models/mt` with the exported encoder, decoder, decoder-with-past, vocabulary and sentencepiece files is used before any translation package, with the language tag read from a table; the decoding loop is tested, and the runtime path is **implemented, not verified** because no weights are installed here.

- Portuguese to German is no longer pivot-only on paper: an int8 ONNX build of a Romance-to-German checkpoint passes the gate's 20 sentences directly — numbers, clocks and negations 1.000, names 0.850, 601.6 ms median against 0.79 s for the two-stage route — and three sentences the pivot broke come back right. Nothing ships from it yet: the engine has no ONNX path, so the pair is measured, not installable.

- `parlo doctor` ends with a **first session** check: every model on disk, the recogniser Settings chose, the shortcut, the settings file and a writable data folder, each pass or fail in one line, and it exits 1 while anything is missing.

- The plan stops waiting for users it does not have. G2 is now the author's own first session on a clean install — models, one sentence, one dictation, reopen — and the external-user round starts when there is a first user; every release still states plainly what has not been validated.

- Captions can be saved. A session keeps the lines it showed, and **Save** writes an SRT with timing into the data folder and names the file it wrote, so a meeting can be read afterwards without another tool.

- A model keeps the copy it replaced. When a model is downloaded again, the build in place is set aside beside it, and a **Restore** row puts it back if the new copy is worse; nothing is deleted until the new download finishes.
- Moving the models says what it costs before it copies. The first press answers with the megabytes that will move and whether the target already holds an identical copy, and only a second press copies anything; a target that already matches is adopted instead of copied again.
- The first start names the recogniser it recommends with the measured speed behind the choice, instead of memory alone.

- The model library is a catalogue by purpose, not a checklist. Rows are grouped into **Speech to text**, **Read text aloud**, **Translation** and **Speech synthesis**, the catalogue names more recognisers and voices than this build installs, and a model that cannot run here says why instead of offering a button. Only what ships or is claimed is measured, so a new row no longer waits for a benchmark of its own.

- The first start ends with the next step instead of a silent change of screen. When a recogniser arrives, the page says `Dictation is ready.` and names the shortcut to hold, taken from the settings, so nobody is left looking at a window with no instruction.

- Whisper can be removed like anything else: the row deletes the weights from the Hugging Face cache, and a download still blocks removal. The first-start choice also stops resetting itself every time the model list refreshes, so a tick someone made stays ticked.

- Whisper base joins the library as a second way to dictate: 145 MB on disk, 148 MB in memory, 0.24 of real time and 0.377 word error on the same recordings, downloaded and removed like any other model. It counts as a dictation model only when Settings selects it, so readiness never points at a model that is not there, and the first start offers it when Parakeet's 746 MB would leave less than 700 MB of headroom on this machine.

- The first start explains itself with measured numbers. Instead of a bare suggestion, each feature states the memory and speed of the model behind it on this machine, so the line reads like `671 MB to download · suggested here · Parakeet TDT 0.6B v3: 746 MB in memory, 0.21 realtime here`.

- The library shows what each model costs on this machine. A new `engines/cascade/scripts/model_memory.py` loads one unit, warms it, then reports the memory it added and how fast it ran: Parakeet 746 MB at 0.21 of real time, Whisper base 148 MB at 0.24, each voice about 2 MB, each translation pair about 112 MB at 278 and 510 ms per sentence. Rows carry those numbers beside the size on disk, measured here rather than quoted from a model card.

- The first start asks before it downloads. Each feature is offered with the size of the models behind it, the ones this machine's memory suggests are already ticked, and one button fetches only what is ticked through `POST /models/download` with the units it was given. A machine with 8 GB is offered dictation, 8 GB or more adds the translation pair, 16 GB adds the voices, and nothing is fetched until someone presses the button.

- The model library shows what exists before anything is installed. Every component the build knows carries its name, what it does, the languages it covers, the size measured on this machine or a plain **size not measured**, its licence and its measured quality where one exists, and the two translation pairs can now be downloaded from that list. A row fetches one model and nothing else, and a component this build cannot install says so instead of offering a button that would fail.

- Streaming keeps its windowed pipeline, and the decision is written down. On recorded speech Parakeet holds a real time factor of 1.023 with flat drift across the run, so the current design meets the latency target on the reference machine. Both native streaming candidates are blocked: `nvidia/nemotron-3.5-asr-streaming-0.6b` carries OpenMDW-1.1, which the licence gate does not approve, and its RNNT weights have no decode path in this repository's transformers build, while `Qwen/Qwen3-ASR-0.6B` streams only through vLLM and its Portuguese tag does not separate Portugal from Brazil. `docs/ENGINES.md` records what would change the decision.

- The last two documents the plan makes mandatory exist. `docs/MODEL_POLICY.md` states which licences may enter the product, what a quality claim needs before it is published, and how a model is added; `docs/PLUGIN_DEVELOPMENT.md` records the local API as the extension point and the contract a plugin will have to meet, and says plainly that no plugin runtime ships today.

- Streaming is measured on recorded speech, not only on a synthetic voice. `stream_bench.py --audio-dir` reads a folder of 16 kHz recordings with a manifest, and `scripts/falar_clips.py` builds that folder from a FalAR shard, keeping the segments the corpus scores at or below 0.05 character error rate. On ten segments of Portuguese parliamentary speech (66.6 s, four speakers), Parakeet reaches 0.243 final word error rate with 84.4% of the sentence confirmed when the segment closes and a real time factor of **1.023**; Whisper base reaches 0.377 and **3.274**. The harness had been ignoring `--stt`, `--model` and `--threads`, so both recognisers were measured as the default one; it now applies all three before it builds the engine.

- Meetings answer questions from the transcript alone. **Ask this meeting** and **Ask every meeting** post to `/meeting/ask` and `/memory/ask`, and the answer is assembled only from stored lines: every answer carries the meeting, the speaker and the time behind each line it used, and a question the transcript does not answer gets one sentence saying so instead of a guess. Deterministic rules, with no model and no network, and a decision is only called a decision when the line closes it.
- The release downloads like a program. The Windows installer is one fixed file, `Parlo-Setup.exe`, so `releases/latest/download/Parlo-Setup.exe` always fetches the current build, and setup opens Parlo as soon as it finishes.
- `parlo app` opens the Parlo window and nothing else. The browser is no longer a way in, so the local address and the microphone prompt attached to it are gone; the window answers the microphone permission itself. Options passed to `parlo app` are saved and the window uses them, and `--port` now points at `parlo serve`, which keeps the local api.
- Escape stops a surface. Live, Captions and a running meeting all end the capture on Escape instead of leaving it running behind another window, and the button that used to say **Pause** says **Stop**, because it ends the capture rather than holding it. The header of each window says the same in a sentence: `Live · listening, every 2.5 seconds · Escape stops`.
- A model can be loaded and unloaded by hand. Every row of the model list has **Load** or **Unload now**, so a model can be brought into memory before a meeting or freed before another program needs the RAM. Unloading refuses with a sentence while a task is running, and it never deletes anything: the files stay on disk.
- Each model decides when it is freed. Its row carries a delay from ten minutes to four hours, or **Keep loaded**, and says whether that delay is its own or the global one. The setting lives in `config.json` as `policies`, which the engine reads at every check, so nothing has to be reloaded. Settings gained the switch that turns automatic memory management off, and the delay is greyed out while it is off.
- The engine measures inactivity per stage instead of for the whole process, so a recogniser that ran for an hour no longer keeps the voice in memory. `GET /models` carries `idle_seconds`, `policy` and `policy_origin`, taken from a new `lifecycle` op on the sidecar protocol, and the row reads `Loaded`, `Installed · unloaded`, `In use` or `Not installed` in the words the plan fixes.
- `POST /models/load/<id>`, `POST /models/unload/<id>` and `POST /models/policy` are the routes. A model whose files are missing is refused with its name, and an unknown id with 404.

## [0.2.2] - 2 November 2026

- Two more keys are settings of their own: `Ctrl+Alt+Shift+D` stays listening without holding anything, and `Ctrl+Alt+C` opens or closes the captions window, beside the existing dictation key. All three are validated when they are saved, refused when they repeat one another, and refused when Windows says another program already owns the combination, with a sentence that names the keys instead of an error code.

- The dictation island opens on the screen the cursor is on, not on the primary one. Its place is the bottom centre of that monitor, and a machine that reports no monitor under the cursor still falls back to the primary one.

- The window stopped starting modes. Home kept its own Live and Dictate buttons, which the tray already offered, so both are gone with the code behind them: Live is the tray entry and the window served from /live, Dictate is the island the shortcut opens. The hold-to-speak button stays as the first-run test and translates one clip.

- The tray lists every destination instead of one door. Home, Library, Meetings, Voice and Settings each open the window on their own screen, so Open Parlo is gone: it did what Home now does. The three modes stay above the separator, the tooltip still repeats the shared state, and the left click still shows the island.

- Onboarding asks for the three things it needs before it proves anything: the pair, the microphone, with the exact Windows place to allow it when it is blocked, and the shortcut, captured from the keys the person presses. Then it waits for one real sentence and reads it back with the program it landed in, and the last line says where the shortcut is and what Escape does. Five steps, every one of them saving a setting that exists, and skipping still stops it asking again.

- Settings is eight sections instead of four. **Dictation** holds the three feature switches, the recogniser and the idle timer, **Languages** the pair and what dictation writes, **Shortcuts** the keys, **Cleanup** the engine and how far it may go, **Provider** the cloud or local model it may call, **Privacy** the key and the sentence about what leaves the machine, **About** the version on this copy and the check for a newer release, and **Advanced** the licences. One Apply sits under every section, so a change is never left waiting behind a tab.

- The cloud key has its own section. **Settings, Privacy** says in one sentence what leaves the machine and when, and holds the API key, the button that removes it and the test sentence that proves the provider answers, all three moved out of the cleanup section where they had been left.

- Live has a surface of its own. The tray item opens a window with two columns, what the microphone heard on the left and the sentence in the other language on the right, always on top and away from the taskbar, instead of raising the main window and starting live inside it. The page is served at `/live` and refuses with a sentence when translation is switched off in Settings. Captions and Live now share one toggle, so the two windows cannot drift apart.

## [0.2.1.5] - 2026-11-02

- The model list says **In use** while the engine is working, without asking it anything. The session keeps the last answer the engine gave about what it holds and marks the recogniser row as busy for as long as a transcription runs, so the page reads the list in a millisecond instead of waiting for the engine it is describing. Only the recogniser is marked: every transcription and every translation goes through it, while the translation pair depends on what the request asked for. Measured with the real engine: a ten second silence sent to `POST /dictate` came back in **2.47 s**, and `GET /models` answered `in use` at the first poll, 0.2 s into that request, then `loaded` once it finished.

- The local server answers one connection per thread, so a request no longer waits behind every earlier one: a health check came back in 3 ms while another request was in flight, and a static file in 3.6 ms. The chosen languages and shortcut sit behind a read lock and the engine behind a mutex, with a test that fails if the session ever stops being safe to share between threads. The engine still transcribes one request at a time, so `In use` stays absent: the model list would wait for the engine it is trying to describe.

- Home answers what happened last: the three most recent dictations sit under the status with their time, their language pair and the program they landed in, so the first screen says what the app did instead of only what it is doing.


## [0.2.1.4] - 2026-11-02

- The model list says whether a model sits in memory. `GET /models` answers with `state` on every row, `not installed`, `installed` or `loaded`, by asking the engine what it holds through a new `loaded` op in the sidecar protocol, which the bundled engine and the Python one both answer. The page shows `In memory` beside a model that is loaded and `On disk` beside one that is downloaded but not loaded, so the two no longer read the same. A translation pair reads as loaded only for the direction the engine is set to, because the engine holds one direction at a time. `In use` is not shown: the local server answers one request at a time, so no page can read the list while a model works.
- Every model row states the quality number measured for it, or says there is none. The recogniser carries 0.24 word error on 20 European Portuguese sentences, Windows 11, 4 threads; each translation pair carries its gate result for numbers, clocks, negations and names; the voices say no number was measured, because none was. `docs/MODEL_MANAGER.md` records the same, and a test fails if a row ever comes back without a sentence.
- The README names the version people can download, says what the model rows show, and states two limits beside the rest: read aloud is a neutral voice no panel of listeners has judged, and `In use` does not exist because the server answers one request at a time.

## [0.2.1.3] - 2026-11-02

- Read aloud speaks European Portuguese. The voice Parlo installs is `pt_PT-tugão-medium` instead of the Brazilian `pt_BR-faber-medium`, because on this project's own 20 sentences the European voice scored 0.24 word error rate against 0.67 for the Brazilian one, measured with Parakeet v3 on Windows 11 and 4 threads. Models already on disk are not moved: the list offers the European voice as a separate download, and `setup_models.py --voice pt_br` still fetches the Brazilian one.
- The reference battery takes the voice as an option, `--voice`, and records it in the report beside the recogniser and the thread count, so a number is never read against the wrong voice.
- Removing a voice or a translation pair switches the feature that needed it off and says so where the person did it: the list names the switch in Settings and the model to download again, and `POST /models/remove/<id>` carries the same sentence. The recogniser has no switch to turn off, because dictation exists only while its files are on disk.
- Every text pair in the window clears 4.5:1, measured on the real colours. The accent is no longer set as text: it measured 4.29 on `surface` and 3.98 on `canvas`, so links and the hover words on a button use `accent-deep`, which measures 6.68 and 6.20; the accent keeps the fills and the borders it had. The button ink goes to `#120a05`, 4.57 on the accent, from 4.33. The warning colour is defined in both themes and used by nothing in the interface, so the 3.79 it measures on `surface` has no reader.

## [0.2.1.2] - 2026-11-02

- The type follows section 85: one interface family and one mono family as tokens, the body at 14/21 instead of 16/1.6, and digits set tabular so timings do not dance while recording. The two large headings drop to the display and title scale. Colour pairs are unchanged, so the ratios already measured still hold, and every body size now sits in the stricter 4.5:1 band that `ink-soft` at 11.84 and `muted` at 5.98 meet.
- The interface takes the tokens from section 85 instead of its own palette: the same fifteen colours in both themes, `surface-sunken` and `tech` included, and one focus ring drawn with the accent on everything that can take the keyboard. Measured on the real pairs: ink on canvas 16.65, ink-soft on surface 11.84, muted on surface 5.98, muted on canvas 5.55, error on canvas 6.66, ok 4.85, listen 5.50, tech 11.01; dark reads 16.44, 11.22, 6.47, 5.80, 8.31, 7.95 and 8.64. The one pair below 4.5 is the plan's own `warn` on the light canvas, at 3.51, and it is used only for large text, icons and fills.
- Translation, read aloud and captions can be switched off without deleting a single model. The switches live in Settings and are saved in `config.json`; with captions off the captions page refuses with a sentence, and with translation off dubbing refuses instead of quietly doing half the work. `GET` and `POST /features` are the routes.
- The engine says what this machine can do and why. `GET /engine` reports the profile, the voice that was asked for, the voice that is used instead, the chain of steps, and a sentence that names the cores, the memory and AVX2; every change is appended to `logs/engines.jsonl`, and the Home screen shows that sentence under the engine. Nothing in it claims a latency that was not measured.

## [0.2.1.1] - 2026-11-02

- The update box only offers **Install update** when the release carries a build for this platform. `/update` now reports whether an archive exists, and a release without one shows the sentence and the link to what changed instead of a button that did nothing.
- The models can live on another drive. **Keep the models in this folder** copies the whole tree, compares the copied bytes with the original, and only then deletes the old folder and saves the new path; a copy that does not match leaves both in place and says so, and a relative path or a folder inside the old one is refused before anything moves.

## [0.2.1] - 2026-11-02

- The translation pairs are in the model list. **Portuguese to English** and **English to Portuguese** each show their size on disk and their own Download and Remove buttons, detected from both layouts the engine uses (`mt/en-pt/ct2` and `mt/translate-pt_en-1_9/model`), so what the list shows is the file that is actually there.
- A model download can be stopped. **Stop the download** appears in the list while one runs and ends the process, the list reports **downloading** from the process itself rather than from a clock, and what already arrived stays on disk; starting again continues from the files the download tool can reuse, and the page says only that much.
- The model list says why each model is the one offered, with the machine it measured: cores, memory and whether AVX2 is there, read at the moment the page asks. Nothing about speed is claimed, because nothing was measured for the new recommendation.
- The sample can be sealed with the Windows account that made it. A profile created with **Keep the sample sealed with my Windows account** stores it as DPAPI ciphertext, the list marks it as sealed, and playback and export unseal it on demand; a sample another account wrote is refused with a sentence instead of failing silently.
- A voice profile can carry a real sample. Ten to thirty seconds are recorded in the window or refused with the measured length, the silent take is refused too, and the profile can then be heard back, exported as one file that marks the voice as synthetic, or deleted with its sample; the engine that turns the sample into speech is still not in the build, and the panel says so.
- The first start offers the recogniser alone, about 640 MB, instead of asking for the whole set of models at once; translation and read aloud are added later, one model at a time.

## [0.2.0] - 2026-11-01

### Changed

- The download is a third of what it was. The engine bundle carried a 310 MB `torch_cpu.dll`, pulled in because the licence bench installs torch in the same environment, and a 47 MB `transformers` copy that faster-whisper lists only as an optional extra; neither is imported anywhere on the dictation, translation or voice path, and both are now excluded from the package and filtered out of what the packaging step collects. The Windows installer went from **231 MB to 44.8 MB** and from **655 MB to 175 MB** installed, with the same features.

### Added

- Models install and leave one at a time. Every row of the list names the feature it serves, its size on disk and its own **Download** or **Remove** button, so a machine can carry the recogniser alone and nothing else; removing frees the space at once, refuses while a download is running, and leaves history, meetings, vocabulary and settings untouched. `POST /models/download/<id>` and `POST /models/remove/<id>` are the routes, and the engine accepts `--only parakeet` so the same split works without the window.
- Dictation can be the first thing installed. **Only what dictation needs** downloads the recogniser by itself and the page follows that one download rather than waiting for the whole set, so speaking works minutes after opening Parlo for the first time while translation and voices stay available but optional. `POST /models/dictation` is the route and `dictation` in `/models` tells the page when it is done.
- The model list says what is missing and who needs it: each gap is written with the feature that depends on it, so a missing voice reads as «Read aloud needs the Portuguese voice» instead of a list of files.
- Models are freed when nothing uses them. A watchdog in the engine asks every minute whether the loaded recogniser, translation, dictation translation and voice have been idle past the delay, drops them when they have, and says in the log what it dropped; the next dictation loads them again. The delay is a setting — 10, 15, 30 minutes, one, two or four hours, or **Never** — written to `config.json` as `unload`, read at every check rather than at startup, so changing it needs no restart, and a machine with the file absent keeps them for 30 minutes. The watchdog holds the same lock as the requests, so a model is never freed in the middle of a dictation.
- Parlo learns the words a person actually uses. **Words Parlo should know** keeps two local lists — names and terms the recogniser keeps getting wrong, and short forms that should expand — and the intelligence engine applies them to the cleaned sentence, on whole words only, before any model is asked and before anything leaves the machine. Each substitution is recorded in the changes beside the cleanup ones, a regular expression never matches, and the words live in `vocabulary.json` in the data folder: no account, no server, nothing sent. The two sides are refused when empty, longer than 64 characters, or of a kind Parlo does not know.
- A meeting can be recorded instead of only imported: **Record a meeting** takes the name from the same field, keeps the transcript in `meetings/` with the moment each line was said, and appends line by line as the recogniser closes them, so a crash costs the last window and not the hour. The microphone is what Parlo hears, so the sound of another application is not captured yet and every line is filed under `Me`; naming a speaker still works on top of that. `POST /meeting/start` and `POST /meeting/segment` are the two routes behind it, and a meeting with no title is called `Meeting`.

## [0.1.9] - 2026-11-01

### Fixed

- Dictation in the app was asking the engine for the other language. `/dictate` passed the request as it arrived, so an empty «Dictation writes» reached the engine as `pt` to `en` and came back translated: the island inserted the English instead of what was said, and a machine without the translation package failed outright. The endpoint now resolves the target first — the language spoken unless another one was asked for — and the change is covered by a test on that resolution.

### Added

- The dictation island now asks for the latest release when it opens, through the same `/update` route the window uses, and says «v0.1.9 is available, you are on v0.1.8. Open Parlo to update.» in its hint. The island still installs nothing on its own: installing stays a click in the window, and a failed or rate limited lookup shows nothing rather than a wrong version.

## [0.1.8] - 2026-11-01

### Documentation

- `PARLO_GLOSSARY.md` names the parts of the product once, with the rule that keeps the names honest: PARLO is the root, each engine carries a two-to-four-letter sigla, and a sigla is never reused. **PAVE** (audio and voice), **PSTE** (speech to text), **PTE** (translation), **PIE** (intelligence), **PIMO** (model orchestration) and **PME** (memory), each with its responsibility, dependencies, the code it lives in today and whether it is implemented, tested or validated. Surfaces keep plain names, and no code is renamed for the sake of the name.
- The master plan gains **Part XVIII** (identity) and **Part XIX** (the intelligence engine): the naming rules, the routing order of `auto`, the deterministic-first rule, the optional loopback model, the key storage per system, the validation that refuses an edit changing meaning, and the list of what is still missing.
- The master plan gains **Part XVI**, sections 114 to 122: model memory and lifecycle. Four states (`Not installed`, `Installed · Unloaded`, `Loaded`, `In use`), an unload policy measured from the last real use with `Never`, 10 and 15 minutes, 30 minutes, 1, 2 and 4 hours and `Automatically`, a global setting with 30 minutes as the recommendation, a per-model policy that overrides it, a rule that a running task suspends the unload, the Resource Manager as the only component that loads and unloads, the Model Hub states and actions, and the separation of `Unload` from `Remove`. The principle is stated once: Parlo manages, the user decides.
- The master plan moves to **v12.5** with a new Part XV: model selection that recommends without blocking, Parlo Meetings as a pillar with transcript, speakers and retroactive naming, a post-meeting surface with decisions kept distinct from proposals, Ask Parlo with citations, meeting memory between sessions, privacy per stored item, four support states per call platform, and three implementation layers. The appendices now come after Part XIV, where the index always said they were.

### Added

- The app has a **How dictation is cleaned up** panel: the cleanup engine (rules only, a model on this machine, a cloud provider, or automatic), how much may change, the provider and model, an optional local model address, the allow-cloud switch, the key field, and a button that sends one sentence to prove the setup works. The settings live in the config file and are read on the next dictation, so changing them costs no model reload; a plain `http://` address is accepted only for a server on this machine, and the compatible provider needs its own address instead of borrowing the local one.
- A key entered in the app goes straight to the operating system's credential store through the engine and is never written to the config file, never logged and never shown again; the panel says which providers have a key and lets one be removed. The engine gained `parlo-engine --intelligence` for this, one request per action, reading from standard input and answering with no secret in the reply.
- PIE, the intelligence engine behind dictation, now decides where a sentence is edited instead of always using the rules: `off` runs the deterministic cleanup alone, `local` adds a model on loopback, `cloud` adds the provider the user authorised, and `auto` tries local, then an authorised provider with a key, then the rules. Cloud is never reached without `PARLO_INTELLIGENCE_CLOUD=1` and a stored key, so an unconfigured machine behaves exactly as before. OpenAI, Anthropic, Google Gemini and any OpenAI-compatible server are prepared, each with an injectable transport so the tests never touch the network.
- API keys are stored in the operating system's credential store and nowhere else: DPAPI on Windows, the keychain on macOS, the secret service on Linux. With none of them Parlo refuses to store the key rather than writing it in clear, an environment variable is read first and never written, a key is never shown again, never logged, and never put in an error message. Requests go over HTTPS or loopback only, directly from the machine to the provider, with no Parlo server in between.
- A model's answer cannot be used until it passes validation: JSON with a `text` field, no number that was not said, no invented proper name, no growth past 1.6×, no shrinkage below 0.4×, no commentary. Anything else falls back to the deterministic text with the reason recorded, so an invalid key, a rate limit or a timeout costs a nicer sentence, never the sentence.
- Dictation now writes the sentence the person meant instead of every word they said: a correction after «quer dizer», «afinal», «não, espera», «não, melhor», «desculpa, queria dizer», «corrigindo» or «ou melhor» replaces what came before it, an abandoned sentence start disappears, hesitations and accidental repetitions are dropped, and nothing else is touched. It runs after recognition and before insertion, on rules alone — no model, no network, microseconds — and the engine takes `original`, `light` or `intelligent` from `PARLO_CASCADE_CLEAN`, with `light` as the default. What came before is decided by overlap, not by the marker: when the second half adds content («Gosto de cinema, quer dizer, gosto especialmente de filmes de ficção científica») both halves stay and only the marker goes, so a clarification is never mistaken for a correction. The sentence that was heard is kept beside the cleaned one. Tested on the PT-PT and English cases in `engines/cascade/tests/test_corrections.py`; not validated with real recordings, and the switch between the two texts is not in the interface yet.
- The dictation shortcut is a setting instead of a constant: `parlo config --shortcut "Ctrl+Alt+Shift+D"` writes it, the window registers whatever the file names and reports a shortcut another program owns, the island shows the same keys in its hint, and the settings page validates and stores it. A restart is what makes the new shortcut live, and Parlo says so rather than pretending the change took effect.
- **Meetings**, the first layer of it: a transcript can be brought in as plain text with a speaker at the start of each line and an optional `[00:12]` timestamp, and Parlo keeps it in `meetings/` beside the configuration, split by speaker. A speaker can be named once and the name applies to every line that speaker had said, while the original marker is kept underneath for audit; an empty name goes back to the marker, and a name without the sentence that supports it is refused. Deleting a meeting removes its file.
- Dictating in another language now shows both sides on the island: the inserted line is the translation, and the hint keeps the sentence that was actually heard, so a mistranslation is visible instead of silent.
- The Hub now shows the **model library** the build actually ships with: every component with its identifier, version, function, licence and whether that licence was checked, served by `GET /catalog` from the catalogue embedded in the binary. It is read only, and the panel says so — installing from there is not in this build.
- A past dictation can be used again: every line in **Recent dictations** is a button that puts that text back on the clipboard, so a sentence said yesterday does not have to be said again. The entry keeps the translation that was inserted, not the raw speech.
- Every dictation is now kept in a local history: what was said, its translation and the pair of languages, in `history.jsonl` beside the configuration. The Hub lists the last twenty under **Recent dictations** with a clear button, `GET /history` serves them behind the token, `POST /history/clear` removes the file, and the store stops at two hundred entries so it cannot grow without a bound. Nothing leaves the machine.
- Dictation can now be written in another language. **Dictation writes** in the Hub takes Portuguese or English, or the language spoken; the island asks the engine to translate the recognised sentence and inserts that instead, so a person who speaks Portuguese can dictate English into any field. The engine translates through the same local models, the choice is stored in `config.json`, and a missing translation model is reported as a sentence rather than a wrong insertion.
- The tray menu now lands where it says it does: **Live** opens the window and starts live translation, and **Settings** opens the window with the languages and recogniser row in view and in focus. The page reads the `#live` and `#settings` fragments, so the menu no longer drops the user on the Home screen.
- Parlo now has one presence: a tray icon whose menu offers Dictate, Live, Open Parlo, Settings and Quit, and whose left click shows or hides the dictation island. The shortcut stays as an accelerator, not as the only way in. Everything the menu names exists; nothing in the menu opens a screen the product does not have.
- Dictation writes into the field it came from. When the island starts listening it asks the engine which window has the focus and remembers it; when the text is ready, `POST /insert` types it with the keyboard only if that same window is still in front, and otherwise the island falls back to the clipboard and says why.
- Dictation has a floating island: a borderless pill at the bottom of the screen, shown and hidden with **Ctrl+Alt+D**. Showing it starts listening, hiding it stops the recording, writes the text and copies it, so one shortcut pressed twice does the whole thing. It is served by the local API at `/island` and uses the same `POST /dictate`, it never takes the keyboard focus from the application you are writing in, and the shortcut is registered with the Win32 hotkey API, so no plugin is added to the window; elsewhere the log says the shortcut is not available yet.
- The window can dictate. A **Dictate** button beside **Live** turns the record button into transcription: hold it, speak, let go, and the text appears in the window and in the clipboard, with no translation and no voice. It goes through a new `POST /dictate` on the local API, which answers with the text and its latency. The request travels the same `dictate` path as the one behind the terminal: `Engine` gained a dictation method, the pipeline forwards it, and the sidecar answers it on the recogniser it already has loaded, so dictating costs no second copy of the model.
- `parlo dictate` turns the microphone into a clipboard: it transcribes in Portuguese or English, prints each segment as it closes, and copies the joined text with `clip`, `pbcopy`, `wl-copy` or `xclip`. The engine gained a dictation mode that skips translation and voice, so a machine without the OPUS-MT packages can still dictate.
- The translation corpus grew to 100 original sentences, 50 in each direction, with numbers, negations, names, dates and times; the first 24 are unchanged.
- `engines/cascade/scripts/mt_gate.py` checks a package against that corpus for numbers, clocks, negations, names and completeness, and exits non-zero below its thresholds.

### Changed

- `stream_bench.py` answers the half of G0 that can be answered on synthetic audio: it reports whether decode time and the real time factor grow from the first third of a run to the last, and fails when the factor grows past 1.25. On 20 PT-PT sentences with the European voice both ratios came out below one (x0.988 and x0.971), so the reprocessing pipeline does not accumulate delay on this machine.
- Portuguese to German is measurable, through the English pivot the plan allows but requires to be declared: 20 business e-mail sentences joined the corpus, `mt_gate.py` grew `pt-de`, German negation and numeral patterns, and `--pivot` composes PT→EN with EN→DE and prints the route. Numbers, clocks, negations and completeness score 1.000 and names 0.950. The pair is not validated: the index carries no `pt` to `de` package, the German references have not been read by a native speaker, and rows the counts cannot see are visibly wrong (`Das Büro in Porto ist 5`).
- The package downloader sends a user agent, because the mirror answers 403 without one, and it reads packages whose contents sit inside a single top folder instead of refusing them (the EN→DE package is built that way).
- A direct PT→DE model was attempted and is not usable yet: `facebook/m2m100_418M`, MIT, converted to CTranslate2 int8 in 471 MB, answers but degenerates into repeated tokens (`Ich habe das Tre Tre Tre …`), with and without the repetition penalties the Marian path uses. The cause is the converter, not the model or the quantisation: `ctranslate2` 4.8.4 against `transformers` 4.44.2 fails with `M2M100ForConditionalGeneration.__init__() got an unexpected keyword argument 'dtype'`, and against `transformers` 5.22.1 it converts weights that repeat themselves. The translator understands a source token and a target token and the gate can read a converted folder, so the route is ready for a converter that works, but PT→DE keeps running only through English.
- The translation gate searched the Argos application's package folders before the folder Parlo installs into, so the published PT↔EN numbers described the Argos copy rather than the one the product writes. `mt.pack_roots` reads Parlo's own folder first now, and with the decoder fix the folders `packs.install` creates clear the gate in both directions. The `ct2/` + `hf/` folder left in the checkout is not what the product installs and is ignored by name.
- `MarianTranslator` joined a hypothesis's pieces with spaces before decoding them, which split numbers in the output: `2026` came out as `20 26` and `1.250,50` as `1.2 50 , 50`. The pieces are decoded as a list now, and on the copy Parlo installs both directions are clean on numbers: PT→EN numbers, clocks and negations 1.000 with names 0.980, EN→PT numbers and negations 1.000 with clocks and names 0.980. The two runs taken before the fix read 0.840 and 0.880, and those numbers were this bug, not the model.
- On the 100 sentence gate both directions pass every criterion: numbers, clocks, negations, names and completeness. PT→EN used to lose the half of the day on afternoon times; the backend now restores the marker when the source states a 24 hour time, which is a rule with tests rather than a better model. One PT→EN row still translates a name (pt-en-003), and three of the four once reported were the gate ignoring the first word of a sentence, so the pair is not declared validated.



## [0.1.7] - 2026-11-01


### Added

- `parlo-app`, a native window built on Tauri 2, so Parlo no longer opens in a browser. It starts `parlo serve` on a free loopback port with a fresh token, waits for `/health`, and shows the page in its own window with a starting screen while the engine loads and a plain failure screen, naming both log files, after four minutes without an answer.
- Closing the window stops the engine, and `PARLO_APP_GUARD` makes the engine exit when its parent's pipe closes, so a crashed window leaves no process holding the port.
- `parlo app` opens the window when `parlo-app` sits beside `parlo`, and falls back to the browser otherwise.
- The release archive carries `parlo-app` next to `parlo` and `parlo-engine`.
- A licence gate, `tools/licenses.py`, that reads the Rust closure from `cargo metadata`, the Python closure from the pinned requirements and the model catalogue, and fails when a licence is missing, denied, outside the allow list for that scope, or attached to an unpinned requirement.
- `THIRD_PARTY_NOTICES.md` and a CycloneDX SBOM generated from the same inventory, both included in every release archive next to `LICENSE` and `NOTICE`.
- `docs/MODEL_LICENSES.md`, `SUPPORT.md`, `GOVERNANCE.md` and a model catalogue at `catalog/models.json`, so each downloadable artefact carries its own licence instead of inheriting the one of the code.
- Text states for streaming recognition: `partial`, `stable`, `final` and `corrected`, with stable words confirmed by local agreement between the last two hypotheses, a segment that closes after 0.45 s of silence, and the mode reported as `reprocess` rather than native streaming.
- `parlo stream <file.wav>` prints those states as they arrive, over a new `stream` operation on the sidecar protocol.
- `engines/cascade/scripts/stream_bench.py` and a 20 sentence European Portuguese corpus measure the first partial, the first stable words, the final text and the word error rate of each stage.
- `setup_models.py --voice pt_pt` fetches the Piper `pt_PT-tugão-medium` voice.
- `parlo_cascade/mt.py`, a translator that runs an OPUS-MT model through CTranslate2 with its own SentencePiece vocabulary, so a model translates without the Argos runtime; it uses the folder in `PARLO_CASCADE_MT_DIR` when set, otherwise the package installed for the pair, and reports a missing model instead of guessing.
- The model catalogue carries the two OPUS-MT packages as CC BY 4.0 with their authors named, read from the licence line the package itself ships.
- `parlo_cascade/packs.py`, a downloader for those packages: it reads the published index, streams the archive with a 512 MB ceiling, refuses entries that escape the folder, checks the files a model needs, writes the SHA-256 and the index it came from next to the copy, and leaves an existing install untouched.
- **Voice profiles in the app.** Create a profile for your own voice, or for someone
  else's with their permission, and Parlo records the consent locally with the purpose,
  the notice version and the time. Revoke or delete it from the same panel; deleting
  removes the folder and everything in it. Recording the sample needs the voice engine,
  which is not in this build yet, so a profile can be created but not used.

### Changed

- `parlo install` copies both programs and points the Start Menu or desktop entry at the window instead of a console.
- The engine log is written to `parlo-engine.log` in the temporary folder when the window starts it, because a double-clicked app has no console.
- The minimum Rust version is 1.85.
- `scripts/parlo-app.cmd` and `scripts/parlo-app.sh` build both programs and open the window.
- Captions reach the screen about 1.6 s after speech starts at a 1.2 s window, 444 ms of processing over 20 sentences, inside the two second target the earlier 2.2 s run missed; the translation stage is the part that changed.
- A two minute soak of the current program turns a segment around in 699 ms mean, p95 940 ms, 66 segments and no errors, voice synthesis included; the run and its conditions are in `docs/BENCHMARKS.md`.
- The cascade translates through that backend and nothing else: `argostranslate` left the engine, the requirements, the PyInstaller spec and the licence closure, taking the AGPL `minisbd` sentence splitter with it. The SentencePiece word marker is cleaned out of the output.
- `setup_models.py` installs the packages itself instead of calling the Argos tooling, and warms the pair through the same backend the engine uses.
- Piper left the engine program: `parlo-engine` no longer bundles `piper`, `piper_phonemize` or the espeak-ng data, so the packaged engine carries no GPL code. The synthesiser is an optional adapter in `engines/tts-piper`, installed separately by the user and driven over JSON lines on a pipe; without it Parlo translates and recognises as before and says the voice is unavailable.
- `ctranslate2` and `sentencepiece` are declared and pinned in the engine requirements, because the translation backend imports them directly now that they no longer arrive through Argos.
- The licence gate no longer treats `r-efi` as an open issue it can only report: it asks cargo for the dependency graph of each release target and fails when a crate marked not shipped appears in one. `r-efi` is absent from all three.
- Engine requirements are pinned to exact versions, every commit in a pull request must carry a DCO sign-off, and the release workflow refuses to build while the licence gate reports an open issue.
- The original code moved to the Apache License 2.0 once the copyright holders confirmed the whole history; releases up to v0.1.7 keep the MIT text they were published with, in `licenses/MIT-Parlo-0.1.x.txt`.
- `LICENSES.md` at the root indexes every licence the project carries, by section, with the code licence, the model or voice licence, the holder, whether it is required or optional, whether it was confirmed and what it obliges; CI regenerates it and fails when it drifts.
- On the European Portuguese voice the cascade reaches the first partial at 849 ms and the final text at 3.36 s, with 0.231 final word error rate for Parakeet and 0.279 for Whisper base, and 81% of the sentence confirmed before the segment closes. The Brazilian voice reading the same European sentences scored about 0.66 for both, so the corpus now uses the PT-PT voice.

## [0.1.6] - 2026-10-31

### Changed

- The release archive now carries the engine, and models, settings and downloads moved to the per-user data directory: `%APPDATA%\parlo` on Windows, `~/Library/Application Support/parlo` on macOS, `$XDG_DATA_HOME/parlo` elsewhere, overridable with `PARLO_MODELS_DIR` and `PARLO_DATA_DIR`.
- The local API refuses a `Host` header that is not the local address and a write whose `Origin` is not the page, which closes DNS rebinding and cross-site writes against the loopback port.
- The hardware profiles follow the plan again: `ultra`, `high`, `medium` and `basic`, with GPU memory read from `nvidia-smi` when it exists and the high and ultra profiles reserved for a GPU the machine actually has.
- On the same 24 sentence battery, Whisper `small` scored 0.217 clean against 0.215 for Parakeet, and degraded faster under noise (0.309 against 0.197 at 10 dB), so Parakeet stays the default on accuracy as well as speed.
- The cascade uses Parakeet TDT 0.6B v3 through sherpa-onnx for recognition: 0.113 real time factor on 4 threads with a 2.5 second window, against 0.309 for Whisper `base`, with fewer name errors. `PARLO_CASCADE_STT=whisper` keeps the old recogniser, and `PARLO_CASCADE_MODEL` applies only to it.
- The setup script downloads Parakeet by default, and caches Whisper only when asked with `--stt whisper`.
- A window sweep with Parakeet confirms the 2.5 second default: shorter windows save about half a second and lose words, so the next latency gain has to come from a sentence boundary, not a smaller cut.
- Models warm up at startup, moving the 12 to 21 second load time away from the first sentence.
- A glossary file corrects names the recogniser mishears, starting with `Parlo`.
- Piper is GPL-3.0-or-later, not MIT. The packaged engine now contains Piper and the espeak-ng data, so `parlo-engine` is distributed under the GPL-3.0-or-later while the `parlo` command line program stays MIT; `docs/LICENSES.md` states the split.
- The cascade segment window defaults to 2.5 seconds and is configurable with `PARLO_CASCADE_SEGMENT`; at 1.2 seconds the real time factor was 2.66.
- Speech recognition runs without beam search and without a second voice activity filter, since the pipeline already gates silence.
- The default engine is the universal CPU cascade, MIT apart from the GPL synthesiser it bundles in `parlo-engine`; Hibiki-Zero becomes an optional premium engine because its weights are CC BY-NC-SA 4.0.
- The recorder peak normalises every clip towards -1 dBFS with a +24 dB ceiling instead of writing the raw signal, after a laptop Realtek microphone measured between -24.7 and -32.2 dBFS peak.
- The voice gate default moved from -45 to -55 dBFS RMS, because that microphone's speech sits between -39.7 and -46.2 dBFS in 100 millisecond windows against a room noise floor of -63.9 to -67.0 dBFS.
- Live listening and the local API apply automatic gain inside the pipeline after the voice gate, up to +24 dB, so a quiet microphone still reaches the cascade engine.

### Added

- CPU cascade engine: faster-whisper, Argos, and Piper translate Portuguese and English in both directions, offline, at about 2.6 seconds per 1.2 second segment on a 12 core CPU. The output voice follows the target language.
- `parlo translate --engine cascade` streams audio through the cascade sidecar.
- `parlo record` captures the microphone to a WAV for benchmarks, and `scripts/compare.py` runs two recognisers over the same recordings.
- `scripts/stt_bench.py` measures a recogniser alone, with a fixed thread count and window.
- `scripts/memory.py` measures peak memory of a real run: 1302 MB with Parakeet, including the 640 MB model.
- `parlo listen` captures the microphone continuously, translates it through the cascade, and reports the time until the first translated audio.
- `parlo serve` exposes an authenticated local HTTP API on `127.0.0.1` with `/health` and `/translate` for 16 kHz mono WAV audio.
- `scripts/soak.py` loops audio through the engine and reports latency drift: two minutes and 86 segments showed no drift and no errors.
- `parlo engines` lists available engines with licenses, hardware, and voice levels.
- `parlo profile` recommends a hardware profile and voice level from the detected CPU.
- `parlo mic setup`, `parlo mic status`, and `parlo mic remove` manage a PipeWire null sink on Linux.
- `parlo translate --engine sidecar` drives the Python sidecar over the JSON protocol instead of the echo engine.
- Engines report their target languages as owned strings, so adapters are no longer limited to static language lists.
- Offline dubbing: `parlo dub video.mp4 --to en` extracts the audio, recognises each spoken segment, translates it, speaks it in the target voice at its original start time, and writes a video with a replaced audio track plus a `.srt`; `--keep-background` mixes music under the dub at 0.18 and `--json` writes the lines.
- A dub panel in the app: drop a video or audio file on the page, watch elapsed time while the local server works, then download the dubbed file and read the translated lines.
- Captions mode: `parlo captions` translates the microphone to text with no speech synthesis, using a 1.2 s window by default. Measured warm on Parakeet at 958 to 1266 ms of processing per segment, so a caption lands about 2.2 s after the words start.
- Language and recogniser settings inside the page, with `GET /settings` and `POST /settings` on the local API. Applying a change reloads the models in about twenty seconds and is written to the config file.
- `--stt parakeet|whisper` on `config`, `app`, `serve`, `listen` and `captions`, and an `stt` field in the config file.
- `parlo speakers` lists output devices, and `parlo listen --play --speaker N` plays the translated voice to one of them through a bounded queue and rate matched resampling.
- `parlo-engine`: the cascade packaged with PyInstaller into one self-contained executable, preferred by the CLI when it sits beside the binary, so a release user installs no Python. The release workflow builds it per platform and ships it inside the archives.
- `parlo config` reads and writes `config.json` (engine, recogniser, language pair, port, device), and `app`, `serve`, `listen` and `translate` start from it.
- `POST /dub` on the local API, uploads limited to 512 MiB, and `GET /dub/<id>` serving the produced file back only from an allowlist of files the server wrote.
- `docs/THREAT-MODEL.md`, an initial threat model written against the code, with what is protected, who could attack and what is still open.
- A reference battery of 24 Portuguese sentences with seeded noise and automatic word error rate scoring, so a recognition regression shows up as a number without anyone recording anything.

### Fixed

- A self-correction replaces the words it corrects instead of the whole sentence: «Quero comprar 2 bilhetes para o cinema, quer dizer, 3 bilhetes para o cinema» now gives «Quero comprar 3 bilhetes para o cinema», and «Vou a Lisboa amanhã, ou melhor, ao Porto amanhã» gives «Vou ao Porto amanhã» rather than losing the beginning or repeating the preposition.

- The live test produced no translated audio at all from 20 seconds of speech on a quiet microphone, because so few frames cleared the gate that the cascade never completed a 2.5 second segment.
- The input stream error was swallowed, so a device that disappeared mid recording ended as a short silent file; capture now ends with `the input device stopped` instead.

### Planned

- Hibiki-Zero inference behind the engine boundary.
- Measured latency and quality benchmarks.
- Linux virtual microphone automation.

## [0.1.5] - 2026-10-31

### Added

- `--from` and `--to` on `app`, `serve`, `listen` and `translate`, validated and passed to the cascade sidecar; English to Portuguese was verified end to end, 6.33 s of input giving 4.21 s of output.
- `scripts/parlo-app.cmd` and `scripts/parlo-app.sh` build once and open the interface, so the app starts without a terminal command.

### Changed

- The app documentation describes both launchers and the one-direction-per-process rule.

## [0.1.4] - 2026-10-31

### Added

- A models panel in the app lists the recogniser and both voices with their size on disk or `Missing`, and `Download models` starts the fetch from the page and refreshes itself until the translator is ready.
- `GET /models` and `POST /models` expose the same state on the local API.

### Changed

- The first start after a boot is published as 18.1 s on Windows 11, from process start to a translated file, with the sidecar and every model included.

## [0.1.3] - 2026-10-31

### Added

- The interface shows the translated sentence as selectable text, returned by the local endpoint in a base64 header next to the audio.
- The update banner installs the release on the spot: a token bearing request to the local server stages the new binary and lets the page explain that the connection closing is the update.

### Changed

- The screen is redesigned around one record card that holds the input level and pulses while listening, a result card with the sentence and the playback, and a three fact status group.
- Updates follow tagged releases only. The `nightly` channel is removed, so nobody is asked to install a commit.
- A thirty minute soak closed the audio half of the v0.2 criterion: 652 cycles, 1095 segments, 420.7 ms mean, p95 485 ms, zero errors and no drift.

## [0.1.2] - 2026-10-31

### Added

- `parlo update` reads the release feed, downloads the build for the platform, and replaces the running binary about two seconds after it exits, keeping the old one beside it as `parlo.previous`; `--check` reports the two versions and changes nothing.

### Changed

- Release titles are the version alone, `vX.Y.Z`, with no codename after it.

## [0.1.1] - 2026-10-31

### Added

- `parlo app` serves one page from the same binary and opens it in the browser with the session token, so the translator needs no command in front of you: hold the control to speak, hear the translated voice, watch the input level, and see the engine and version.
- The page offers a newer release when the GitHub feed has one, with the notes linked, and never installs anything without a click.
- Every push to `main` publishes the `nightly` prerelease for the three build targets.

### Changed

- The roadmap gains a `v0.4 App` phase and the later phases move up one number, since an interface comes before dubbing a video and a native shell.

## [0.1.0] - 2026-10-31

First tagged release of the command line prototype. Everything under `[Unreleased]` above describes this same code, and the release notes live in `docs/releases/v0.1.0.md`.

### Added

- Streaming pipeline with 20 ms frames, voice gate, resampling from 48 kHz to 16 kHz, and an engine boundary.
- `Engine` trait plus an echo engine for testing without a model.
- Latency budget with a 3 second target and a 5 second ceiling.
- Bounded ring buffer that keeps the newest audio and reports evictions.
- PCM16 WAV reader and writer with header validation.
- `parlo` CLI: `doctor`, `demo`, and `translate`.
- Reference Hibiki sidecar with a JSON lines protocol, honest unavailability errors, and tests.
- Documentation for architecture, engines, languages, privacy, virtual microphones, benchmarks, and troubleshooting.
- CI for Linux, macOS, and Windows, release builds on tags, CodeQL, and dependency updates.

[Unreleased]: https://github.com/PedroNascimento09/parlo/compare/v0.3.0...HEAD
[0.2.5]: https://github.com/PedroNascimento09/parlo/releases/tag/v0.2.5
[0.2.4]: https://github.com/PedroNascimento09/parlo/releases/tag/v0.2.4
[0.1.0]: https://github.com/PedroNascimento09/parlo/releases/tag/v0.1.0
