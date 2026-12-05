# Dictation

Reference read: `backend/services/dictation_cleanup.py`,
`backend/api/routers/dictation.py`,
`docs/features/dictation.md`,
`backend/services/sherpa_dictation.py`,
`backend/services/aec.py`,
`backend/api/routers/capture_ws.py`,
`tests/backend/services/test_aec.py`.

## What the reference does

- Dictation records from one system shortcut, transcribes locally, and inserts
  into the window that was in front when the shortcut was pressed. The pill
  never needs keyboard focus.
- The target is captured at shortcut-down and carried through partial,
  utterance and summary messages, so a late result cannot land in a newer
  window.
- Insertion is reported as `Inserted` only after native delivery succeeds;
  `Copied` means insertion was unavailable and the transcript is on the
  clipboard.
- Cleanup is deterministic, model-free and idempotent: sentence case for caps,
  hesitations, English stutters, `i` to `I`, spaces before punctuation,
  spoken punctuation, doubled spaces. A model refinement is a separate opt-in
  step on top, and it is the only part that needs a model.
- Hesitations are language-specific: `um` is a word in Portuguese and `er` is
  one in German, so they are removed in English only.
- Stutters collapse on short function words only, so emphasis (`very very`)
  and real doubles (`that that`, `had had`) survive.
- Spoken punctuation is off by default and English only.

## Limits and numbers

- Cleanup runs on the final transcript, never on a partial one, so the field
  does not flicker.
- The cleanup grace for a polish replacement is 400 ms.
- Codes live in `commands.rs`: `\u{1}` numbered list, `\u{2}` next number,
  `\u{7}` delete word, `\u{8}` scratch.

## Failures

- No clipboard tool: the transcript is shown and the app says why it was not
  copied.
- Insertion into a window that is gone: the app offers the text instead of
  typing into the wrong one.

## Our version

- The text commands already exist in `crates/parlo-cli/src/commands.rs`, are
  bounded to three words per phrase, and are documented in the plan.
- `crates/parlo-cli/src/cleanup.rs` is the deterministic floor, added on
  3 December 2026: hesitations, English stutters, `i` to `I`, shouting,
  doubled spaces, space before punctuation and the closing sentence. It
  records every change it makes, and the dictation reply carries the list so
  the app can show what was cleaned beside the text.
- The cleaner is a hook the person owns, not an endpoint: an executable at
  `parlo/hooks/transcription` in the data folder, or the command in
  `PARLO_CLEAN_HOOK`. The final text goes to its input, and what it writes
  to its output is what lands, minus one trailing newline. Thirty seconds is
  the limit, an empty output pastes nothing, and a hook that fails or runs
  past the limit leaves the text the rules left. Its change is recorded beside
  the others, so the island still says what it cleaned.
- The dictation stream can cancel the echo of the far end with `?aec=1`. In
  aec mode each binary frame carries a 1-byte tag (0x01 for the playback,
  anything else for the microphone), the microphone samples are cleaned by
  the canceller in `crates/parlo-core/src/aec.rs` before they reach the
  pipeline, a far end older than 250 ms is passed through, and double talk
  freezes the adaptation. The end of the stream reports the measured result:
  `aec.frames` and `aec.double_talk`.

- Captures are opt-in, added on 3 December 2026: a dictation keeps its
  16 kHz mono samples only when the request says `x-parlo-capture: on`, and
  the sealed audio lands in `parlo/captures/<id>.pcm` under the data folder.
  The seal is the one the pending recovery already uses, so another platform
  refuses to store a capture and says so instead of writing plain audio, and a
  part file takes the name only once the bytes are on disk.
  `GET /history/captures` lists the captures that still have audio,
  `POST /history/retranscribe` reads the sealed audio, runs it through the
  same pipeline as a dictation with the current snippets, style and cleaner,
  and answers with the text before and after and whether it changed, and
  `POST /history/compare` compares a stored line with the text the person
  passes so an edit is judged without the engine. A capture without audio is
  refused with a sentence, and deleting or clearing a dictation removes its
  audio from disk.
  The whole flow is asserted over HTTP here, on Windows: the dictation keeps
  the audio, `POST /history/retranscribe` answers with the text before and
  after, an edited line shows both with `changed`, and deleting the dictation
  removes the file. The suite never installs a recogniser, so that route test
  injects the recording engine the suite already uses and the parakeet path
  itself stays unexercised without a model; elsewhere the capture is refused
  because the seal is the Windows account protection.

- The spoken language is worked out per dictation, added on 4 December 2026.
  `POST /dictate` transcribes the first ten seconds, scores the function words
  and the letters of each preferred language (`crates/parlo-cli/src/language.rs`)
  and writes the rest with the guess as the source, switching the engine's pair
  for that one request and putting it back afterwards. The preferred list is
  `languages` in the config, an empty list follows the pair in use, and the
  boolean `auto_language` turns the guess on; both are saved through
  `POST /settings` (a code that is not two letters answers 400 with the value
  it refused) and printed by `parlo config`. The reply carries `language` and
  `detected` beside the text, the history stores the language that was used,
  and a dropped recording says which language it was written in. An explicit
  language wins: `x-parlo-language: en` on a request, `x-parlo-language: auto`
  to ask for the guess once, the pair in Settings otherwise. A dictation
  already in the language they hear is read against the other side of the pair
  and not translated, because the engine refuses the same language twice.
  Seen at the route with piper sentences: three Portuguese recordings came
  back `language: pt, detected: {pt, score 0.56/0.38/0.06}` with no
  translation, three English ones `language: en` translated to Portuguese, the
  same Portuguese take with `x-parlo-language: en` answered `language: en`, and
  the app showed "Escrito em Português" after a drop with no language chosen.

- Profiles are per program, added on 3 December 2026: a profile names the
  program, the style, the language it writes in and the punctuation, and the
  punctuation is `auto` or `off`. `POST /profiles` refuses a value that is
  neither with a sentence that names both, and `GET /profiles` lists the
  punctuation beside the style and the language.
  The program of the window in front picks the profile, and its punctuation
  is applied to the final text before insertion: with `off` the floor keeps
  the case and the end exactly as they were spoken, and with `auto` it
  capitalises and closes the sentence. The dictation reply carries the
  profile that applied beside the text (`app`, `style`, `write`,
  `punctuation`), and the island shows it under the sentence beside what was
  cleaned. Two tests in `settings.rs` cover the profile form, one in
  `cleanup.rs` covers the floor with `off`, the island test reads the
  overlay, and the dictation route test asserts the profile in the reply.

- A long recording is read in blocks, added on 4 December 2026. Past `chunk`
  seconds of audio, `crates/parlo-cli/src/chunk.rs` cuts the recording into
  windows and joins the texts in order; `0` keeps a recording in one piece and
  anything above 60 s answers 400 with the limit in the sentence. A cut lands
  in the longest quiet run of the last eight seconds of the block (frames of
  20 ms, floor 0.006, a run of at least three frames measured at its middle),
  and only falls back to the block length when the search finds no pause at
  all. Joining drops a tail of three to six words that the next block wrote
  again, so a seam never repeats itself. The reply carries `chunks` beside the
  text.

  Measured on this machine with parakeet and piper sentences, because the
  first choice of length came from a guess and the measurement corrected it:
  thirty seconds of continuous speech read as one block came back with 43 to
  59 words of about 105, twenty seconds with 54 to 84, and blocks of 6, 8, 10,
  11, 12, 13 and 14 seconds with 94 to 118 each, so the recogniser holds about
  fifteen seconds and loses most of a longer block. The default is therefore
  ten seconds, and a three minute Portuguese take (twenty distinct sentences
  four times, 203 s) came back as 31 blocks with all 80 sentences in order,
  no repeats at the seams and `language: pt`; the English take (180 s) came
  back as 24 blocks with all 80 and `language: en`, both in about half a
  minute of wall clock against 78 s and 561 characters for the same audio read
  in one pass. A ten second recording still comes back as one block with
  `chunks: 1`, and an explicit `x-parlo-language` still wins over the guess.

  A language the pair cannot write is refused before the engine is touched: an
  explicit code with no shipped pack from it to the target answers 400 with the
  pair it could not serve, and a guess that lands on one keeps the text in the
  language spoken with the note the missing translation already had. The
  preferred list itself is limited to the seven languages the guess can tell
  apart (`en, pt, es, fr, de, it, nl`), because a code it can never return was
  saved without ever being used; an engine that answers with a line that is
  not an answer is stopped instead of leaving the next request reading the
  previous one's reply.

- A password field in front stops the dictation, added on 4 December 2026.
  Windows has no Secure Event Input (that is the macOS answer Handy uses),
  so Parlo asks for the field that holds the focus: `crates/parlo-cli/src/secure.rs`
  reads `ES_PASSWORD` from the style of the focused window, falls back to
  `UIA_IsPassword` from UI Automation, and caches the answer for half a second
  per foreground window. `GET /state` carries `secure`, `POST /dictate/begin`,
  `/insert`, `/reinsert` and the live update refuse with one sentence instead of
  writing, and the island shows the sentence and disables the record button
  while it polls `/state` every two seconds. The sentence is in all twenty one
  locales.

  Seen here against a native password box, an `ES_PASSWORD` edit window brought
  to the front: `/state` answered `{"state":"idle","secure":true}`,
  `/dictate/begin` and `/insert` both answered 409 with the sentence, and with a
  plain window in front the same calls went through and `/state` said false. The
  UI Automation half is unverified here: the probe windows that could be brought
  forward (a WinForms text box and a bare edit) answer `E_INVALIDARG` for
  `UIA_IsPassword`, so whether a browser's password input answers true has not
  been seen on this machine, and a control that hides behind the person's own
  windows stays unread.

- Speech is cut to the words before recognition, added on 4 December 2026.
  `engines/cascade/parlo_cascade/vad.py` holds three gates behind one `trim`:
  `silero` (512-sample frames, 64 of context, recurrent state, threshold 0.5,
  utterances closer than 320 ms joined, the longest one kept, 128 ms of pad),
  `energy` (the volume trim this code already had, moved there) and `off`. The
  engine builds the gate once, on the first transcription, and prints one line:
  `vad: silero, reading silero_vad_v6.onnx`, or `vad: energy, because ...` when
  the model is missing, does not load, or the mode is unknown. The model is
  looked up in `PARLO_VAD_MODEL`, then the models folder, then inside
  `faster-whisper`. The setting is `vad` in the config, `parlo config --vad`,
  `POST /settings` and Settings › Speech detection, and the binary hands it over
  as `PARLO_CASCADE_VAD`.

  Seen here: a 5.98 s clip (1.5 s silence, 2.98 s speech, 1.5 s silence) kept
  3.01 s through Silero and 3.20 s through the volume gate; silence scores under
  the threshold on every frame; `POST /dictate` returned the sentence in 575 ms
  with `vad: silero` in the log; with the model pointed at a missing file the
  same dictation came back with `vad: energy, because the silero model ... did
  not load` and the words intact; switching to `energy` in `POST /settings`
  rebuilt the engine and the next dictation logged `vad: energy` without a
  restart. Fifteen tests in `tests/test_vad.py` cover the span, the joining, the
  three fallbacks and a real model on silence.

- The sentence can end the way the program needs, added on 4 December 2026.
  Two switches sit under Settings › How dictation runs: `trailing_space` leaves
  one space after the inserted text so the next sentence does not stick to it,
  and `submit` presses Enter once the sentence has landed, which sends a chat
  message or runs a command. They are saved from `POST /settings`, by
  `parlo config --trailing-space on|off` and `--submit on|off`, and printed by
  `parlo config`. `crates/parlo-cli/src/finish.rs` is the whole decision: the
  text is trimmed of trailing whitespace, sending takes the place of the space
  because a space before Enter is noise, and an empty dictation neither gains a
  space nor sends. Enter is delivered by the same per-platform code that types
  the text: `SendInput` on Windows, `xdotool key Return` on X11, `key code 36`
  on macOS, and a refusal that says the platform has no way to press a key. A
  password field is checked again before Enter, so a send can never fire into
  one. The reply from `/insert` carries `sent` and, when Enter was refused, the
  sentence that says why. Five unit tests hold the composition; the insertion
  itself is not run here, because it writes into whatever window is in front on
  this machine.

  Why not the reference's `auto_submit_key`: the reference lets the user pick
  between Enter and another chord. Parlo ships Enter only, and the note says so
  rather than pretending a choice exists.

### The five rows the reference had and Parlo did not

Filled in on 5 December 2026, each one a switch the person owns rather than a
behaviour guessed for them.

- Silence. `mute_playing` mutes the speakers for the length of a recording and
  puts them back exactly as they were, from one `Drop` guard, so a failure
  mid-dictation still restores what was there. `IAudioEndpointVolume` on Core
  Audio does the work on Windows, and the guard remembers both the mute flag
  and the level. Not proven here: whether the level really returns, because
  that needs speakers on this machine, so only the build is checked, and the
  other platforms keep a stub that does nothing rather than pretending.
- Hold against tap. `hold_threshold_ms` replaces the 250 ms constant the island
  used: a press shorter than the threshold is a tap. `tap_records` then decides
  whether a tap opens the panel and waits or starts recording, which the next
  press stops. The hook keeps the number in an atomic, so a change in the
  settings reaches a held key without a restart, and the hold thread no longer
  sends the panel back to ready when a tap has already started a dictation.
- Type or paste. `insert_mode` picks between typing the text key by key and
  copying it and sending the paste chord, which is the difference between a
  field that takes fast input and one that drops it. Polish and live text keep
  typing, because a paste would replace what is already there.
- Start hidden and autostart. The sign-in entry already existed; `start_hidden`
  reaches `parlo app`, so a window opened at sign-in opens away from the desk,
  and `GET/POST /autostart` lets the panel read and turn the entry without the
  terminal.
- Fillers. `fillers` holds up to 50 words or short phrases, up to 40 characters
  each and free of control characters, dropped from the final transcript by the
  rule that already drops `um` and `er`, and counted in the same
  `rule: "filler"` note, so cleanup stays honest about what it removed. An
  empty list changes nothing.

Why not the reference's chord list for sending: it lets a person pick Enter or
another chord. Parlo sends Enter only, as the note above says, and these five
rows do not add a second keyboard path.

## Open questions

- Whether a second dictation model may be demoted after a silent decode, and
  how to measure that without a download.
- How to verify insertion into the three common targets on Windows from the
  suite, not only by hand.
- Whether a second chord for `submit` earns its place; Enter covers chat boxes
  and command lines, and the reference's list of chords is longer than the
  cases seen here.
