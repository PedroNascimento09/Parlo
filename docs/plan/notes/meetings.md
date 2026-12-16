# Meetings

A meeting is one conversation kept on this machine: who spoke, what was said, what
was decided, who took what, and the notes a person can carry into the next call.
Nothing leaves the computer, and the same page answers questions about the
conversation it holds.

## What the reference does

The reference splits a meeting into three moments and names them: while it runs,
the live transcript with the person's own notes and an assistant that can be asked
without leaving the call; when it ends, the notes wait on the home screen with an
overview and the decisions; afterwards, the conversation becomes something to dig
into, and the answer to a question can be added to the notes. A written
conversation is the same object without a recording.

Two details are worth keeping. The assistant is a side panel beside the
transcript, so the question never covers the words it is about. And the record of
a call is one page with the transcript, the overview and the notes under the same
title and time, so the work that follows the call starts where the call was.

## What we do

`crates/parlo-cli/src/meeting.rs` owns the record and its folder. A meeting holds
a title, a start, the segments with their speaker and moment, and an optional
speaker count. Functions cover start, append, name a speaker with the sentence
that proves it, import a written conversation, list, load, delete and clear.
`crates/parlo-cli/src/notes.rs` writes the notes as Markdown, with decisions,
action items and the transcript, and names the file after the meeting.

The pad is `crates/parlo-cli/web/src/parts/pad.js`: it starts a meeting,
listens on the microphone in four second frames, sends each frame to `/dictate`
and appends what came back. `Note` opens one field and writes what the person
types as a note of their own, Summary asks the local
model, and a stop saves the meeting and opens it in the app. The page is
`crates/parlo-cli/web/src/parts/meetings.js`: the list with its counts and a
search by title, and `crates/parlo-cli/web/src/parts/meeting-detail.js`, one
meeting with the question box, actions, decisions and the notes. The list search
reads the title and the transcript, so a person can find the meeting by a word
that was said in it.

## The page gives work back

A meeting is not only read, it is used. Four controls carry it out of the page.

- **Listen** reads the recap with `say` and `playBlob`, the same voice the Read
  page uses, so the recap leaves the screen without the meeting leaving the
  computer.
- **Share page** builds one HTML document in the browser and downloads it:
  `crates/parlo-cli/web/src/parts/meeting-share.js` writes the recap, the
  decisions, the tasks with their state and the transcript, with the styles in
  the document itself. The person's notes stay out, as they do in the follow-up.
- **Mark done** closes a task. The moment of the line is the key, and
  `POST /meeting/done` keeps the closed moments in the meeting, so the count
  survives a restart and travels to the card in the list.
- **An example meeting** writes a short call into the folder from the empty list.
  A person sees what a meeting is before giving one, and deletes the example like
  any other.

## What the page says when a model is missing

The page reads `local_model_url` from `/settings`, which mirrors the intelligence
setting, so the question "is a model set?" never starts an engine. When it is
empty, the meeting page carries one notice above the recap and the Meetings page
carries the same notice under what a meeting holds: the rules still read the
conversation, they still find the line that answers a question, and a local
model would write the recap and answer in its own words. The notice holds the
link to Settings, so the sentence and the way out of it sit together. The byline
under the recap stays plain, because the notice already offers the model.
Without a model, Catch up lists both the decisions and the promised next steps.
With a model, Ask in one meeting and Ask across all meetings both use it on a
bounded excerpt of up to four transcripts, and the answer names the model.

The island never invents a line. A microphone that does not answer, and a
recogniser that does not answer, both speak in the island's own hint under the
clock, with a pointer to the settings that fix it. Writing a line called Parlo
into the transcript made a broken microphone look like a quiet meeting.

## Where the sound comes from

Two streams feed a meeting. The microphone comes from the page, through
`/dictate`, because the pad already holds it. The sound of the call itself
comes from the engine: Windows lets a program record what the speakers play
(WASAPI loopback), and the engine can already do it for a file, so a meeting
uses the same capture in the background.

`crates/parlo-cli/src/meet_system.rs` starts one capture thread per meeting.
The thread records the speakers in two second blocks. Each block goes straight
to `meeting::live::save_pcm` with track `system` and its offset from the start
of the meeting. Blocks accumulate for six seconds, then the speech part goes to
`/meeting/window` with `x-parlo-source: system` and the moment where that speech
starts. Each window send runs in its own thread, so a slow recogniser never
blocks capture or the stop control. The route puts those voices in their own
room, so a remote speaker is numbered apart from the microphone. Stopping the
capture thread joins it in under two seconds and waits up to two and a half
seconds for windows already sent, so the final block reaches the mix before the
meeting finishes. The WASAPI event wait is bounded to 50 ms, so a silent output
never blocks capture or the stop control. Silence is dropped before the
recogniser sees it: a model given a quiet room writes words that were never
said.

## The live call keeps one recording

A live meeting now keeps one WAV file beside uploaded recordings, so the player
on the meeting page plays the whole call and seeks it from every line and from
every time in the summary.

The microphone track comes from the same AudioWorklet as the live transcript.
`surfaceListen` accepts a fourth argument that receives each Float32 block
before the four second frame is sent to dictation. The pad collects two seconds
of blocks, builds a 16 kHz mono WAV chunk and posts it to `/meeting/track` with
`x-parlo-track: mic` and `x-parlo-at`, the offset in milliseconds from the
server's `started_at`. A promise chain keeps the chunks in order while `liveBusy`
slows dictation, and `End` flushes the last partial chunk and waits for the chain
before it posts `/meeting/finish`. `End` also waits up to 1.5 seconds for a
dictation frame still in flight, then clears the meeting id so a late answer
changes nothing. Dictation timestamps come from the frame's start, not from
the moment the recogniser answered, so a line and its sound start together.

The system track comes from the same loopback thread that feeds
`/meeting/window`. On Windows it saves the untrimmed block through
`meeting::live::save_pcm` instead of crossing the server socket. Both tracks use
`AudioFormat::mono(16_000)`, the format loopback already requests, so no
resampling is needed.

`crates/parlo-cli/src/meeting/live.rs` validates each chunk as 16 kHz mono PCM16,
writes its raw samples under `audio/<id>/live/` with a name that carries the
track, the offset and a unique counter, and rejects chunks over 8 MB or past the
recording limit. Mixing runs in `finish`: it sizes a temporary raw file to the
longest track, adds every chunk at `at_ms * 16` samples with saturation so two
voices never wrap around, writes a 44 byte WAV header and streams the result to
`recordings/<id>.wav`. A mix with no sound is removed instead of leaving a
silent player. The live folder goes away on success, on delete and on clear,
which already remove `audio/<id>` and `recordings`. Nothing leaves the folder,
and the rule is the same as for an uploaded recording. The transcript player
also offers a Download button that fetches the same WAV and saves it with the
meeting title.

## The note has five short screens

One page with everything in a column was the problem: the recap, the speakers,
the guide, the decisions, the ask box, the follow-up and the transcript shared a
single scroll, and the eye had no order to follow. The page is now five panels
under one tab bar, each with one job.

- **Summary**: the recap, then the decisions and the actions side by side in
  `.meeting-facts-grid`, then the guide and the notes in folded rows. The recap
  from the rules is folded, because it repeated those two lists; a recap from a
  local model stays open. Every decision and task opens its line through
  `meet-jump`, so the old Key moments panel was removed.
- **Added by hand**: each list of decisions, actions and questions has an empty
  field and an Add button. The item is stored in `Meeting.manual` with its kind,
  takes `You` as the speaker, and appears in the summary, the follow-up, the
  exports and the shared page without a timestamp. A task can be marked done and
  every added item can be removed. The route `POST /meeting/manual` checks the
  kind, the index, the empty text and the 400 character limit, and the server
  hides the jump control because there is no line to open.
- **Transcript**: the find field, the copy control, a chip per speaker, the
  bubbles, the translation and Who spoke, both folded.
- **Ask**: a full width question box, four example questions, the answer with
  its citations, and the control that keeps an answer as a note.
- **Follow-up**: the subject, the body, Write, Copy and the mail link.
- **My thoughts**: the person's own notes.

`meeting-panels.js` builds the panels, `meeting-actions.js` holds the actions and
`meeting-detail.js` assembles the page and wires the controls, so no part passes
the 400 line limit. The tab bar is a `.meet-tabs` row that wraps, and it sits on
the left edge because `.page > *` centres every child.

## The note has three tabs

The reference opens a meeting on three tabs and never mixes them: the person's
own notes, the generated summary and the transcript. Ours follows that shape,
because the mix was the problem: the summary, the ask box, the actions and the
transcript shared one column, and the eye had no order to follow.

- **Summary** first, because it answers the question a person opens the page
  with. It holds the recap written by `/meeting/summary`, then the decisions and
  the actions with their moment, then the ask box and the follow-up. The recap
  says who wrote it: a model on this computer, or the rules when none is
  installed, so the page never passes one for the other.
- **My thoughts** is the person's own text, kept as segments whose speaker is
  `Note`. It is written during the call and after it, it has its own tab, and the
  follow-up leaves it out, and the export keeps it under `## Notes`, never as a
  line someone spoke. The reference keeps typed words exact
  and separate for the same reason: the machine's version must not overwrite the
  person's.
The Meetings page carries one box that asks every meeting at once: `/memory/ask`
reads the transcripts on this computer, and each citation links to the meeting
it came from, so the answer is always one click from the words behind it.

- **Transcript** is the conversation as bubbles, one side per speaker, with the
  moment beside the name and one control that copies the whole thing as
  `Speaker: text` lines. The name on a bubble opens the field that names that
  voice, so `Speaker 2` becomes the person it was.
- **An answer can stay.** The answer to a question carries one control that
  keeps it as one of the person's own notes, which is what the reference does:
  the useful sentence from the conversation lands in the notes, not in the chat
  that disappears.

## The pad is an island

The pad is not a sidebar. It is a small dark island that floats over the call,
centred at the bottom of its window, and it looks nothing like the dictate
island: that one is a one row pill that shows the words of one sentence, this one
is a card that keeps the last three lines with the person's name and colour next
to each. The same shortcut that opens it ends the meeting: the island asks the
engine to finish, closes, and the app opens on the meeting it just wrote, with the
conversation, the people, the questions, the actions and the decisions.

- **One control per moment.** While a meeting runs the island shows the clock,
the live dot, the last lines, `Catch up`, `Note` and `End`. When it is idle it is a compact
pill with `Start a meeting` and one sentence about privacy. No tab, no panel, no
colour picker.
- **The shortcut is the end.** In the app, pressing the meeting shortcut while
the island is open asks the page to end the meeting before it hides the window;
in the browser the page answers a message from the app window. Nobody has to
hunt for a stop button to stop recording.
- **The newest line is the only loud one.** Older lines fade, so the eye lands on
what was just said.

## A recording becomes a meeting

The list takes a recording as well as the pad: an audio or video file, dropped on
the composer or chosen from disk, with an optional title, a language hint and a
speaker count. The file never leaves the computer. The server keeps the source
in its own job folder, so a failed or stopped job can be tried again without
uploading it again.

One job has four named steps with a real percentage: `Read the audio` decodes to
16 kHz mono through ffmpeg when the file is not plain PCM wav, `Separate
speakers` runs the local diarisation and falls back to one speaker when no
separator is available, saying so in the job note, `Transcribe speech` calls the
local recogniser in 20 second windows and assigns each window to the speaker with
the largest overlap, and `Write notes and tasks` saves the meeting and keeps the
recording beside it. Inferred names use the same proof rules as the live pad.

Every job has a state the page shows: `waiting` in the queue, `running` with the
current step and percent, `done` with an Open link to the meeting, `failed` with
the reason and Try again, and `cancelled` after Stop, also with Try again. A job
left `running` by a closed app reads as failed on the next visit. Removing a job
throws away only its folder; the meeting stays.

`meeting_jobs.rs` owns the manifest, the cancel flags and the work;
`routes/meeting_jobs.rs` serves `POST /meeting/file`, `GET /meeting/jobs`,
`GET /meeting/jobs/<id>`, `POST /meeting/jobs/<id>/cancel`,
`POST /meeting/jobs/<id>/retry` and `DELETE /meeting/jobs/<id>`. The browser
polls `GET /meeting/jobs/<id>` every 650 ms while its request runs. The job writes
`jobs/<id>/manifest.json` under the meetings folder, which `meeting::list` skips
because it only reads top level `.json` files.

The meeting page plays that recording through `GET /meetings/<id>/audio` in an
audio element and every time in the transcript seeks it to the line's moment and
highlights the line. Exports come from the server in four files under
`/meetings/<id>/`: Markdown, SRT, VTT and a standalone HTML page; each leaves the
person's own notes out where the form calls for it, and the page offers one
button per file. A time in the summary, the decisions, the actions or the
questions calls the same seek, so it plays the recording and opens the
transcript when a recording exists, and jumps to the line when one does not.

## Reading the recording better

When the language stays on Auto, the job guesses it from the first ten seconds
with `language::guess`, over the preferred languages in the settings. The job
switches the speech engine to the guessed language for the transcription and
returns to the stored pair when it ends, even after a stop or a failure. A guess
that the engine refuses leaves the stored pair in place. A recording short enough
for one window skips the guess.

The rules that read a transcript now cover more of the words people use. A
decision includes `fica para`, `moves to` and `stays at`, while a proposal with
`podíamos`, `maybe` or `could` stays out. An action includes English future and
assignment verbs, Portuguese `vai enviar`, `temos de` and `preciso de`, and a
deadline such as `by the 10th`. `We` and `Let's` never become the owner of a
task; the owner is a person named near the verb or else the speaker.

Questions are `crates/parlo-cli/src/questions.rs`: a spoken line with a question
mark, or a line that starts with a question word in English or Portuguese, is a
question. Notes are left out and repeated lines are kept once. The meeting JSON
carries `questions`, and the summary, the Markdown and HTML exports and the
follow-up rules list them as questions raised, never as unresolved questions.

## Notes from a model, read like notes

The local model writes the recap in Markdown under Overview, Decisions, Action
items and Open questions, in the language of the transcript. A long transcript
is shortened for the model: lines that carry a decision, a task or a question
stay, and the rest are sampled up to a fixed byte budget with a line that says
some lines were left out. The model never sees an unbounded prompt.

The meeting page renders that answer as headings, lists, bold text and
paragraphs after escaping it, so raw HTML from a model never runs. Copy copies
what the model wrote, and Listen strips the Markdown marks before it speaks. The
rules recap uses the same renderer and carries an overview line, decisions,
actions and questions. A byline stays visible when a configured local model
fails, so the reason is on the page beside the rules fallback.

The follow-up also asks the local model when one is configured: the prompt holds
the decisions, action items and questions raised, and asks for a subject line and
plain text body in the language of the notes. The page shows which model wrote
it. A missing, slow or refused model returns the rules email unchanged with the
reason beside it, so Write always fills the subject and body.

An answer from the local model that says it cannot find the fact in the
transcript falls back to the line-based answer and its citations, with the byline
saying the answer came from the transcript.

## A transcript from anywhere

The composer has a `Paste transcript` control beside `Choose file`. It opens a
text area and `Import transcript` posts to `/meeting/import`, then opens the
meeting the same way an upload does. The same button is on an empty list, so a
person can try the page without a recording.

The parser reads `Speaker: text`, `[mm:ss] Speaker: text`, `Speaker (mm:ss):
text` and `Speaker [mm:ss]: text`, and it reads SRT and VTT cues: a timing line
sets the moment of the next line, the `WEBVTT` header, note lines and cue
numbers are skipped, and `-->` arrows never become speech. An empty title becomes
`Meeting` in the same way a live meeting does.

## Names from the conversation

Diarisation says `Speaker 2`. A person says `Bruno, consegues fechar isto?` and
the answer comes back `Consigo`. That answer is Bruno, and every line of that
speaker takes the name, including the ones already written.

`meeting::infer_names` reads the meeting after every line and names a speaker on
two signals only:

1. **An introduction.** `I'm Ana`, `my name is Ana`, `sou o Bruno`, `chamo-me
Ana`, `aqui é o Bruno`. An article after the marker is skipped.
2. **An address and its answer.** A line that starts with a name and a comma, or
ends with a comma and a name, calls that person; the next line by another
speaker, within eight seconds, takes the name.

A name is also given by hand. The name on every bubble is a control: it opens
one field, and `/meeting/name` writes the name on every line of that voice with
the evidence the person gave. The guess never replaces it.

Guards keep the guess honest: a single word only, never a common word from a
stop list (`Ótimo`, `vamos`, `the`, `aqui`), one name belongs to one speaker, a
name applied by hand is never overwritten, and a name is written with the
sentence that proves it, so the page can show why.

## Who spoke, key moments, follow-up, translation

- **Who spoke** lists each raw voice with the name Parlo shows, its line
  count and the sentence kept as evidence. The server now answers `name`,
  `name_evidence` and `name_inferred` per line. A bubble rename sends the
  raw voice label, not the shown name, so a second rename reaches the server
  instead of failing with no line spoken by the shown name.
- **Key moments** sorts decisions and actions by moment. Find switches to
  Transcript and highlights the nearest line at or after that moment.
- **The follow-up** is editable on the page: subject and body are fields,
  Write fills them from `/meeting/followup`, Copy copies them, and the mail
  link opens the mail app with both set. Nothing leaves by Parlo itself.
- **Translate** chunks spoken lines with speaker prefixes under 1500
  characters and posts each to `/translate/text` in order. When no engine
  is installed, the server error is shown and the meeting is untouched.
- **Search across meetings** reads speaker names, decision text and task
  owners beside the title and transcript, still locally in the page.
- **Title from the first decision** shows a banner only when the title is
  the default `Meeting`. Use title posts to `/meeting/title`.
- **Speaker filter** keeps chips for each shown name and All. The word
  search and the speaker filter apply together.
- **Highlights** wrap numbers, money, times and weekday words in `mark`
  after escaping, in `highlightText` in `meetings.js`.
- **Meeting guides** are three lists of questions in `meeting-actions.js`.
  A guide only lists questions; it never writes a note.
- **Edit a line** posts to `/meeting/edit`. The server finds the line by
  moment and raw speaker, replaces the words, re-runs name inference and
  saves. Decisions and actions are computed on read, so they follow the
  edit without a recalculation step.

## Decisions

- **A meeting that heard nothing is not kept.** A start writes the record, because
  the pad appends to it, so a stop now asks `POST /meeting/finish`; the server
  deletes a meeting with no segments and the pad says nothing was heard. Without
  this every accidental start left a file the list hides, and the folder grew with
  meetings nobody could see or delete.
- **The clear button follows the folder, not the list.** The list hides empty
  meetings, so a folder full of them had no way out. The button now appears when
  the folder holds anything.
- **Tests never write into the person's folder.** `PARLO_MEETINGS_DIR` moves the
  folder, and the serve tests point it at a temporary one. Before that, every test
  run left a meeting in the real folder: seven hundred of them were found there.
- **Answers come from the transcript, and say so.** `/meeting/ask` finds the lines
  that carry the answer and cites the speaker and the moment. A summary made
  without a local model is marked `by: rules` with an empty model, so the page
  never pretends a model wrote it.
- **The pad is a window, not a page.** It stays over the call and closes into the
  meeting it saved, which is why the transcript is written as it arrives and never
  held in the page alone.
