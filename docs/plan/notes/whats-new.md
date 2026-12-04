# What changed, once, after an update

D10 asked for three small things that make the app feel finished: a portable
mode, a "what changed" on the first run after an update, and a warning when the
focused field is a password. Portable and the password warning were closed on 27
November 2026 (`8d4d181`). This pass closed the middle one.

## What the app already downloads

`GET /update` asks GitHub for the newest release of the chosen channel and
already received its `tag_name`, its `assets` and its `html_url`. The app put
the tag in a banner and the `html_url` behind "See what changed", so the notes
were one click away from the browser but never in the app.

## What this pass added

1. `update::Latest` carries the release `body` — the notes GitHub stores beside
   the tag — and `update::whats_new(running, latest, seen)` decides whether they
   are owed: the feed's newest release is the version on disk (an update
   already happened), the body is not blank, and the version was not already
   dismissed. A build running ahead of the feed, or behind it, shows nothing:
   the panel is about what changed in *this* install, not about a release not
   installed yet.
2. `GET /update` answers `release_notes` (the body), `notes_url` (the page) and
   `unseen`. The link key `notes` is unchanged, so the banner keeps working.
3. `POST /update/seen` (token, like every write) stores the running version in
   `Config.whats_new_seen` and answers `{"seen":"<version>"}`. It is a
   config-only write, no network, and posting it twice is harmless.
4. The panel: inside the existing Updates settings section, a row with
   "What changed" and the version, up to eight lines of the notes with their
   markdown marks stripped, and a "Got it" button in the same `install` style as
   the other Apply buttons. It is hidden until `/update` says `unseen`, and
   "Got it" posts `/update/seen` and hides it. Dismissal is remembered in the
   config, so the next launch stays quiet until the next version.
5. Both strings (`text.What changed`, `text.Got it`) are in all 21 locales with
   real translations, not English stand-ins.

## Proven by test

- `update::tests::the_notes_of_the_release_on_disk_are_owed_once` — owed for
  the running version when nothing was seen and when an older version was seen;
  not owed once the running version was seen; not owed when the feed is ahead
  (a release not installed yet); not owed when the body is blank.
- The route table test (`POST /update/seen` refuses a wrong token) and the
  route coverage test both pass with the new route.
- `Config` round trip keeps `whats_new_seen`, and its default is empty.

## Proven live, on a real server

`POST /update/seen` with the token answered `{"seen":"0.3.0"}`, wrote
`whats_new_seen: "0.3.0"` into `config.json` (read back afterwards), and the
unauthenticated call answered 401. The key was set back to empty afterwards, so
the real install still owes its notes.

## What still needs a person

- The panel itself was not seen in a browser in this pass: the markup and the
  script were added and `node --check` passes on the app script, but no browser
  session was opened here. The first person to update, or anyone who sets
  `whats_new_seen` to an older version in `config.json` and reloads the app, will
  see the row appear on the Updates section and disappear on "Got it".
- The events that make `unseen` true need the feed's newest tag to equal the
  running build, which is what happens right after a real update; that cannot be
  faked without a release, so it is covered by the unit test above rather than by
  a live run.
