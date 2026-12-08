# Engines

An engine turns audio in one language into audio, text, or both in another. Parlo does not care which model does the work, only that the adapter respects the contract and the license policy.

## The Rust contract

```rust
pub trait Engine: Send {
    fn id(&self) -> &str;
    fn target_languages(&self) -> Vec<String>;
    fn latency_ms(&self) -> u32;
    fn process(&mut self, input: &Frame) -> Result<EngineOutput, EngineError>;
}
```

Rules an adapter must follow:

1. Input is 16 kHz mono `f32` in `[-1.0, 1.0]`. Do not change the format.
2. Return `EngineOutput::empty()` rather than silence when there is nothing to say.
3. Report a realistic `latency_ms`. An optimistic number makes the budget lie.
4. Fail with `EngineError::Unavailable` when the model is missing, `Rejected` when the frame is invalid. Never panic, never invent audio.

## Engines and licenses

`parlo engines` prints this table from the registry encoded in `crates/parlo-cli/src/engines.rs`, so the product cannot drift from its own policy.

| Id | Mode | Hardware | License | Role |
|---|---|---|---|---|
| `cascade` | Voice, captions | Any modern CPU, GPU optional | Apache-2.0, optional GPL voice | Default, working for Portuguese and English |
| `echo` | Development only | Any | Apache-2.0 | Tests and demos |
| `hibiki` | Voice preserved | NVIDIA 8 to 12 GB VRAM | CC BY-NC-SA 4.0 | Optional premium |
| `cloud` | Voice | Any | Vendor terms | Opt-in, off by default |

## Graphic acceleration

Speech recognition can run on a graphics card when the build and the runtime
allow it. The choice is made once, at start, from the cards the machine reports
and from the `inference` setting: `auto` asks for CUDA when the NVIDIA driver
answers `nvidia-smi`, asks for DirectML on Windows and Vulkan elsewhere for any
other card, and stays on the processor when there is no card at all. Settings ›
Read speech on, `parlo config --inference auto|cuda|directml|vulkan|cpu` and
`inference` in `POST /settings` pin it, and the reason is printed either way:
`inference: cpu for parakeet because ...`.

What a build may ask for is compiled in, because asking a runtime for a backend
it does not carry is how an app dies on start:

| Build | May ask for | Needs |
|---|---|---|
| `cargo build --release` | cpu | nothing |
| `--features gpu-cuda` | cuda, cpu | an NVIDIA card, and a `sherpa-onnx` built for CUDA (parakeet) or `faster-whisper` with cuBLAS and cuDNN (whisper) |
| `--features gpu-directml` | directml, cpu | Windows and a `sherpa-onnx` build that carries the DirectML provider; whisper has no DirectML backend and stays on the processor |
| `--features gpu-vulkan` | vulkan, cpu | a Vulkan runtime; neither bundled recogniser exposes a Vulkan provider today, so it lands on the processor |
| `--features gpu` | all three, cpu | as above |

The sidecar refuses a backend its recogniser cannot drive before opening a
model, and a backend that fails to open falls back to the processor with one
line on the error stream: `inference: parakeet fell back to cpu because cuda
could not start: ...`.

Proven here: the choice and every reason, from a hardware report built by hand
for NVIDIA, AMD, no card, an unknown vendor, a card the driver does not report
usable and a backend this build cannot ask for
(`crates/parlo-cli/src/inference.rs`); the recogniser refusing and falling back
without a GPU (`engines/cascade/tests/test_inference.py`); and a dictation on
this machine reading on the processor with that line in the log. Not proven: a
run on a real card. This machine's Radeon is listed by Windows and no installed
runtime reports it usable, so no CUDA or DirectML run has carried real audio
here.

## Speech detection

A recording is cut to the words before it reaches the recogniser. `vad` picks
what does the cutting: `silero` (the default) runs the Silero model,
`energy` cuts by volume, which is what Parlo always did, and `off` reads the
whole recording. Settings › Speech detection, `parlo config --vad
silero|energy|off` and `vad` in `POST /settings` are the three ways in; the
binary hands the choice to the engine as `PARLO_CASCADE_VAD`, which the engine
also reads on its own. Changing it rebuilds the engine on the spot, so no
restart is needed.

The Silero gate reads 512-sample frames with 64 samples of context and the
recurrent state the model expects, scores each frame, joins utterances
separated by less than 320 ms, keeps the longest one and pads it by 128 ms on
each side. The model comes from `PARLO_VAD_MODEL`, then
`<models>/silero_vad.onnx`, then the copy that `faster-whisper` ships.

When the model is not there, does not load, or the mode is not one of the
three, the volume gate takes over and one line on the error stream says why
(`vad: energy, because the silero model ... did not load: ...`). A recording
is never lost to a missing model.

Measured here on a 5.98 s clip built as 1.5 s of silence, 2.98 s of speech and
1.5 s of silence: the Silero gate kept 3.01 s and the volume gate 3.20 s, so
both drop the silence and land 6% apart; silence alone scores below the 0.5
threshold on every frame. A dictation through `POST /dictate` returned `The 8
o'clock train leaves from platform 3.` in 575 ms with `vad: silero, reading
silero_vad_v6.onnx` in the log, and with `PARLO_VAD_MODEL` pointing at a file
that does not exist the same dictation came back with `vad: energy, because
the silero model missing-silero.onnx did not load: ... File doesn't exist`.
Fifteen tests in `engines/cascade/tests/test_vad.py` cover the span, the gap
joining, the fallbacks and a real model on silence. Not measured: no recording
with music behind the voice was available here, so the plan's "2% apart with
background music" is still open.

## Instructions for the cleanup model

`intelligence.prompt` is one field of at most six hundred characters that the
engine puts inside the system prompt just before the JSON answer line, under
the rules that keep facts, names and numbers. It changes style only: the
validation that refuses invented numbers, dropped sentences or free-form
answers runs after the model either way. Empty sends the plain prompt, and
Settings > The model that tidies your words writes it.

## Translation in dictation

A dictation is written in `write`, empty for the language spoken. The engine
translates with an Argos pair, found in `PARLO_MT_PACKS_DIR`, `<models>/mt`,
`%APPDATA%/argos-translate/packages` or `~/.local/share/argos-translate/packages`,
and keeps three translators in memory. `parlo config --write pt|off`, `POST
/settings` and the per-program `Write in` set it; the Translation box falls
back to the other language of the pair.

The log says `translation: on, <from> to <to>` when a translator starts and
`translation: off, because <reason>; the words stay as spoken` when there is
none or it fails, both on the error stream, because the sidecar's standard
output is the JSON protocol and a plain line there is read as an answer. A
named language without a pack is refused with 400 and the pair; an inherited
one stays as spoken with a note and the words; a pack that fails to load is
retried without translation.

Measured here on a three second English recording: `The 8 o'clock train leaves
from platform 3.` and `O comboio das 8 horas parte da plataforma 3.` in 574 ms
with `translation: on, en to pt`, and the same words with an empty translation
when the box is off or the packs folder is empty. `docs/plan/notes/translation.md`
holds the comparison with Handy (Whisper's English-only translate task) and
VoiceStudio (NLLB-200 in torch for dubbing) and the reasons the pairs stayed.

## Speech synthesis engines

Speech synthesis is the fourth stage of the cascade and has its own engines, each one a separate process with its own licence:

| Id | Licence | Sidecar |
|---|---|---|
| `piper` | GPL-3.0-or-later runtime, MIT voices | [`engines/tts-piper`](../engines/tts-piper) |
| `sherpa` | Apache-2.0 runtime, MIT voices, GPL espeak-ng phonemes | [`engines/tts-sherpa`](../engines/tts-sherpa) |
| `kokoro` | Apache-2.0 weights, MIT runtime, GPL espeak-ng phonemes | [`engines/tts-kokoro`](../engines/tts-kokoro) |
| `chatterbox` | MIT weights and runtime, BSD-3 torch and librosa beside them | [`engines/tts-chatterbox`](../engines/tts-chatterbox) |
| `xtts` | CPML weights and output, non commercial, MPL-2.0 runtime | [`engines/tts-xtts`](../engines/tts-xtts) |
| `voxcpm` | Apache-2.0 weights and runtime | [`engines/tts-voxcpm`](../engines/tts-voxcpm) |
| `cosyvoice` | Apache-2.0 weights and runtime | [`engines/tts-cosyvoice`](../engines/tts-cosyvoice) |
| `native` | AGPL-3.0-only, Parlo's own code, no model weights | [`engines/tts-native`](../engines/tts-native) |
| `espeak-ng` | GPL-3.0-or-later | [`engines/tts-command`](../engines/tts-command) |
| `espeak` | GPL-3.0-or-later | [`engines/tts-command`](../engines/tts-command) |
| `flite` | MIT-like (CMU) | [`engines/tts-command`](../engines/tts-command) |
| `festival` | MIT-like (CMU) | [`engines/tts-command`](../engines/tts-command) |
| `pico2wave` | Apache-2.0 | [`engines/tts-command`](../engines/tts-command) |
| `mimic3` | MPL-2.0 | [`engines/tts-command`](../engines/tts-command) |
| `mimic` | GPL-3.0-or-later | [`engines/tts-command`](../engines/tts-command) |
| `rhvoice` | LGPL-2.1-or-later | [`engines/tts-command`](../engines/tts-command) |
| `ekho` | GPL-2.0-or-later | [`engines/tts-command`](../engines/tts-command) |
| `balcon` | Proprietary, free to use | [`engines/tts-command`](../engines/tts-command) |
| `sapi` | Proprietary system voice | [`engines/tts-command`](../engines/tts-command) |
| `say` | Proprietary system voice | [`engines/tts-command`](../engines/tts-command) |
| `coqui` | MPL-2.0 runtime, weights by model | [`engines/tts-command`](../engines/tts-command) |
| `kokoro-cli` | Apache-2.0 | [`engines/tts-command`](../engines/tts-command) |
| `mbrola` | Non commercial MBROLA voices | [`engines/tts-command`](../engines/tts-command) |

Fifteen of these engines are programs the machine already has, run by one
adapter in `engines/tts-command`: eSpeak NG, eSpeak, Flite, Festival, SVOX Pico,
Mimic 3, Mimic, RHVoice, Ekho, Balabolka, Windows SAPI 5, macOS `say`, Coqui TTS,
the Kokoro CLI and MBROLA. The adapter runs the program the engine names, reads
the WAV it writes and answers on the same protocol as the others; a program that
is not installed fails with the exact command it would have run. Their voices
ship as names in this build, so nothing is downloaded for them.

Two of these engines build a voice instead of borrowing one: `voxcpm`
(VoxCPM2) reads a description in parentheses before the text, and
`cosyvoice` (CosyVoice-300M-Instruct) reads an instruction in words. Both
are Apache-2.0 on weights and runtime, so a designed voice may be sold;
both declare no voice of their own, because the words are the voice. They
are switched on with `PARLO_TTS_DESIGN=1`, the way the expressive and
multilingual engines keep behind their own switches.

The voices each engine declares, and the licence of every voice model, are in the checked inventory [FEATURES.md](FEATURES.md), which is compared with the code and with this page on every build.

## Cloning a voice

Two engines turn a saved voice profile into speech, and the licence decides the order:

| Id | Licence | Languages | Switch |
|---|---|---|---|
| `chatterbox` | MIT weights and runtime, commercial use ok | `en` | `PARLO_TTS_EXPRESSIVE=1` |
| `xtts` | CPML weights and output, non commercial, never the default | `ar`, `cs`, `de`, `en`, `es`, `fr`, `hi`, `hu`, `it`, `ja`, `ko`, `nl`, `pl`, `pt`, `ru`, `tr`, `zh` | `PARLO_TTS_MULTILINGUAL=1` |

`parlo voice say --profile "Ana"` clones through the first engine that reads the profile's language and whose switch is on, and it prefers the commercial one: English goes through Chatterbox, and a profile in any of the sixteen other languages goes through XTTS-v2 once the user accepts its non commercial terms. When nothing reads the language, the run says which languages cloning reads and reads the text with a catalogue voice instead. The reference never leaves this computer, the wave carries the synthetic marker with the profile and the engine, and an export made through XTTS-v2 carries the CPML limit beside it. One command installs either engine, packages and weights included: `parlo voice setup chatterbox` or `parlo voice setup xtts --accept-non-commercial`, and `parlo voice switch on chatterbox|xtts` turns one on as a saved setting rather than a variable; a non commercial engine will not switch on until its licence is accepted, and the receipt pins the terms. [CLONING.md](CLONING.md) walks through both.

The cascade adapter lives in [../engines/cascade](../engines/cascade) and runs end to end today in both directions: Parakeet TDT 0.6B v3 int8 through sherpa-onnx, an OPUS-MT package read through CTranslate2, and a Piper neutral voice in the target language. The recogniser is CC-BY-4.0, the runtime Apache-2.0. Measured at 0.113 real time factor on 4 threads with a 2.5 second window; Whisper base remains available with `PARLO_CASCADE_STT=whisper` at 0.309. The first start after a boot costs about 18 s here, sidecar and every model included, while a warmed process turns a segment around in 420.7 ms.

## Recogniser models

Parakeet is the default because it measured both faster and more accurate on the clips this project tests with. Whisper stays available as a fallback for machines that cannot spare the 640 MB.

| Setting | Recogniser | Download |
|---|---|---|
| `PARLO_CASCADE_STT=parakeet` (default) | Parakeet TDT 0.6B v3 int8 via sherpa-onnx | About 640 MB, into `engines/cascade/models/parakeet/` |
| `PARLO_CASCADE_STT=whisper` with `PARLO_CASCADE_MODEL=tiny`, `base`, `small`, `medium`, or `large-v3` | faster-whisper on CPU with int8 | The size the name implies, in the Hugging Face cache |

Both run on 4 threads unless `PARLO_CASCADE_THREADS` says otherwise.

An unknown `PARLO_CASCADE_MODEL` fails at startup with an error that lists the supported sizes, instead of handing the name to faster-whisper and downloading something unexpected. The cascade server refuses to start rather than run a model nobody asked for.

Fetch what you need before the first run, because the engine does not download models by itself:

```bash
python engines/cascade/scripts/setup_models.py --stt both --whisper small
python engines/cascade/scripts/setup_models.py --stt whisper --whisper medium
```

The first command installs Parakeet and caches Whisper `small`, so both can be compared; the second caches only `medium`. Voices and the two OPUS-MT packages are installed as well; each package is fetched from the published index, checked before it is unpacked, and kept outside the program.

Two measurements that must not be read against each other, because they count different work:

| What was measured | Conditions | Result |
|---|---|---|
| Whole cascade, recognition plus translation plus synthesis | Ten 6 second Portuguese clips from a laptop Realtek microphone, Windows 11, 4 threads | Parakeet mean RTF 0.45, Whisper base mean RTF 1.27 |
| Recognition only | 4.95 seconds of synthetic Portuguese speech, 4 threads, 2.5 second window | Parakeet v3 0.113, Whisper base 0.309 |

The second row is why Parakeet is the default: it is faster on the recogniser and it keeps more words. The first row is what a user feels on ordinary hardware, where translation and synthesis are part of the wait.

Two policies are enforced by tests:

- The default engine requires no GPU and contains no non-commercial model.
- A non-commercial or GPU-bound engine is never the default and is never bundled in the release archive.

Speech synthesis is the one optional piece with a different licence. Piper is GPL-3.0-or-later and lives in [`engines/tts-piper`](../engines/tts-piper), outside the engine program: it is not in [`parlo-engine.spec`](../engines/cascade/parlo-engine.spec), not in `requirements.txt` and not in any release archive, and the user installs it with its own command. The engine talks to it over JSON lines on a pipe and reports synthesis as unavailable when the adapter is absent. A process boundary is not by itself a legal conclusion, which is why [docs/LICENSES.md](LICENSES.md) states the arrangement and no more than that.

The consequence is the reason the project still wants a permissive synthesiser with a European Portuguese voice, and Kokoro 82M (Apache-2.0 weights) was measured for it: on the reference CPU it reads the test sentence at 0.390 real time factor against 0.070 for `pt_PT-tugão`, and Parakeet recovers 0.929 of its words against 0.710, but its Portuguese is Brazilian and `kokoro-onnx` needs GPL-3.0 `phonemizer` and espeak-ng, so it does not make the distribution more permissive. Since 3 December 2026 it ships anyway, as an English engine beside Piper and sherpa-onnx, with that licence written on its card and with the European Portuguese voice as the default.

For the fourth engine, the expressive one, the choice fell on Chatterbox: MIT for the weights and for its code, twenty three languages upstream though this build exposes the English voice, and one number for emotion. It is also the only engine here that a processor cannot keep up with, at 9.6 times real time for one sentence, so it stays behind `PARLO_TTS_EXPRESSIVE` instead of sitting in the same list as the others. Chatterbox's own README says Resemble archived it in August 2026; a model that will not move again is a fair trade for an optional voice that nothing else depends on. The table is in [BENCHMARKS.md](BENCHMARKS.md). It is a decision about measured quality, not a date. The component by component table is in [LICENSES.md](LICENSES.md), and `parlo engines` prints the same policy from the registry.

Hibiki-Zero's weights are **non-commercial**. It can be used at home and in research, not in paid work, and the app must say so before downloading it. The universal cascade exists so nobody is forced into that licence to get a working product.

## Captions mode

Captions are the same cascade with the last stage removed: the recogniser and the translation run, the synthesiser does not, and the text goes to the screen instead of a voice to the speaker. That is voice level 0 in the ladder below, and it is what an older four core laptop can afford.

```bash
parlo captions
parlo captions --from en --to pt --window 1.0
```

The command listens to the microphone, prints one translated line per segment as `[  12.4s] text`, and ends with the number of captions and the time of the first one. It never plays or writes audio. Flags: `--seconds` for how long to listen, `--window` for the segment window in seconds, `--from` and `--to`, `--stt` and `--device`, all the same values as the other commands.

Underneath, the engine runs with `PARLO_CASCADE_CAPTIONS=1`, which skips synthesis, and the segment window defaults to 1.2 s instead of the 2.5 s the voice path uses [in the code](../engines/cascade/parlo_cascade/engine.py). The shorter window is the trade captions make: less waiting, less context for the recogniser.

Measured warm on the reference machine with Parakeet, a 1.2 s window costs 958 to 1266 ms of processing, so a caption lands about 2.2 s after the words begin. The basic profile in [BENCHMARKS.md](BENCHMARKS.md) targets captions in under 2 s, and this does not reach it yet; a shorter window closes the gap and costs words. Publishing the number as it is beats pretending the target is met.

## Voice fidelity ladder

A voice is a level, not a promise:

| Level | What you get | Typical hardware |
|---|---|---|
| 0 | Captions only, no synthesised voice | Any recent CPU |
| 1 | Good neutral voice, chosen gender and tone | 6+ core CPU |
| 2 | Neutral voice with your timbre approximation | 6 to 8 cores or a modest GPU |
| 3 | Cloned voice from a short sample of you | Mid GPU or a strong CPU |
| 4 | End to end voice transfer in the translation | NVIDIA 8 to 12 GB |

`parlo profile` recommends a level from the detected hardware and says plainly that GPU and memory are not inspected yet.

## Reference sidecar

`engines/hibiki` is the protocol reference. It speaks newline delimited JSON over stdio.

```json
{"op": "hello"}
{"op": "hello", "engine": "hibiki", "available": false, "sample_rate": 16000, "target_languages": ["en"]}

{"op": "translate", "seq": 1, "pcm16": "<base64 little endian pcm>"}
{"op": "translated", "seq": 1, "pcm16": "<base64>", "text": "hello", "latency_ms": 1400}

{"op": "translate", "seq": 2, "pcm16": "<base64>"}
{"op": "error", "seq": 2, "error": "torch is not installed; install the model extra from engines/hibiki"}
```

Base64 costs about 33 percent overhead. That is acceptable for a reference adapter and will move to a binary frame header in v0.2, when throughput matters.

## Using the sidecar from the CLI

```bash
parlo translate in.wav out.wav --engine sidecar
```

The CLI starts `serve.py` in `engines/hibiki`, performs the `hello` handshake, and sends every frame through the protocol.

| Variable | Default | Purpose |
|---|---|---|
| `PARLO_PYTHON` | `python` | Interpreter used to start the sidecar |
| `PARLO_HIBIKI_DIR` | `engines/hibiki` | Directory containing `serve.py` |

If the model is missing, the sidecar answers with an error and the CLI prints the model's own reason instead of hanging or inventing audio.

## Candidate cascade components

All must be checked for license, quality, and speed in v0.2. This is an evaluation list, not a decision.

| Stage | Candidates | Note |
|---|---|---|
| Voice detection | Silero VAD, TEN VAD | Light, CPU friendly |
| Speech recognition | Parakeet v3, chosen; whisper.cpp and sherpa-onnx streaming as alternatives | LocalAgreement streaming for stable text |
| Translation | Opus-MT via CTranslate2, MADLAD-400, small quantised LLMs | Avoid non-commercial weights by default |
| Speech synthesis | Kokoro, Piper, Chatterbox, OpenVoice, Pocket TTS | Cloning on CPU is the hard part |
| Voice conversion | OpenVoice, kNN-VC | Fast TTS, then match the timbre |

## Adding an engine

1. Create `engines/<name>` with a server answering `hello` and `translate`.
2. Map output to 16 kHz mono PCM16 and text.
3. Add a Rust adapter that spawns the sidecar and exchanges frames.
4. Add tests for the failure paths first: missing model, invalid audio, engine crash.
5. Add the engine to the registry with its real license and hardware requirement.
6. Document its languages and measured latency here.

## The Rust engine

`crates/parlo-engine-rs` is the engine written in Rust. It speaks the same line protocol as the Python sidecar and answers `hello`, `dictate`, `write`, `translate`, `stream` and `stream_close`.

Measured on the reference machine with the same models and the same six second recording: dictation returns the same text as the Python engine, decoding takes 647 ms against 652 ms, and the translation returns the same sentence as `mt.py` word for word, through CTranslate2 and sentencepiece called from Rust. The whole binary is 6 MB and carries no interpreter and no numpy.

Live mode confirms words instead of rewriting them. A hypothesis stays provisional until two rounds agree, then the agreed words are announced once as `stable`; when the end of a segment changes what was already announced, it is announced again as `corrected` before the `final` text. The interval between decodes follows the time the last decode took, one and a half times it, so a slower machine decodes less often instead of falling further behind: on the same recording and machine a six and a third second clip is decoded nine times rather than fifteen, the first stable words arrive after one second of audio, the whole run costs 4.7 s against 12.6 s when every chunk was decoded, and the final text matches the dictation word for word.

Read aloud is wired into the Rust engine. Piper voices carry no sample rate or voice name in their ONNX metadata, so the engine appends those fields to a temporary copy before loading it, builds the token table from `phoneme_id_map`, and points sherpa at the `espeak-ng-data` folder from `PARLO_ESPEAK_DATA` or the voice folder. On the reference machine, `speak` returned 2.03 s of 22 050 Hz audio for “Olá, isto é um teste do motor em Rust.” with the European Portuguese voice; that is a smoke result, not a quality claim.

The crate is outside the Cargo workspace because the shared sherpa-onnx runtime carries espeak-ng for speech, which is GPL-3.0-or-later. That is why the Rust engine is optional: `PARLO_ENGINE=rust` tries it first and falls back to the Python engine, `PARLO_ENGINE=python` skips it, and with no variable the Python engine stays the default. The Windows release carries `parlo-engine-rs` beside the Python engine, so the same installer offers both.

It builds for the MSVC target with the runtime aligned to static:

```
cargo build --manifest-path crates/parlo-engine-rs/Cargo.toml --release --target x86_64-pc-windows-msvc
```

with `RUSTFLAGS="-C target-feature=+crt-static"`, `CC` and `CXX` unset so cc-rs picks the Microsoft compiler for the target and the system compiler for build scripts, and the Microsoft linker named through `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER`. The crate keeps `ct2rs` without its default features, plus `ruy` for the int8 kernels, so the tokenizer dependency that refuses to build is left out. The build needs CMake and the MSVC build tools; GitHub's Windows runner has both.

## Changing languages without a restart

A new language pair used to cost a restart: the app killed the engine process, started another one, and loaded the recogniser again before it could hear the first word. On the reference machine that is the first start in the table at the top of this page, paid again on every swap.

The engine process now stays, and `pair` changes the pair inside it:

```json
{"op": "pair", "seq": 7, "from": "pt", "to": "de"}
{"op": "switched", "seq": 7, "target_languages": ["de"]}
```

The recogniser stays loaded, because it is the largest model in the cascade and it serves every pair the same way. The voice of the old target is released, and so are the audio buffer and the caption session. The translator of a pair nobody has used yet loads on first use, 391 to 455 ms on the reference machine as [BENCHMARKS.md](BENCHMARKS.md) records. The dictation path keeps the previous language in a two entry cache, and the Rust engine keeps the last two translators and the last two voices, so a pair used a moment ago costs nothing to load again.

In the app, `POST /settings` compares the requested engine and recogniser with the running ones. When both match, it asks the engine for the new pair and leaves the process alone; when either differs, or the swap is refused, the session rebuilds the pipeline exactly as before. Changing only the language dictation writes in no longer restarts anything, because nothing in the engine depends on it.

## Streaming, the decision

The 0.3 milestone asked whether the windowed pipeline stays or a native streaming recogniser replaces it. On ten recorded European Portuguese segments (`docs/BENCHMARKS.md`), Parakeet keeps a real time factor of 1.023 with flat drift (x0.84 decode, x0.80 real time factor), and local agreement confirms 84.4% of a segment's words before it closes. **The pipeline stays for v0.3**, because it meets the latency target on the reference machine and neither replacement is shippable yet:

- `nvidia/nemotron-3.5-asr-streaming-0.6b` streams natively, lists pt-PT in its transcription-ready tier, and runs on CPU through NVIDIA's NeMo-Speech.cpp in GGUF form. Two blockers: its licence, OpenMDW-1.1, is not approved in `tools/license-policy.json`, and the weights do not decode through the transformers build in this repository. `Nemotron3_5AsrForRNNT` loads, but it has no token generation path this project can drive, and an RNNT decode needs the vendor runtime. Its published Portuguese number is pt-BR, not pt-PT.
- `Qwen/Qwen3-ASR-0.6B` is Apache-2.0 and lists Portuguese without distinguishing Portugal from Brazil. Its streaming path needs vLLM on a GPU, and its CPU path is a community ONNX export rather than an official release. That is not a local-first default.

What would change the decision: an approved licence, a measured CPU runtime on these clips, and a word error rate at or below Parakeet's 0.243 with a real time factor under 1. Until then reprocessing is the shipped answer, and the plan's criterion is met where it can be measured on this machine.

## The speech engine protocol

Synthesis engines are separate processes that speak JSON Lines, and the
protocol is documented in [ENGINE_PROTOCOL.md](ENGINE_PROTOCOL.md): `hello`
carries the protocol version, the installed voices and the capabilities,
`speak` asks for audio for one voice and speed, `cancel` stops a running
request, and `bye` closes the process. One process serves one engine and keeps
its models loaded while the voice changes, which is why switching voice no
longer pays the model load again.

Four adapters implement it: `engines/tts-piper` for Piper, `engines/tts-sherpa`
for sherpa-onnx, `engines/tts-kokoro` for Kokoro 82M and
`engines/tts-chatterbox` for Chatterbox, which starts only when
`PARLO_TTS_EXPRESSIVE=1`. Each loads a voice once
and reuses it, lists only the voices the registry declares for it, and answers
with a readable error when its runtime or a model is missing, so a machine
without one engine still speaks with the others. A voice id is the registry id
(`voice-pt`), never a file name, and the client starts one process per engine
and closes it with `bye`. `parlo engines` prints the same state per engine: the
protocol version, the declared voices and how many of them are installed here.
