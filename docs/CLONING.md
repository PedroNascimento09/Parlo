# Cloning a voice

Parlo reads a text in the voice of a recording you made. The recording stays on
this computer: no part of it is uploaded, and no engine sends it anywhere.

Two engines clone, and their licences decide which one speaks your language and
what you may do with the result.

| Engine | Licence | Languages | Turn it on with | Weights |
|---|---|---|---|---|
| Chatterbox | MIT, commercial use ok | `en` | `PARLO_TTS_EXPRESSIVE=1` | 3.2 GB |
| XTTS-v2 | CPML, non commercial weights and output | `ar`, `cs`, `de`, `en`, `es`, `fr`, `hi`, `hu`, `it`, `ja`, `ko`, `nl`, `pl`, `pt`, `ru`, `tr`, `zh` | `PARLO_TTS_MULTILINGUAL=1` | 2.1 GB |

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

## Read a text in that voice

```bash
PARLO_TTS_EXPRESSIVE=1 parlo voice say "Hello, this is my voice." --profile "Ana"
PARLO_TTS_MULTILINGUAL=1 parlo voice say "Olá, esta é a minha voz." --profile "Ana"
```

PowerShell spells the switch `$env:PARLO_TTS_EXPRESSIVE="1"`, and the Windows
command prompt spells it `set PARLO_TTS_EXPRESSIVE=1`. The profile's language
picks the engine: an English profile goes through Chatterbox, and a profile in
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

## What is not here yet

The window does not have a cloning tab. Its models page downloads the weights
of a model but does not install an adapter's Python packages, so today the two
commands above are the install. The API already carries the whole flow, which
is what a tab needs.
