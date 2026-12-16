# The app

Parlo opens as a window of its own. The window, `parlo-app`, is a thin native shell around a page that the `parlo` binary serves from `127.0.0.1`; there is no address bar because there is no browser, nothing is installed, and no account is involved.

## Start it

From a release, unzip the archive and double-click `parlo-app`, which is `parlo-app.exe` on Windows. The archive carries three things: `parlo`, the command line; `parlo-app`, the window; and a folder named `parlo-engine`, the self-contained translation engine with its libraries, about 900 MB once unpacked. The engine folder must stay next to the other two, because the window looks for it beside itself, and no Python is involved. From a terminal, `parlo app` opens the window, which has to sit beside `parlo`; without it the command says so instead of opening a page. Models are not in the archive: the Models panel downloads them on first use into `%APPDATA%\parlo\models` on Windows, `~/Library/Application Support/parlo/models` on macOS, or `$XDG_DATA_HOME/parlo/models` elsewhere, and `PARLO_MODELS_DIR` moves them. That first download is roughly 800 MB for dictation, plus about 1.9 GB when translation is enabled, so the first launch needs a network connection once, and everything works offline afterwards. The config file sits beside that folder.

To keep the release somewhere permanent, `parlo install` copies both programs and the engine folder into `%LOCALAPPDATA%\Programs\Parlo` on Windows, `~/Applications/Parlo` on macOS or `~/.local/opt/parlo` on Linux, and writes one menu entry that opens the window rather than a console. `--dir` installs somewhere else and `--no-shortcut` skips the entry. `parlo uninstall` removes both and keeps your models, because redownloading them on a whim is not a kindness; `--purge` removes them as well.

From a source checkout, double-click `scripts/parlo-app.cmd` on Windows, or run `scripts/parlo-app.sh` on Linux and macOS: the first run builds the programs, then every run opens the window. From a terminal the same thing is:

```bash
cargo build --release -p parlo-cli -p parlo-app
target/release/parlo-app
```

The window starts the server behind it and stops it on the way out, so no terminal has to stay open. Both programs have to be built, because the window looks for `parlo` beside itself.

The language pair and the recogniser are chosen inside the page. `parlo app --from en --to pt --stt whisper` writes those values to the config file and opens the window, which reads them at start.

## The window

`parlo-app` does one thing before the page appears: it starts `parlo serve` on a free loopback port with a fresh token, waits for the local server to answer `/health`, and only then loads the page with the token already in the address. The page, the endpoints and the behaviour described below are the whole app.

While the engine loads, the window shows a quiet starting screen with a pulsing mark. A cold start measured about 18 seconds on the reference machine, and the window waits up to four minutes before giving up, which leaves room for a first run that is still fetching models.

If the engine never answers, a failure screen replaces it: close Parlo and open it again, and if it repeats, the reason is in `parlo-app.log` and `parlo-engine.log` in the system temporary folder, `%TEMP%` on Windows.

Closing the window stops the engine. If the window's own process is killed outright, the engine sees the pipe to its parent close and exits by itself, so no copy is left holding a port.

The window needs the system webview: WebView2 on Windows, which Windows 10 and 11 already have through Edge, and WebKitGTK on Linux. It is not packaged as a `.msi` or a `.dmg` yet, so a release is still an archive that is unzipped and opened.

## What the screen does

The page is a single column built around the one thing you do most:

| Part of the screen | What happens |
|---|---|
| Top strip | The running version, and the update banner when a newer release exists, with the notes linked. |
| Record card | The large control at the centre with the input level inside it. Hold it to speak, or click once to start and again to stop; it pulses while it listens, and the clip goes to the local server. |
| Live toggle | Keeps listening instead of recording one clip, translating a window at a time and speaking each one in order. Details below. |
| Result card | The translated sentence, selectable so a name or a word can be copied, and the translated voice playing back under it. |
| Settings | Language pair and recogniser, loaded from the server and applied with one button. Changing either reloads the models. |
| Status group | The engine in use, how long the app has been running, and whether the microphone opened. |
| Models panel | One row per model with its size on disk or `Missing`, and a **Download models** button when something is absent. It never blocks the record card, the first run of a released archive starts here, and while the download runs the panel says it is working instead of looking stuck. |
| Dub panel | Drop a video or audio file on the page, or pick one, and the local server dubs it into the other language. The translated lines appear while it works and the new file downloads from the same panel. |

## Live mode

The `Live` toggle beside the record control turns the page into an interpreter that never stops listening. It cuts the microphone audio into windows of about 2.5 seconds, sends one window at a time to the local server, and plays each translated window in order, without ever overlapping the previous one. The translated sentences stack up in the page, so one that scrolled past can still be read, and toggling it off stops the microphone and the playback.

Every window costs its own 2.5 seconds plus the processing time published in [BENCHMARKS.md](BENCHMARKS.md), so the wait per sentence is about three seconds. Live mode cannot remove that window: it is how the recogniser knows a sentence ended. It refuses to start while a file is dubbing, and it needs the models installed, because there is nothing to translate with until they are there.

Live mode is not the way into a call. Neither a window nor a page can present itself as a microphone, so the practical route on Windows and macOS is a virtual cable with `parlo listen --play --speaker N`, described in the README.

## The Live section

The rail carries a **Live** section with three pages, each one talking to the local server instead of pretending:

- **Translate while speaking** keeps the same 2.5 second loop as the toggle above, from inside the app: it reads the pair from the settings, records a window, posts it to `/live/translate` and shows what was heard beside what was translated. If the pair has no translation model the page says which pair is missing instead of showing an empty box.
- **Virtual microphone** asks `/live/device` what this computer offers. On a machine with a virtual cable it names the device and the command that sends the translation into it, and the copy button copies that command; on a machine without one it says that Windows gives no program a microphone of its own without a signed driver, names the cable to install, and repeats that Parlo never installs a driver by itself.
- **Live captions** posts each window to `/live/captions` and paints the partial the recogniser is still holding, then replaces it with the finished phrase. The recogniser is the one chosen in Settings, so a streaming model shows words before the window ends and a windowed one shows them when the window is read.

The three pages name the recogniser in use under their controls, and every state line is either what is happening or the sentence that says what failed.

## The Voices section

The rail carries a **Voices** section (`Alt+0`) with four pages, filed under Create, that read the speech engine catalogue and ask it to speak:

- **Engines** lists every engine the build can read with, from `GET /voices/engines`: name, id, licence, the languages its voices read and the voices themselves, with the engine that is chosen marked and a filter over the four. **Use this engine** posts to `/voices/engines/select`, which writes the choice to the data folder, so the next session and the syntheses that follow read with it.
- **Voices** lists every installed voice the build can read with, from `GET /voices/catalogue`, grouped by language and drawn as rows instead of cards: a colour orb, the name, a descriptor anyone can read aloud (`Female · British English · Kokoro 82M`), a play button for the preview and **Use**, which becomes **In use** for the voice that will actually be read. The descriptor is derived from the voice id and the catalogue, never invented: Kokoro ids carry the accent and the speaker's gender, the Piper ids name their Portuguese variety, and anything unknown falls back to the language. Licence codes are not repeated on every row; each engine's licence lives in Engines and Settings ▸ Licences, together with the acceptance receipt. The page still marks the catalogue's `best` answer per language, so the voice in use is the one the server picks, not the first in a list. Presets kept beside the voices are created with `POST /voices/presets` and removed with `POST /voices/presets/delete`; a preset is a line in the data folder, not a copy of a model.
- **Synthesise** posts the text, the voice and the pace to `/voices/say`, which runs the engine, writes the WAV into the data folder and answers with its path, its duration and its size; the page plays the file back through `/voices/audio/<id>` and says which engine answered or, when the engine refuses, the sentence it gave.
- **History** reads `GET /voices/history`: the text, the engine, the voice, the duration, the moment and the path of every WAV still kept, newest first. **Clear the history** takes a second click and removes the lines and the files.

Each voice carries a plain colour orb and nothing else, so the list is read by
colour before the name: no glyph, no initials, a soft gradient with a single
highlight. Colour is never the only signal: the grouping, the written accent and
engine in the descriptor, and the **Best for …** badge carry the meaning. The
recommended voice is listed first inside its language and the voice in use is
marked.

**Hear it** asks `/v1/voices/<id>/preview`, which speaks one sentence in the
voice's own language: a Chinese voice reads Chinese, not an English line in a
Chinese accent. The first render of each voice is written to `previews/` in the
data folder and every later request answers from that file, so the second click is
immediate; the page also prefetches a card when the pointer or the keyboard focus
reaches it. On a round play button the busy state is a spinning icon only; the word **Hearing…** appears only where the button has room for it.

Each page loads when it is opened and not before, every state line says what is loading, what came back or what failed, and an engine that is not installed answers with the exact command the adapter would have run.

## The API section

The rail carries an **API** section with four pages, filed under Adjust, that describe and drive the local server:

- **Endpoints** lists every route the server answers, with method, path, whether it needs a token and what that part of the app is for. The list comes from the same route table the server tests check the router against, so a route added to the server without a row fails the suite instead of quietly missing from the page. The filter looks at path, group and method as you type.
- **Tokens** creates a named token for a script or another machine. The secret is shown once, with a copy button, and only its SHA-256 digest is kept; the list shows the name, the masked value, when it was created, when it was last used and how many requests it has opened. Revoke removes it and the next request that presents it answers 401. A token is accepted by the same gate as the token the window carries.
- **Requests** is the log the server writes while it answers: method, path, status, duration, which caller (the window's own token, a named token, a share PIN or nobody) and the request id. It fills as the app is used, the filter splits 2xx, 4xx and 5xx, and clear takes a second click.
- **Diagnostics** shows what the server reports about itself: version, port, uptime, the data folder, how many routes it answers, how many models are installed, what is in the queue, how many transcripts and log entries it holds, and how many tokens and requests exist. The test button sends a real `POST /api/ping`, prints the round trip in milliseconds, and the request shows up in Requests.

The requests page watches the server every three seconds while it is on screen and stops when the reader leaves the section.

## The Activity section

The rail carries an **Activity** section with four pages, filed under Review, that read the server instead of a story about it:

- **Downloads** lists every model the registry declares, its size and whether it is on this machine, and shows the download job the server is running with its stage, percentage and error. The start button submits the same `models` job the welcome screen submits, and the stop button cancels that job in the queue, so a download started here can be watched from anywhere and stopped without leaving the page.
- **Jobs** reads the queue: kind, title, state, stage, progress, when it started and the error that ended it. Anything queued or running can be stopped from here; a finished job keeps its result and its message.
- **Sessions** lists what Parlo heard and what it wrote, newest first, with the app or mode it came from, the pair, the duration and a second click to clear the list. Open shows the whole entry in the panel beside it, and the text can be copied back.
- **Errors** reads the crashes in the session log, each with the message the engine recorded and the file and line that saw it. Clear wipes the log on a second click; the log is the same one `/logs` reads, not a second copy.

The downloads and jobs pages watch the server every three seconds while they are on screen, and stop as soon as the reader leaves the section.

## Languages and the recogniser

The settings row offers the 24 languages that M2M100 answers, any pair between them, and 23 recognisers: **Parakeet**, the default, which measured faster and more accurate on this project's test audio; the **Whisper** sizes from tiny to large v3 turbo and the distilled large, for a machine that cannot spare the 670 MB or one that wants the most accurate ear; **Moonshine**, **SenseVoice**, sherpa-onnx Whisper and the four **streaming zipformers**; and `remote` for a recogniser on another machine. A language outside the 24 is refused with the pair named, before any audio is written, and a translation model the machine does not have is reported instead of a silent copy of the original.

That limit is about translation. Reading aloud and the voice catalogue are not tied to it: every language an installed voice covers is available in Read and in Voices, which on the reference machine is eight (English, Portuguese, Spanish, French, Italian, Japanese, Chinese and Hindi) through Kokoro 82M, plus the European and Brazilian Portuguese Piper voices.

Applying a change unloads the models and loads the new ones, which takes about twenty seconds on the reference machine, and the page says so while it happens rather than looking frozen. Everything else on the screen keeps working through the wait.

The same choice from a terminal, without opening the page:

```bash
parlo config --from en --to pt --stt whisper
```

## The dictation shortcut

The island opens and closes on **Ctrl+Alt+D**. To use other keys, write them once and restart Parlo:

```
parlo config --shortcut "Ctrl+Alt+Shift+D"
```

The island settles at the bottom of the monitor where the cursor is, so on a two-screen desk it follows the screen you are working on instead of the middle of another one. The key has two gestures: a tap opens the island with its choices, and holding it starts the dictation at once, with the microphone open from the moment the key goes down, so the first word is not lost. The recognised words are shown as you speak, and the final sentence is written once into the window you were typing in when you stop; with Polish on, that sentence is the cleaned one. The island also takes a typed request: the field beside **Start** sends what you type through the same path as your voice, so a sentence you would rather not say out loud, or a request to the AI writer, is typed and not spoken. You never press Ctrl+V: the island restores the target and writes the text itself. If Windows refuses the target, the island says why.

Three shortcuts live beside each other: the dictation key, `Ctrl+Alt+Shift+D` for hands free and `Ctrl+Alt+C` for captions. Each can be typed in its settings row, which validates it, refuses a combination another of the three already uses, refuses one Windows reports as taken by another program, and stores it. Ctrl, Alt, Shift or Win plus a letter, a digit, a function key or Space is accepted, and a bare key is refused because a global shortcut without a modifier would swallow typing everywhere. The new keys are registered the next time the window starts; until then the old ones still work, and the window log names whatever it registered, including the case where another program already owns the combination.

## Start at login

A dictation shortcut is only useful while Parlo is running, so the tray carries **Start at login** above Quit, and the same switch exists as `parlo autostart on`, `off` or `status`. It registers the program that ran the command, which is the window when it sits beside `parlo`, and the window opens hidden in that mode so signing in does not throw a panel over the desktop. `parlo doctor` prints the entry and where it points, which is also the quickest way to notice an entry left over from an older install folder.

On Windows the entry is one value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`; on macOS it is a launch agent in `~/Library/LaunchAgents`; on Linux a `.desktop` file in `~/.config/autostart`. Each one can be removed by the same command or by hand, and none of them needs administrator rights.

## What dictation leaves out

People correct themselves while they talk, and the dictated text should be the sentence they meant rather than every word they said. Three modes decide how much of that is done, and the engine takes one of them from `PARLO_CASCADE_CLEAN`: `original` writes what the recogniser heard, `light` is the default and removes self-corrections, abandoned sentence starts, hesitations and accidental repetitions, and `intelligent` adds tidier spacing and a capital letter at the start.

A correction is applied when the words after «quer dizer», «afinal», «não, espera», «ou melhor» or «corrigindo» replace what came before: «Quero comprar 2 bilhetes para o cinema, quer dizer, 3 bilhetes para o cinema» becomes «Quero comprar 3 bilhetes para o cinema». When the second half adds something instead of replacing it, as in «Gosto de cinema, quer dizer, gosto especialmente de filmes de ficção científica», both halves stay and only the marker goes, because dropping an idea is worse than leaving a hesitation. The sentence that was heard is always kept beside the cleaned one, so nothing is destroyed, and `original` brings all of it back.

The cleanup runs on text alone, after recognition and before anything is inserted: no model, no network, microseconds. It only knows the markers it was taught, in both supported languages, so a correction said without a marker ("two tickets… three tickets") is left alone.

After cleanup, one last step belongs to the user: an executable at `hooks/transcription` in Parlo's data folder rewrites the text in the final moment before it is pasted. It receives the cleaned text on its standard input and its standard output is what gets pasted, with one trailing newline removed; empty output pastes nothing, and a hook that is missing, fails or runs longer than thirty seconds leaves the original text standing. It is the place for things Parlo should not guess at, like script conversion for a language's own orthography or a personal formatting rule.

## Dub a file

The dub panel is for recordings, not for a call: drop a video or an audio file on the page, choose the target language, and press the dubbing control. The request goes to the local server on `127.0.0.1`, which runs the same offline pipeline as `parlo dub`, so the file never leaves the machine. It takes minutes on a long file, the panel keeps counting while it works, and the finished media and its `.srt` download from the page when it ends.

`ffmpeg` and `ffprobe` must be on `PATH`, and the models must be installed; the panel says so instead of failing halfway. What file mode can and cannot do, with measured numbers: [DUB.md](DUB.md).

## Read text aloud

**Read** (`#/read`) is the short path from text to sound: paste a paragraph, a
page or a script, pick an installed voice, and press **Read it**. The voice list
is grouped by language, puts the current language first, and marks the voice the
engine recommends for that language; **Pace** changes the speed, and **Download**
saves the WAV. Ctrl and Enter reads without reaching for the mouse.

Tags in square brackets direct the voice and are never spoken: `[pause]`,
`[louder]`, `[quieter]`, `[whispering]`, `[excited]`, `[slow]`. Each engine
degrades the tag it cannot express instead of failing, so the same script reads
on Piper, Kokoro and Chatterbox. Everything is rendered and played on this
machine: the text and the audio never leave it.

## The command palette

Ctrl and K opens the palette from anywhere. It lists what can be done, not just
where to go: **Read what I copied** speaks the clipboard with the current voice,
**Open Read with what I copied** carries that text into Read, and **Start a
dictation** and **Dub a file** open their pages. Navigation follows, with the
deep pages (Cloning, Workbench, Clips, Settings) that really exist. Arrows move,
Enter runs, Esc closes, and the input keeps its caret. When the browser refuses
to read the clipboard, the palette asks for Ctrl and V and takes the text from
that paste; an empty clipboard says so instead of failing quietly.

## Updates

Releases are tags `vX.Y.Z`, and only a tagged release reaches a user: nothing is published per commit, so the version in the banner is a release and never a change that happened to land on `main`.

The interface checks the latest published release when it starts and shows a slim banner with its version and a link to the notes. The same banner carries an **Install update** button: it asks the local server, which downloads the build, stages it and replaces the `parlo` binary a couple of seconds after the engine stops. Nothing is installed without that click, and nothing has to be uninstalled either.

That replacement is not silent, to be plain about it: the window loses its connection to the server on purpose, so close Parlo and open it again and the new version runs. The window program itself is not replaced by that button yet, only the binary behind the page, so a change to the interface arrives without a reinstall while a change to the window needs the newer archive.

To install that update over the running copy, without uninstalling anything:

```bash
parlo update --check
parlo update
```

The check prints the version it found. The update verifies the downloaded archive against the selected release's SHA-256 before extraction, then schedules replacement of the CLI binary after it exits. The updater does not replace the window or engine and does not create a rollback copy. Install the full archive over the existing installation to update all components.

## First run

The welcome screen starts with a voice, not a form: **Hear Parlo now** offers
one sample sentence per language (the language of the computer, the one Parlo
is configured for, and English), read by the best voice already installed. The
button says **Reading…** while the engine wakes, the line under it names the
voice that is speaking, and a missing voice or a failed render is a sentence
with a link to Models instead of a dead button. **Skip setup** stays in the
header, so the audition never gates the setup.

A released archive starts with no models. The page opens on a four-step guide: your name, the language pair, the microphone, and one sentence you say and watch appear. Every step can be skipped, and the guide does not return once it finishes. Then the record card says the microphone is ready, and the Models panel lists what is missing with one **Download models** button: about 800 MB into the user data folder, or about 2.7 GB with translation, once, after which the machine can be offline for good. No other program needs to be installed, and in local mode nothing is uploaded.

If dubbing is what you came for, `ffmpeg` must also be on `PATH`; the dub panel says so in a sentence instead of failing halfway through a file.

## Privacy

The page talks to two places only: the local server on `127.0.0.1`, and the GitHub releases API for the update check. Your audio goes to the local server and nowhere else. Nothing is uploaded, there is no telemetry, and no account is involved.

## Limitations

- Windows is the only platform validated end to end so far, the window included; macOS and Linux are compiled and tested by CI, but `parlo-app` has not been run there.
- Translation and dubbing cover the 24 languages M2M100 answers, any pair between them. Only Portuguese to English and English to French were measured, and both cut the Portuguese sentence short; no other pair is claimed. Reading aloud covers the languages your installed voices cover.
- Machine translation quality, not human quality.
- The first translation arrives a few seconds after you start speaking, and live mode keeps that wait for every window.
- Live translation exists in the page, but a call app still sees the system microphone: routing the translated voice into Zoom, Meet or Teams needs the virtual cable today, and the Live › Virtual microphone page names the cable it finds and the command that uses it.

## Home

Home opens with a time-of-day greeting, the search box, and three illustrated
creation cards (read aloud, dictate anywhere, clone a voice), followed by quick
links to the tools and a two-column area: recent activity on the left, and on the
right the voice currently in use with its play button, plus the checklist below.

### First steps on Home

Home carries a **First steps** checklist until the three things that make the
product real have happened: the setup is finished or skipped, a sentence has
been read in Read, and a voice of your own has a sample saved. Each line marks
itself from the real state (the onboarding answer, a local receipt written when
a read succeeds, the voice profiles), so it survives a reload and cannot be
ticked by hand. The panel disappears when all three are done.

## The first run

A first launch is answered by `GET /onboarding`, not by guessing from installed files: the state lives in `onboarding.json` beside the settings, so a skip can be resumed and a reset can start the questions again. Five features are offered -- dictation, read aloud, translate, meetings and cloning -- and each one lists the models it needs, whether they are installed, and the licence that gates it.

Only the chosen features' units reach the installer: dictation asks for `recognition` and `whisper-tiny`, read aloud for `voice`, translation for the two translation models. `POST /onboarding/start` queues that subset as a job; the sheet polls `GET /onboarding` for the job's progress and the per-model ticks, so a slow or stopped download says which model is missing instead of spinning.

A feature whose engine is non commercial (cloning, `xtts`) answers `409` with the terms. The sheet shows them with **Accept and turn it on** and **Decline**. Accepting writes the receipt through the same route the Engines page uses and turns the engine on; declining removes the feature and leaves the rest of the setup running. Skipping the whole sheet leaves a banner on Home naming what is still missing.
