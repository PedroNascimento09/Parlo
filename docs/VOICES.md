# Voices

Every voice Parlo shows has a name, an engine and a licence. The name is the
label the product gives the voice; the speaker column is what the engine's pack
calls it, and it is the id a client can still ask for. Only the voices this
project builds carry the Parlo name; a voice that comes from another model is
named after its speaker, and the engine stays beside it.

The names are ours to choose. The weights are not: Kokoro 82M is Apache-2.0 from
its publisher, Piper is GPL-3.0-or-later with MIT voices, and sherpa-onnx is
Apache-2.0 with MIT voices and GPL espeak-ng phonemes. [LICENSES.md](LICENSES.md)
and [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) carry the notices, and the
engine's card in the app names them too.

## Kokoro 82M

One 310 MB model reads all fifty four voices below, at 24 kHz. American English
is the unmarked accent; British English is named in the label.

| Name | Speaker | Language |
|---|---|---|
| Ava | `af_heart` | English |
| Nora | `af_alloy` | English |
| Chloe | `af_aoede` | English |
| Bella | `af_bella` | English |
| Jessica | `af_jessica` | English |
| Cora | `af_kore` | English |
| Nicole | `af_nicole` | English |
| Nova | `af_nova` | English |
| River | `af_river` | English |
| Sarah | `af_sarah` | English |
| Sky | `af_sky` | English |
| Adam | `am_adam` | English |
| Echo | `am_echo` | English |
| Eric | `am_eric` | English |
| Finn | `am_fenrir` | English |
| Liam | `am_liam` | English |
| Michael | `am_michael` | English |
| Owen | `am_onyx` | English |
| Puck | `am_puck` | English |
| Nick | `am_santa` | English |
| Alice (British) | `bf_alice` | English |
| Emma (British) | `bf_emma` | English |
| Isabella (British) | `bf_isabella` | English |
| Lily (British) | `bf_lily` | English |
| Daniel (British) | `bm_daniel` | English |
| Felix (British) | `bm_fable` | English |
| George (British) | `bm_george` | English |
| Lewis (British) | `bm_lewis` | English |
| Lucía | `ef_dora` | Spanish |
| Mateo | `em_alex` | Spanish |
| Hugo | `em_santa` | Spanish |
| Camille | `ff_siwis` | French |
| Ananya | `hf_alpha` | Hindi |
| Priya | `hf_beta` | Hindi |
| Arjun | `hm_omega` | Hindi |
| Rohan | `hm_psi` | Hindi |
| Giulia | `if_sara` | Italian |
| Marco | `im_nicola` | Italian |
| Aoi | `jf_alpha` | Japanese |
| Hina | `jf_gongitsune` | Japanese |
| Yui | `jf_nezumi` | Japanese |
| Sakura | `jf_tebukuro` | Japanese |
| Haru | `jm_kumo` | Japanese |
| Inês | `pf_dora` | Portuguese, Brazilian accent |
| Duarte | `pm_alex` | Portuguese, Brazilian accent |
| Tomás | `pm_santa` | Portuguese, Brazilian accent |
| Mei | `zf_xiaobei` | Chinese |
| Lin | `zf_xiaoni` | Chinese |
| Xinyi | `zf_xiaoxiao` | Chinese |
| Yue | `zf_xiaoyi` | Chinese |
| Wei | `zm_yunjian` | Chinese |
| Jun | `zm_yunxi` | Chinese |
| Hao | `zm_yunxia` | Chinese |
| Ming | `zm_yunyang` | Chinese |

The three Portuguese voices are labelled as Brazilian on purpose: Kokoro's card
gives that accent, and the product does not pass it off as European. The
European voice is Portugal, from Piper.

## Piper

One voice per language, 22 050 Hz, a few tens of megabytes each.

| Name | Language |
|---|---|
| Portugal | European Portuguese |
| Brasil | Brazilian Portuguese |
| English | English |
| Español | Spanish |
| Français | French |
| Deutsch | German |
| Italiano | Italian |
| Nederlands | Dutch |
| Русский | Russian |
| Polski | Polish |
| Svenska | Swedish |
| Čeština | Czech |
| Dansk | Danish |
| Suomi | Finnish |
| Ελληνικά | Greek |
| Română | Romanian |
| Magyar | Hungarian |
| Türkçe | Turkish |
| Українська | Ukrainian |
| Català | Catalan |

## Pocket TTS

One neural voice per language, 24 kHz, weights under CC-BY-4.0, downloaded on
first use. The catalogue the model ships carries twenty six speaker prompts;
the first seven below are the per language defaults, the same ones
`parlo voice say` reads with, and the twenty Portuguese
speakers below are the rest of the catalogue in the same model.

| Name | Speaker | Language |
|---|---|---|
| Rafael | `rafael` | European Portuguese |
| Alba | `alba` | English |
| Estelle | `estelle` | French |
| Giovanni | `giovanni` | Italian |
| Lola | `lola` | Spanish |
| Juergen | `juergen` | German |
| Daan | `daan` | Dutch |
| Anna | `anna` | Portuguese, Brazilian accent |
| Azelma | `azelma` | Portuguese, Brazilian accent |
| Bill | `bill_boerst` | Portuguese, Brazilian accent |
| Caro | `caro_davy` | Portuguese, Brazilian accent |
| Charles | `charles` | Portuguese, Brazilian accent |
| Cosette | `cosette` | Portuguese, Brazilian accent |
| Eponine | `eponine` | Portuguese, Brazilian accent |
| Eve | `eve` | Portuguese, Brazilian accent |
| Fantine | `fantine` | Portuguese, Brazilian accent |
| George | `george` | Portuguese, Brazilian accent |
| Javert | `javert` | Portuguese, Brazilian accent |
| Jean | `jean` | Portuguese, Brazilian accent |
| Marius | `marius` | Portuguese, Brazilian accent |
| Mary | `mary` | Portuguese, Brazilian accent |
| Michael | `michael` | Portuguese, Brazilian accent |
| Paul | `paul` | Portuguese, Brazilian accent |
| Peter | `peter_yearsley` | Portuguese, Brazilian accent |
| Stuart | `stuart_bell` | Portuguese, Brazilian accent |
| Vera | `vera` | Portuguese, Brazilian accent |

The twenty Portuguese speakers come from the one Portuguese model and each
was checked to generate audio here. Their accent is **not** European
Portuguese: the model reads them with a Brazilian accent, which is what the
maintainer heard on the sheet in `out/voice-sheet/`, and `Portugal` from Piper
stays the European voice the product picks first. A voice with a
stated accent comes from a real recording: clone one in the Cloning tab and it
becomes a profile with its own sample.

## Designed voices

A design engine builds a voice from words instead of shipping one. OmniVoice
reads a short string of tags: gender, age, pitch, whisper, accent and Chinese
dialect. Parlo lists the 1 098 voices those tags describe: two genders, five
ages, five pitches, ten English accents and twelve Chinese dialects, less the
pairs no person has, with whisper only for adult voices at low or moderate
pitch. Language is not a tag: the engine reads the text it is given, so one row
speaks every language the model knows.

The Levels page recommends this voice for Rich, Complete, Reading out
loud, Dictation and Dubbing. Light uses MOSS-TTS-Nano, with 20 languages,
and Balanced uses Supertonic-3, with 31 languages. The 3.1 GB model stays
out of the two lightest modes.

These are the only voices Parlo offers. The voices of the older engines are not
listed in the gallery, in a picker, in a preset list, in `/voices/catalogue` or
in `/v1/voices`; an id that names one is answered with 404. They stay on disk as
the last resort: when a stored choice names a designed voice and the designing
engine is gone, Parlo reads with the best voice that is installed instead of
leaving silence.

Measured on this machine on 9 December 2026, Windows, CPU only, OmniVoice
CC-BY-NC-4.0 weights of 3.1 GB, on the sentence "The valley had been quiet for
a hundred years.":

| Tags | Audio | Median pitch | Time |
|---|---|---|---|
| female, middle-aged, low pitch, british accent | 2.43 s | 186 Hz | 31 s |
| male, elderly, very low pitch | 2.82 s | 104 Hz | 27 s |
| female, young adult, high pitch, american accent | 2.66 s | 235 Hz | 27 s |

Measured again on 12 December 2026, same machine, a Portuguese sentence of
3.4 s at 6 threads, with the decoding steps changed:

| Steps | Time |
|---|---|
| 32, the default | 45 s |
| 24 | 33 s |
| 16 | 22 s |
| 12 | 17 s |

A cloned voice took 34 s for each sentence while the reference was handed to
the model again. With the clone prompt made once, each sentence took 11.3 s in
the same process and 26.5 s in a new one, which includes loading the model and
reading the prompt from disk. Making that prompt takes 24 to 26 s, and Parlo
keeps it next to the reference. Twelve threads did not help: 47 s against 45 s
at 32 steps.

The default is 16 steps. It halves the 45 s of 32 steps to 22 s on the 3.4 s
sentence, and the audio is valid; `PARLO_OMNIVOICE_STEPS` sets another count
from 4 to 64. Measured in the app on 12 December 2026, one designed voice,
16 steps, the model already loaded:

| Language | Audio | Time |
|---|---|---|
| pt | 2.08 s | 16.0 s |
| es | 2.32 s | 13.9 s |

The first request after the server starts took 70.8 s for two sentences,
because it loaded the model. Parakeet read the Spanish audio back word for
word and the Portuguese as "Bom dia, esta é uma prova da voz do Paro."

Measured through the Text to speech page on 12 December 2026, with the same
designed voice and the language sent by the selector:

| Read | Language | Audio | Time |
|---|---|---|---|
| "Bom dia. Esta é uma prova da voz do Parlo." | pt | 123 224 bytes, 2.8 s | 18.4 s |
| The same sentence after the engine had left memory | pt | 123 224 bytes, 2.8 s | 36.1 s |
| "Bo día. Esta é unha proba da voz do Parlo." | gl | 123 224 bytes, 2.8 s | 18.0 s |

Measured again on 12 December 2026, the same page, hot engine, a text of
several sentences read while the rest is still being made. A sentence the
engine cannot speak on its own, under 20 characters, goes with the next one.
A take whose samples are not centred is made again, up to three times:

| Read | First audio | Synthesis done | Audio |
|---|---|---|---|
| 3 sentences, pt | 15.89 s | 28.29 s | 228 524 B |
| 2 sentences, gl | 15.32 s | 28.33 s | 201 164 B |

Whisper medium, on the WAV the page received, read the Portuguese back as
"Bom dia, esta é uma prova da voz do Parlo. O áudio começa antes do fim." and
the Galician as "Esta é uma prova da voz do parlo. O audio começa antes do
final.": both sentences, in order. A text that starts with "Bom dia." alone
used to lose that sentence, because the engine answered with a DC offset
instead of speech and the page played it. The Galician "Bo día" made the
engine answer that way in all three tries, so it is refused with an error;
the two-sentence Galician text above is the one measured. A language outside
the 646, such as `zz`, is still refused with an error instead of silence.

The single-sentence path is unchanged: 27.26 s cold and 12.47 s hot on this
machine, and its request carries no stream.

Galician is not one of the 24 app languages; the page listed it under
"Declared by OmniVoice, not checked here", sent `language: "gl"`, and the
player received the WAV. The page shows 24 app languages and the 646 declared
ones, each group labelled. The 36.1 s read is the model load, not a slower
sentence: the engine leaves memory when the window has been behind for three
minutes, and the next read loads it again.

OmniVoice declares 646 languages in `engines/tts-omnivoice/languages.json`.
The app lists all of them and marks the ones beyond its own 24 as declared by
the model, not checked on this machine. The 26 languages on the voice rows are
the ones the designed voices were built for, not the model's limit. Arabic is
declared as `arb`; `ar` is mapped to it. A language outside the 646 is refused
with an error instead of falling back to no language.

A designed row is listed only when a design engine's weights are on disk. The
Parlo v1 fine-tune has no checkpoint yet, so these voices read with the base
model and the engine's name sits next to them. Pitch and pace were not rated by
a listener; the numbers above are what the wave shows.

## What a name does not say

No name here is a claim about how the voice sounds to a listener. The numbers
that exist are word error and times real audio, in [BENCHMARKS.md](BENCHMARKS.md),
and no listener panel has rated these voices. A voice keeps the name it has even
when the engine behind it changes, so a client that asks for `Ava` gets the
same voice until the pack it comes from is replaced on purpose, and a release
that changes that mapping says so.
