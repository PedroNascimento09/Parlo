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

Twenty to thirty seconds of clear speech is enough for the engines that read a
reference once. OmniVoice reads the reference on every step of a read, so a long
reference costs time on every sentence: on this machine a 5.26 second reference
read a short sentence in 25.5 seconds, where a 2.75 second cut of it read the
same sentence in 16.5. Do not cut a recording to buy that time. The cut carries
the words around it into the read, which was heard and measured here, and the
voice the shorter cut keeps was not measured at all. The model recommends three
to ten seconds, and a new recording made as one short complete sentence is the
only short reference that is clean. `parlo voice check ana.wav` measures a
recording before you keep it, and `parlo voice profiles` lists what you kept.
Only record your own voice, or a voice whose speaker agreed in writing.

## Install an engine with one command

```bash
parlo voice setup                  # list the engines, their licence, their size and their switch
parlo voice setup chatterbox       # the Python packages, then the weights, then the switch to use
parlo voice setup xtts --accept-non-commercial
parlo voice setup kokoro           # the same two steps for a reading engine, nothing to switch on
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
  -d '{"engine":"xtts"}' \
  http://127.0.0.1:8787/voice/accept

curl -s -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"engine":"xtts"}' \
  http://127.0.0.1:8787/voice/setup

curl -s -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"profile":"ana","text":"Olá."}' \
  http://127.0.0.1:8787/voice/clone -o clone.wav
```

A read can be asked for at `0.85` or `1.15` instead of the voice's own pace with
`"speed"` on the same request (it takes 0.75 to 1.5); the answer names the take it
kept in `X-Parlo-Take`, carries the speaker match in `X-Parlo-Match` when it could
be measured, and `GET /voice/takes` returns the same number as `voice_match` on
each take, and `GET /voice/takes` gives each take's speed and the
numbers of its audio (peak in dBFS, share clipped, share silence). The recorded
permission goes up as a wav with `X-Parlo-Voice` on `POST /voice/consent`, and
`POST /voice/consent/play` gives it back.

`POST /voice/match` takes `{"profile":"ana","steps":16}`, reads one short
sentence at that step count and answers the time, the speaker similarity and the
take. The count goes from 4 to 64, and `text` can name the sentence; without it
the route picks a short line in the profile's language. `denoise: true` gates the
reference before the read, so the same voice can be measured with and without a
cleaned reference. Only a profile cloned by OmniVoice is measured, because the
step count is that engine's. The take joins `GET /voice/takes` like any other
clip, and it carries the step count and the similarity it was measured at.

A read uses the step count the voice was declared with, and the default is 32.
`voice_steps` on `POST /settings` sets it for every cloned voice, from 4 to 64.
The app sets it from the Text to speech page: `Detail` is a bar beside tone,
pacing and emotion, from 8 to 32 steps, and a line under it changes with the bar:
fewer steps read sooner and keep less of the voice, more steps keep more and take
longer. The numbers behind that line are in `docs/BENCHMARKS.md`: on a
processor, 32 steps cost about 93 seconds for a 3.7 second sentence and 16 cost
about 48, and the similarity measured on this machine fell from 0.72 to 0.58
between them. The engine restarts when the count changes, because it is declared
when the engine starts.

`POST /voice/setup` answers `400` with the licence text until the acceptance is
sent, and so does `POST /voice/clone` for a non commercial engine. A window can
therefore offer one button, show the licence before it, and send the acceptance
only after the user agrees; nothing is downloaded or generated before that.

## In the window

Voice → Cloning is the place you clone from, laid out like the rest of the studio:
the voice you kept at the top, the words it should read under it, and the engines
it comes from below. Choose a saved voice (each one shows its label and language,
and `Play sample` reads the recording back), type or paste the script, and
`Generate speech` returns the clip with a player and a download. A `Speed` next to
it reads it slower or faster, a line under the player gives the clip's own numbers
(peak, clipped samples, silence), and every kept clip in `Clips you made here` has
`Read again`, which puts back its voice, its script and its speed and reads it
once more. A voice whose
sample is missing or revoked never appears in the list, and a voice whose engine
is off or whose licence was not accepted says so, in the interface language,
before anything is sent -- pointing at the card below that fixes it.

On a machine with no weights the tab opens with `Start here`: the three steps in
the order they have to happen -- install an engine, accept its licence if it asks,
add ten seconds of a voice -- each one a sentence, with `Install` and `Add a
voice` beside them. The panel disappears once an engine is installed, switched on
and, if it is non commercial, accepted; the rest of the page works before that,
so a voice and its reference can be prepared while the weights come down.

`Add a voice` sits under the voice list for the first use: a name, the language, whose
voice it is, and a reference recorded in the page (ten seconds, the same recorder
as the voices page) or a wav you already have. The reference is measured before it
is sent: a recording too quiet to clone from is named on the spot, and anything
shorter than ten seconds is refused with the length it had. Up to ninety seconds
can be sent, and the server keeps the thirty seconds with the most speech in
them, so a minute recorded around a pause still gives a usable reference. The
profile and its sample are created in one step, then selected for the next read.
A third party's voice needs the permission box ticked, and the server refuses the
profile without it; `Record the permission` reads the sentence aloud and keeps
that clip beside the sample, with the date on the profile.

Below the form, the same tab lists the two engines with their licence, their languages,
their weights and their switch. Install fetches what that engine needs, Read
the licence and accept asks before anything is recorded, and the switch stays
where you leave it. A non commercial engine's switch is disabled until its
licence is accepted, and answering No leaves everything as it was.

While a download runs the tab shows the file and how much of it has arrived,
read from the numbers the installer leaves in `models/.setup-progress.json`, and
two buttons follow it: `Cancel the download` stops the child process the step is
running in -- the packages install as well as the weights download -- and
`Try again` starts it once more. A stopped download keeps
its partial file -- and keeps it even when the folder is set aside for the new
attempt -- so the next try asks the server for the rest with a byte range and
carries on from the byte it reached, checks the published digest, and only then
publishes the weights. A transfer that ends short of the published size keeps
what arrived instead of discarding it. `GET /voice/setup` returns `running`
beside the numbers, so a page that was reloaded still shows the stop button while
the download is alive and the retry once it is not.

Every clone also carries one number: how much of the recorded voice it kept.
Parlo compares the take with the sample it was made from using a speaker model
(28 MB, the one meetings use) and says it as a percentage, in the line that
follows the clip. Above about 50% the voice is recognisably the same person;
below that the sample or the take was too thin to keep it, and the line says so
and points at a longer, quieter sample. The number is measured after the audio
exists, so a clone is never refused or delayed for it: when the speaker model is
missing, or the take is under a second, the line is simply absent.

`Clips you made here` under the player is the history of the tab: every clip a
clone produced is kept on this computer with the voice, the sentence, the engine
and the length, newest first, and the list survives a reload. Each take plays,
downloads as a wav, and can be deleted; the twenty newest are kept and the oldest
falls off with its audio. The files live in `clone-takes/` inside the data
folder, and the tab reads them from `GET /voice/takes`, `GET /voice/takes/<id>`
and `POST /voice/takes/<id>/delete`.

Two environment variables exist only for the tests, and both are described where
they are read: `PARLO_MODELS_SOURCE` points the weights download at a local
mirror (the packages step is skipped and the published digests are not checked,
because the bytes are not the published ones), and `PARLO_CLONE_DEMO` answers
`POST /voice/clone` with a made up clip so the takes, the player and the download
can be exercised on a machine without weights. Neither changes an install that
sets neither.

The tab speaks the interface language: its words are keys, not sentences, and every
locale the app ships carries them. `every_locale_has_every_key_and_nothing_is_empty`
in the Rust tests and `clone-i18n.test.mjs` in the web tests both fail when one goes
missing or is copied from English. Only the engine names, the licence identifiers
(MIT, CPML) and the licence text itself stay as the licensor wrote them.

The tab calls `GET /voice/engines`, `POST /voice/accept`, `POST /voice/switch`
and `POST /voice/setup`, so a script can do the same.
