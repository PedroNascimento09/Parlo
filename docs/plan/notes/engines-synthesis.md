# Engine registry and synthesis adapters

Reference read: `backend/services/tts_backend.py`, `backend/engines/*`,
`docs/features.yaml`, `config/models.yaml`, `backend/services/model_catalogue.py`.

## What the reference does

- One ABC, `TTSBackend`, with a single generation method that returns mono audio
  plus its sample rate. Streaming is explicitly out of scope for v1.
- A dict of id to class, `_REGISTRY`, plus `_LAZY_REGISTRY` mapping an id to
  `(module, attribute)`. The lazy layer keeps import time and RAM low: only the
  selected engine is imported, and an id resolves on first access.
- Every adapter lives in the same module (5,000+ lines) as a class. Availability
  is a tuple `(bool, message)`; the message doubles as the install hint, and a
  separate list endpoint flattens registry, availability, reason and hint.
- Selection is one environment variable with a default, resolved through a
  `get_*_backend()` helper. Callers never import a concrete class.
- Secrets in failure messages are masked at the boundary before serialization.
- A known transient download failure is retried once with a fresh client.
- Unknown id raises an error that lists the known ids.
- `features.yaml` is the inventory; CI fails when registry, README and docs
  disagree.

## Numbers and limits that matter

- One model resident per process, chosen by env; a switch means a new process.
- The catalogue is separate from the adapters: artefacts, sizes and licences
  live in `config/models.yaml`, not in code.
- Engine availability is data, never an exception at import time.

## What we will do differently

- One small module per engine under `engines/tts-<name>/`, not one 5,000-line
  file. The adapter stays readable and a broken engine is one directory.
- The registry is `registry.rs`, not Python, so the app, the CLI, the pickers and
  the doctor read one source of truth without a round trip.
- The protocol is JSON Lines over stdio with `hello`/`speak`/`cancel`/`bye`, one
  process per engine and several voices loaded per process. Parlo today starts
  one Piper process per voice through `PARLO_PIPER_VOICE`; that restart is the
  thing this boundary removes.
- Voices are registry data `(engine, voice, language, bytes, licence)`, so the
  model cards, the language validation and the dub cast cannot drift.
- No torch, no global client, no lazy import trick: a missing model is a state,
  not an exception.

## Open questions

- How many voices a single Piper process can hold before memory is a problem on
  a 8 GB machine. Needs a measurement, not a guess.
- Whether sherpa-onnx TTS loads models per voice or per family, and the cost of
  switching. Measure before promising a number.
- The exact reply cap for one `speak`: a 30 s line at 22 kHz mono PCM16 is about
  1.3 MB, so the protocol needs a documented ceiling and a streaming variant
  before an audiobook chapter is synthesised in one call.

## Restart and licence, decided 3 December 2026

- A stopped engine restarts after a growing wait: 0, 250 ms, 500 ms, 1 s and
  2 s over five attempts, capped at 8 s, then a failure that says how many
  times it stopped. A sentence that comes back clears the ladder. The
  reference waits 2 s over three attempts because it reloads multi-GB weights;
  a fresh Piper process is cheap, so Parlo can afford one wait per attempt.
- The licence gate lives in `parlo doctor` and reads `SynthSpec.licence`,
  `SynthSpec.commercial` and the `ModelSpec.licence` of every voice the
  engine declares. An engine or voice with no licence fails the gate, so does
  an engine whose licence forbids commercial use while it is the default.

## What the first three engines proved, 3 December 2026

- One process per engine is enough: the Piper process held two voices and
  switched between them at 0.073 real time, and the first call of a process pays
  the model load once (4.63 s for a 63 MB Piper voice, 1.67 s for Kokoro's
  354 MB model, half a second for a 37 MB sherpa-onnx folder).
- A voice id has to be the registry id, not a file stem. sherpa-onnx models are
  folders, and a stem is ambiguous the moment two engines ship a model with the
  same name, which already happens here: Piper and sherpa-onnx both carry a
  Portuguese tugão voice.
- Lazy loading belongs on the reader thread, not the worker. Both `piper` and
  `kokoro-onnx` hang when the import and the model load happen inside the thread
  that then synthesises; loading where the request is read, and synthesising in
  the worker, works for all three.
- sherpa-onnx 2.0 dropped the built-in espeak frontend (`vits-data-dir` is
  deprecated and ignored) and now expects phoneme ids from an external
  phonemiser, so the adapter pins 1.x. A future upgrade is a phonemiser
  dependency, not a version bump.
- The reference's lazy registry exists for a reason we can now measure: import
  and model load are the second and third largest costs after synthesis itself,
  so a client must not start an engine it will not use. Parlo starts the engine
  a voice belongs to and no other.

## The expressive engine, 3 December 2026

- Chatterbox is the only candidate that survived the first filter. StyleTTS 2
  and EmotiVoice need the same torch stack and add licences or checkpoints we
  would have to defend; Chatterbox is MIT, and its author archived it in August
  2026, which for an optional voice is a feature: the weights will not move.
- The price is 3.2 GB of weights in five files and 9.6 times real time for one
  sentence here (23.9 s for 2.48 s of audio, 50.8 s when the call also loads the
  model). Nothing else in the app may wait on that, so it sits behind
  `PARLO_TTS_EXPRESSIVE` and no default path picks it.
- `from_local` is the entry point that matters: the client owns the folder, so
  the snapshot lives in the models directory like every other voice and the
  registry can say whether it is installed. `conds.pt` is the built in voice,
  which is why it is the file the registry names.
- Two traps, both from dependencies. The perth watermarker imports
  `pkg_resources`, so `setuptools>=81` silently leaves it as `None` and the
  model raises `'NoneType' object is not callable`; the engine pins
  `setuptools<81`. And perth prints a line to standard output, which in a JSON
  Lines protocol is corruption: the adapter keeps its own handle on stdout and
  sends everything else to standard error for the whole load and generate call.
- No speed control exists in the model, so the adapter refuses a speed other
  than 1.0 instead of ignoring it. Emotion is one number, 0 to 1, default 0.5,
  set with `PARLO_TTS_EXAGGERATION`; an interface for it is P4 work.

## Next code step

P1 is closed: `SynthSpec` plus the protocol, the Piper adapter on it, one fake
engine, the seventeen missing manifests, the Models page and the voice
resolution in the four surfaces that cast one all exist since 3 December 2026.
P2 adds the engines, so the next step here is the first of them, sherpa-onnx
TTS, as an adapter directory plus a manifest and a licence row.

## A voice set is declared when an engine starts, 4 December 2026

The protocol hands a process its voices once, in `PARLO_TTS_MODELS` before
`hello`, and a running engine knows no voice it was never told about. Two
requests disagreed with that: reading aloud with a catalogue voice and then a
profile answered `unknown_voice`, and so did the second profile after the
first, because the pool reused the process it already had.

The pool now keeps the set it declared beside each process. A request whose set
differs closes that process and starts a new one with the set it needs, prints
one line saying why, and leaves the restart ladder alone: this is not a failure.
Releasing an engine for the memory budget, and an engine that died mid request,
clear the set with the process, so the next request starts clean.

Read aloud resolves a name through the registry and then through the saved
profiles. `POST /v1/audio/speech` takes a voice id, the stem of its file, the
name the app shows, or a profile as `clone-<id>`, its id or its name; a profile
is read by the cloning engine that takes its language, from the reference the
profile keeps, unsealed into a temporary file for the length of the request and
removed after it. A revoked profile is refused by name. The eleven voice names
the OpenAI API defines keep meaning the configured voice, because none of them
exists here, and a name nothing answers to is a `400` with `param: "voice"`
instead of a sentence that names no fault.

Tested here: the set decision in four cases in `synth.rs`; the name resolution
by prefix, id, name and case, plus a revoked profile, in `voice.rs`; and the
route, where an unknown name answers `400` while `alloy` still speaks. Not run:
a real cloned read aloud, because neither cloning engine has its weights on
this machine, so that path is covered up to the engine and not through it.

## The whole Kokoro catalogue, 4 December 2026

Kokoro 82M ships one model file, one voice pack and fifty four speakers over
eight languages, and Parlo declared one English voice: every other speaker was
invisible and a language other than English could not be read at all. The
reference (`PRESET_VOICES` in the Voice Studio backend) lists the same fifty
four with the same letters, so the two agree on the set: a American English,
b British English, e Spanish, f French, h Hindi, i Italian, j Japanese,
p Portuguese, z Chinese.

The catalogue is registry data. `Source::Preset(file, speaker)` names a speaker
inside a file another row owns, so fifty four rows point at `kokoro-v1.0.onnx`
and the engine weighs what it weighed before: the file is counted once, on
`voice-kokoro-en`, every preset carries zero bytes, and the budget still reads
353.7 MB rather than fifty four copies of it. `carrier()` sends an install of a
preset to the row that owns the file, so downloading one speaker fetches what it
needs.

A speaker answers to the three names every other voice does: the id
(`voice-kokoro-af-bella`), the stem (`af_bella`) and the name the app shows.
`voice::engine_for` finds the engine from any of them, so `/v1/audio/speech`
takes `af_bella` without being told it is Kokoro, and a speaker that does not
exist stays a `400` with `param: "voice"`. The first speaker the model card
names leads each language, which is what `for_language` picks.

Which language a request speaks is decided per voice, not per process. The
adapter maps the letter of the speaker to the espeak code kokoro-onnx takes
(a to en-us, b to en-gb, e to es, f to fr-fr, h to hi, i to it, j to ja, p to
pt-br, z to cmn) and reads it from the `speaker` field the pool sends beside the
declared languages, so an English request after a Portuguese one goes to
`af_heart` then `pf_dora` in the same process and neither is spoken in the
other's language. No second process and no restart for a language change; the
pool still restarts when the declared set of voices changes, which is what a
different set of installed speakers produces.

Proven here: the fifty four rows and their languages in `registry.rs`, the three
names, the per language lead and the engine lookup in `voice.rs`, the `speaker`
and language the pool declares in `synth.rs`, the catalogue rows in
`catalog/models.json`, and in `engines/tts-kokoro/test_serve.py` the letter to
code mapping, an English request after a Portuguese one landing on `en-us` and
back on `pt-br`, the carrier voice falling back to `af_heart`, an unknown
speaker refused, and two languages through the protocol in one process. All of
it against a stub model, because `kokoro-onnx` and its 353 MB of weights are not
installed on this machine: no real Kokoro audio was synthesised here, so the
eight languages are declared from the model card and the reference rather than
heard.

## A chapter at a time, 4 December 2026

The protocol takes 4000 characters in one `speak` and the client refused more,
so a chapter, a page or a subtitle track could not be read at all: the app
answered that the text was too long. That is the one place where the reference
does more than us, because it splits long text before it speaks, and it is a
client decision, not an engine one: the engine should keep receiving text it can
hold in one reply.

`synth::parts_of` cuts a text that does not fit after the last sentence that
does, counting characters rather than bytes, so the eight languages of Kokoro
and the German of Piper are cut the same way. A sentence ends at `.`, `!`, `?`,
`;`, `…`, `。`, `！` or `？` followed by a space or the end of the text; a run
with no sentence end falls back to the last space, and a run with no space to
the bound itself, always on a character boundary, so no letter is torn in half.
`Synth::speak_all` then sends one `speak` per part on the same voice and joins
the replies with 180 ms of silence, which is what makes the seam audible as a
pause instead of a jump. The sample rate is read from the first part and every
later part must match it, or the request fails naming both rates: splicing
silence at the wrong rate would put a gap of the wrong length in the middle of
the audio. A part that fails names its position, `part 2 of 3`, so a reader
knows where the text broke and why.

Everything above the connection gets it for free: read aloud, dubbing, stories,
audiobooks and `parlo voice say` all go through `speak_as`, which calls
`speak_all`. A text that fits is still one request and one reply, so nothing got
slower.

Proven with the fake engine in `synth.rs`: a text that fits is one part; 5600
characters over four sentences arrive as two requests, the audio is the two
replies plus one pause, and no part carries more than 4000 characters; a run
with no sentence end is cut at spaces and keeps every word; an accented text is
cut without tearing a letter; and an engine that changes its rate between parts
is refused naming both rates. Not proven against real audio, for the same reason
as everything else in this note: no synthesis weights of any engine are
installed on this machine.

## A level of expression per request, 4 December 2026

The expressive engine had one exaggeration number for the whole process, read
from the environment when the adapter started, and the client had no way to say
anything else: every sentence of every read aloud sounded the same, and asking
for another level silenced the whole process. The declaration was already there,
`voice-chatterbox-en` carries the `emotion` capability, so the gap was the
request.

The registry now says which engines take a level (`SynthSpec::emotion`, true on
Chatterbox alone), the client offers `speak_emotional(engine, text, voice,
speed, level)`, and the `speak` request carries `emotion` when one was asked
for. A level for an engine that declares none is refused by name, naming the
engine that does, and the range is 0.0 to 2.0, checked before the process is
started, so a typo costs a sentence and not a model load. The level travels as
a number to two decimals: a 32 bit float of 1.2 prints as 1.2000000476837158,
which is true and unreadable in a protocol meant for people as much as programs.

The adapter reads the field, falls back to `PARLO_TTS_EXAGGERATION` when the
request carries none, and passes it as `exaggeration` to the model, so one
process can read a calm line and then an excited one without a restart. A level
outside the range is `bad_emotion` on that request, and the process stays up.

Proven here: the registry declares the capability on one engine, a level for
Piper is refused naming Chatterbox, 2.5 is refused on the range, and the fake
engine receives `1.2` as a field of the request and nothing when none was asked
for. In `engines/tts-chatterbox/test_clone.py`, against a stub model, a request
with 1.2 reaches `generate` as 1.2, the next request without one falls back to
0.5, and 3 is answered `bad_emotion`. Not proven on real audio: the Chatterbox
weights are not installed here, so what a level does to the delivery stays
`not measured`, and no control in the app picks it yet.

## A pace per request, 4 December 2026

The client had a `speed` argument from the first protocol day and every caller
passed 1.0, the route refused anything else with "this build speaks at normal
speed", and the one engine that took the number took it backwards: Piper's
`length_scale` is the inverse of the pace, so 1.4 read slower instead of faster.
Three surfaces, one broken parameter.

The pace is now a declared capability. `SynthSpec::speed` says where it comes
from: `Native` when the model takes the factor (Piper, sherpa-onnx, Kokoro),
`Stretched` when the model has no pace and the client changes the rate
(Chatterbox, XTTS), `Unsupported` when neither is possible, which no engine in
this build is but which the refusal is written and tested for. A factor for an
`Unsupported` engine is refused by name listing the engines that take one,
before any process starts, and the range is 0.5 to 2.0, so a typo costs a
sentence and not a model load.

Piper now sends `length_scale = 1 / speed`, which is what its own documentation
says: a length scale above one is slower. When the client stretches, it
resamples the PCM to `rate * factor` and returns that rate, so the audio is
shorter and the sample rate is the one the audio actually has: nothing lies about
its own pace, and a WAV written from it carries the right header. A pace travels
to two decimals, because a 32 bit 1.4 prints as 1.3999999761581421.

Long text and pace meet in the parts. Every part is asked at the same pace, a
stretched engine is asked at its own 1.0 and each part is stretched after it
arrives, and the 180 ms between parts is inserted at the rate the audio has, so
the pause stays 180 ms of real time whatever the pace.

The base of a pace is the engine's, not the client's. A request that names no
pace sends no `speed` field at all, so the adapter reads at `PARLO_TTS_SPEED`,
which it validates once per request and reports on stderr before reading at 1.0;
a factor multiplies that base and the product is clamped to 0.5–2.0. Until now
the client filled in 1.0 on every request, which silenced an operator's base
entirely: the number looked honoured and was not.

Proven here: the registry declares a policy per engine; a factor for a synthetic
`Unsupported` engine is refused naming the engines that take one; 2.5 fails the
range; the fake engine receives `1.4` and then `1.0`; the stretch turns eight
samples at 16 kHz into six at 22.4 kHz and back; and a 5 600 character text with
`emotion` 1.2 and a stretched pace of 1.4 arrives as two parts, each at the level
and at the engine's own pace, with one unstretched pause at the new rate. In the
adapters, against stubs: Piper receives `length_scale` 0.714 for 1.4 and none for
1.0, Kokoro receives 1.4 and then 1.0, and a pace of 3 is `bad_speed` with the
process still serving the next request.

Not measured: how 1.4 sounds on any real engine, and how a stretched Chatterbox
or XTTS sentence sounds beside a native one. No weights are installed here, so
the numbers above are the mechanism, not the result. The rate change is linear
interpolation, not a time-domain or phase-vocoder stretch: at 0.5 it will sound
as thin as resampling always does, and a proper stretcher is its own decision.
