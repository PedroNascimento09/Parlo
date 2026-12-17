<p align="center">
  <img src="assets/parlo-banner.png" width="760" alt="Parlo">
</p>

<p align="center">
  <b>Speech becomes text on your own computer.</b><br>
  Hold a key and speak; the sentence is typed into the window you were using, at the cursor.<br>
  No account, no telemetry, no audio uploaded.
</p>

<p align="center">
  <a href="https://github.com/PedroNascimento09/Parlo/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/PedroNascimento09/Parlo?style=flat-square&color=121213"></a>
  <a href="https://github.com/PedroNascimento09/Parlo/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/PedroNascimento09/Parlo/ci.yml?style=flat-square"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-AGPL--3.0-121213?style=flat-square"></a>
</p>

Parlo is dictation for your own computer. Hold one key, speak, let go, and the sentence is typed into whatever you were writing in. The recogniser runs on the machine, from a model downloaded once, and no audio is uploaded.

It also translates what you say, shows captions, keeps a meeting and dubs a file. Those are extra keys on the same offline engine, not the reason to install it. Typing into other applications has not been validated end to end on Windows yet; macOS and Linux build from the same source.

<p align="center">
  <img src="docs/screenshots/home.png" width="760" alt="Parlo home: Start dictation, Read text aloud and Translate a sentence, with the engine, microphone and last line below">
</p>

## Install

**Windows**, in PowerShell:

```powershell
irm https://github.com/PedroNascimento09/Parlo/raw/main/scripts/install.ps1|iex
```

Or [download Parlo-Setup.exe](https://github.com/PedroNascimento09/Parlo/releases/latest/download/Parlo-Setup.exe) and double-click it. Either way Parlo lands in `%LOCALAPPDATA%\Programs\Parlo`, adds a Start menu entry and opens the window.

**macOS and Linux:**

```bash
curl -fsSL https://github.com/PedroNascimento09/Parlo/raw/main/scripts/install.sh|bash
```

The build is unsigned, so Windows may show **Windows protected your PC** once: choose **More info**, then **Run anyway**. [Check the download](#check-the-download) shows how to confirm the file before you run it.

The installer carries the programs, not the models. Each model is named with its size before anything moves, and the default recogniser is about 670 MB, so the first dictation download is about 800 MB; translation adds about 1.9 GB when you enable it. That download happens once. `parlo install` and `parlo uninstall` do the same from a terminal, and uninstall keeps your models unless you pass `--purge`. `parlo models verify` hashes what is on disk and compares it with the receipt taken the first time each file was seen, so a truncated download is named rather than used.

Updates arrive inside the app, with the release notes beside the button, and a version is always a tagged release, never a commit.

Package managers (winget, Homebrew, AUR, Snap, DEB, AppImage, Nix and Docker) have manifests under [packaging](packaging/README.md). Each channel is marked Partial there: the manifest is checked against the release workflow, but no install has been run end to end from this machine, so treat it as a recipe that may need a fix before it works.

## First run

Open Parlo and the Models panel lists what is missing. Press **Download models** once. The first start takes about twenty seconds while the engine loads, and the window says so rather than looking stuck.

When the first sentence is written, turn on **Start at login** in the tray or run `parlo autostart on`: the shortcut then works from the moment you sign in, without opening Parlo by hand.

## What you can do

| Task | What happens |
|---|---|
| Dictate | `Ctrl+Alt+D` opens the bar. Speak, and when you let go the sentence is typed into the window you were in, at the cursor, while that window is still in front. If the window moved, Parlo puts the sentence on the clipboard instead and says so. Use Review dictation in the tray menu to focus and review the full result, then press Ctrl+Enter to copy it. Copy dictation in the tray copies it directly. `Ctrl+Alt+Shift+D` keeps listening without holding a key. |
| Ask for the words | With the AI writer on, what you say is a request and not a transcript: "make this formal", "reply to this", "summarise this page". A local model (Qwen3 4B or Gemma 4 E4B) writes the answer and it lands where you were writing. It reads the app in front, the selection and the clipboard, and it can read the window, press safe controls, type, press Tab and scroll. Anything that sends, deletes, pays or confirms waits for your **Confirm**, with a box drawn around the control first. Nothing leaves the machine, and nothing is spoken: the answer is text on the screen. |
| Read while you speak | Live text shows your speech and the translation in two columns, in windows of about 2.5 seconds. `Ctrl+Alt+C` puts the same stream in a thin caption bar over a call or a video. |
| Keep a meeting | Press `Ctrl+Alt+Shift+M` in any program and a thin pad opens on the right edge of the screen: one **Start meeting** button, then every line lands under it with a time and a speaker while you keep working. Hide the pad with the same key and the transcript keeps growing; **Stop** ends it and opens the meeting in Parlo. There the meeting is one page — what was agreed, who spoke, the whole conversation — with a chat to ask it anything and an answer that points at the line it came from. |
| Dub a file | Drop a video or audio file and get the same content in the other language, with subtitles synced to the original. The original background can stay under the new voice. |
| Hear the sentence | The translated sentence is read aloud in a local voice for the language it was translated into, in the same window. |
| Batch | Drop a folder of files and Parlo reads each one, one after another, and writes a report and subtitles when the run ends. |
| Stories | Paste a text or drop a book and Parlo splits it into chapters, reads each one with the voice you chose, and keeps the audio in the library. |
| Teach it names | A local vocabulary fixes the names the recogniser keeps missing, one word at a time, before any model reads the sentence. The history keeps what was said, what was written and the program it landed in, and one click puts a line back on the clipboard. |

## The window

The window is for setup and review. Daily use happens through the shortcut, the bar and the tray.

- **Home** shows whether it is ready, which engine and model it found, whether the microphone opened, and the last sentence with the program it landed in.
- **Meetings** keeps recordings, transcripts and speakers.
- **Dictation** writes what you said, and drops the recogniser's loops before the text lands: a word said six times in a row becomes one, and a repeated syllable stops at one copy.
- **Power** keeps Parlo light. With the window in front the models stay warm. Behind another window, a model unused for three minutes leaves memory, but the speech voice loads in the background after fifteen seconds of stillness, so coming back finds it ready. Hover or focus warms before the first click, and the voice and the models load at once. Five minutes without input, and memory is emptied and one speech engine stays at most; the next sentence loads what it needs. Settings, Data, Power shows what is in memory and frees it on a click, and [POWER.md](docs/POWER.md) has the numbers.
- **The menu** is a narrow rail with four primary destinations — Home, Text to speech, Dictate and Settings — and everything else (Meetings, Translation, Voices, Voice Creation, Library, Dubbing, Dialogue, Audiobooks, Activity, Models) under **More**. Groups fold with the arrow beside their name, a path line above the page says where you are, and the arrow at the bottom of the rail hides the menu (Alt+B brings it back).
- **Translation packs** in Settings › Models › Library list one row per direction, each saying which language it turns into which, and the tab has a language picker: Opus-MT is Helsinki-NLP's open translator, run on this machine.
- **Voice** is its own section: your voices, compare, packs and pronunciation, each a page of its own.
- **Insights** counts the words you dictated, the minutes spoken and where the text landed.
- **Library** sits after Voice Creation and opens on a shelf of six cards: Lines, Clips, Books, Dubs, Meetings and Projects. Each card says how many it holds and when the newest one arrived, and a strip of chips opens any of them. Lines keeps the filters, Clips plays the audio, Books shows the covers, Dubs lists the files, Meetings lists the talks, and Projects counts the lines in each folder. A Recent list pulls the last six items from every section into one place, and an empty library says what fills it.
- **Settings** is five groups: Appearance; Dictation (Mic, Dictation, Text, Words, Pronunciation, Style, Voice, Sound); Models (Setup, Intelligence, Engines & packs); This app (Startup, Data, Keys, API, Privacy, About); and Rules (Licences, Credits, Updates). **Voice** records a 10 to 30 second sample, seals it with your Windows account if you ask, plays it back, exports it marked as synthetic, or deletes it with the profile.

The tray lists the three modes above a separator and the sections below it, and a left click opens the bar. First-run setup is six steps: what Parlo does, the three things it does offline, privacy, a hardware check that recommends a mode, picking that mode, and installing it. One **Skip setup** leaves all six at once, and setup does not return once finished; the writing style and the shortcut wait in Settings.

## Shortcuts

| Keys | What happens |
|---|---|
| `Ctrl+Alt+D` | Opens the bar and types the sentence into the window you were in, at the cursor |
| `Ctrl+Alt+Shift+D` | Keeps listening without holding any key |
| `Ctrl+Alt+C` | Opens or closes captions |
| `Ctrl+Alt+Z` | Removes the text Parlo typed last, while that window is still in front |
| `Escape` | Discards the phrase, or stops live text, captions or a meeting in progress |
| `Ctrl+Alt+Shift+M` | Opens the meeting pad over any program, and hides it again |

The dictation, hands-free and captions shortcuts can be changed in Settings. An optional global copy shortcut is disabled until you choose one. Parlo does not check whether another program already uses a combination before you save it. Global shortcuts are available on Windows only.

## From the terminal

The same engine answers on the command line, for scripts and for a machine without a window:

```bash
parlo dictate                      # one phrase to the clipboard
parlo listen --play --speaker 3    # the microphone, translated into another output
parlo dub talk.mp4 --srt talk.srt  # a dubbed file and its subtitles
parlo doctor                       # whether capture and engine are healthy
parlo diagnostics                  # one file to attach to a report, with no audio and no text
```

The local API is documented in [docs/API.md](docs/API.md), and every command is listed in `parlo --help`.

## Measured

Windows 11, 12-core CPU, no GPU, recogniser on 4 threads. Conditions and every raw line are in [docs/BENCHMARKS.md](docs/BENCHMARKS.md).

| What | Result |
|---|---|
| Dictation, end of audio to text | **375 ms** median on a 5 s clip, with silence trimmed |
| Live segment, recognition to voice | **420.7 ms** mean, 485 ms p95 over a 30 minute soak on the reference machine; the current end to end run through a different translation stage costs **699 ms** mean — the two are not a before and after |
| Captions, speech to screen | **about 1.6 s** in a 1.2 s window |
| Streaming, first partial to finished sentence | **849 ms** to **3,355 ms** |
| Recogniser, real-time factor | **0.113** |
| Recognition, 20 European Portuguese sentences | **0.24** word error rate |

No cloud provider number is published here, because none was measured with a real key.

## Privacy

Local mode makes no network call. Audio is not written to disk unless you pass an output path. The local API listens on loopback and uses a token the window generates at each start. The update check is the only call Parlo makes on its own, and it carries no audio and no identifier. A cloud provider is contacted only when you enable it, with your own key, over HTTPS or loopback. History, meetings, vocabulary, voice samples and the pending dictation recovery stay in your per-user data folder. Recovery text is sealed with Windows account protection on Windows until discarded or a new dictation starts after copying; its Discard button removes the pending record. Filesystem backups may retain copies. No font, script or image loads from a CDN. [docs/PRIVACY.md](docs/PRIVACY.md) shows how to check this, command by command.

## Where Parlo stands

- Beta. The build is unsigned, there is no signed `.msi`, `.dmg` or `.deb`, and SmartScreen may warn once.
- The current dictation flow has not been validated end to end on Windows. macOS and Linux are compiled and tested by CI, but the window has not been opened there.
- The dictation shortcut exists on Windows only. Insertion types into the window captured when the dictation started, only while that window is still in front; otherwise the text goes to the clipboard. Parlo's undo sends one backspace per character of the last dictation into the window you were writing in, while it is still in front; it cannot see the cursor, so if you typed or moved in that window after dictating, check the field after undoing.
- Translation uses one multilingual model instead of one pack per pair: M2M100 418M (MIT, commercial use allowed) answers any two of 100 languages, NLLB-200 distilled 600M (non commercial) waits behind its terms, and Opus-MT many-to-English is library only. The app offers 24 languages; anything outside them is refused with the pair named. Measured here on 9 December 2026, only Portuguese to English and English to French were run, and every model cut the Portuguese sentence short: `docs/LANGUAGES.md` carries the output and the limits. No pair outside those two is claimed.
- Dictation has been tested with the author's recordings, not with a panel of other speakers.
- The AI writer's screen actions are Windows only, act in the window the dictation started in, and have no measured success rate for a screen task yet. They read the accessibility tree, never a screenshot, so a canvas, a game or a remote desktop shows them little or nothing. Parlo does not move the mouse, open apps or switch windows, and the only keys it presses are Tab, Shift+Tab, the arrows, Page Up, Page Down, Home, End and Backspace.
- Meetings and captions read the microphone, not another app's audio, so routing the translation into a call still needs a virtual cable.
- Read-aloud picks the installed voice with the best fit for the language and the machine: Phonon 31M first for English (Apache-2.0, 64 MB of q8 weights, seven catalog voices, 0.29 to 0.40 real time on a processor in `docs/BENCHMARKS.md`), then Supertonic-3 (31 languages), then Zonos3-Mini (emotion, cloning, 43 languages), Qwen3, Kokoro, Chatterbox, Supertonic, MOSS-v15, MeloTTS, Dia, CSM, Kitten, OuteTTS, MBROLA, Pocket, sherpa-onnx and Piper last. Phonon 31M reads English only, so other languages skip it; a non commercial engine is used only after its terms are accepted. European Portuguese keeps Zonos3 and Qwen3 first and puts Piper ahead of Pocket, because Pocket TTS reads Portuguese with a Brazilian accent and Phonon reads English only. Every installed engine stays selectable in Voices, so a person can switch at any time. Read-back word error with Kokoro is 0.000 in English, 0.026 in Spanish, 0.033 in Italian, 0.163 in French and 0.064 in Brazilian Portuguese on this project's fixed sentences, at 1.3 to 1.6 times real time on a CPU (`docs/BENCHMARKS.md`); the Phonon figures cover speed only. **No listener panel has judged any of these voices yet.** Voice cloning from a sample exists behind its own switch (see [Cloning](docs/CLONING.md)), but cloned voice quality has not been measured with a listener panel yet.

## Check the download

Every release ships `SHA256SUMS.txt` and a build provenance record naming the workflow, commit and repository that built it.

```bat
certutil -hashfile Parlo-Setup.exe SHA256
```

Compare the result with the `Parlo-Setup.exe` line in `SHA256SUMS.txt`. With the GitHub CLI logged in, this also checks where the file came from:

```bash
gh attestation verify Parlo-Setup.exe --repo PedroNascimento09/Parlo
```

Neither check replaces code signing, which this build does not have yet. [Windows code-signing reality](docs/WINDOWS_SIGNING_REALITY.md) explains the situation in full.

## Documentation

- [Start here](docs/START.md) walks from a fresh computer to a first dictated sentence.
- [App guide](docs/APP.md) covers the window, the bar, live mode and dubbing.
- [Architecture](docs/ARCHITECTURE.md) and [engines](docs/ENGINES.md) describe how the pieces fit.
- [Models](docs/MODEL_MANAGER.md), [model policy](docs/MODEL_POLICY.md) and [languages](docs/LANGUAGES.md) cover what runs, what it costs and what ships.
- [Voices](docs/VOICES.md) maps every Parlo voice name to the speaker inside its pack and the licence behind it.
- [Cloning](docs/CLONING.md) is the one page on reading a text in your own voice, the two engines and what their licences allow.
- [Benchmarks](docs/BENCHMARKS.md), [dubbing](docs/DUB.md) and [privacy](docs/PRIVACY.md) carry the numbers and the checks.
- [Install](docs/INSTALL.md) has the archive, the Windows script without an installer, and building from source.
- [Troubleshooting](docs/TROUBLESHOOTING.md) and [changelog](CHANGELOG.md) answer the rest.

## Community

- [Contributing](CONTRIBUTING.md) and [governance](GOVERNANCE.md) describe how changes land.
- [Security policy](SECURITY.md) says how to report a vulnerability, and [support](SUPPORT.md) where to ask for help.
- [Code of conduct](CODE_OF_CONDUCT.md) applies to every space this project uses.
- If Parlo earns a place on your machine, starring the repository is the simplest way to help other people find it.

## License

The code is **AGPL-3.0-only**: if you run a modified Parlo as a network service, you offer its source to the people using that service. Model weights keep the terms of their own publishers: Parakeet is CC-BY-4.0, the OPUS-MT packages are CC BY 4.0, and the optional speech engines are installed separately and never embedded in an archive: Piper is GPL-3.0-or-later, sherpa-onnx is Apache-2.0 with MIT voices and GPL-3.0 espeak-ng data, Phonon 31M is Apache-2.0 weights with an MIT and Apache-2.0 runtime, Kokoro 82M is Apache-2.0 weights with an MIT runtime and GPL-3.0 espeak-ng phonemes, and Chatterbox is MIT weights and code behind `PARLO_TTS_EXPRESSIVE`, with the BSD-3 torch stack beside it. [LICENSES.md](LICENSES.md) is the index and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) carries the notices.
