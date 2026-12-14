# Engines and synthesis

Synthesis in Parlo is a client that speaks JSON lines to a persistent
engine process (`speak` one part, `bye` at the end), streams 16-bit PCM
back, and joins the parts with silence. Text is cut into parts at sentence
ends (`parts_of_within` in `crates/parlo-cli/src/synth.rs`) and each part is at
most the characters the engine declares (`text_bound`, 400 for OmniVoice, Fish,
Chatterbox, Qwen and XTTS, 6 000 for none of them and 4 000 everywhere else).
A part the engine would refuse is never sent: the text is asked in two pieces
instead. The silence between parts is drawn from the
part itself, never random, so the same text always reads with the same
pauses. The character the part ends on sets how long that silence is: a
question hangs longest, then an exclamation, then a full stop, a colon, a
comma, and a part that was cut mid-sentence gets almost none, because the
sentence has not ended. The part's own text adds a deterministic nudge on top,
and a longer part adds a little breath. A pace the caller asked for moves the same way, 0.96 to 1.04 of
it, chosen from the part and its position, so consecutive sentences do not
share one speed. A read that names no pace sends none, so the engine keeps
its own base, and a stretched engine keeps one pace for the whole request
because the factor changes the sample rate and the stream carries a single
rate.

Each part is levelled before it is handed over: a gain of at most 1.4 and
at least 0.7 pulls a part toward a common loudness, with a ceiling at
32000 so no sample clips, and a part already at that level is left
alone. Measured on this machine, three sentences of three Pocket voices
differ by 1.0 to 1.5 dB in loudness, which is the drift this corrects.

The `emotion` level rides two ways. An engine that declares emotion
receives it on the wire. Every other engine receives it as delivery: the
level moves the target loudness between 0.8 and 1.2 of the common one, so
a low number reads softer and a high number reads louder. That is a change
in level, not emotion in the model, and the documentation says so.

Engines and measured behaviour (`docs/BENCHMARKS.md` carries the numbers
and their conditions):

- Kokoro 82M. First choice for English, Spanish, French, Italian, Hindi,
  Japanese and Chinese. Read-back word error is near zero in those
  languages on this machine.
- Pocket TTS. The Kyutai neural voice carried for narration, now a reading
  engine. Warm real-time factor 0.51 in Portuguese on a 12-core CPU with
  no GPU, 24 kHz output. Its Portuguese voices read with a Brazilian
  accent; the maintainer rated all twenty by ear (two sentences each,
  descriptive means only, below the five-rating panel minimum) in
  `docs/eval/runs/2026-12-07-pocket-pt-sheet.json`. Piper `Parlo Portugal`
  stays the European Portuguese default.
- Piper. Small, fast, the European Portuguese and Welsh voices.
- sherpa-onnx. Their exports of the Piper voices.

Digits are expanded before the model sees them in the seven languages the
Pocket voices read (`engines/tts-pocket/spoken.py`): numbers (including
millions and thousands separators), hours, percentages, currency amounts in
euros, dollars and pounds, and ordinals become words. Grammar follows each
language: French soixante/quatre-vingt, German and Dutch unit-first
compounds, Spanish veintiuno, Italian ventitré, the Italian `un euro` and
`duemila`. Other engines normalize their own text. The text cut into parts never falls after an abbreviation
(`Sr.`, `Dr.`, `etc.`) or a single capital initial, so the pause between
parts never lands mid-name.

Licensing model for non-commercial model weights.

A model whose weights are non-commercial (Creative Commons NC, or a
research-only licence) is never bundled with Parlo and Parlo never
redistributes it. The weights enter the machine only by download from the
model's own public source at the moment the user chooses the engine, so
the download itself already carries the original licence. Before the
engine runs, the app shows the licence and what it forbids (commercial
use of the model, commercial use of the audio it generates, redistribution)
and the engine stays locked until the user ticks that they accept it for
their own use. Parlo makes no promise of commercial use for such engines,
never appears beside them in advertising, and drops the engine if the
project ever becomes monetised. The audio generated with such a model is
not the model's licence's to reuse commercially: a user who wants it for
paid work needs a separate licence from the rights holder. Model weights
under Apache-2.0, MIT or CC-BY carry no such gate. The per-model licences,
their uses, and the fine-tuning rules live in `docs/MODEL_LICENSES.md`.

A direction from the client — tone, pacing, emotion, character and context —
is the same delivery, resolved into one plan before the engine is asked: a
pace, a level of expression, a length for the pauses and a shelf on the wave.
The pace and the level travel the paths above. The pauses and the shelf are
carried out on the whole wave after the last part arrives, so every engine
takes them and none of them changes the speaker. The shelf splits the wave at
320 Hz and moves the high part by up to 6 dB. A run of samples below 48, which
is about -56 dBFS, and longer than 50 ms is a pause, and it takes the factor the
words ask for, between 0.7 and 1.4. The words are a fixed list in
`crates/parlo-cli/src/direction.rs`; a word outside it is refused and never
ignored. A tag inside the text carries the same plan for the words after it:
`[warm]`, `[bright]`, `[serious]` and `[playful]` set the shelf on that
segment, and every engine takes it, streaming included.

Limits, stated plainly:

- No neural European Portuguese voice exists in this build besides the
  small Piper one. A natural European voice needs either a larger model
  or a clone of a recorded European voice with consent.
- Prosody inside a sentence (word-level stress, intonation, emphasis,
  mid-phrase pacing) lives in the model weights. Code controls pause
  length between parts, speed, and level. It does not add emotion,
  breaths or filler words the model never generated.
- Cloning engines (Chatterbox, XTTS, VoxCPM, CosyVoice) wait behind a
  switch in the app; Pocket does not clone.

Emotion rides a second engine, never the read engine, with the same voice.

VoiceStudio 0.5.8 states it plainly, in our words: emotion is not available
with OmniVoice; IndexTTS2 offers graduated emotion; CosyVoice 3 and VoxCPM2
take a written direction. The reason is measured, not aesthetic: OmniVoice
`generate()` has no emotion knob and its maintainer calls emotion "out of
scope" without annotated data (issue #78) — the model only knows 13 inline
non-verbal tags `[laughter]`, `[sigh]`, `[question-*]`, `[surprise-*]`,
`[confirmation-en]`, `[dissatisfaction-hnn]` (its `_NONVERBAL_PATTERN`).
Measured here on 12 December 2026 with the model on this CPU (bfloat16,
16 steps, no GPU): `[laughter]` changes the read (2.24 s against 1.87 s,
frequency band under 300 Hz falls from 0.258 to 0.007); `[sigh]` is breathier
(high band 0.249 against 0.071). So sounds the model owns ride its own text.
Named emotions ride a different one. Chatterbox is MIT but its plain 500M
model has no inline tags at all — only the Turbo class reads `[laugh]` — so
our earlier `[laughter]` pass into it was dropped; the `emotion` flag stays
the only thing it receives.

The routing in `speak_directives_in` (`serve/session/speech.rs`) decides
once per read:

- Segments that carry a named emotion (`[excited]`, `[sad]`, `[angry]`,
  `[calm]`, and their equivalents in the word list) set `Segment.tone` to
  the name the engine reads (`directive.rs`, `directive/tests.rs`). The first
  tone carries the whole read, because an engine acts one emotion at a time;
  `tone_of` returns it and `plain_text` joins the words without their tags.
  The acted stretch is then cut at sentence ends and asked one part at a time,
  so the first sentence is joined before the last one is written, and each part
  is cached on its own, so a paragraph that changes one sentence keeps the
  audio of the others.
- The tone engine is chosen by the language the read asks for. IndexTTS-2
  covers English and Chinese, where it takes the emotion as an eight number
  vector beside the reference recording. Fish S2-Pro covers the wider list
  (Portuguese, Spanish, French, German, Italian, Japanese, Korean, Russian,
  Dutch and more), where the emotion rides as a cue at the start of the text
  (`[excited]`) and the timbre still comes from the same reference. Both
  are non commercial, so each needs its licence accepted here.
- A written direction the caller sends rides CosyVoice with that direction
  and the same voice.
- Sample rates differ per engine (IndexTTS2 22 050 Hz), so a read never
  mixes engines mid-text: one read, one engine, joined afterwards by the
  same silence plan as every other read.

"Same voice" is the voice's reference recording: built-in voices carry one
in the voice store, and an OmniVoice designed voice gets a short sample
rendered with that design and cached, because the design string alone is
not a recording. IndexTTS2 disentangles timbre from emotion, so the voice
stays and only the emotion moves. The read result names the engine that
acted the emotion, and the read page asks without `stream` when the text
carries a tag, because a tagged read is acted in one piece.

Not fine-tuning OmniVoice for this: it needs GPU-days of annotated data,
its weights are CC-BY-NC but its audio tokenizer carries the Higgs Audio 2
community licence and a Llama 3 licence with a 100 k users a year ceiling.
Cross-engine prosody transfer was rejected on published results: it leaks
timbre and drops prosody similarity against one expressive engine reading
in context. The RX 6500 XT helps nothing for torch on Windows; these two
engines run on the CPU here and that sets the sentence time, which is
honest in the table. The DirectML route is closed by three independent facts,
all measured on 13 December 2026 on this machine: torch-directml 0.2.5 pins
torch==2.4.1, omnivoice (every published version, 0.1.0 to 0.2.1) requires
transformers>=5.3.0, and transformers 5.x refuses torch below 2.6 and uses
its newer APIs (DTensor lives at torch.distributed.tensor there, not at
torch.distributed._tensor, and placement modules need _StridedShard), so the
gate bypass reveals a second missing API. No combination installs. The only
route that remains is an ONNX export of the 28 layer model run by ONNX
Runtime's DirectML execution provider, which has no torch version at all.
That is a export and runtime build of its own, and it stays unbuilt until
it is written as its own milestone: shipping a half-replicated sampler
would change the audio it reads. Half of that build was written today and
killed by measurement. The right export is the dynamo one (torch.onnx with
onnxscript, dynamic batch and sequence): with a wrapper that calls the
embeddings, the transformer and the audio heads, its logits match torch
fp16 (argmax agreement 1.0, mean absolute difference 0.0008) on CPU ONNX
Runtime, at 180 tokens as at 32. The classic TorchScript export runs on the
DirectML provider (0.075 s per forward against 0.266 s on the CPU provider
for a 2x32 prompt) but its values are uncorrelated with torch, because the
tracer freezes the causal-mask rule and the cache in the way transformers
5.27 builds them. The dynamo graph runs correctly on the CPU provider and
the DirectML provider rejects one of its Reshape nodes at run time
(E_INVALIDARG on node_view_2), with the mem-pattern and the graph optimizer
both off, and at opset 19 as at 18. So the runtime exists on paper and the
execution provider cannot run it: the graphs that are right do not run,
and the graphs that run are wrong. What is left is a graph surgery on the
attention reshapes, or a different provider snap, and neither is a fix I
can pose as engineering today.

Graph surgery had one variant worth trying before it was called dead:
remove the dynamic shapes. A forward at a fixed 256 tokens and two rows,
exported with the dynamo path in fp16 and in fp32, has no Reshape that
depends on an input. DirectML refuses both at the moment the session is
built, with `E_INVALIDARG` from the operator layer and no operator named,
with graph fusion on and off. A two node MatMul builds and runs on the
same card in the same runtime, so the card and the runtime are healthy and
the refusal belongs to this graph. The same fp32 graph runs correctly on
the processor provider (argmax agreement 1.0, largest difference 0.0001)
at 2.3 to 2.5 s per forward, against 2.7 to 2.9 s for torch on the same
shape and the same six threads. That 12 to 15% is the last real speedup
found, and it does not pay for writing the sampler again. The processor
levers are closed by measurement too: bf16 is 4.7 times slower because Zen
2 has no half precision arithmetic, eight and ten threads sit inside the
run-to-run spread of six, and thread pinning is slower than leaving the
scheduler alone. The reasoning is in `docs/BENCHMARKS.md` with every
number and its conditions.

Measured on this machine (16 GB of memory, no GPU that torch can use):

- IndexTTS-2 weights plus its auxiliary models (w2v-BERT 2.0, MaskGCT
  semantic codec, CAMPPlus, BigVGAN) take 10.7 GB on disk, 5.2 GB of it in
  `hf_cache`.
- Its own loader calls `torch.load` on `gpt.pth` (3.4 GB) and on `s2mel.pth`
  (1.2 GB) and then copies them into the model, so the free memory fell to
  0.3 GB of 8.6 GB and the process died with code 139.
- Reading the two checkpoints with `mmap=True` removes that second copy: the
  tensors come from the file and Windows can reclaim those pages. With the
  same weights and the same machine the model then loads in 28.5 s and the
  lowest free memory stays at 2.9 GB. `torch` is 2.8.0+cpu, Python 3.11.9.
- On this CPU a 2.51 s sentence takes 77.2 s and a 3.34 s sentence 86.5 s,
  at 22 050 Hz. So the engine runs here, and it is slow: about 30 times the
  length of what it reads.
- `use_fp16` does nothing on the CPU, because the engine forces it off when
  the device is not a GPU.
- Because of that, the read page names the engine that acts the emotion in
  the chosen language, or says plainly that no installed engine acts one
  there. The choice follows `/engines`, which reports each engine's
  languages, instalment and `tone` flag.
- The sidecar's tone table needs no model: `vector_of` turns each of the 14
  tags the reader sends into the eight number vector, and the Python tests
  run in 0.03 s.

## How a small set of models gives a large voice catalogue

VoiceStudio 0.5.8 installs three to five models per level and still offers
a gallery of more than a thousand voices. The gallery is not a set of
weights: it is a list of descriptions that one zero-shot model reads.
Read from its voice-design taxonomy and its gallery client (AGPL, read
only, noted in our words).

- A voice is a short instruct string, one tag per category: gender (two),
age (five), pitch (five), whisper (one), English accent (ten) and
Chinese dialect (twelve). The engine takes the instruct and the text and
returns audio; no weights belong to a voice.
- Language is not a tag. The instruct carries no language, and the model
reads the sample text in any language it knows. An accent tag exists only
for English and a dialect tag only for Chinese; any other pairing is
refused before synthesis.
- The list is the product of the axes, pruned of pairs a person cannot
have: no child with a very low pitch, no teenager with a very low pitch,
no elderly with a very high pitch, and whisper only for adult voices at
low or moderate pitch.
- Measured with that module run on this machine: 1 126 voices in total,
51 curated and named across seven use-case categories, 595 English, 504
Chinese and 27 across nine more languages (Spanish, French, German,
Italian, Portuguese, Russian, Hindi, Japanese, Korean). The curated set
is listed first and the generated set fills "browse all".
- The id is a digest of the instruct and the language, so the list is the
same on every machine and needs no file per voice.
- Previews are rendered once, then published as a signed set of small
files, one per voice, so a first run plays every voice before the 2.4 GB
model is loaded.

The other engines use fewer axes for the same result: Kokoro 82M reads 54
speakers from one 310 MB file, and Qwen3-TTS carries nine preset speakers
in one checkpoint. Piper ships one small model per voice and makes up for
it with a small model.

What this means for Parlo:

- The pack that carries the catalogue is Parlo v1, the fine-tune of OmniVoice
that `docs/FINETUNE.md` describes. One row in the model manager says "Parlo
v1, fine-tuned from OmniVoice, 600+ languages", and every designed voice
below it reads with that one checkpoint. The tune adds the thing the
reference does not have: the same speaker in every language.
- The catalogue already carries this shape. The 54 Kokoro rows share one
weight, and a row can hold accent, gender, tone and variant. A designed
voice is a row too, but nothing generates rows from axes yet.
- `catalogue()` in `crates/parlo-cli/src/voices/catalogue.rs` hides every
engine that clones, so the largest model in the build has no voice in the
list. That filter is the first thing the change removes.
- `engines/tts-omnivoice/serve.py` accepts a reference recording and no
instruct, so OmniVoice can only copy a voice a user already recorded.
- The design path in `crates/parlo-cli/src/design.rs` has four axes (age,
gender, pace, timbre) plus a free accent, and its words reach only VoxCPM
or CosyVoice when `PARLO_TTS_DESIGN=1`. Pitch and whisper are missing
from the axes, and pace is ours, not a tag the model reads.

Three steps, in this order:

1. OmniVoice takes `instruct` on the wire beside `ref_audio`, with the
tag whitelist the model itself validates, so one request can design a
voice or clone one.
2. The design axes gain pitch and whisper, and the catalogue gains a
generated section built from those axes, pruned, with ids derived from
the instruct and the language.
3. The gallery lists the curated set first, one preview each, and a search
over the whole list.

Not done, and why: OmniVoice is not installed on this machine (no module,
no weights under `models/omnivoice`), so no designed voice can be measured
here yet. No voice enters the catalogue before it reads on this machine,
and the note then names its languages and its result.

The full parity method (`docs/plan/STUDY_METHOD.md`) does not exist yet;
this note records measured facts so synthesis work has a floor to stand
on, not a finished study.

## The multilingual translator route

VoiceStudio carries one multilingual translator instead of a pack per
direction. The closest permissively measurable choice was not usable: the
build's pairs are CC-BY-4.0 and Apache-2.0, small, and already measured, so
they stay the path.

What was added: `facebook/nllb-200-distilled-600M`, one checkpoint for 24
languages, reached through `transformers` on the processor, in
`engines/cascade/parlo_cascade/nllb.py`. It is chosen only when
`PARLO_CASCADE_MT=nllb` and its files are under `<models>/nllb-200`, between
the environment's own pair and the Argos lookup that already existed. Its
licence is CC-BY-NC-4.0, so it is never the default and its receipt is
written before its files arrive.

Measured here on 9 December 2026 on one sentence per pair: pt to en answers
in 3.38 s after an 8.32 s load, en to fr in 6.77 s after 11.59 s, both on the
processor, and the pt to en sentence loses its verb. One sentence is not a
pair, so `docs/LANGUAGES.md` claims these two and nothing else.

## What the remaining audio controls would cost

Three controls are left from the reference: a bit depth menu, a denoise pass
over the reference, and a panel that shows what a step count costs the voice.
None of them ships yet, and each has a reason.

Bit depth. OmniVoice returns 16-bit samples at 24 kHz. Writing 24 or 32 bits
from that data adds bytes and no detail, because the information was never
there. Depth pays when a chain sums many channels or moves a fader by tens of
dB; a read from one model goes straight to a player. The file stays 16-bit.

Reference denoise. A spectral gate removes room noise, and with it the breath
and the sibilants that carry a clone. The 15 s reference used in the clone
tests scores 0.72 against its own reading at 32 steps; no pair has been
measured with a gate in front of it, so the change would be a guess with a
real chance of lowering that number. The gate is now reachable as
`denoise: true` on `POST /voice/match`, which measures the same reference with
and without it, and it stays off by default until that run shows it keeps the
similarity.

Parlo Afina. The endpoint and the panel ship. `POST /voice/match` reads one
short sentence at the requested count and runs `voice_match::score` on it, and
the Voices page offers 8, 16, 24 and 32 steps beside the number. On this
machine that probe costs 67.9 s at 8 steps, 104.8 s at 16 and 229.7 s at 32, so
the panel names the wait instead of caching a guess, and every number it shows
was measured on the person's own reference. The engine takes `steps` on the
wire, so no restart sits between two counts.

Measured on 13 December 2026, Ryzen 5 3600, 15.9 GB, processor only, a 15 s
reference: 32 steps read in 229.7 s and matched 0.72, 16 in 104.8 s and 0.58,
8 in 67.9 s and 0.13.

Where the time goes. A read at 32 steps costs 229.7 s on this processor, and
one total says nothing about which stage to attack. The adapter now writes the
model load, the clone prompt, every take and the encoding to its log with a
millisecond count, so the next run answers that question with four numbers
instead of one. The same run showed the wire is not the problem: base64 costs
about 3 ms for a five second sentence, 0.006% of the wait, so the protocol
keeps its shape.

Warming one voice. `load` used to build the clone prompt of every installed
reference. Each cold prompt transcribes its reference, and the adapter frees
the transcriber after each one, so a start with three cold references loaded
the same 3 GB model three times. The request now carries the voice it is about
to read, and only that prompt is built. A request with no voice still warms
them all, which is what the setup screen wants.

The weights are on this machine after all, under `engines/cascade/models/omnivoice`,
which `models_root()` finds through its cascade fallback. Measured there on
13 December 2026, Ryzen 5 3600, 15.9 GB, processor only, six threads, fp32, a
5.26 s reference and a 3.7 s sentence: the load is 5.97 s, the clone prompt is
35.28 s, and the read is 23.89 s at 8 steps, 47.98 s at 16, 72.65 s at 24 and
93.46 s at 32. The step count is the whole cost, at about 3 s per step, and the
prompt is paid once per reference because it is cached beside it.

Four levers were measured and all four are closed. Guidance at 0 instead of 2.0
saves 4%, so the guided and unguided passes are not two full runs here. Twelve
threads against six is inside the run-to-run spread and four is 25% slower, so
the physical core count is already the knee. Dynamic int8 on the language model
saves 5% and changes the audio, which is the wrong trade for a clone. What is
left is the step count, which costs similarity, and a runtime faster than this
processor.

The retry loop is not a cost in practice. A normal take scores 4 strong blocks
against the 3 it needs, so the second and third takes almost never run.

Reading steps. A cloned voice is made in steps, and the count decides both the
wait and how much of the reference survives. It now travels with the voice: the
client declares it on the cloned row of `PARLO_TTS_MODELS`, the adapter holds it
beside the reference, and a request that names its own count still wins. A voice
that declares none falls back to `PARLO_OMNIVOICE_STEPS` and then to 32. The
count is a setting in the app and the engine restarts when it changes, because
the declaration it was started with is the one it keeps.

Measured with the declaration carrying 16 and a request carrying none: the log
says `steps=16`, and the read of `Bom dia.` took 28.6 s against 58.3 s at 32.

The sentence now reaches the model as written. The adapter used to drop the
closing full stop and to raise a short opening one to an exclamation. Both were
measured: the full stop adds no trailing silence (0.114 s against 0.113 s), and
1.53 s of audio against 1.71 s. A rewrite that changes what the model reads
needs a reason, and this one had none on the numbers. The ear has not been
consulted, so this is a change to re-check with headphones before a release.

The clone prompt is paid once per reference and no earlier read pays it. A clone
writes the reference with `keep_reference` and then narrates through it, so the
prompt is built and saved inside the clone request. `/voice/match` keeps its
cleaned reference at a stable path (`<voice>-denoised`), so the denoised variant
caches the same way.

## Zonos3-Mini, built and measured on this machine

Zyphra's ZONOS3-Mini is the first engine here that carries emotion, whisper,
pace and voice design in one Apache-2.0 checkpoint of 1.2 GB, and it runs on
the processor without a GPU. It was built and measured on 14 December 2026,
Ryzen 5 3600, 15.9 GB, processor only, before any Parlo code was written for
it.

Build. The CMake project lives in `servers/ggml` of the checkout, not at its
root, and the README's `cmake -B build` from the root fails for that reason.
With CMake 3.31.5, Ninja 1.12.1 and the machine's MSVC 14.44 toolchain the
build needs no source patch: the two patches reported publicly for the MSVC
`head` member and the Japanese text did not apply to this version. One thing
does bite: the text normalization is a Rust static library built by cargo, and
the machine's default Rust toolchain is GNU, which writes
`libzyphra_textnorm.a` where the MSVC link expects `zyphra_textnorm.lib`, so
the link stops with LNK1181. Building that crate with
`RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc` makes it compile and link.
The backup route is llama.cpp, whose llama-tts reads the same GGUF files.

Weights. The README names `zonos3-ptq.gguf` and the release carries
`backbone-ptq.gguf`, so the README's own download line returns a 15 byte
"Entry not found". The four files that matter weigh 663 150 624 B, 452 325 440
B, 45 385 728 B and 204 960 B for the backbone, the `keep2` decoder, the
speaker encoder and the steering bundle: 1 161 066 752 B together. The full
size decoder `zac.gguf` is an optional extra and was not taken.

Startup and speed. The server warms the backbone in 3 991 ms and serves on the
processor with 4 decoder threads and batch 8. A Portuguese sentence of 95
characters came back as 7.8 s of audio at 44 100 Hz in 6.40 s on the first
call and 6.71 s on the second, which is a real-time factor of 0.86. A shorter
Portuguese sentence returned 4.33 s of audio in 3.51 s, a factor of 0.81. The
same text with the same seed returns byte identical audio, so the cache a read
writes stays valid.

Controls, all answered with 200 on this build: `mood.valence`, `mood.arousal`,
`emotions.happy`, `emotions.angry`, `emotions.sad`, `delivery.tempo`, and
`delivery.whisper` inside a `control_spans` entry over a character range. A
preset name sent as a control key, `{"happy": 4}`, is refused with 400: the
presets are a menu over the controls, not controls themselves. The bundle
offers 23 emotions — adoring, angry, confused, content, cute, desirous,
disappointed, disgusted, distressed, ecstatic, embarrassed, fearful, guilty,
happy, interested, pained, proud, realizing, relieved, sad, scared, serene,
surprised — and the presets publish a measured dose for five of them: angry
and happy and calm 4, sad 6, confused 3, scared 12.

Portuguese voices ship with the release. `Leonor_pt_F_1` and `Thiago_pt_M_1`
came back from `GET /v2/speakers` as `default_e11f53895cad62fa` and
`default_4562e98e005b69cc`, each 192 numbers, each with a preview. So the
accent problem the plan feared does not exist: the language field is `pt_br`
and the speaker is a Portuguese recording.

Not measured yet, and nothing is claimed for it: the ear, the word error rate,
the time to the first streamed chunk, the same run on the graphics card, and
the number normalisation in Portuguese.

## What Zonos3-Mini made of this plan, shipped

Everything below was checked on this machine on 14 December 2026.

Zonos3-Mini is the fifth engine in the registry and the first commercial one
that acts an emotion. It brings nine voices, seven of them English and two
Portuguese, and reads 43 languages from one checkpoint:

- `engines/tts-zonos3/serve.py` speaks the same JSON protocol as every other
  sidecar: `hello`, `speak`, `load`, `cancel`, `bye`. It starts
  `zonos3-server` on demand, asks for a wave, and hands back 44.1 kHz PCM16.
- The request carries the language, the speaker and `seed: 1`, so a repeat of
  the same text is the same audio. `start_immediately` is not sent: this
  checkpoint has no start token and the server refuses the field with a 400,
  which is how the first read through the app failed until it was removed.
- A read aloud tag becomes a control, not text: `[warm]` reaches the engine as
  `emotions.content` and `mood.valence`, `[tender]` as `delivery.whisper`, a
  pace tag as `delivery.tempo`. The fourteen tones the tag parser produces
  all have a place on the engine's menu, and a tone with no equivalent is
  refused instead of approximated. The engine's own presets are not used as
  they are: measured on one sentence they span 14 dB and 1.6 s, from angry at
  -17.0 dB to calm at -31.3 dB, and the doses were cut until every tone sits
  within 4.7 dB and 1.0 s of the plain read. The table is in
  `docs/BENCHMARKS.md`.
- The nine voices are registry models, catalogue rows with real sha256 sums in
  `catalog/manifests/zonos3-voice-en.json`, and installer units
  `voice-zonos3-*`: one download of 1.1 GB brings the weights and the voices.
  The English voice is the one the models page shows, so the engine installs
  from that page like any other.
- The English voice lists all 43 languages, the other eight list what their
  recording reads. `voice::emotion::acts_tone` asks the voice, not the engine,
  so a Portuguese voice carries the emotion and an engine installed without its
  weights never claims a tone.

Measured: real-time factor 0.86 on a 95 character Portuguese sentence and 0.81
on a shorter one, on the processor; 3 991 ms of warm-up; byte identical audio
for the same seed; 44 100 Hz; every control above answering 200 and a preset
name answering 400. The row is in `docs/BENCHMARKS.md` with its conditions.

Not measured, and nothing is claimed for it: the ear, the word error rate, the
time to the first streamed chunk, the same run on a graphics card, and number
normalisation outside English. Nobody has listened to the waves yet.

Read through the app on this machine: the English voice was installed from the
models page, `POST /v1/text-to-speech/voice-zonos3-en` answered 200 with 2.73 s
of audio in 11.83 s on the first call and 0.22 s from the cache on the second,
and three warm English sentences read at real time factors of 1.40, 0.90 and
0.83. The engine binary is not installed by the download: `zonos3-server.exe`
and its three `ggml` DLLs have to sit in `<models>/zonos3` beside the weights,
and the adapter says so in a sentence when they are missing.
