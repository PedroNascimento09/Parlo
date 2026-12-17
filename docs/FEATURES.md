# Features, voices and licences

The checked inventory. `crates/parlo-cli/src/drift.rs` fails the build when a row here
and the code disagree, in either direction, and when `README.md`, `docs/ENGINES.md` or
`docs/LICENSES.md` attach a licence the code does not give an engine or a pipeline.
The root `LICENSES.md` is not read here: `tools/licenses.py index` writes it and CI fails
a hand edit, so the generator is its own check.

## Features

| Feature | Models |
|---|---|
| Dictation | parakeet, parakeet-v2, moonshine-base, moonshine-tiny, sensevoice, whisper-torch-large-v3-turbo, whisper-torch-large-v3, whisperx, whispercpp, sherpa-whisper-tiny, whisper, whisper-tiny, whisper-small, whisper-medium, whisper-large-v2, whisper-large-v3, whisper-large-v3-turbo, whisper-distil-large-v3, sherpa-stream-en, sherpa-stream-paraformer, sherpa-stream-zh, sherpa-stream-zh-en |
| Diarisation | pyannote-3.1, sortformer-v1 |
| Expressive read aloud | voice-zonos3-cillian, voice-zonos3-en, voice-zonos3-imogen, voice-zonos3-jett, voice-zonos3-leonor, voice-zonos3-rupert, voice-zonos3-sakura, voice-zonos3-thiago, voice-zonos3-willow, voice-chatterbox-en, voice-phonon-alfie, voice-phonon-bryony, voice-phonon-easton, voice-phonon-en, voice-phonon-hadley, voice-phonon-maeve, voice-phonon-miles |
| Meetings | speakers |
| Voice cloning | voice-confucius-clone, voice-dots-clone, voice-fish, voice-gpt-sovits-clone, voice-indextts-clone, voice-ming-clone, voice-moss-nano, voice-omnivoice, voice-qwen3-base, voice-voxcpm-clone, voice-xtts-multi |
| Fine-tuned voice | voice-parlo-v1 |
| Read aloud | voice-balcon-en, voice-br, voice-ca, voice-coqui-en, voice-cs, voice-csm-1b, voice-da, voice-de, voice-dia-en, voice-ekho-zh, voice-el, voice-en, voice-es, voice-espeak-en, voice-espeak-ng-pt, voice-festival-en, voice-fi, voice-flite-en, voice-fr, voice-hu, voice-it, voice-kitten-mini, voice-kokoro-af-alloy, voice-kokoro-af-aoede, voice-kokoro-af-bella, voice-kokoro-af-heart, voice-kokoro-af-jessica, voice-kokoro-af-kore, voice-kokoro-af-nicole, voice-kokoro-af-nova, voice-kokoro-af-river, voice-kokoro-af-sarah, voice-kokoro-af-sky, voice-kokoro-am-adam, voice-kokoro-am-echo, voice-kokoro-am-eric, voice-kokoro-am-fenrir, voice-kokoro-am-liam, voice-kokoro-am-michael, voice-kokoro-am-onyx, voice-kokoro-am-puck, voice-kokoro-am-santa, voice-kokoro-bf-alice, voice-kokoro-bf-emma, voice-kokoro-bf-isabella, voice-kokoro-bf-lily, voice-kokoro-bm-daniel, voice-kokoro-bm-fable, voice-kokoro-bm-george, voice-kokoro-bm-lewis, voice-kokoro-cli-en, voice-kokoro-ef-dora, voice-kokoro-em-alex, voice-kokoro-em-santa, voice-kokoro-en, voice-kokoro-ff-siwis, voice-kokoro-hf-alpha, voice-kokoro-hf-beta, voice-kokoro-hm-omega, voice-kokoro-hm-psi, voice-kokoro-if-sara, voice-kokoro-im-nicola, voice-kokoro-jf-alpha, voice-kokoro-jf-gongitsune, voice-kokoro-jf-nezumi, voice-kokoro-jf-tebukuro, voice-kokoro-jm-kumo, voice-kokoro-pf-dora, voice-kokoro-pm-alex, voice-kokoro-pm-santa, voice-kokoro-zf-xiaobei, voice-kokoro-zf-xiaoni, voice-kokoro-zf-xiaoxiao, voice-kokoro-zf-xiaoyi, voice-kokoro-zm-yunjian, voice-kokoro-zm-yunxi, voice-kokoro-zm-yunxia, voice-kokoro-zm-yunyang, voice-mbrola-pt, voice-melotts-multi, voice-mimic-en, voice-mimic3-en, voice-moss-v15, voice-nl, voice-outetts-clone, voice-pico-es, voice-pl, voice-pocket-alba, voice-pocket-anna, voice-pocket-azelma, voice-pocket-bill-boerst, voice-pocket-caro-davy, voice-pocket-charles, voice-pocket-cosette, voice-pocket-daan, voice-pocket-eponine, voice-pocket-estelle, voice-pocket-eve, voice-pocket-fantine, voice-pocket-george, voice-pocket-giovanni, voice-pocket-javert, voice-pocket-jean, voice-pocket-juergen, voice-pocket-lola, voice-pocket-marius, voice-pocket-mary, voice-pocket-michael, voice-pocket-paul, voice-pocket-peter-yearsley, voice-pocket-rafael, voice-pocket-stuart-bell, voice-pocket-vera, voice-pt, voice-qwen3-aiden, voice-qwen3-dylan, voice-qwen3-eric, voice-qwen3-ono-anna, voice-qwen3-ryan, voice-qwen3-serena, voice-qwen3-sohee, voice-qwen3-uncle-fu, voice-qwen3-vivian, voice-rhvoice-ru, voice-ro, voice-ru, voice-sapi-pt, voice-say-en, voice-sherpa-en, voice-sherpa-pt, voice-supertonic-3, voice-sv, voice-tr, voice-uk |
| Translation | mt-m2m100-418m, mt-nllb-200, mt-opus-mul-en |
| AI writer | writer, gemma-writer |

## Live

The rail has a Live section with three pages, each one behind a route that answers:

| Page | Route | What it does |
|---|---|---|
| Translate while speaking | `POST /live/translate` | records a 2.5 second window, writes it down with the recogniser chosen in Settings and shows the words beside the translation; a pair with no model is refused before the engine runs |
| Virtual microphone | `GET /live/device` | names the cable it finds and the `parlo listen --play --speaker N` command that feeds it, or says which cable to install and that Parlo installs no driver by itself |
| Live captions | `POST /live/captions` | paints the partial the recogniser still holds, then the finished phrase |

Both listening pages read `GET /live/state` on load, so the page names the recogniser in use rather than guessing it.

## API

The rail has an API section with four pages, each one behind a route that answers:

| Page | Route | What it does |
|---|---|---|
| Endpoints | `GET /api/endpoints` | every route the server answers, read from the route table the tests hold it to: method, path, whether it needs a token, group and what the part is for |
| Tokens | `GET /api/tokens`, `POST /api/tokens`, `POST /api/tokens/revoke` | named tokens stored as SHA-256 digests, listed masked with their last use, shown in full once at creation and revoked on demand |
| Requests | `GET /api/requests`, `POST /api/requests/clear` | the requests the server answered, recorded by the response writer with status, duration, caller and id |
| Diagnostics | `GET /api/diagnostics`, `POST /api/ping` | version, port, uptime, data folder, route count, installed models, queue, transcripts, tokens and recorded requests; the test button earns its round trip |

A named token is accepted wherever the master token is, and a request that uses one is recorded with that token's name.

## Activity

The rail has an Activity section with four pages, each one behind a route that answers:

| Page | Route | What it does |
|---|---|---|
| Downloads | `GET /activity/downloads` | every model the registry declares, what is installed and what is missing, plus the progress, stage and error of the download job the server is running |
| Downloads | `POST /activity/downloads/start`, `POST /activity/downloads/cancel` | starts the same models job the welcome screen starts, or stops the one already in the queue |
| Jobs | `GET /activity/jobs`, `POST /activity/jobs/cancel` | the queue with each job's state, stage, progress and error; anything unfinished can be stopped |
| Sessions | `GET /activity/sessions`, `POST /activity/sessions/open`, `POST /activity/sessions/clear` | what was heard and written, where it came from, how long it took; open one in full or clear the list on a second click |
| Errors | `GET /activity/errors`, `POST /activity/errors/clear` | the crashes the engine recorded in its session log, with the message and the file and line that saw them |

Every page names what it could not do instead of showing an empty box, and the queue page keeps watching the server only while it is open.

## Synthesis engines

| Engine | Licence | Voices |
|---|---|---|
| piper | GPL-3.0-or-later runtime, MIT voices | voice-br, voice-ca, voice-cs, voice-da, voice-de, voice-el, voice-en, voice-es, voice-fi, voice-fr, voice-hu, voice-it, voice-nl, voice-pl, voice-pt, voice-ro, voice-ru, voice-sv, voice-tr, voice-uk |
| sherpa | Apache-2.0 runtime, MIT voices, GPL espeak-ng phonemes | voice-sherpa-en, voice-sherpa-pt |
| kokoro | Apache-2.0 weights, MIT runtime, GPL espeak-ng phonemes | voice-kokoro-af-alloy, voice-kokoro-af-aoede, voice-kokoro-af-bella, voice-kokoro-af-heart, voice-kokoro-af-jessica, voice-kokoro-af-kore, voice-kokoro-af-nicole, voice-kokoro-af-nova, voice-kokoro-af-river, voice-kokoro-af-sarah, voice-kokoro-af-sky, voice-kokoro-am-adam, voice-kokoro-am-echo, voice-kokoro-am-eric, voice-kokoro-am-fenrir, voice-kokoro-am-liam, voice-kokoro-am-michael, voice-kokoro-am-onyx, voice-kokoro-am-puck, voice-kokoro-am-santa, voice-kokoro-bf-alice, voice-kokoro-bf-emma, voice-kokoro-bf-isabella, voice-kokoro-bf-lily, voice-kokoro-bm-daniel, voice-kokoro-bm-fable, voice-kokoro-bm-george, voice-kokoro-bm-lewis, voice-kokoro-ef-dora, voice-kokoro-em-alex, voice-kokoro-em-santa, voice-kokoro-en, voice-kokoro-ff-siwis, voice-kokoro-hf-alpha, voice-kokoro-hf-beta, voice-kokoro-hm-omega, voice-kokoro-hm-psi, voice-kokoro-if-sara, voice-kokoro-im-nicola, voice-kokoro-jf-alpha, voice-kokoro-jf-gongitsune, voice-kokoro-jf-nezumi, voice-kokoro-jf-tebukuro, voice-kokoro-jm-kumo, voice-kokoro-pf-dora, voice-kokoro-pm-alex, voice-kokoro-pm-santa, voice-kokoro-zf-xiaobei, voice-kokoro-zf-xiaoni, voice-kokoro-zf-xiaoxiao, voice-kokoro-zf-xiaoyi, voice-kokoro-zm-yunjian, voice-kokoro-zm-yunxi, voice-kokoro-zm-yunxia, voice-kokoro-zm-yunyang |
| zonos3 | Apache-2.0 weights and runtime, MIT server code | voice-zonos3-cillian, voice-zonos3-en, voice-zonos3-imogen, voice-zonos3-jett, voice-zonos3-leonor, voice-zonos3-rupert, voice-zonos3-sakura, voice-zonos3-thiago, voice-zonos3-willow |
| pocket | MIT package, Apache-2.0 backend, CC-BY-4.0 weights | voice-pocket-alba, voice-pocket-anna, voice-pocket-azelma, voice-pocket-bill-boerst, voice-pocket-caro-davy, voice-pocket-charles, voice-pocket-cosette, voice-pocket-daan, voice-pocket-eponine, voice-pocket-estelle, voice-pocket-eve, voice-pocket-fantine, voice-pocket-george, voice-pocket-giovanni, voice-pocket-javert, voice-pocket-jean, voice-pocket-juergen, voice-pocket-lola, voice-pocket-marius, voice-pocket-mary, voice-pocket-michael, voice-pocket-paul, voice-pocket-peter-yearsley, voice-pocket-rafael, voice-pocket-stuart-bell, voice-pocket-vera |
| chatterbox | MIT weights and runtime, BSD-3 torch and librosa beside them | voice-chatterbox-en |
| xtts | CPML weights and output, non commercial, MPL-2.0 runtime | voice-xtts-multi |
| moss | Apache-2.0 weights and runtime | voice-moss-nano |
| supertonic | OpenRAIL-M weights, MIT runtime | voice-supertonic-3 |
| phonon | Apache-2.0 weights, MIT and Apache-2.0 runtime | voice-phonon-alfie, voice-phonon-bryony, voice-phonon-easton, voice-phonon-en, voice-phonon-hadley, voice-phonon-maeve, voice-phonon-miles |
| kitten | Apache-2.0 weights and runtime | voice-kitten-mini |
| gpt-sovits | MIT weights and runtime | voice-gpt-sovits-clone |
| dots | Apache-2.0 weights and runtime | voice-dots-clone |
| indextts | bilibili IndexTTS2 model licence | voice-indextts-clone |
| ming | MIT weights and runtime | voice-ming-clone |
| confucius | Apache-2.0 weights and runtime | voice-confucius-clone |
| moss-v15 | Apache-2.0 weights and runtime | voice-moss-v15 |
| dia | Apache-2.0 weights and runtime | voice-dia-en |
| csm | Apache-2.0 weights and runtime | voice-csm-1b |
| melotts | MIT weights and runtime | voice-melotts-multi |
| outetts | CC-BY-NC-SA-4.0 weights, non commercial | voice-outetts-clone |
| voxcpm | Apache-2.0 weights and runtime | voice-voxcpm-clone |
| cosyvoice | Apache-2.0 weights and runtime |  |
| espeak-ng | GPL-3.0-or-later | voice-espeak-ng-pt |
| espeak | GPL-3.0-or-later | voice-espeak-en |
| flite | MIT-like (CMU) | voice-flite-en |
| festival | MIT-like (CMU) | voice-festival-en |
| pico2wave | Apache-2.0 | voice-pico-es |
| mimic3 | MPL-2.0 | voice-mimic3-en |
| mimic | GPL-3.0-or-later | voice-mimic-en |
| rhvoice | LGPL-2.1-or-later | voice-rhvoice-ru |
| ekho | GPL-2.0-or-later | voice-ekho-zh |
| balcon | Proprietary, free to use | voice-balcon-en |
| sapi | Proprietary system voice | voice-sapi-pt |
| say | Proprietary system voice | voice-say-en |
| coqui | MPL-2.0 runtime, weights by model | voice-coqui-en |
| kokoro-cli | Apache-2.0 | voice-kokoro-cli-en |
| mbrola | Non commercial MBROLA voices | voice-mbrola-pt |
| qwen3 | Apache-2.0 weights and runtime | voice-qwen3-aiden, voice-qwen3-base, voice-qwen3-dylan, voice-qwen3-eric, voice-qwen3-ono-anna, voice-qwen3-ryan, voice-qwen3-serena, voice-qwen3-sohee, voice-qwen3-uncle-fu, voice-qwen3-vivian |
| omnivoice | CC-BY-NC-4.0 weights, non commercial | voice-omnivoice |
| parlo-v1 | CC-BY-NC-4.0 tune of k2-fsa/OmniVoice, non commercial | voice-parlo-v1 |
| fish | Fish S2-Pro research licence, non commercial | voice-fish |

## Pipelines

| Pipeline | Licence |
|---|---|
| cascade | Apache-2.0, optional GPL voice |
| echo | Apache-2.0 |
| hibiki | CC BY-NC-SA 4.0 |
| cloud | vendor terms |

## Voices

| Voice | Licence |
|---|---|
| voice-zonos3-cillian | Apache-2.0 |
| voice-zonos3-en | Apache-2.0 |
| voice-zonos3-imogen | Apache-2.0 |
| voice-zonos3-jett | Apache-2.0 |
| voice-zonos3-leonor | Apache-2.0 |
| voice-zonos3-rupert | Apache-2.0 |
| voice-zonos3-sakura | Apache-2.0 |
| voice-zonos3-thiago | Apache-2.0 |
| voice-zonos3-willow | Apache-2.0 |
| voice-espeak-ng-pt | GPL-3.0-or-later |
| voice-espeak-en | GPL-3.0-or-later |
| voice-flite-en | MIT-like (CMU) |
| voice-festival-en | MIT-like (CMU) |
| voice-pico-es | Apache-2.0 |
| voice-mimic3-en | MPL-2.0 |
| voice-mimic-en | GPL-3.0-or-later |
| voice-rhvoice-ru | LGPL-2.1-or-later |
| voice-ekho-zh | GPL-2.0-or-later |
| voice-balcon-en | Proprietary, free to use |
| voice-sapi-pt | Proprietary system voice |
| voice-say-en | Proprietary system voice |
| voice-coqui-en | MPL-2.0 runtime, weights by model |
| voice-kokoro-cli-en | Apache-2.0 |
| voice-mbrola-pt | Non commercial MBROLA voices |
| voice-br | MIT |
| voice-ca | MIT |
| voice-chatterbox-en | MIT |
| voice-qwen3-base | Apache-2.0 |
| voice-qwen3-vivian | Apache-2.0 |
| voice-qwen3-serena | Apache-2.0 |
| voice-qwen3-dylan | Apache-2.0 |
| voice-qwen3-eric | Apache-2.0 |
| voice-qwen3-ryan | Apache-2.0 |
| voice-qwen3-aiden | Apache-2.0 |
| voice-qwen3-ono-anna | Apache-2.0 |
| voice-qwen3-sohee | Apache-2.0 |
| voice-qwen3-uncle-fu | Apache-2.0 |
| voice-omnivoice | CC-BY-NC-4.0 |
| voice-parlo-v1 | CC-BY-NC-4.0, fine-tune of k2-fsa/OmniVoice |
| voice-fish | Fish S2-Pro research licence |
| voice-moss-nano | Apache-2.0 |
| voice-supertonic-3 | OpenRAIL-M weights, MIT runtime |
| voice-phonon-en | Apache-2.0 weights, MIT and Apache-2.0 runtime |
| voice-phonon-alfie | Apache-2.0 |
| voice-phonon-bryony | Apache-2.0 |
| voice-phonon-easton | Apache-2.0 |
| voice-phonon-hadley | Apache-2.0 |
| voice-phonon-maeve | Apache-2.0 |
| voice-phonon-miles | Apache-2.0 |
| voice-kitten-mini | Apache-2.0 |
| voice-gpt-sovits-clone | MIT weights and runtime |
| voice-dots-clone | Apache-2.0 |
| voice-indextts-clone | bilibili IndexTTS2 model licence |
| voice-ming-clone | MIT |
| voice-confucius-clone | Apache-2.0 |
| voice-moss-v15 | Apache-2.0 |
| voice-dia-en | Apache-2.0 |
| voice-csm-1b | Apache-2.0 |
| voice-melotts-multi | MIT weights and runtime |
| voice-outetts-clone | CC-BY-NC-SA-4.0 weights, non commercial |
| voice-voxcpm-clone | Apache-2.0 |
| voice-cs | MIT |
| voice-da | MIT |
| voice-de | MIT |
| voice-el | MIT |
| voice-en | MIT |
| voice-es | MIT |
| voice-fi | MIT |
| voice-fr | MIT |
| voice-hu | MIT |
| voice-it | MIT |
| voice-kokoro-af-alloy | Apache-2.0 |
| voice-kokoro-af-aoede | Apache-2.0 |
| voice-kokoro-af-bella | Apache-2.0 |
| voice-kokoro-af-heart | Apache-2.0 |
| voice-kokoro-af-jessica | Apache-2.0 |
| voice-kokoro-af-kore | Apache-2.0 |
| voice-kokoro-af-nicole | Apache-2.0 |
| voice-kokoro-af-nova | Apache-2.0 |
| voice-kokoro-af-river | Apache-2.0 |
| voice-kokoro-af-sarah | Apache-2.0 |
| voice-kokoro-af-sky | Apache-2.0 |
| voice-kokoro-am-adam | Apache-2.0 |
| voice-kokoro-am-echo | Apache-2.0 |
| voice-kokoro-am-eric | Apache-2.0 |
| voice-kokoro-am-fenrir | Apache-2.0 |
| voice-kokoro-am-liam | Apache-2.0 |
| voice-kokoro-am-michael | Apache-2.0 |
| voice-kokoro-am-onyx | Apache-2.0 |
| voice-kokoro-am-puck | Apache-2.0 |
| voice-kokoro-am-santa | Apache-2.0 |
| voice-kokoro-bf-alice | Apache-2.0 |
| voice-kokoro-bf-emma | Apache-2.0 |
| voice-kokoro-bf-isabella | Apache-2.0 |
| voice-kokoro-bf-lily | Apache-2.0 |
| voice-kokoro-bm-daniel | Apache-2.0 |
| voice-kokoro-bm-fable | Apache-2.0 |
| voice-kokoro-bm-george | Apache-2.0 |
| voice-kokoro-bm-lewis | Apache-2.0 |
| voice-kokoro-ef-dora | Apache-2.0 |
| voice-kokoro-em-alex | Apache-2.0 |
| voice-kokoro-em-santa | Apache-2.0 |
| voice-kokoro-en | Apache-2.0 |
| voice-kokoro-ff-siwis | Apache-2.0 |
| voice-kokoro-hf-alpha | Apache-2.0 |
| voice-kokoro-hf-beta | Apache-2.0 |
| voice-kokoro-hm-omega | Apache-2.0 |
| voice-kokoro-hm-psi | Apache-2.0 |
| voice-kokoro-if-sara | Apache-2.0 |
| voice-kokoro-im-nicola | Apache-2.0 |
| voice-kokoro-jf-alpha | Apache-2.0 |
| voice-kokoro-jf-gongitsune | Apache-2.0 |
| voice-kokoro-jf-nezumi | Apache-2.0 |
| voice-kokoro-jf-tebukuro | Apache-2.0 |
| voice-kokoro-jm-kumo | Apache-2.0 |
| voice-kokoro-pf-dora | Apache-2.0 |
| voice-kokoro-pm-alex | Apache-2.0 |
| voice-kokoro-pm-santa | Apache-2.0 |
| voice-kokoro-zf-xiaobei | Apache-2.0 |
| voice-kokoro-zf-xiaoni | Apache-2.0 |
| voice-kokoro-zf-xiaoxiao | Apache-2.0 |
| voice-kokoro-zf-xiaoyi | Apache-2.0 |
| voice-kokoro-zm-yunjian | Apache-2.0 |
| voice-kokoro-zm-yunxi | Apache-2.0 |
| voice-kokoro-zm-yunxia | Apache-2.0 |
| voice-kokoro-zm-yunyang | Apache-2.0 |
| voice-nl | MIT |
| voice-pl | MIT |
| voice-pocket-alba | CC-BY-4.0 |
| voice-pocket-anna | CC-BY-4.0 |
| voice-pocket-azelma | CC-BY-4.0 |
| voice-pocket-bill-boerst | CC-BY-4.0 |
| voice-pocket-caro-davy | CC-BY-4.0 |
| voice-pocket-charles | CC-BY-4.0 |
| voice-pocket-cosette | CC-BY-4.0 |
| voice-pocket-daan | CC-BY-4.0 |
| voice-pocket-eponine | CC-BY-4.0 |
| voice-pocket-estelle | CC-BY-4.0 |
| voice-pocket-eve | CC-BY-4.0 |
| voice-pocket-fantine | CC-BY-4.0 |
| voice-pocket-george | CC-BY-4.0 |
| voice-pocket-giovanni | CC-BY-4.0 |
| voice-pocket-javert | CC-BY-4.0 |
| voice-pocket-jean | CC-BY-4.0 |
| voice-pocket-juergen | CC-BY-4.0 |
| voice-pocket-lola | CC-BY-4.0 |
| voice-pocket-marius | CC-BY-4.0 |
| voice-pocket-mary | CC-BY-4.0 |
| voice-pocket-michael | CC-BY-4.0 |
| voice-pocket-paul | CC-BY-4.0 |
| voice-pocket-peter-yearsley | CC-BY-4.0 |
| voice-pocket-rafael | CC-BY-4.0 |
| voice-pocket-stuart-bell | CC-BY-4.0 |
| voice-pocket-vera | CC-BY-4.0 |
| voice-pt | MIT |
| voice-ro | MIT |
| voice-ru | MIT |
| voice-sherpa-en | MIT |
| voice-sherpa-pt | MIT |
| voice-sv | MIT |
| voice-tr | MIT |
| voice-uk | MIT |
| voice-xtts-multi | CPML, non commercial weights and output; MPL-2.0 runtime |