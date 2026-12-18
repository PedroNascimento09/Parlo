# Parlo

Parlo is a local voice studio for your own computer. Read any text aloud in a natural voice, clone a voice from a sample, translate, dub a file, keep a meeting, turn a book into chapters of audio, and live-translate or caption speech. Everything runs on the machine with downloaded models: no account, no telemetry and no audio uploaded.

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

The build is unsigned, so Windows may show **Windows protected your PC** once: choose **More info**, then **Run anyway**.

The installer carries the programs, not the models. Models are named with their size before anything moves and are downloaded once from the Models panel or when a feature is used. `parlo install` and `parlo uninstall` do the same from a terminal, and uninstall keeps your models unless you pass `--purge`. `parlo models verify` hashes what is on disk and compares it with the receipt taken the first time each file was seen.

Updates arrive inside the app, with the release notes beside the button, and a version is always a tagged release, never a commit.

## What you can do

| Task | What happens |
|---|---|
| Read text aloud | Paste or type a sentence and hear it in a local voice for its language. Voices are chosen automatically for the language and machine, and every installed voice can be picked in Voices. |
| Clone a voice | Keep a voice from a short recording, with its consent record on this computer. Voice cloning is available behind its own switch. |
| Translate | Translate speech and text between languages with local models. The app offers 24 languages; a pair outside them is refused with the reason. |
| Dub a file | Drop a video or audio file and get the same content in another language, with subtitles synced to the original. The original background can stay under the new voice. |
| Live translation and captions | Show speech and its translation in two columns, or put the same stream in a thin caption bar over a call or a video. |
| Dialogue | Give two or more voices turns in a script and render the whole scene to audio. |
| Stories and audiobooks | Paste text or drop a book and Parlo splits it into chapters, reads each one with the chosen voice and keeps the audio in the library. |
| Meetings | Import a recording or a transcript, give it titles and speakers, read the whole conversation, ask questions about it and export it. |
| Batch | Drop a folder of files and Parlo processes each one in a row and writes a report and subtitles when the run ends. |
| Library and history | Keep the voices, clips, books, dubs and meetings created here, with favourites and history for each shelf. |

## The window

The window is for setup, review and creating voice work.

- **Home** shows whether the engine is ready, which models it found and the last work created.
- **Text to speech** reads text aloud and keeps the result in the library.
- **Voices** and **Voice Creation** list installed voices, packs and cloning engines.
- **Translation**, **Dubbing**, **Dialogue**, **Audiobooks** and **Meetings** hold their own pages and history.
- **Insights** and **Activity** keep the requests the server answered, with caller, status and duration.
- **Settings** covers models, engines, voices, API tokens, updates, appearance and data retention.

## Privacy

Local mode makes no network call. Audio is processed on the computer and is not uploaded. The update check is the only call Parlo makes on its own, and it carries no audio and no identifier. A cloud provider is contacted only when you enable it, with your own key, over HTTPS or loopback. Meetings, voice samples, library items and history stay in your per-user data folder. No font, script or image loads from a CDN. [docs/PRIVACY.md](docs/PRIVACY.md) shows how to check this, command by command.

## Where Parlo stands

- Beta. The build is unsigned, there is no signed `.msi`, `.dmg` or `.deb`, and SmartScreen may warn once.
- macOS and Linux build from the same source and are tested by CI; the window has not been opened there by the maintainer.
- Translation uses one multilingual model instead of one pack per pair: M2M100 418M (MIT, commercial use allowed) answers any two of 100 languages, NLLB-200 distilled 600M (non commercial) waits behind its terms, and Opus-MT many-to-English is library only. The app offers 24 languages; only Portuguese to English and English to French were measured here. `docs/LANGUAGES.md` carries the output and the limits.
- Read-aloud picks the installed voice with the best fit for the language and machine. Every installed engine stays selectable in Voices. **No listener panel has judged these voices yet.** Voice cloning quality has not been measured with a listener panel yet.
- Meetings and captions read the microphone, not another app's audio, so routing translation into a call still needs a virtual cable.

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

- [App guide](docs/APP.md) covers the window, voices, translation, dubbing, stories and meetings.
- [Architecture](docs/ARCHITECTURE.md) and [engines](docs/ENGINES.md) describe how the pieces fit.
- [Models](docs/MODEL_MANAGER.md), [model policy](docs/MODEL_POLICY.md) and [languages](docs/LANGUAGES.md) cover what runs, what it costs and what ships.
- [Voices](docs/VOICES.md) maps every Parlo voice name to the speaker inside its pack and the licence behind it.
- [Cloning](docs/CLONING.md) covers reading text in your own voice and what the licences allow.
- [Benchmarks](docs/BENCHMARKS.md), [dubbing](docs/DUB.md) and [privacy](docs/PRIVACY.md) carry the numbers and the checks.
- [Install](docs/INSTALL.md) has the archive, the Windows script without an installer, and building from source.
- [Troubleshooting](docs/TROUBLESHOOTING.md) and [changelog](CHANGELOG.md) answer the rest.

## Community

Issues and feature requests are welcome on [GitHub](https://github.com/PedroNascimento09/Parlo/issues). Parlo is licensed under [AGPL-3.0](LICENSE); third-party notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
