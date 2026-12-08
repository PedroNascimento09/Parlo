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

The full parity method (`docs/plan/STUDY_METHOD.md`) does not exist yet;
this note records measured facts so synthesis work has a floor to stand
on, not a finished study.
