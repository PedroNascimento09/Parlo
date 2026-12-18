# API

Parlo serves a local HTTP API on `127.0.0.1` with a token and answers nowhere else. Every example below is the request `examples/openai_client.py` sends, and the response shown is the shape the server returns.

```bash
python examples/openai_client.py --port 8787 --token <the token parlo serve prints>
```

The client prints one line per endpoint: `models`, `transcribe`, `translate`, `speech` and `refused`.

A TypeScript client generated from `docs/openapi.json` lives in
`sdk/typescript/parlo.ts`. `py -3 tools/openapi_sdk.py --check` fails when the
client and the spec drift apart.

## GET /health

Answers from the moment the port is open, and carries `ready` for the speech voice:

```json
{"status":"ok","ready":true,"uptime_s":6,"engine":"cascade","stt":"parakeet","from":"en","to":"pt"}
```

At startup the server loads the speech voice for the configured target language before it writes `address.json` and prints its URL, so the first voice request after that point costs the same as any later one instead of reading the model from disk. Until then `ready` is `false`; a voice request made earlier still works and queues behind the load, which takes about 5 s on the reference machine because the ONNX session of the voice costs that much (measured in [eval/runs/2026-12-08-voice-load.json](eval/runs/2026-12-08-voice-load.json)). The app polls this field, shows "Getting the voice ready" while it is `false`, and holds the speech it was asked for until it is `true`, so the wait is visible. The speech-recognition and cleanup warm-up runs after this, in the background.

## GET /v1/models

```bash
curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8787/v1/models
```

```json
{"object":"list","data":[{"id":"parakeet","object":"model","owned_by":"parlo","kind":"stt","feature":"Transcription","installed":true,"licence":"CC-BY-4.0","languages":["pt","en"],"default":true}]}
```

Every card carries its licence and its languages, and a model that is not on disk is listed with `"installed": false`, so a client can ask before downloading. No token means `401` with `{"error":"wrong token"}`.

## POST /v1/audio/transcriptions

Multipart with `model` and `file`; the audio is decoded locally and recognised by the transcription pipeline.

```bash
curl -s -H "Authorization: Bearer $TOKEN" -F model=parakeet -F file=@sample.wav http://127.0.0.1:8787/v1/audio/transcriptions
```

```json
{"text":"Bom dia, tudo bem?"}
```

`response_format` accepts `json`, `text`, `verbose_json`, `srt` and `vtt`. A model outside `whisper-1`, `whisper` and `parakeet` is refused with `400` and an `invalid_request_error` naming `model`, which is the `refused: 400` line the client prints.

`verbose_json` carries `words`, one object per word with `word`, `start` and `end` in seconds, taken from the recogniser's own token times. A word that the glossary or the cleanup rewrote keeps the time of what was said. The measured example and its conditions are in [eval/runs/2026-12-08-word-times.json](eval/runs/2026-12-08-word-times.json).

## POST /v1/audio/translations

The same multipart shape; the answer is the translation of what was said.

```bash
curl -s -H "Authorization: Bearer $TOKEN" -F model=parakeet -F file=@sample.wav http://127.0.0.1:8787/v1/audio/translations
```

```json
{"text":"Good morning, how are you?"}
```

## POST /v1/audio/speech

```bash
curl -s -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" -d '{"input":"Bom dia","response_format":"wav"}' http://127.0.0.1:8787/v1/audio/speech -o speech.wav
```

The reply is `audio/wav` and starts with `RIFF`; `response_format` also takes `pcm` and `mp3`. Empty input, more than 4096 characters, a speed other than 1 and an unknown format are each refused with `400`.

`voice` chooses who reads:

```bash
curl -s -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"input":"Bom dia","voice":"voice-kokoro-en","response_format":"wav"}' \
  http://127.0.0.1:8787/v1/audio/speech -o speech.wav
```

It takes a voice the build offers, under its id, the stem of its file or the name the app shows, or a saved profile under `clone-<id>`, its id or its name. Kokoro 82M offers its whole catalogue that way: fifty four speakers over the eight languages it reads, so `af_bella`, `voice-kokoro-af-bella` and the name the app shows, `Parlo Bella`, are one voice, and a speaker that does not exist is refused like any other name. [VOICES.md](VOICES.md) is the table of Parlo names against the speakers inside each pack.

The request carries `emotion` beside `voice`: an optional number from 0.0 to 2.0.
An engine that declares it, which today is Chatterbox, receives it as part of the
request. Any other engine receives it as delivery: the client settles each part
toward a louder level for a high number and a softer one for a low number, which
is a change in level, not emotion in the model. Without a voice that names an
engine the route answers `400` with `param: "emotion"`, and so does a level
outside the range.

`speed` is the pace, from 0.5 to 2.0: refused outside that range with `400` and
`param: "speed"`, and like `emotion` it needs a voice this build offers, because
the pace is the engine's. Leaving `speed` out names no pace, and the engine
keeps the base it is set to (`PARLO_TTS_SPEED`) instead of being forced to 1.0;
a factor given here multiplies that base and the product stays inside the range. It applies to the whole `input`, including the parts a
long text is cut into, and the 180 ms between those parts is not stretched with
the speech. A voice whose engine has no pace of its own is resampled by the
client, which reports the rate the audio really has.

`direction` changes how a voice reads, in five words, and every voice in this
build takes one because the client carries it out on the audio:

```bash
curl -s -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"input":"Bom dia","voice":"voice-kokoro-bf-emma","response_format":"wav",
       "direction":{"tone":"warm","pacing":"slow","emotion":"soft",
                    "character":"storyteller","context":"audiobook"}}' \
  http://127.0.0.1:8787/v1/audio/speech -o speech.wav
```

| Word | Choices | What it changes |
|---|---|---|
| `tone` | `neutral`, `warm`, `bright`, `serious`, `playful` | A shelf on the audio at a 320 Hz split, moving the high part by up to 6 dB, and a small change in level |
| `pacing` | `slow`, `steady`, `brisk` | The pace, 0.9, 1.0 or 1.1 of it, and the silence between sentences |
| `emotion` | `soft`, `steady`, `strong` | The level of expression: 0.35, the engine's own, or 1.6 |
| `character` | `narrator`, `announcer`, `storyteller`, `teacher`, `friend`, `presenter`, `guide`, `interviewer` | The length of the pauses and a small change in pace and tone |
| `context` | `audiobook`, `announcement`, `tutorial`, `conversation`, `phone`, `podcast`, `meditation`, `theatre` | The same two, chosen for where the audio is heard |

Every word is optional. A word this page does not list answers `400` and names
the choices. `direction` needs a voice this build offers, and it answers `400`
with `stream`, because the pauses are shaped after the whole read is made. The
words change the reading, not the speaker: no model here was trained on them,
so a `playful` tone on a flat voice is brighter and louder, never another
person.

A `stream: true` in the body and a `wav` or `pcm` format answer with
`Transfer-Encoding: chunked` instead of a length: the wave header goes out as
soon as the first part of the text is read, and every later part follows as its
own chunk, so a client can start playing before the last sentence is made. The
header carries placeholder sizes because the total is not known when it is
written. A stream names a voice that this build offers, because it is the engine
that streams; a saved profile answers in one piece.

`input` may be up to 32000 characters. The client cuts what exceeds the 4000 a
single engine request holds after the last sentence that fits and joins the
audio with a pause, so a chapter is read in one call. An `input` above the bound
is a `400` naming `input`, and an `input` without `speed` reads at the
pace the engine is set to rather than at a forced 1.0. A profile is read by the cloning engine that takes its language, from the reference kept on this machine, and a revoked profile is refused by name. The eleven voice names the OpenAI API defines (`alloy`, `ash`, `ballad`, `coral`, `echo`, `fable`, `onyx`, `nova`, `sage`, `shimmer`, `verse`) are accepted and mean the voice the app is set to, because none of them exists here. A name nothing answers to is refused with `400` and `param: "voice"`, naming what the app can speak. Without `voice`, the configured voice reads.

## Client shaped speech

`GET /v1/voices` lists the voices this build offers as `voice_id` with
`category: "premade"` and a `labels` block naming the engine, the language, the
licence and whether the voice is installed. Where the catalogue states it, the
block also carries `accent`, `gender` and `variant`, and `metadata_sources` says
where each one came from:

| Label | Source |
|---|---|
| `accent` | The Kokoro speaker id: `a_` is American, `b_` is British |
| `gender` | The Kokoro speaker id: `_f_` is female, `_m_` is male |
| `variant` | The voice file name: `pt_BR-faber` becomes `pt-BR` |

Every row also carries `tier` and `size_mb`. The tier is `read` for an engine
with a fixed voice, `expressive` when the engine declares emotion tags, and
`clone` when it builds a voice from a recording; the size is the model on disk
in megabytes. Both come from the registry, not from a judgement about how the
voice sounds.

No age, use case or description is published, because the catalogue does not
state one for any voice and this page does not invent it. A voice with nothing
derivable carries none of the three labels and still appears in the list.

`?search=` filters that list by voice id, name or language. `?gender=female` or
`?gender=male` keeps only the voices whose id states it, `?accent=american` or
`?accent=british` does the same for the accent, and `?variant=pt-BR` keeps the
voices whose file names that region; the value is case insensitive. Filters
combine with AND, a voice that carries none of the requested labels is left out
of a filtered answer, and a value no voice carries answers `400` with
`detail.param` naming the filter. `GET /v1/voices/{voice_id}` answers one row, and
`GET /v1/voices/{voice_id}/preview` answers a short sentence read in that
voice as a wave, in the voice's own language. `GET /v1/models`
answers one `parlo_tts` model, so a client written for another speech service
can list before it speaks.

`POST /v1/text-to-speech/{voice_id}` takes `{"text": "...", "output_format":
"mp3_44100_128"}` and answers audio. `output_format` is the query parameter such
clients send, and it is also read from the body; the writers here are
`mp3_44100_128`, `mp3_44100_192`, `wav_16000` and `pcm_16000`. `voice_settings.speed`
is the pace, 0.5 to 2.0, and it is refused outside that range.
`voice_settings.style_exaggeration`, or `voice_settings.style` under the name a
client of another service sends, is the level of expression, 0.0 to 2.0, and
only an engine that declares one takes it; the others refuse it by name.
`voice_settings.stability`, `voice_settings.similarity` and
`voice_settings.similarity_boost` are accepted in the range 0.0 to 1.0, and
`voice_settings.use_speaker_boost` as a boolean, for client compatibility. They
do not change the audio: no local engine here has a counterpart for them, and
the docs say so instead of pretending. A top level `seed` is accepted as an
integer from 0 to 4294967295 and is not applied, because the engines here do not
sample from one; a value of the wrong type or outside the range answers `400`
with `detail.param: "seed"`. A `voice_id` that names nothing here answers `400`
with `detail.param: "voice_id"` and the list of voices, instead of reading in a
different voice.

Audio tags sit inside `text` in square brackets and direct the words that
follow them: `[whispering]`, `[shouting]`, `[excited]`, `[sad]`, `[calm]`,
`[angry]`, `[laughing]`, `[slow]`, `[fast]`, `[pause]`, `[long pause]`,
`[short pause]`, `[sigh]`, `[very slow]`, `[warm]`, `[bright]`, `[serious]`,
`[playful]`, `[surprised]`, `[tender]`, `[confident]`, `[dramatic]`, `[tired]`
and `[friendly]`, in 17 language groups: English, Portuguese, Spanish, French, German, Italian,
Dutch, Swedish, Danish, Finnish, Polish, Czech, Turkish, Greek, Russian,
Ukrainian, Romanian, Hungarian and Catalan (`[sussurrando]`, `[chuchotant]`,
`[fluesternd]`, `[urlando]`, `[fluisterend]`, `[ψιθυριστά]`, `[шёпотом]` and so
on). The new words also answer to their Portuguese names (`[pausa longa]`,
`[pausa curta]`, `[muito devagar]`, `[calorosa]`, `[brilhante]`, `[séria]`,
`[brincalhona]`, `[surpreendida]`, `[meiga]`, `[confiante]`, `[dramática]`,
`[cansada]`, `[amigável]`). A tag is never spoken: it changes the pace, the
level of expression, the volume or the colour of the words after it, and
`[pause]`, `[long pause]`, `[short pause]` or `[sigh]` insert silence. Volume
tags are `[louder]` (+6 dB), `[quieter]` (−6 dB), `[normal]` (back to the
base level), `[mais alto]` and `[mais baixo]`; `[whispering]` also drops the
volume by 10 dB and `[shouting]` raises it by 5 dB, so the delivery works on
engines that take no expression at all. A bracket that names no known tag
stays as text.

`POST /v1/text-to-dialogue` takes `{"inputs": [{"text": "...", "voice_id":
"..."}, ...], "output_format": "..."}` and answers one audio file with every
turn read in its own voice, in order, with the tags of each turn applied. A
turn with no text or no voice, or a voice this build does not offer, answers
`400` naming the turn.

`POST /v1/text-to-speech/{voice_id}/stream` answers chunked instead of one
file: the wave header goes out with the first part and every later part follows,
so a client can start playing before the last sentence is made, the same shape
`/v1/audio/speech` with `stream: true` already answered.

`effects` (or `audio_effects`) names a post-processing preset applied with
ffmpeg before the answer is written: `phone`, `radio`, `hall` or `distance`.
An unknown name answers `400` with the options. A tag that asks for
expression on a voice whose engine takes none keeps its pace and moves the
level of the reading; an explicit `emotion` or `style_exaggeration` on such a
voice does the same.

## Media

`POST /media/trim` takes `{"input", "start_ms", "end_ms", "output"?}`,
`POST /media/normalise` takes `{"input", "output"?}` and levels to -16 LUFS with
a -1.5 dB ceiling, `POST /media/denoise` takes `{"input", "output"?}` and takes the
background noise out with an adaptive filter that estimates it from the
recording itself — the voice isolator lite, a filter rather than a model —
and `POST /media/convert` takes `{"input", "format", "output"?}` where the format
is `wav`, `flac`, `mp3` or `ogg`. The answer names the written
file, its bytes and its provenance record. A missing input, an end before the
start and a format with no writer are each a `400` that says which.

Every file these write gets `<name>.provenance.json` beside it: the operation,
the source, the bytes, the sha256, the time, the tool and its version, and
`"generated": true`. It is made on this machine and needs no network, which is
what a disclosure of synthetic audio needs.

## Projects

`GET /projects` lists the names, `POST /projects` takes `{"name"}` and makes one,
`GET /projects/{name}` returns the project with the problems found now,
`POST /projects/{name}/add` takes `{"path", "role"?, "notes"?}`,
`POST /projects/{name}/remove` takes `{"path"}` and `POST /projects/{name}/export`
takes `{"to"}` and copies the manifest and every file into that folder.

A project is one `.parlo` file: a name, a time, optional notes and a list of
files with their role, bytes and sha256. Adding a file does not copy it; opening
the project later says which files are `missing`, `changed` or `unreadable`. The
name is letters, digits, spaces, dots, dashes and underscores, at most 64
characters, so a name can never leave the projects folder.

## POST /stories/import

Takes `{"path", "title"?, "author"?, "language"?}` and makes a story from a
manuscript. Four containers are read: txt and markdown as they are, an EPUB as
the pages its package lists in spine order (so a spine that differs from the
archive order still reads in the book's order, headings become chapters, and
scripts and styles are not text), and a PDF as the text its pages draw, with a
line per text position and a word gap where the page kerns one. A markdown
heading, a line that starts with chapter, capítulo, capitulo or parte followed by
something, and a line that is only a number each start a chapter; blank lines
separate the paragraphs, which become lines of a narrator voice in the requested
language. The title is the one given, or the file name, and the answer is the
story with its ids ready to render. A Word file is a `400` that names the
extension it cannot read, a scanned PDF is refused with the word OCR instead of
being saved empty, and an EPUB with no page text is refused the same way.

A line carries the speaker's voice unless it names one itself: `"voice"`
on a line is any voice the speaker's engine declares, and the cast can then be
set line by line without a character for every shade. A voice the engine does
not declare is a `400` that names the engine, the voice and the line.

A manuscript that announces its speakers keeps them: a paragraph that starts
with `ANA: ...`, `**Ana:** ...` or `__Ana:__ ...` becomes a line that person
says, every name gets a character and a voice of its own for the story
language, and the remaining paragraphs stay with the narrator. Lowercase text
with a colon, and `Note:` or `Chapter 1:` lines, stay prose. A language with
fewer voices than names reuses them rather than dropping a character, and every
speaker keeps an id so its voice and pace can be edited afterwards.

## GET /engines

Every speech engine this build carries, with `resident` (a process is up now),
`declared` (voices it announced), `installed` (voice models on disk), `speed`
(`native`, `stretched` or `unsupported`), `emotion` and `detail`, which is the
sentence that says what is missing when the engine is not ready. An engine that
sits idle is closed by its own adapter after a quiet period, so `resident` is a
fact about this moment and not a promise.

## POST /media/separate

Pulls one recording into its voice and what plays under it:
`{"input": "song.mp4", "output": "stems/"}` answers
`{"vocals": "...-vocals.wav", "background": "...-background.wav", "note": ...,
"provenance": [...]}`. Without `output` the stems go beside the recording, in
`<name>-stems/`. The separator runs once for both halves, so the voice and the
background come from the same pass.

**This is off by default, because of a licence.** The separator's code is MIT,
but its `htdemucs` weights are not: their author states they are for scientific
purposes only, and they were trained on a non-commercial corpus. The route
therefore answers `409` with that sentence until a person sets
`PARLO_SEPARATOR_LICENCE=accept-research-only`, and even then the use it enables
is not cleared for commercial work. A separator that ships weights under a
licence that allows it is the way out; until one is in the pack, dubbing's
"keep background" already depends on these same weights and carries the same
restriction.

## GET /stories/{id}/epub

Builds the story as an EPUB 3 beside its other files and answers it as
`{title}.epub`: the chapters become XHTML (`<strong>Name</strong>` before a line
that person says), with a navigation page, `content.opf` carrying the title,
language, author and identifier, and a mimetype entry that comes first and is
stored, which is what a reader looks for. The text is the manuscript the story
already holds, so an export never disagrees with the reading. A story with no
chapters is refused with `404` and the reason rather than an empty book.

## Model packs

`GET /models/packs` answers the modes a person can install in one go:
`{"packs": [{"id": "qualidade", "name": "Rich", "purpose": ...,
"models": [{"id": "voice-omnivoice", "kind": "voice", "licence": ...,
"installed": true, "bytes": ...}], "missing": ["parakeet"], "bytes": 1234,
"complete": false}]}`. The modes are `rapido` (Light), `equilibrado` (Balanced),
`qualidade` (Rich), `maximo` (Complete) and `estudio` (Studio). Each mode names
at most one model for each job, and every mode names a voice that reads in more
than ten languages. Every model comes from the registry, so a mode adds no new
licence.

`POST /models/packs/{id}` (with the token) starts a download of the models of
that mode that are not on disk. The body may carry `{"skip": ["parakeet"]}` to
leave models out, and the answer is `202 {"started": true, "installing":
[...]}`. A mode with nothing left to install answers `409`, an unknown id
answers `404` with the names of the modes, and the download is the same one
`POST /models` starts, so it can be watched and cancelled the same way.

## GET /mcp/tools

The MCP tools as a plain JSON list, for a client that only wants to browse them
before it connects.

## POST /v1/audio/transcriptions/stream

A WebSocket upgrade. Send 16 kHz mono PCM16 frames and read `partial`, `stable` and `final` events, each with the session id; close the socket to finish.

```python
import json
import websocket

socket = websocket.create_connection(
    f"ws://127.0.0.1:{port}/v1/audio/transcriptions/stream",
    header=[f"Authorization: Bearer {token}"],
)
socket.send_binary(frame)
print(json.loads(socket.recv()))
```

## POST /v1/jobs and GET /v1/jobs/{id}

Each line of a dub report now carries its own quality: `seconds` is how long
the rendered audio really is, `drift_ms` is that minus the slot the line was
given, and `verdict` is `clean`, `overrun` (more than 120 ms longer, so it will
push into the next line), `short` (more than 400 ms shorter, which leaves the
picture silent) or `failed`. The report closes with `qc`, the counts of those
four, so a client can list only the lines that need a person. The report written
to disk carries the same numbers.

### A voice built from words

`POST /v1/audio/speech` takes the OpenAI `instructions` field and means it: the
text is read in a voice the engine builds from that description, with no
reference clip and no voice id. The engines that do this are `voxcpm` (VoxCPM2,
a description in parentheses before the text) and `cosyvoice`
(CosyVoice-300M-Instruct, an instruction in words); both are Apache-2.0 on
weights and runtime, and both are off until `PARLO_TTS_DESIGN=1`.

```json
{"input": "Bom dia.", "instructions": "a warm elderly storyteller, slight
rasp", "response_format": "wav"}
```

`instructions` longer than 600 characters is a `400` with
`param: "instructions"`; `stream: true` beside it is a `400` too, because a
designed voice is made in one piece; and a build with no design engine switched
on answers `409` naming the two engines and the switch. `voice` is ignored when
`instructions` is present, since the words are the voice.

## The retiming of a dub

A finished dub lasts what its timeline says. Every rendered line is fitted to the
slot the timeline gives it with a pace change (ffmpeg's `atempo`), so the
speaker's cadence and pitch survive it; a second pass measures what the first
left and closes it. The picture then lasts the timeline: frames are cut where the
timeline ends, or the last frame is held when the picture was shorter, and the
picture is re-encoded because a copied stream stops at the packet it reaches and
made a 2 s timeline come out at 2.2 s.

The report gains a `retime` block:

```
"retime": {"seconds": 2.0, "video": true,
  "lines": [{"id": "l1", "slot_ms": 1000, "measured_ms": 1300,
             "residual_ms": 2, "policy": "speed", "factor": 1.3}]}
```

`measured_ms` is the audio the line arrived with, `residual_ms` is how far the
fitted audio still is from its slot (positive is long), `policy` is `natural`,
`speed`, `stretch` or `hold`, and `factor` is the pace change applied. A line
whose audio still misses the tolerance of 40 ms after the correction pass, or
that would need more than 2.5 times its own pace and stop sounding like a person,
fails the render with the line, the drift and the tolerance in the message,
instead of a silent gap in the mix.

## The music under a dubbing

A dubbing keeps its own duck floor. `POST /dub` with `x-parlo-duck-floor: 0.2`
saves it with the run (it lands in the run's `manifest.json`), and every render
or re-render of that run hands the same value to the engine, so resuming a
dubbing tomorrow ducks exactly as the first pass did. Without the header the run
keeps the old fixed floor, which is also what a run saved before this field
read as.

## Takes of a line

`GET /dub/{id}/lines/{line}/takes` lists every reading of the line, ordered:
`{"line": "l3", "active": "l3-....wav", "takes": [{"number": 0, "name": "l3-....",
"bytes": 4021, "active": true}, {"number": 1, "name": "l3-...-take-1.wav", "bytes":
3980, "active": false}]}`. Number 0 is the reading the mix plays, marked `active`;
the takes kept beside it follow with their own numbers. A re-render never overwrites what it replaces; the previous
reading becomes `<active>-take-N.wav`, and `POST /dub/{id}/lines/{line}/take/N`
puts take N in the place the next mix reads while the reading that was there is
kept as the next take, and answers the same listing with the promoted reading
now first and `active: true`. Take 0 is refused, because that reading is already
in the mix, and a take that is not on disk is refused with its number. Neither
route re-renders anything.

Dubbing jobs queued through the API. `POST /v1/jobs` with the project takes the work, `GET /v1/jobs/` lists it and `GET /v1/jobs/{id}` reports one.

```bash
curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8787/v1/jobs/
```

```json
{"object":"list","data":[{"id":"j-1","kind":"dub","state":"running","stage":"translate","progress":0.4}]}
```

`POST /v1/jobs/{id}/cancel` stops one that has not finished. The API is bound to `127.0.0.1`, so every one of these calls stays on this computer.
