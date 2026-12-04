# Cloning a voice

Parlo reads a text in the voice of a recording you made. The recording stays on
this computer: no part of it is uploaded, and no engine sends it anywhere.

Two engines clone, and their licences decide which one speaks your language and
what you may do with the result.

| Engine | Licence | Languages | Turn it on with | Weights |
|---|---|---|---|---|
| Chatterbox | MIT, commercial use ok | `en` | `parlo voice switch on chatterbox` | 3.2 GB |
| XTTS-v2 | CPML, non commercial weights and output | `ar`, `cs`, `de`, `en`, `es`, `fr`, `hi`, `hu`, `it`, `ja`, `ko`, `nl`, `pl`, `pt`, `ru`, `tr`, `zh` | `parlo voice switch on xtts`, after the licence | 2.1 GB |

Neither engine is on by default, and neither brings its weights: Parlo downloads
them once, from the source named in their licence, after checking the published
digest. A release archive never contains them.

## Keep a voice from a recording

```bash
parlo voice record --name "Ana" --language pt --transcript "the sentence you said" --licence "I recorded this" --consent "I agree"
```

Twenty to thirty seconds of clear speech is enough. `parlo voice check ana.wav`
measures a recording before you keep it, and `parlo voice profiles` lists what
you kept. Only record your own voice, or a voice whose speaker agreed in writing.

## Install an engine with one command

```bash
parlo voice setup                  # list the engines, their licence, their size and their switch
parlo voice setup chatterbox       # the Python packages, then the weights, then the switch to use
parlo voice setup xtts --accept-non-commercial
```

Each command installs the Python packages into the interpreter Parlo runs with
(`PARLO_PYTHON` when you set one), downloads the weights with their digests
checked, and prints the line that turns the engine on. It takes minutes and a
few gigabytes; nothing else needs a terminal.

## Turn it on, and read a text in that voice

```bash
parlo voice switch on chatterbox        # English, commercial
parlo voice switch on xtts              # the other sixteen languages
parlo voice say "Olá, esta é a minha voz." --profile "Ana"
```

The switch is a setting, kept in the same file the window reads and writes, so
nobody has to learn an environment variable. `parlo voice switch` lists both
engines with their switch and their licence state. The variables
`PARLO_TTS_EXPRESSIVE=1` and `PARLO_TTS_MULTILINGUAL=1` still work for a script
that prefers them.

The XTTS-v2 switch will not turn on until the licence is accepted. The setup
command records that acceptance, and `parlo voice switch accept xtts` records it
without downloading anything; the receipt pins the exact terms shown, with the
time, and a later release that changes those terms asks again. Deleting the
receipt from `config.json` withdraws the acceptance.

The profile's language picks the engine: an English profile goes through Chatterbox, and a profile in
any of the other sixteen languages goes through XTTS-v2. If no engine reads the
language, the run says so and reads the text with a catalogue voice instead.

The wave keeps a synthetic marker naming the profile and the engine, and the
`.json` written beside it carries the same note, the engine that actually spoke
and, for XTTS-v2, the CPML address.

## What the licences allow

- **Chatterbox** is MIT, weights and runtime, so a voice cloned with it and the
  audio you publish are yours to use, including commercially. Its reference
  implementation is archived research; Parlo calls it, it does not relicense it.
- **XTTS-v2** is the Coqui Public Model License: non commercial use only, and
  **the output inherits that limit**. A voice cloned with it, and anything you
  publish from it, may not be sold or used in a commercial product. The terms
  also ask that anyone who receives a copy of the output from you receives the
  terms or their address, so Parlo writes the address
  `CPML 1.0.0, non commercial, https://coqui.ai/cpml` into the wave and into the
  `.json`; if you re-encode a
  clip, keep that note or send the link yourself. If you need commercial use,
  record a commercial voice and use Chatterbox; Coqui the company has closed, so
  there is no one left to sell an XTTS-v2 commercial licence.
- You may not redistribute the weights, mirror the download, or present the
  output as your own model. Parlo does none of these and neither should an
  installation you pass on.
- Deleting the model folder stops the engine from cloning; `parlo voice forget
  "Ana"` deletes the profile and its recording. Neither touches the other.

## From the API

The same two steps are on the local API, with the same acceptance:

```bash
curl -s -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"engine":"xtts","accept_noncommercial":true}' \
  http://127.0.0.1:8787/voice/setup

curl -s -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"profile":"ana","text":"Olá.","accept_noncommercial":true}' \
  http://127.0.0.1:8787/voice/clone -o clone.wav
```

`POST /voice/setup` answers `400` with the licence text until the acceptance is
sent, and so does `POST /voice/clone` for a non commercial engine. A window can
therefore offer one button, show the licence before it, and send the acceptance
only after the user agrees; nothing is downloaded or generated before that.

## In the window

Voice → Cloning is the place you clone from, laid out like the rest of the studio:
the voice you kept at the top, the words it should read under it, and the engines
it comes from below. Choose a saved voice (each one shows its label and language,
and `Play sample` reads the recording back), type or paste the script, and
`Generate speech` returns the clip with a player and a download. A voice whose
sample is missing or revoked never appears in the list, and a voice whose engine
is off or whose licence was not accepted says so, in the interface language,
before anything is sent -- pointing at the card below that fixes it.

`Add a voice` sits under the script for the first use: a name, the language, whose
voice it is, and a reference recorded in the page (ten seconds, the same recorder
as the voices page) or a wav you already have. The reference is measured before it
is sent: a recording too quiet to clone from is named on the spot, anything
longer than thirty seconds keeps its first thirty, and anything shorter than ten
is refused with the length it had. The profile and its sample are created in one
step, then selected for the next read. A third party's
voice needs the permission box ticked, and the server refuses the profile without
it.

Below the form, the same tab lists the two engines with their licence, their languages,
their weights and their switch. Install fetches what that engine needs, Read
the licence and accept asks before anything is recorded, and the switch stays
where you leave it. A non commercial engine's switch is disabled until its
licence is accepted, and answering No leaves everything as it was.

While a download runs the tab shows the file and how much of it has arrived,
read from the numbers the installer leaves in `models/.setup-progress.json`.
`GET /voice/setup` returns the same numbers, and the downloader resumes where it
stopped if the connection drops: it keeps the partial file, asks the server for
the rest with a byte range, and checks the published digest before it publishes
the weights.

The tab speaks the interface language: its words are keys, not sentences, and every
locale the app ships carries them. `every_locale_has_every_key_and_nothing_is_empty`
in the Rust tests and `clone-i18n.test.mjs` in the web tests both fail when one goes
missing or is copied from English. Only the engine names, the licence identifiers
(MIT, CPML) and the licence text itself stay as the licensor wrote them.

The tab calls `GET /voice/engines`, `POST /voice/accept`, `POST /voice/switch`
and `POST /voice/setup`, so a script can do the same.
