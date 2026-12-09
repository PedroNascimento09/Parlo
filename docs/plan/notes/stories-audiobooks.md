# Stories and audiobooks

## What the reference does

The stories screen is a three-column workspace: a narrow list of the
manuscript's projects, the script itself, and a right rail of settings. The rail
is not a form; it is a stack of collapsed groups, each with a one-line summary
of its own value, so the whole book's configuration fits beside the script
without scrolling. Expanding a group reveals its controls in place and leaves
the others as they were. Groups seen in the reference, in rail order: the book
title, the narrator voice, the pace applied to lines without their own pace, the
language, the output format, the cast, production substitutions, cover and
details, and the volume of the preview.

The audiobook screen is the same workspace with the export controls promoted:
a button renders the whole book, and a second screen lists the rendered files.
The rail survives both screens unchanged, and the cast group is the one that
changes the most often, because assigning a voice per character is the work a
person does while reading the script.

Collapse state belongs to the person, not to the book: an expanded group stays
expanded when another story is opened, and it survives a reload.

## What Parlo already has

`pageStory` in `crates/parlo-cli/web/src/parts/audiobooks.js` draws chapters on
the left, the paragraphs in the middle and one inspector on the right. The
inspector is a pair of tabs, settings and takes, and it edits the paragraph that
is selected. Nothing in it describes the book as a whole, so the title, the
author, the language and the cast can only be set when the book is created.

The server stores a `Draft` with title, author, year, series, comment, language,
characters and chapters, and `PUT /stories/{id}` replaces all of it. The cast is
a list of characters, each with an engine and a voice id; `GET /stories/voices`
lists the voices the default engine offers, with the languages each one speaks.

## Decision

The right column becomes a rail of four collapsible groups, in this order:
details (title, author, series, year, language), cast (one voice per character),
pronunciation (the words this book says its own way) and paragraph (the existing
settings and takes tabs). Groups open and close with the keyboard and remember
their state in `localStorage`, like the density and motion choices.

The cast group edits the book as it is read, not only which voice reads it: a
name is typed in place, Add character appends one on the first installed voice
no one else has, and Remove moves that person's lines to the Narrator before the
cast is saved, because a line cannot outlive its speaker. The paragraph group
names the speaker of the selected line from the same cast, so multi-cast work
happens where the line is read rather than in a separate screen.

Pronunciation is per book, not per machine: the app's saved pronunciations
belong to the person, and a novel needs its own names and terms. A rule matches
a whole word only, case-insensitively, through the same boundary code the app's
pronunciations use, so `SELECT` never touches `selection`. The rules change the
text sent to the engine alone; the line, the EPUB, the takes and the chapter
titles keep what the author wrote.

Every save sends the whole draft back, because the route replaces the story
rather than patching it. One helper builds that draft from the story in memory,
so a paragraph save, a chapter add, a details save, a rule save and a cast save
cannot drift apart.

## Making a book

The app makes a book in four steps, because a book is four decisions and not one
form: where the text comes from (a file on the computer, or the text pasted),
the chapters the text was found to hold, the voice of every person, and the
words this book says its own way. A bar fills as the steps pass, each step is a
chip somebody can go back to, and Back never loses a typed answer. Nothing is
written until the last button, so a cancelled wizard leaves no book behind.

There is no path to type. A person drops the file on the page or picks it in the
file window the system already has, and the app never asks for a folder written by
hand. The models folder in Setup is chosen the same way, through `POST /pick`,
which opens the native window on its own thread and answers the path the person
chose, or nothing when they cancel. A slash path stays a developer tool in the
CLI, not something a person using the app has to know.

The file is dropped on the page or picked from a file chooser, and the browser sends
its bytes to `POST /stories/inspect` with the name in `x-parlo-filename` and the
language in `x-parlo-language`. The server writes the bytes to a temporary folder,
reads the manuscript there so the extension still says EPUB or PDF, and removes the
folder as soon as the book is judged. An EPUB answers the title and the author its
package names, so a book brought in from a file keeps the name the publisher gave
it, and the file name is only the fallback. Picking a file goes straight to the
chapters, because the promise of the step is that Parlo reads it.

The file is read by `POST /stories/inspect`, which parses and judges a manuscript
and answers the book that would be created without saving it. The same parser
serves the pasted text, so a pasted heading starts a chapter in the same way it
does in an EPUB. The wizard then posts the book with the cast and the rules the
person chose and starts the read, so the book opens on its first chapter while
the engine works.

## Reading a book

A book is edited after it is read, so a save must not throw away what the
engine already made. Every line is keyed by the words the engine would read
(the line with the book's pronunciation rules), the voice that reads it and its
pace. A save carries the file, the takes and the times of every line whose key
did not change, and the whole-book mix is kept only when nothing changed at
all, because the mix carries the old words, the old order and the old pauses.
The line cache in the engine uses the same idea, so a paragraph edited after a
render is read again instead of playing the take of the draft before it.

A book holds 2,500 lines, 200 chapters and 32 characters. A paragraph longer
than 1,000 characters is read in parts, cut at the end of a sentence and then
between two words, so no line is refused for being long. A heading the book
numbers itself, `1. Introdução` or `2.1 Modelo de Dados`, is a chapter, and a
year at the start of a sentence is not.

Chapters are renamed, moved with two buttons and deleted with the audio of
their lines, and a book is deleted from the shelf with its render. The book page
says how many lines have audio and how many failed, because a failed line is
the reason a book cannot be packaged yet. The paragraph on screen is saved
before a click moves to another line, so typing is never lost. A line can name
its own voice, which the engine resolves against the speaker's engine.

The `.m4b` is leveled: the book is measured, then encoded to -18 LUFS and
-2 dBTP in the same pass, and the tag says what was measured and what was
applied. The file carries the title of the book.

## What stays out

The reference's format, volume, substitutions and cover groups have nothing
behind them in Parlo: the audiobook route renders one M4B, there is no preview
volume for a story, and substitutions are a per-project feature. A group that
saves nothing would be a promise with no code behind it, so those four are not
drawn. The reference's payouts, analytics and resource screens belong to its
marketplace, which Parlo does not have, so they are not drawn either.

A character description and a preview line stay out too: the engine is chosen by
voice, so a description nothing reads would be a box with no effect.
