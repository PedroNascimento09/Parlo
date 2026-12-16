# Install Parlo

Parlo is one folder and one program. Nothing is installed system-wide, no administrator password is needed, and no account exists to create.

## Windows, easiest first

1. Open the [latest release](https://github.com/PedroNascimento09/Parlo/releases/latest).
2. Download `Parlo-<version>-Setup.exe` and double-click it.
3. If Windows says *Windows protected your PC*, choose **More info**, then **Run anyway**. The build is unsigned, so this appears once.
4. The Parlo window opens with its own design and one sentence about what the program does. Press **Install Parlo**, watch the line fill as it downloads and unpacks, then **Open Parlo**.

It installs into `%LOCALAPPDATA%\Programs\Parlo` for your user alone, adds **Parlo** to the Start menu, and puts an entry in *Apps and Features* with the Parlo icon and the version, so removing it later is the ordinary Windows way. Two optional tick boxes add a Desktop shortcut and starting Parlo with Windows; both are off unless you ask. No administrator password is asked and nothing runs in a console.

## Windows, from the terminal

1. Press **Start**, type `PowerShell`, press **Enter**.
2. Paste this line and press **Enter**:

```powershell
irm https://github.com/PedroNascimento09/Parlo/raw/main/scripts/install.ps1|iex
```

3. When it finishes, **Parlo** is in the Start menu. Open it, press **Download models** in the Models panel, and wait once.

That is the whole installation. The script downloads the Windows archive straight from the latest release with `curl`, unpacks it into `%LOCALAPPDATA%\Programs\Parlo` and adds the Start menu entry. To read it before running it, open [scripts/install.ps1](../scripts/install.ps1); it downloads and unpacks, nothing else.

## A model that asks for a Hugging Face token

Two of the models Parlo offers are gated by their publisher: pyannote 3.1 for
Diarisation and CSM-1B for Read aloud. They need a free Hugging Face account and
a read token. The steps are:

1. Accept the model card on huggingface.co with your account.
2. Create a read token at huggingface.co/settings/tokens.
3. Paste it in **Settings**, **Licences**, **Hugging Face** and press **Save
token**.
4. Press **Download** on the model row.

[Hugging Face access](HUGGINGFACE.md) walks through each step, shows every card
that has to be accepted, and explains each error the download can print.

Measured on the reference machine (Windows 11, no administrator rights): the installer is **44.8 MB** and installs **175 MB**; a silent install took **19 seconds**, and the window does the same work with a progress bar. The earlier **37 seconds** figure was measured when the package was 220 MB, so it is now a fifth of the bytes. No terminal stays open, nothing is installed system-wide, and **Apps and Features** removes it.

The wait people notice is afterwards, on the first start: about **800 MB of models** for dictation, plus about **1.9 GB** if you add translation, once, from the Models panel.

## Windows, without a terminal

1. Open the [latest release](https://github.com/PedroNascimento09/Parlo/releases/latest).
2. Download `parlo-windows-x86_64.zip`.
3. Right-click the file, **Extract All**, and open the folder it creates.
4. Double-click `parlo-app`. If Windows says *Windows protected your PC*, choose **More info**, then **Run anyway**. The archive is not signed, so that warning appears once.
5. Keep the folder where it is: the translation engine lives beside the program. To move it somewhere permanent, use `parlo install` from that folder, which copies it to `%LOCALAPPDATA%\Programs\Parlo` and adds the Start menu entry.

## macOS

```bash
curl -fsSL https://github.com/PedroNascimento09/Parlo/raw/main/scripts/install.sh|bash
```

The published build is for Apple silicon. It lands in `~/Applications/Parlo`, and `parlo-app` is linked into `~/.local/bin`. Without the terminal: download `parlo-macos-aarch64.tar.gz`, unpack it with a double-click, and open `parlo-app`; macOS may ask for confirmation the first time because the build is unsigned.

## Linux

```bash
curl -fsSL https://github.com/PedroNascimento09/Parlo/raw/main/scripts/install.sh|bash
```

It unpacks into `~/.local/opt/parlo` and links `parlo-app` into `~/.local/bin`, so the window opens from any terminal. The window needs WebKitGTK, which most desktops already have; on a minimal system install `libwebkit2gtk-4.1-0`.

## The first run

The archive carries the programs, not the models. The window opens, the Models panel lists what is missing, and one **Download models** button fetches about 800 MB into your user data folder, or about 2.7 GB with translation — once, on a connection you already have. After that Parlo works with the network switched off.

The first start can take around twenty seconds while the engine loads, and the window says so instead of looking stuck.

## Updates

Parlo checks the latest published release when it starts. When a newer one exists, a slim banner shows the version and the notes, with an **Install update** button. Nothing installs without that click, nothing is uninstalled to upgrade, and a user who never opens the app is never updated behind their back.

Installing by hand again over the same folder works too: the new files replace the old ones and your models, meetings and vocabulary stay where they are.

## A copy on a stick

Parlo runs from any folder. Put a file named `parlo.portable` next to `parlo.exe`
(an empty one is enough) and everything it writes — settings, models, history,
recordings — stays in `parlo-data` beside the executable, so the stick holds one
whole copy and the home folder is left alone. `parlo doctor` prints
`portable yes` and the folder it chose. Without the file, the user data folder
is the one named at the end of this page.

## Uninstall

- Windows: `parlo uninstall` from the installed folder, or delete `%LOCALAPPDATA%\Programs\Parlo` and the Start menu shortcut.
- macOS and Linux: delete `~/Applications/Parlo` or `~/.local/opt/parlo`, and the `parlo-app` link in `~/.local/bin`.

Both leave your models in place unless you add `--purge`, because downloading them again is not a kindness.

## When something does not work

| What you see | What to do |
|---|---|
| *Windows protected your PC* | **More info**, then **Run anyway**. The build is unsigned. |
| The window stays on the starting screen | Wait up to four minutes on a first run; if it never loads, read `parlo-app.log` and `parlo-engine.log` in `%TEMP%`. |
| The Models panel says something is missing | Press **Download models**; a partial download resumes from where it stopped. |
| Dubbing refuses to start | `ffmpeg` and `ffprobe` must be on `PATH`; the panel says which one is absent. |
| The microphone never opens | Windows Settings, Privacy, Microphone: allow desktop apps, then reopen Parlo. |
| The shortcut does nothing | Another program owns that combination; change it in Settings, which validates it and says a restart registers it. |

More detail: [APP.md](APP.md), [TROUBLESHOOTING.md](TROUBLESHOOTING.md).
