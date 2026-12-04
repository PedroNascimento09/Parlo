# Translation in dictation

A dictation can be written in another language than the one spoken. The words
are what the recogniser heard, the translation is what goes into the program,
and the history keeps both.

## Where the choice lives

One value, `write`, on the settings: empty means write what was spoken,
otherwise a two letter code. `parlo config --write pt|off` sets it, `POST
/settings` with `{"write":"pt"}` does, Settings > Programs holds a per-program
override (`Write in`, `Default` leaving the global value), and the Translation
box in Settings decides whether a dictation with no `write` falls back to the
language on the other side of the pair. The reply carries `text` (what was
heard), `translation` (empty when it stayed as spoken), `note` (one sentence
when something was not available) and `write` (the language it ended in).

## How the engine does it

`CascadeEngine.write` transcribes, cleans, and then asks for a translator for
the target language. `mt.from_environment` finds a pack named
`translate-<from>_<to>` in, in order, `PARLO_MT_PACKS_DIR`, `<models>/mt`,
`%APPDATA%/argos-translate/packages` and
`~/.local/share/argos-translate/packages`, and loads it through Argos. The
translator is cached per language (three kept), so the second dictation of the
day costs nothing extra.

The log says one line when a translator is created, `translation: on, en to
pt`, and one line when there is none or it fails, `translation: off, because
<reason>; the words stay as spoken`. Both go to the error stream on purpose:
standard output of the sidecar is the JSON protocol with the binary, and a
plain line there is read as an answer and kills the engine (that is what the
first attempt at this logging did, and it turned every translated dictation
into a 500 until it was moved).

On the binary side `POST /dictate` checks the registry for `mt-<from>-<to>`
before it starts. A dictation that names its own language explicitly and has
no pack is refused with 400 and the pair in the sentence; a dictation that
inherits the pair and has no pack stays as spoken, says so in `note` and in
the log, and still writes the words. A pack that exists in the registry but
fails to load inside the engine is caught at runtime: the route reads the
audio again without translation, keeps the text, and logs why.

## What the two programs we compare with do

Handy has a single switch, `translate_to_english`, and it is gated on the
recogniser's `supports_translate` capability: it is Whisper's own translate
task, so it only ever produces English and a model without that capability
silently writes the source language instead

VoiceStudio translates with NLLB-200-distilled-600M in torch: floats on the
processor, half precision only on CUDA, weights installed on purpose at a
pinned revision and loaded from disk, and it is part of the dubbing flow
rather than a dictation.

Keeping the pairs Argos ships was the choice here because a pair is about a
hundred megabytes and reads one sentence on the processor in something like a
tenth of a second, while NLLB is around 2.5 GB before torch, and because a
pair works in both directions of any two of the twenty languages instead of
only into English. What NLLB does better on long paragraphs is not on trial
here: a dictation is one sentence.

## Seen here on 4 December 2026

A three second English recording (`en-01.wav`) with translation on answered
`The 8 o'clock train leaves from platform 3.` and `O comboio das 8 horas parte
da plataforma 3.` in 574 ms, with `translation: on, en to pt` in the log. The
same recording with the Translation box off answered the English text and an
empty translation, exactly as before. With `PARLO_MT_PACKS_DIR` pointing at an
empty folder the dictation still answered the full English text, the
translation was empty, `note` said `The translation was unavailable, so the
sentence stayed in the language spoken.`, and the log said `translation: off,
because no translation model for en->pt; run
engines/cascade/scripts/setup_models.py; the words stay as spoken`.

Six tests in `engines/cascade/tests/test_engine_write.py` hold this: a working
translator answers in the other language, a broken one keeps the words and
prints the reason, the same language never loads a translator, silence stays
empty, a missing pack keeps the words and says which pair, and a loaded pack
says which languages it writes.

## What is only written down

Nothing was measured with a pack that downloads badly or half way, and no
second pair was installed here, so the cache with three translators and the
400 for a pair without a pack are covered by reading the registry and the
route, not by a run. The interface has no new field of its own: the pair on
Settings > Languages plus the Translation box already decide the language a
dictation is written in, and `write` stays where it was, per program and in
the config.
