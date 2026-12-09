# Voices

Every voice Parlo shows has a name, an engine and a licence. The Parlo name is
the label the product gives the voice; the speaker column is what the engine's
pack calls it, and it is the id a client can still ask for.

The names are ours to choose. The weights are not: Kokoro 82M is Apache-2.0 from
its publisher, Piper is GPL-3.0-or-later with MIT voices, and sherpa-onnx is
Apache-2.0 with MIT voices and GPL espeak-ng phonemes. [LICENSES.md](LICENSES.md)
and [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) carry the notices, and the
engine's card in the app names them too.

## Kokoro 82M

One 310 MB model reads all fifty four voices below, at 24 kHz. American English
is the unmarked accent; British English is named in the label.

| Parlo name | Speaker | Language |
|---|---|---|
| Parlo Ava | `af_heart` | English |
| Parlo Nora | `af_alloy` | English |
| Parlo Chloe | `af_aoede` | English |
| Parlo Bella | `af_bella` | English |
| Parlo Jessica | `af_jessica` | English |
| Parlo Cora | `af_kore` | English |
| Parlo Nicole | `af_nicole` | English |
| Parlo Nova | `af_nova` | English |
| Parlo River | `af_river` | English |
| Parlo Sarah | `af_sarah` | English |
| Parlo Sky | `af_sky` | English |
| Parlo Adam | `am_adam` | English |
| Parlo Echo | `am_echo` | English |
| Parlo Eric | `am_eric` | English |
| Parlo Finn | `am_fenrir` | English |
| Parlo Liam | `am_liam` | English |
| Parlo Michael | `am_michael` | English |
| Parlo Owen | `am_onyx` | English |
| Parlo Puck | `am_puck` | English |
| Parlo Nick | `am_santa` | English |
| Parlo Alice (British) | `bf_alice` | English |
| Parlo Emma (British) | `bf_emma` | English |
| Parlo Isabella (British) | `bf_isabella` | English |
| Parlo Lily (British) | `bf_lily` | English |
| Parlo Daniel (British) | `bm_daniel` | English |
| Parlo Felix (British) | `bm_fable` | English |
| Parlo George (British) | `bm_george` | English |
| Parlo Lewis (British) | `bm_lewis` | English |
| Parlo Lucía | `ef_dora` | Spanish |
| Parlo Mateo | `em_alex` | Spanish |
| Parlo Hugo | `em_santa` | Spanish |
| Parlo Camille | `ff_siwis` | French |
| Parlo Ananya | `hf_alpha` | Hindi |
| Parlo Priya | `hf_beta` | Hindi |
| Parlo Arjun | `hm_omega` | Hindi |
| Parlo Rohan | `hm_psi` | Hindi |
| Parlo Giulia | `if_sara` | Italian |
| Parlo Marco | `im_nicola` | Italian |
| Parlo Aoi | `jf_alpha` | Japanese |
| Parlo Hina | `jf_gongitsune` | Japanese |
| Parlo Yui | `jf_nezumi` | Japanese |
| Parlo Sakura | `jf_tebukuro` | Japanese |
| Parlo Haru | `jm_kumo` | Japanese |
| Parlo Inês | `pf_dora` | Portuguese, Brazilian accent |
| Parlo Duarte | `pm_alex` | Portuguese, Brazilian accent |
| Parlo Tomás | `pm_santa` | Portuguese, Brazilian accent |
| Parlo Mei | `zf_xiaobei` | Chinese |
| Parlo Lin | `zf_xiaoni` | Chinese |
| Parlo Xinyi | `zf_xiaoxiao` | Chinese |
| Parlo Yue | `zf_xiaoyi` | Chinese |
| Parlo Wei | `zm_yunjian` | Chinese |
| Parlo Jun | `zm_yunxi` | Chinese |
| Parlo Hao | `zm_yunxia` | Chinese |
| Parlo Ming | `zm_yunyang` | Chinese |

The three Portuguese voices are labelled as Brazilian on purpose: Kokoro's card
gives that accent, and the product does not pass it off as European. The
European voice is Parlo Portugal, from Piper.

## Piper

One voice per language, 22 050 Hz, a few tens of megabytes each.

| Parlo name | Language |
|---|---|
| Parlo Portugal | European Portuguese |
| Parlo Brasil | Brazilian Portuguese |
| Parlo English | English |
| Parlo Español | Spanish |
| Parlo Français | French |
| Parlo Deutsch | German |
| Parlo Italiano | Italian |
| Parlo Nederlands | Dutch |
| Parlo Русский | Russian |
| Parlo Polski | Polish |
| Parlo Svenska | Swedish |
| Parlo Čeština | Czech |
| Parlo Dansk | Danish |
| Parlo Suomi | Finnish |
| Parlo Ελληνικά | Greek |
| Parlo Română | Romanian |
| Parlo Magyar | Hungarian |
| Parlo Türkçe | Turkish |
| Parlo Українська | Ukrainian |
| Parlo Català | Catalan |

## Pocket TTS

One neural voice per language, 24 kHz, weights under CC-BY-4.0, downloaded on
first use. The catalogue the model ships carries twenty six speaker prompts;
the first seven below are the per language defaults, the same ones
`parlo voice say` reads with, and the twenty Portuguese
speakers below are the rest of the catalogue in the same model.

| Parlo name | Speaker | Language |
|---|---|---|
| Parlo Rafael | `rafael` | European Portuguese |
| Parlo Alba | `alba` | English |
| Parlo Estelle | `estelle` | French |
| Parlo Giovanni | `giovanni` | Italian |
| Parlo Lola | `lola` | Spanish |
| Parlo Juergen | `juergen` | German |
| Parlo Daan | `daan` | Dutch |
| Parlo Anna | `anna` | Portuguese, Brazilian accent |
| Parlo Azelma | `azelma` | Portuguese, Brazilian accent |
| Parlo Bill | `bill_boerst` | Portuguese, Brazilian accent |
| Parlo Caro | `caro_davy` | Portuguese, Brazilian accent |
| Parlo Charles | `charles` | Portuguese, Brazilian accent |
| Parlo Cosette | `cosette` | Portuguese, Brazilian accent |
| Parlo Eponine | `eponine` | Portuguese, Brazilian accent |
| Parlo Eve | `eve` | Portuguese, Brazilian accent |
| Parlo Fantine | `fantine` | Portuguese, Brazilian accent |
| Parlo George | `george` | Portuguese, Brazilian accent |
| Parlo Javert | `javert` | Portuguese, Brazilian accent |
| Parlo Jean | `jean` | Portuguese, Brazilian accent |
| Parlo Marius | `marius` | Portuguese, Brazilian accent |
| Parlo Mary | `mary` | Portuguese, Brazilian accent |
| Parlo Michael | `michael` | Portuguese, Brazilian accent |
| Parlo Paul | `paul` | Portuguese, Brazilian accent |
| Parlo Peter | `peter_yearsley` | Portuguese, Brazilian accent |
| Parlo Stuart | `stuart_bell` | Portuguese, Brazilian accent |
| Parlo Vera | `vera` | Portuguese, Brazilian accent |

The twenty Portuguese speakers come from the one Portuguese model and each
was checked to generate audio here. Their accent is **not** European
Portuguese: the model reads them with a Brazilian accent, which is what the
maintainer heard on the sheet in `out/voice-sheet/`, and `Parlo Portugal`
from Piper stays the European voice the product picks first. A voice with a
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

The Levels page recommends this voice for every level except the fastest one,
which the app labels Light (id `rapido`). Balanced, Rich, Complete, Reading out
loud, Dictation and Dubbing all name OmniVoice. Light keeps the small reader it
always had, because a 3.1 GB model is not light.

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

A designed row is listed only when a design engine's weights are on disk. The
Parlo v1 fine-tune has no checkpoint yet, so these voices read with the base
model and the engine's name sits next to them. Pitch and pace were not rated by
a listener; the numbers above are what the wave shows.

## What a name does not say

No name here is a claim about how the voice sounds to a listener. The numbers
that exist are word error and times real audio, in [BENCHMARKS.md](BENCHMARKS.md),
and no listener panel has rated these voices. A voice keeps the name it has even
when the engine behind it changes, so a client that asks for `Parlo Ava` gets the
same voice until the pack it comes from is replaced on purpose, and a release
that changes that mapping says so.
