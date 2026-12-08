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

The right column becomes a rail of three collapsible groups, in this order:
details (title, author, series, year, language), cast (one voice per character)
and paragraph (the existing settings and takes tabs). Groups open and close with
the keyboard and remember their state in `localStorage`, like the density and
motion choices.

Every save sends the whole draft back, because the route replaces the story
rather than patching it. One helper builds that draft from the story in memory,
so a paragraph save, a chapter add, a details save and a cast save cannot drift
apart.

## What stays out

The reference's format, volume, substitutions and cover groups have nothing
behind them in Parlo: the audiobook route renders one M4B, there is no preview
volume for a story, and substitutions are a per-project feature. A group that
saves nothing would be a promise with no code behind it, so those four are not
drawn.
