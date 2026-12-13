# Engines and synthesis

Synthesis in Parlo is a client that speaks JSON lines to a persistent
engine process (`speak` one part, `bye` at the end), streams 16-bit PCM
back, and joins the parts with silence. Text is cut into parts at sentence
ends (`parts_of` in `crates/parlo-cli/src/synth.rs`) and each part is at most `MAX_TEXT` characters. The silence between parts is drawn from the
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
honest in the table.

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
