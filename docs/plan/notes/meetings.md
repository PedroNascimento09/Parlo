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

The pad is `crates/parlo-cli/web/src/parts/surfaces-2.js`: it starts a meeting,
listens on the microphone in four second frames, sends each frame to `/dictate`
and appends what came back. Mark writes a line by hand, Summary asks the local
model, and a stop saves the meeting and opens it in the app. The page is
`crates/parlo-cli/web/src/parts/meetings.js`: the list with its counts, and one
meeting with the conversation, the question box, actions, decisions and the notes.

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
