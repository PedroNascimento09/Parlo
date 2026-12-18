# Benchmarks

Published numbers are the difference between a project people trust and a demo people stop believing. Parlo publishes what it measures and nothing else.

## AI writer, 15 December 2026

Windows 11, Ryzen 5 3600, 15.9 GB, processor only: this build has no graphics backend, so the Radeon RX 6500 XT was not used. Qwen3 4B as the installed writer model, already loaded and kept loaded between runs. One request at a time through `POST /write`, read as a server-sent stream by a Python client: first token is the arrival of the first token event, total is the end of the answer. Each row is three consecutive runs of the same prompt.

| Spoken request | First token | Total | Answer |
|---|---|---|---|
| "Rewrite this formally: hey, can you send me the report before friday?" | 0.06 to 0.13 s | 0.58 to 0.69 s | "Hey, can you send me the report before Friday?" on all three runs |
| "Translate to Portuguese: the build is ready." | 0.07 to 0.12 s | 0.31 to 0.35 s | "o build está pronto." on all three runs |
| "Make this shorter: I just wanted to say thank you very much for your help with the project last week." | 0.07 to 0.13 s | 0.85 to 0.93 s | "I wanted to thank you very much for your help with the project last week." twice, the unchanged sentence once |

A first batch of the same three prompts some minutes earlier measured 0.76 to 0.81 s, 0.40 to 0.51 s and 1.16 to 1.42 s in total. The first request after the writer starts is not in the table: it includes the model load and took 14.7 s, and the "preparing" event reached the client at 0.03 s, before the load. Two of nine answers in the table missed the instruction: the formal rewrite kept "Hey, can you" on every run, and the shorten request returned the sentence unchanged once. That is the 4B limit noted in [WRITER.md](INTELLIGENCE.md).

These are writer times only. The microphone, the speech model and the insertion are not timed here.

## Writer screen actions, 15 December 2026

Windows 11, Ryzen 5 3600, 15.9 GB, processor only, Qwen3 4B as the local writer, the app installed at `%LOCALAPPDATA%\Programs\Parlo`, `Act in the app window` on. The target was a test form in the foreground (PowerShell WinForms, title `Parlo test`, a text box named `Message` and two buttons, `Reply` and `Send`). Each run started with `POST /dictate/begin` and the app was not restarted between runs; times are curl wall clock for the whole request, model already loaded.

| Spoken request | Time | What happened |
|---|---|---|
| "Use read_screen once and list the names of the controls in the window." | 19.0 s | Listed the text `Message`, the field `Message` with value `Hello from Parlo` and focus, and the buttons `Reply` and `Send`. |
| "Use click_control on the field named Message, then use type_text to type exactly: Hello from Parlo" | 12.2 s | Clicked the field, typed the text, and the form handler wrote `Hello from Parlo` to the test file. |
| "Press the Reply button." | 88.1 s | The button was pressed and the form handler wrote `pressed`. The final answer, however, was an unrelated paragraph; the writer's context includes recent dictations, and the 4B model repeated one of them. |
| "Press the Send button." | 4.9 s | Refused with "Press the Send button yourself." and the form handler did not run. |

An earlier read request was made while the wrong window was captured (Parlo itself) and was abandoned by the client after 150 s; it is not in the table. One earlier attempt before the form was forced to the foreground gave `The focus is not in a text field. Click the field first.` for the typing request and `The "Reply" button is not available.` for the button request, both read from Parlo's own window. The reply quality with 4B remains the open gap against the reference; the actions themselves followed the request and the refusal held.

## Voice readiness, 8 December 2026

On the same machine, piper `voice-pt` for the configured target language, one fresh process per row, `GET /health` polled by the harness and the single request timed with Python `http.client`. Full record in [eval/runs/2026-12-08-voice-warm.json](eval/runs/2026-12-08-voice-warm.json).

| First request of a fresh process | Before | After |
|---|---|---|
| `POST /v1/text-to-speech/voice-pt` | 6.440 s | 0.165 s |
| `POST /v1/text-to-speech/voice-pt/stream`, first audio | 6.457 s | 0.074 s |
| `POST /v1/audio/speech` | 6.658 s | 0.250 s |
| Later requests of the same process | 0.128 s (one run) | 0.128 to 0.18 s |

Before, the Piper voice was read from disk inside the first voice request: 5.6 s of loading that only the first caller paid. Now the server loads that voice at startup, before it writes `address.json` and prints its URL; `/health` answers during the load and reports `"ready": false` until it is done, then `true`. The speech-recognition warm-up still runs afterwards in the background. A voice that is not the configured default is loaded when it is first asked for, as before: four concurrent requests for different voices all answered, and one for a voice that is not installed answered with the list of installed ones.

Readiness itself is 6.9 to 8.8 s on this machine, and the app shows a "Getting the voice ready" line and holds speech requests until `/health` says `ready`, so a click in the first seconds reports that state instead of a silent wait. Full record in [eval/runs/2026-12-08-voice-load.json](eval/runs/2026-12-08-voice-load.json).

### What the load costs, 8 December 2026

The load is a 1.2 s Python start, a 5.1 s ONNX session and a 0.2 s sentence, and the voice thread now starts before the server session is built, so the 4 s of recogniser and pipeline setup runs beside it instead of before it: readiness fell from 8.1 to 9.7 s to 6.9 to 8.8 s.

The 5.1 s is not a knob this project left unturned. On the same model, `onnxruntime.InferenceSession` took 5.141, 5.080, 5.056 and 5.088 s on four runs, and stayed between 5.07 and 5.79 s with the graph optimiser off, basic and extended, with one, four and twelve intra-op threads, with the CPU memory arena and the memory pattern off, with sequential execution, when built from a bytes object instead of a path, with the model bytes and initializer entries, with thread spinning off, and after pre-touching 96 MB of memory. A pre-converted `.ort` model, which skips graph optimisation at load, measured 4.60 to 4.63 s. A 1.2 MB model loads in 0.03 s and this one carries 59 MB of weights, and the runtime's own verbose log puts 4.4 s of it between graph partitioning and saving the initializers.

What the remaining seconds mean in practice: a voice request made during the load waits for it and answers with audio (5.1 s measured), rather than failing; the voice that was warmed answers in 0.25 s while three voices that were not each pay their own 5.1 s in turn; and a voice that is not installed answers 500 naming the ones that are.

## Speech latency, 8 December 2026

On Windows 11 with 12 logical cores and no GPU in use, piper `pt_BR-faber-medium`, measured with curl against `parlo serve` and with the first request of the process excluded. The engine was already started; the model was not reloaded between runs. Full record in [eval/runs/2026-12-08-tts-latency.json](eval/runs/2026-12-08-tts-latency.json).

| Request | Before | After |
|---|---|---|
| `POST /v1/text-to-speech/voice-br`, "Bom dia." | 1.329, 1.349, 1.489 s | 0.161, 0.166, 0.200 s |
| `POST /v1/audio/speech`, "Bom dia, tudo bem?" | 1.347, 1.318 s | 0.213, 0.222 s |
| First audio of a 190 character stream | 1.561 to 1.620 s | 0.079 to 0.174 s |
| Whole 190 character stream | 1.561 to 1.621 s | 0.814 to 1.230 s |

Before, every request paid about one second whatever the text: `release_for` asked the machine for its hardware to decide the engine memory budget, and that report cost 1.09 s on this machine (a `nvidia-smi` attempt, a `rocm-smi` attempt and the platform card query). The report now comes from a snapshot that is reused for 30 s. The first request of a process still costs 7.1 to 7.2 s because the piper voice is read from disk then; `PiperVoice.load` alone measured 5.65 s in Python.

The stream changed with it: a whole paragraph was one piece, so the first audio arrived with the last, while now a stream asks for one sentence at a time. Concatenation of the pieces and the 120 ms gap inside one text are unchanged, so the audio of a stream and of a single request differ only at sentence boundaries.

## Expressive engines, one sentence each, 8 December 2026

The question here is whether a more expressive voice can replace the fast ones on a processor. Measured on the reference machine, Windows 11 with 12 cores and 15 GB and no GPU in use, one process per engine, one warm-up run excluded, with `benchmarks/quality/ttfb.py`. Raw readings in [ttfb-piper-pt.json](benchmarks/ttfb-piper-pt.json) and [ttfb-kokoro-en.json](benchmarks/ttfb-kokoro-en.json); the Chatterbox attempt ended before it could write one.

| Engine | Voice | Audio per request | First audio p50 | p95 | Real time factor |
|---|---|---|---|---|---|
| Piper | `pt_PT-tugão-medium`, Portuguese | 2.88 s | 124.2 ms | 132.9 ms | 0.042 |
| Kokoro 82M | `af_heart`, English | 3.61 s | 1 528.2 ms | 1 564.3 ms | 0.424 |
| Chatterbox | built-in English voice | not measured | not measured | not measured | not measured |

Piper returns a sentence in about a twenty-fourth of the audio's own length. Kokoro takes 0.42 of it, which a person hears as a pause before the first word.

Chatterbox did not run here today. Its 3.2 GB of weights and torch load, and the adapter then stopped at Windows error 1455, the paging file being too small for the allocation. An earlier clone from a synthetic 2.9 s reference returned 0.68 s of audio in 34.1 s, about fifty times real time; a 44 character sentence asked for a clone produced no audio in seven minutes, and the run after it ended at the same error. The 3 December row in this page, 23.9 s of work for 2.48 s of audio, was measured with the same weights on the same machine and is the better figure when the engine has room.

Two more candidates could not be measured, and the reason is worth writing down:

- Qwen3-TTS 0.6B CustomVoice, Apache-2.0, ten languages including Portuguese. The package installs, the 1.7 GB of weights load, and the first `speak` stops because the package reaches for SoX, which this machine does not have (`sox` is not recognized). Nothing about the voice was measured.
- CosyVoice 2 Instruct and VoxCPM2, both Apache-2.0 and both with an adapter and a registry entry here. Neither package nor weights is installed on this machine, so neither has a row.

A clone needs a number before it is offered as a voice, and the number is the speaker embedding cosine. The harness is `benchmarks/quality/similarity.py`, and the control run on this machine puts the same Piper voice against itself across two sentences in two languages at 0.590, and the same voice against a different voice at 0.051. A clone far below 0.5 kept the timbre of the reference poorly, whatever it sounds like. The control run is [eval/runs/2026-12-08-speaker-similarity-control.json](eval/runs/2026-12-08-speaker-similarity-control.json).

## Recent recogniser-only check

On Windows 11 with 12 logical CPUs, Parakeet int8 and four threads, the fixed 5.00 s Portuguese speech clip was decoded three times after one warm-up using `bench_dictate.py --runs 3 --threads 4 --clip speech --no-compare --json`. Cold model load took 4906.5 ms, the first write 523.4 ms, and the three later totals were 576.0, 530.5 and 556.0 ms (median 556.0 ms). This measures the recogniser script, not microphone capture, the app window or clipboard delivery. There was no same-session control, so it does not establish a speedup.

## OmniVoice on a processor, 13 December 2026

The cloned voice is the slow one, and this is where its seconds sit. Windows 11, Ryzen 5 3600, 15.9 GB, processor only, six threads, fp32, one process, a 5.26 s reference and the sentence `A cidade ficou em silêncio quando o comboio partiu às oito da manhã.`

| Stage | Time |
|---|---|
| Model load | 5.97 s |
| Clone prompt from the reference | 35.28 s |
| Read at 8 steps, 3.83 s of audio | 23.89 s |
| Read at 16 steps, 3.67 s of audio | 47.98 s |
| Read at 24 steps, 3.86 s of audio | 72.65 s |
| Read at 32 steps, 3.70 s of audio | 93.46 s |

The step count is the whole cost: about 3 s per step, and the audio length barely moves it. The clone prompt is paid once per reference and then read from the `.prompt` file beside it.

Four other levers were tried at 16 steps, one process each, same reference and sentence:

| Change | Time | Against |
|---|---|---|
| Guidance 0 instead of 2.0 | 50.66 s | 52.73 s, 4% |
| Twelve threads instead of six | 50.24 s | 52.73 s, inside the run-to-run spread |
| Four threads instead of six | 65.85 s | 52.73 s, 25% slower |
| int8 dynamic on the language model | 40.86 s | 43.09 s, 5%, and the audio changed |

Reading: none of them is worth a change. Guidance does not double the work here, the thread count is already at its knee, and dynamic int8 saves a twentieth while changing the output. The remaining levers are the step count, which costs similarity, and a faster runtime than this processor.

The step count also reaches the engine from the voice, not from the sentence. The same reference and the sentence `Bom dia.` at six threads: 28.6 s at 16 steps and 58.3 s at 32, and the second run read the clone prompt from its file in 15 ms instead of 33.7 s.

### The reference recording costs every step, 14 December 2026

The reference is not paid once. Its tokens sit in the sequence that every step reads, in both branches of the guidance, so a longer recording makes every read slower. Same machine, six threads, fp32, 16 steps, the sentence `Bom dia.`, the clone prompt made from each cut with the engine's own transcription:

| Reference | Tokens | Clone prompt | Read |
|---|---|---|---|
| 5.26 s, the whole clip | 131 | 26.4 s | 25.5 s, 0.90 s of audio |
| 4.37 s, cut at a pause | 109 | 22.3 s | 22.2 s, 1.36 s of audio |
| 2.75 s, cut at a pause | 68 | 20.1 s | 16.5 s, 1.36 s of audio |

Reading: the shortest reference reads in 16.5 s where the longest takes 25.5 s, a third less, and that is with more audio in the answer, so the saving is in the sequence and not in the sentence. What this file cannot say is whether the voice is the same one: the takes were not compared by a speaker model. Similarity is measured by `POST /voice/match`, which takes a profile and a step count, and it was not run for these three cuts.

Then the takes were heard on this machine, and both cuts carry a fragment of the reference sentence into the read. The durations agree: `Bom dia.` is 0.90 s of audio from the whole reference and 1.36 s from either cut, half a second more than the words ask for. The cause is the cut, not the length: the reference here is one long sentence, so every pause inside it ends a clause and not a sentence, and the model continues from the fragment it was given. A cut reference is therefore only clean when the cut falls where a sentence ends, which this recording never does before its last word.

The model's own note recommends a reference of three to ten seconds, and its preprocessing trims anything above twenty. Every extra second of reference is paid on every sentence read with that voice, and the way to spend less is a short reference recorded as a complete sentence, not a longer one cut in the middle.

### The reading knobs, 13 December 2026

Guidance (how hard the voice follows its reference), variety (how far it may depart from its most likely sound) and the long-text block now reach the model from the voice declaration and from a request, and they were verified against the real model, one process, same reference, 16 steps, the sentence `Bom dia. Esta é uma frase de teste para medir o que cada controlo muda na voz.`:

| Request | Audio | Time |
|---|---|---|
| nothing, the model's own numbers | 4.40 s | 122.8 s, first read, prompt included |
| guidance 1.0 | 4.42 s | 45.5 s |
| guidance 3.0 | 4.37 s | 48.2 s |
| variety 0.5 | 4.44 s | 58.3 s |
| block of 8 seconds, on `Bom dia.` | 0.92 s | 55.9 s, prompt included |

The controls are wired end to end and reach `generate`, and the audio length does not move with them in this sentence. What the table cannot say is how the voices differ, which is a similarity question: `POST /voice/match` measures it on the person's own reference, and the knobs exist so that measurement can be repeated at a chosen value instead of guessed.

### The closing full stop

The engine used to send every sentence without its final full stop. The reason a rewrite like that usually exists is a trailing silence that the full stop causes, so it was measured on the same reference, one process, six threads, 8 steps:

| Text sent | Audio | Trailing silence | Last pitch |
|---|---|---|---|
| `Bom dia, tudo bem.` | 1.53 s | 0.114 s | 120 Hz |
| `Bom dia, tudo bem` | 1.71 s | 0.113 s | 115 Hz |

The full stop adds no silence: the two differ by a millisecond in the tail. It shortens the read a little and lifts the last pitch slightly. Nothing here justifies moving the punctuation, so the sentence now reaches the model as it was written. What this cannot say is how the two sound, which needs a person with headphones.

### The processor at its wall, 14 December 2026

A forward pass of the language model on this processor costs about 2.7 s at 256 tokens and two rows, and a read is 16 to 32 of them. That is the number every lever below is measured against. Windows 11, Ryzen 5 3600, 15.9 GB, processor only, the reference `say-1797080646-0.wav`, the sentence `Bom dia.`

Half precision first, because it halves the arithmetic if the processor can do it natively. Same script, the clone prompt made in each run, 16 steps:

| Weights | Audio | Time |
|---|---|---|
| fp32 | 0.82 s | 46.5 s |
| bf16 | 0.81 s | 220.3 s |

Reading: bf16 is 4.7 times slower. Zen 2 has no bf16 or fp16 arithmetic, so every product is emulated through conversions. Half precision is for a card, not for this processor, and the engine keeps fp32.

Thread count, the clone prompt read from its file, 16 steps, two runs where the row shows two:

| Threads | Time |
|---|---|
| 6 | 30.5 s, 25.8 s |
| 8 | 29.3 s, 24.8 s |
| 10 | 34.0 s |

Reading: the spread inside one row is 4.7 s, which is larger than the difference between the rows. Eight threads is not measurably better than six, and ten is worse. The engine keeps the physical core count.

Thread affinity, which pins each thread to its own core, 8 steps: 15.8 s as the engine runs it, 97.7 s with `KMP_AFFINITY=compact,granularity=fine`, 34.9 s with that and `KMP_BLOCKTIME=0`. Reading: pinning costs time here, so the engine leaves the scheduler alone.

A second runtime for the same graph, one forward at 256 tokens and two rows, fp32, the same inputs on both sides:

| Runtime | Time | Agreement with torch |
|---|---|---|
| torch, processor | 2.68 s, 2.90 s | by definition |
| ONNX Runtime, processor | 2.32 s, 2.51 s | argmax 1.0, largest difference 0.0001 |
| ONNX Runtime, DirectML | refused, ran on the processor | |

Reading: ONNX Runtime is 12 to 15% under torch on this processor. It is not a free 15%: the sixteen to thirty-two step sampler, its schedules, its two branches and its sampling would all have to be written again against the runtime, and a mistake there changes the audio. The gain does not pay for that risk.

### The card, 14 December 2026

The RX 6500 XT is in this machine and its runtime is not torch: `torch-directml` needs torch 2.4.1, `transformers` 5.27 needs torch 2.6, and the OmniVoice package needs `transformers` 5.3 or later, so that road is shut at three levels. ONNX Runtime with the DirectML provider was the remaining road, and it was measured with a graph exported by torch's dynamo path, which reproduces the model: fp32 argmax agreement 1.0 and largest difference 0.0001 against torch, on the processor.

| Graph | Weights | DirectML |
|---|---|---|
| 2 by 8 by 32 tokens, classic export | fp16 | runs, 0.075 s warm, and its values do not follow torch |
| dynamic shapes, dynamo export | fp16 | builds, fails at run time on a Reshape, `E_INVALIDARG` |
| 256 tokens, fixed shapes, dynamo export | fp16, 1.2 GB | session refused, `E_INVALIDARG` while the operators are made |
| 256 tokens, fixed shapes, dynamo export | fp32, 2.4 GB | session refused, same error |
| 256 tokens, fixed shapes, graph fusion off | fp32 | session refused, same error |
| a two node MatMul | fp32 | builds and runs |

Reading: the card works, and a small graph builds on it. Every shape of the OmniVoice graph either refuses to build or builds and returns values that do not follow torch. Fixed shapes were the last idea, because they remove the Reshape node the dynamic graph dies on, and the session is refused before that node is ever reached. The error comes from the DirectML operator layer with `E_INVALIDARG`, and the operator that raises it is not named. Chasing it means reading the graph node by node against the operator list, with no promise at the end, so it stays unbuilt and unclaimed.

What is left for a faster clone on this machine is a card whose runtime torch supports, or a faster processor. Both are hardware, not code.

## What the wire costs, 13 December 2026

The sidecar hands audio back as base64 inside one JSON line. Before changing that protocol, the cost was measured on this machine, Python 3.12, median of 30 runs, random 16-bit samples at 24 kHz:

| Audio | PCM | base64 | Encode and frame | Parse the line | Decode the field |
|---|---|---|---|---|---|
| 2 s | 94 KB | 125 KB | 0.51 ms | 0.23 ms | 0.35 ms |
| 5 s | 234 KB | 312 KB | 1.55 ms | 0.40 ms | 1.25 ms |

Reading: a five second sentence pays about 3 ms across both sides, against the 54 s the model itself takes for one short sentence at 8 steps. The field is 0.006% of the wait, so the protocol stays as it is and the bytes are not the problem.

## Published results

Reference machine: 12 core desktop CPU, no GPU, Windows 11, Python 3.12. Engine: Parakeet TDT 0.6B v3 int8 via sherpa-onnx, the OPUS-MT Portuguese to English package, Piper medium. Test audio: 4.95 s of Portuguese synthetic speech.

### How to read these numbers

A cell in this file holds a number with its conditions beside it, or it says `stated by the model`, or it says `not measured`. Nothing else is written in a cell.

A number is only comparable to another with the same command, the same clip and the same thread count. Where that fails, the file says so rather than ranking the two.

`stated by the model` is a property the model card claims, such as its output sample rate. The author asserts it and this machine has not checked it.

`not measured` is the absence of a run here. It describes this machine and not the model, so a famous model and an obscure one get the same blank. A score published by someone else enters this file with its source, its date and the conditions it ran under, quoted as theirs; a figure without those does not enter at all.

### Dictation hot path, audio end to text

`parlo bench dictate` decodes a fixed 5.00 s clip five times on four threads and prints the median of each stage. The default clip is speech: 1.10 s of silence, 2.81 s of recorded Portuguese from `engines/cascade/tests/fixtures/timing/source.wav`, and 1.09 s of silence. It decodes to words ("Bom dia, uma prova dos modos de tempo do Dói."), so post-processing cleans a real sentence and is measured instead of skipped.

| Stage, speech clip | Trimming off | Trimming on |
|---|---|---|
| Load, cold recogniser, once per process | 2604.7 ms | 2604.7 ms |
| Warm-up, first write, not counted | 374.8 ms | 374.8 ms |
| Decode | 567.0 ms | 373.9 ms |
| Post-processing | 0.8 ms | 0.9 ms |
| **Audio end to text** | **569.9 ms** | **375.0 ms** |

The two columns come from one process, five runs each, recorded in `docs/benchmarks/dictate-speech.json` at commit 669ddf7 with the machine. Load and warm-up are paid once and are not part of the per-dictation total. Two further sessions measured 349.5 ms and 361.9 ms against controls of 528.6 ms and 561.6 ms, so the three sessions were 34.2%, 33.9% and 35.6% faster with trimming (median 34.2%). The recorded baseline is 375.0 ms.

What changed: the engine trims leading and trailing silence before the encoder, at a -50 dBFS floor relative to the clip peak, with a 0.25 s margin and 20 ms frames. A clip where no frame clears the floor is left alone, so a quiet recording is not mistaken for silence. Threads were already at their best value: on the synthetic clip 2 threads cost 715 ms, 4 cost 555 ms, 8 cost 743 ms and 12 cost 1518 ms, which says the decode is CPU bound and 4 is the knee.

A machine under load stretches every run in a session, which is why the ruler also times the clip with trimming off. The control and the measured run share the conditions, so the percentage survives a busy laptop even when the absolute number does not.

### Long blocks, 4 December 2026

A long dictation is cut into blocks, and the block length is a property of the recogniser rather than of the person. Measured on this machine with the packaged cascade engine, Parakeet int8 and four threads: thirty seconds of continuous piper Portuguese, cut into fixed blocks of the length below and each block sent through `POST /dictate` with the language named, counted as words returned.

| Block length | Words from 30 s of speech |
|---|---|
| 6 s | 113, 108 |
| 8 s | 94, 108 |
| 10 s | 111, 111 |
| 11 s | 106, 118 |
| 12 s | 102, 112 |
| 13 s | 109, 110 |
| 14 s | 112, 109 |
| 20 s | 84, 54 |
| 30 s | 43, 59 |

The same audio holds about 105 words at this speaking rate, so a block past fifteen seconds loses between a third and a half of it. That is why `chunk` defaults to ten seconds and not to thirty.

End to end through the same route with no language chosen: a 202.9 s Portuguese take (twenty distinct sentences, four rounds) came back in 31 blocks with all 80 sentences in order, no repeat at any seam and `language: pt`; a 180.4 s English take came back in 24 blocks with all 80 and `language: en`. Both took 27 to 34 seconds of wall clock, against 78 seconds and 561 characters of mostly repeated text for the same 307 s audio read as one pass before chunking existed.

### Whisper gain on quiet speech

The island can force a 4x microphone gain (Whisper mode) for very quiet speech. On the same 5.00 s Portuguese speech clip scaled to 4% of its level (peak 0.040, RMS 0.0067), decoded once per level with the cascade engine (`CascadeEngine`, Parakeet, four threads, trimming off), the recogniser returned an empty transcript against the full-level decode's twelve-word reference (word error rate 1.0). The same clip at 4x gain (peak 0.160, hard clipped like the island) decoded to ten of twelve reference words (0.25). So at whisper level the gain is the difference between nothing and a sentence; the auto-detection stays for unforced quiet, and this does not claim human whisper results, only that the recogniser needs signal above this floor.

The synthetic tone is still there with `--clip tone`, with its own baseline in `docs/benchmarks/dictate.json`: 304.3 ms in a later session against the recorded 567.1 ms, and a post stage of 0 ms because the tone decodes to no words.

### Recogniser choice on modest hardware

To approximate an ordinary laptop, the recogniser was limited to 4 threads on the same 12 core machine. 4.95 s of Portuguese audio, 2.5 s segment window, five runs each, mean reported.

| Recogniser | Size | RTF | Transcript |
|---|---|---|---|
| **Parakeet v3** | 640 MB int8 | **0.113** | "Este é um teste do palo. Só a falar em... português para ver se a tradução funciona bem." |
| Whisper base | 145 MB int8 | 0.309 | "Oh, este é um teste do palo. Só vou falar em... Poto guias para ver se a tradução funciona bem." |

Whole utterance, without the 2.5 s window: Parakeet 0.092, Whisper base 0.153. Parakeet is both faster and more accurate here, and it does not invent the "Oh" that Whisper adds to a clipped first syllable.

With a fast recogniser the window becomes a latency choice, not a speed one. Sweep with Parakeet on the same 4.95 s, 4 threads:

| Window | RTF | Transcript |
|---|---|---|
| 1.0 s | 0.131 | "Uh. do Palo. a falar em português funciona bem." |
| 1.5 s | 0.111 | "Este é um teste do pá. Só a falar em português..." — loses a content word |
| 2.0 s | 0.108 | "Este é um teste do palo. a falar em português para ver se a tradução funciona bem." |
| 2.5 s | 0.094 | "Este é um teste do palo. Só a falar em... português para ver se a tradução funciona bem." |

**Decision taken:** the 2.5 s window stays. Cutting it to 1.5 s saves about 0.5 s of waiting and loses words, which is the wrong trade for a translator. The remaining latency is the window itself, so the fix is a sentence boundary (push to translate), not a smaller window.

Earlier measurements on the superseded Whisper-only engine, kept for comparison:

| Model | Threads | RTF | Segment | Transcript |
|---|---|---|---|---|
| tiny | 4 | **0.50** | 748 ms | "Oh, and full of Parlo's test..." |
| base | 4 | 0.56 | 1092 ms | "Oh, this is a Parlo test..." |
| small | 4 | 0.98 | 3042 ms | "Hello, this is Paul's test..." |

Segment window sweep with Whisper small on 12 threads:

| Window | Wall time for 4.95 s | RTF | Calls |
|---|---|---|---|
| 1.2 s | 13.14 s | 2.66 | 4 |
| 2.5 s | 4.76 s | 0.96 | 1 |
| 4.0 s | 5.66 s | 1.15 | 1 |

Per stage on a 4.95 s block: recognition 3.39 s, translation under 0.05 s, synthesis 0.28 s. Recognition is the cost; translation is not the problem.

**Decision taken:** Parakeet v3 is the default. It reaches 0.113 on 4 threads, which is 4.4 times under the 0.5 comfort target and 2.7 times faster than Whisper base at the same window, and its transcript keeps more words. `PARLO_CASCADE_STT=whisper` keeps faster-whisper as a fallback for machines where the 640 MB model is too much. The recogniser is no longer the bottleneck; the remaining latency is the 2.5 second window plus synthesis, which is why the next measurement has to be a live microphone.

Warm-up now loads every model at startup: 12 to 21 seconds before the first request, instead of the same wait on the first sentence.

What this means, plainly: **the real time gate is met with margin on the recogniser.** 0.113 leaves room for a second stream or a slower laptop. This says nothing yet about perceived latency, which also contains the window, capture, buffers and synthesis.

### Latency, corrected

An earlier version of this document estimated 3.6 seconds for the first translated word by adding the 2.5 second window to the processing time. **That is a floor, not an expectation.** It ignores microphone capture buffering, the operating system audio buffer, the time the synthesiser itself takes to speak, and whatever the calling app adds. The only way to know is a live capture, and the tool for it exists now:

```bash
parlo record out/voice-01.wav --seconds 6
```

### Measurement validity

Everything above uses synthetic Piper speech on the reference 12 core desktop. The comparison of Parakeet and Whisper proves a direction, not a final ranking. Slower machines are untested: limiting threads approximates core count, not clock speed, memory bandwidth, or thermal throttling, so a weak laptop is a known limit rather than a promise. The project targets the reference machine and does not gate on four core hardware.

The decisive test is ten recordings of a real voice, run through both recognisers:

```bash
python engines/cascade/scripts/compare.py out/voice --recognisers parakeet whisper --threads 4
```

### What each model costs on this machine

Size on disk says nothing about what a model does to the computer when it runs. `engines/cascade/scripts/model_memory.py` loads one unit, makes a warm call, then reports the memory the process gained and how long the work took. Measured on Windows 11, 4 threads, one process per unit, before and after a garbage collection:

| Unit | On disk | In memory | Speed | Measured on |
|---|---|---|---|---|
| Parakeet TDT 0.6B v3 int8 | 671 MB | 746 MB | 0.206 real time | one 6.35 s FalAR parliamentary clip |
| Whisper base int8 | 145 MB | 148 MB | 0.239 real time | the same clip |
| Voice pt-PT (Tugão) | 63 MB | 189 MB | 0.157 real time | one 2.33 s sentence |
| Voice en-US (Lessac) | 63 MB | 120 MB | 0.119 real time | one 3.58 s sentence |
| OPUS-MT pt to en | 83 MB | 112 MB | 278 ms per sentence | one business sentence |
| OPUS-MT en to pt | 83 MB | 111 MB | 510 ms per sentence | the same sentence, other direction |

Parakeet TDT 0.6B v2, Moonshine base and tiny, SenseVoice, WhisperX, whisper.cpp and the two PyTorch Whisper sizes are in the library, and none has a published measurement on this machine yet. They have no row rather than a borrowed number.

Reading: the recogniser is the only model that costs real memory, which is why the first-start suggestion treats it as the one that has to be affordable. The voices cost little to run and 120 to 189 MB each to hold once the adapter process is counted; the old 2 MB was the script alone, before the adapter became its own process. The translation pairs sit in between, and the en to pt direction is nearly twice as slow as the other.

The measurement is one warm call, so it is an order of magnitude and not a corpus average. Memory is the change in resident set size, not a peak. The clip is a real recording; the sentences are the project's own.

### Several voices in one adapter process

One Piper adapter declares and holds several voices at once, switching by
voice id without a restart. Measured on Windows 11 on 3 December 2026, one
adapter process, the four installed medium voices, one sentence with each,
resident memory summed across the process tree:

| Voice | Growth as it loads | Speed |
|---|---|---|
| `pt_PT-tugão` (first) | **188.9 MB** | one 2.4 s sentence |
| `pt_BR-faber` | **128.1 MB** | one sentence |
| `pt_BR-cadu` | **147.9 MB** | one sentence |
| `en_US-lessac` | **120.4 MB** | one sentence |

The whole tree held **620.4 MB** with the four loaded, **585.3 MB** more
than the baseline process, and **22.2 s** to load and speak with each. The
first voice pays for the adapter process; the next three cost 120 to 148 MB
each. Conditions: Windows 11, the project's `.venv` on Python 3.12, `piper`
installed, the models 63 MB on disk each, one call per voice, no gpu.

Reading: four voices fit inside 8 GB beside the recogniser, because 620 MB
plus 746 MB leaves most of the machine free. Two engines resident is still
`not measured`: no second engine is installed here to hold beside Piper.

```bash
python engines/cascade/scripts/model_memory.py --unit voices
```

That run also produced a visible failure worth keeping: en to pt turned *the delivery deadline is day 23 of March* into *o prato de entrega é dia vinte e três de março*, where "deadline" became "prato". The pair's gate scores stay where they are; the sentence is a reminder that a count is not a reading.

```bash
python engines/cascade/scripts/model_memory.py --unit parakeet
python engines/cascade/scripts/model_memory.py --unit mt-en-pt
```

### Speech engines, four processes, 3 December 2026

Four synthesis engines answer the same protocol, one process each; the fourth
starts only when `PARLO_TTS_EXPRESSIVE=1`. Measured on Windows 11, 12 cores,
15 GB of memory, no graphics card, Python 3.12, one process per engine kept open
across the calls, Piper at commit `342f2c5`, Kokoro at `ced2c51`, sherpa-onnx at
`a0a46b0` and Chatterbox at `1c55bc2`:

| Engine | Voice | Model on disk | Audio per call | Steady state | First call | Output |
|---|---|---|---|---|---|---|
| Piper | pt_PT-tugão medium | 63 MB | 3.05 s | 0.15 s, **0.050 real time** | 4.78 s, loading included | 22050 Hz |
| sherpa-onnx | pt_PT-tugao-medium int8 | 37 MB | 3.17 s | 0.92 s, **0.291 real time** | 3.51 s, loading included | 22050 Hz |
| sherpa-onnx | en_US-amy-low int8 | 37 MB | 3.39 s | 0.73 s, **0.215 real time** | 3.13 s, loading included | 16000 Hz |
| Kokoro 82M | af_heart, English | 354 MB | 2.67 s | 1.24 s, **0.465 real time** | 2.91 s, loading included | 24000 Hz |
| Chatterbox | built in English voice | 3.2 GB | 2.48 s | 23.9 s, **9.6 times real time** | 50.8 s, loading included | 24000 Hz |
| XTTS-v2 | cloned voice, seventeen languages | 2.1 GB | not measured | not measured | not measured | 24000 Hz, stated by the model |
| VoxCPM2 | a voice designed from words | not measured | not measured | not measured | not measured | 48000 Hz, stated by the model |
| CosyVoice 2 Instruct | a voice designed from words | not measured | not measured | not measured | not measured | 22050 Hz, stated by the model |

The Portuguese sentence is `Hoje está um dia bonito em Lisboa e apetece passear
à beira do rio.` and the English one is `The quick brown fox jumps over the
lazy dog.` Steady state is the mean of the calls after the first, with the model
already in memory; the first call pays for loading it, once per process.

Reading: three of the four speak faster than real time on this machine, Piper by
about twenty times and Kokoro by about twice. This is not a ranking of quality,
which none of these numbers measures: it is the cost of holding a voice ready
and of asking it for a sentence. sherpa-onnx loads a 37 MB folder in half a
second and speaks Portuguese three times faster than Kokoro speaks English;
Piper is the cheapest of the three and the only one whose runtime is GPL.

Chatterbox is the exception and the reason it sits behind a switch: the same
sentence costs it 24 seconds, so a page of text would take about eight minutes.
Its first call also pays for 3.2 GB of weights, and the perth watermark loads
first, which is the difference between 50.8 and 23.9 seconds. A graphics card
would change that number, and this machine has none, so the figure describes a
processor and nothing else.

Cloning is a separate question and shares none of these rows. Chatterbox
turns a saved reference into the voice of the person who recorded it, and the
adapter is covered by a stub that returns 0.1 s of silence: that proves the
reference arrives as `audio_prompt_path`, not that a cloned sentence sounds
right. XTTS-v2 covers the other sixteen languages under CPML, non
commercial, and it was not run here at all, because neither
`coqui-tts` nor its weights are installed. Both stay `not measured` for
quality, similarity and speed until a machine with the weights runs them.

Not measured: quality, naturalness, languages other than the two above, other
hardware, any machine with a graphics card, and the emotion setting itself,
which changes the delivery and not the cost. These numbers stop at the moment
the engine returns its audio.

### Memory

Peak resident memory for one Portuguese to English run with Parakeet, 4 threads: **1302 MB across three processes** (the CLI, the sidecar, and its worker), including the 640 MB int8 recogniser. The recogniser is now the largest single allocation, which matters for the 8 GB machines this is meant to run on.

```bash
python engines/cascade/scripts/memory.py out/pt.wav --threads 4
```

### Soak of continuous audio

Two minutes of looped speech through the real cascade, 4 threads: **86 segments, 522 ms mean, 618 ms p95, zero errors**. The first ten segments averaged 536 ms and the last ten 491 ms, so there is no upward drift; if anything the run warms up. That was the warm-up, and the thirty minute criterion needed the full run.

The full run: Windows 11, 4 threads, the cascade engine with Parakeet TDT 0.6B v3 int8, Argos and Piper, one 6 s Portuguese recording from a laptop Realtek microphone, looped without a break for thirty minutes. **30.0 minutes, 652 cycles, 1095 segments, 420.7 ms mean per segment, 417 ms median, 485 ms p95, zero errors.** The first ten cycles averaged 457.5 ms and the last ten 399.4 ms.

Reading: latency did not drift across half an hour. The last ten cycles were 58 ms faster than the first ten, and no cycle raised an error. This covers the audio continuity half of the v0.2 criterion; cold start, and a second person reproducing the same run, are still open.

```bash
python engines/cascade/scripts/soak.py out/voice/07.wav --minutes 30 --threads 4
```

### Recognition battery

The reference battery synthesises 24 Portuguese sentences with the Portuguese Piper voice, adds seeded white noise, and scores recognition only, so a regression shows up as a number without anyone recording anything. Windows 11, 4 threads, Parakeet TDT 0.6B v3 int8, seed 7.

| Condition | Sentences | Mean word error rate |
|---|---|---|
| Clean | 24 | 0.215 |
| 20 dB signal to noise | 24 | 0.199 |
| 10 dB signal to noise | 24 | 0.197 |

The rate counts a digit against a written number as an error even when the recogniser heard it correctly, so the sentences with a number in them carry the worst rows; the number is a regression signal, not a quality grade. Adding noise did not raise the mean here, which is a sign the noise is mild against this recogniser rather than a claim that noise does not matter. A recorded set from several speakers is still needed before v1.0.

### Two recognisers on the same battery

The same battery, the same seed and the same 4 thread limit were run against both engines. Only the flag that chooses the recogniser changed, which is the point: a comparison is fair when the command around the variable is identical.

```bash
python engines/cascade/scripts/battery.py --stt parakeet --out out/battery-parakeet.json
python engines/cascade/scripts/battery.py --stt whisper --model small --out out/battery-whisper.json
```

| Recogniser | Clean | 20 dB signal to noise | 10 dB signal to noise |
|---|---|---|---|
| **Parakeet TDT 0.6B v3 int8** | **0.215** | **0.199** | **0.197** |
| Whisper small int8 | 0.217 | 0.242 | 0.309 |

On clean speech the two are within a fifth of a percent of each other, which is noise rather than a ranking. The difference appears as the audio gets worse: Whisper small climbs with the noise and Parakeet does not, which matches the earlier finding that Whisper invents words at the start of a clipped syllable. Whisper base, measured on six sentences only before this run, sat around 0.329 clean, so the size of the model matters more than the family.

Parakeet stays the default for two reasons: it holds its rate under noise, and it is about three times faster per the real time factor table above. Whisper stays selectable through `--stt whisper` for machines where the 640 MB model is too much.

### Streaming, partial to final

The cascade publishes text in four states: partial, stable, final and corrected. The recogniser reads a growing buffer every 0.4 s of audio and confirms a word only when the last two hypotheses agree on it (LocalAgreement, the policy section 4.3 of the plan names for models that cannot stream natively); the buffer closes after 0.45 s of silence or the segment window, 12 s in the tables below and 3 s in the app. The mode is reported as `reprocess`, not native streaming, because every decode re-reads the whole segment.

Corpus: 20 European Portuguese sentences written for this test (`engines/cascade/tests/corpus/pt_pt.txt`), synthesised with the Piper `pt_PT-tugão-medium` voice. Windows 11, 4 threads, decode every 0.4 s, two agreeing hypotheses before a word is stable.

| Recogniser | First partial | First stable | Final | p95 final | Final WER | Stable coverage |
|---|---|---|---|---|---|---|
| **Parakeet TDT 0.6B v3 int8** | 849 ms | 1978 ms | 3355 ms | 3918 ms | **0.231** | 81.1% |
| Whisper base int8 | 887 ms | 1951 ms | 3379 ms | 3907 ms | **0.279** | 72.8% |

Reading: the first provisional text lands about 0.9 s after speech starts, the first confirmed words after about 2.0 s, and the finished sentence about 3.4 s after it began. Parakeet scored 0.231 against 0.279 for Whisper base, which is the first time the two separate by more than noise on this corpus; at 20 sentences that is a direction, not a ranking, and the real time factor table above favours Parakeet by roughly three times regardless.

The stable text is a prefix of the sentence, so its word error rate counts the words it has not reached yet as errors. Coverage is the honest companion: 81.1% of the sentence is confirmed when the segment closes, which is what someone dictating would see as settled text. The earlier policy, which required a word to repeat across decodes before accepting it, reached 67.3%; local agreement is both simpler and better here.

Agreement window and decode cadence, Parakeet, the same 20 sentences:

| Policy window | Decode every | First partial | First stable | Final | Stable coverage | Final WER |
|---|---|---|---|---|---|---|
| **LocalAgreement 2** | **0.4 s** | **849 ms** | **1978 ms** | **3355 ms** | **81.1%** | **0.231** |
| LocalAgreement 2 | 0.6 s | 921 ms | 2299 ms | 3349 ms | 64.2% | 0.209 |
| LocalAgreement 3 | 0.4 s | 835 ms | 2409 ms | 3367 ms | 42.2% | 0.222 |
| LocalAgreement 3 | 0.6 s | 937 ms | 2732 ms | 3391 ms | 21.2% | 0.268 |

**Decision taken:** two hypotheses and a 0.4 s cadence stay. Waiting for a third hypothesis halves the confirmed text and adds half a second to the first stable words for a final rate inside the noise; decoding less often saves CPU and costs both latency and coverage.

The voice matters more than the recogniser: the same 20 sentences synthesised with the Brazilian `pt_BR-faber-medium` voice scored 0.67 and 0.65 final WER, against 0.24 and 0.22 with the European voice. A recogniser cannot be judged on PT-PT with a PT-BR voice.

The spread inside a recogniser is wide: the best sentence scored 0.0 and the worst 0.8, so a mean of 0.23 is not a per sentence guarantee.

```bash
python engines/cascade/scripts/setup_models.py --voice pt_pt
python engines/cascade/scripts/stream_bench.py --voice pt_PT-tugão-medium.onnx --out out/stream.json
```

The close of a sentence was measured on its own, because it is the moment a person notices. A close that arrives on silence used to decode the same audio it had already read; two builds of the engine, one before and one after that close reuses its last hypothesis, read the same 20 rendered clips (`--write-clips`, so both processes see identical audio), segment 3 s, decode every 0.4 s, 4 threads, `pt_PT-tugão-medium`:

| Build | Final latency at a silence close | Decodes per sentence | Loop wall time per sentence | Final WER | Finals that changed |
|---|---|---|---|---|---|
| Before (`50aa1ea`) | **285.4 ms** | 7.20 | 1328.2 ms | **0.218** | — |
| After (`be5d415`) | **0 ms** | 6.45 | 1117.4 ms | **0.218** | 1 of 20 |

Reading: a sentence that ends on silence costs no decode at all now, 285.4 ms of recogniser time removed from the close, 10.4% fewer decodes and 210.8 ms less wall time per sentence across the whole stream. The first final of a long sentence is still a segment close, so the p95 first final is unchanged (3401 against 3404 ms); what changed is the moment the sentence actually ends. Quality is level: the same mean WER to three decimals, the same 163 words, and the one final that differs scores the same error rate on both builds. `stream_bench.py` now reports the kind of every close (silence, segment or end of audio) and how many decodes each sentence took, so this is re-run rather than believed.

The island's request cadence was measured the same way, then changed from 600 ms to 300 ms. Two runs of each cadence, interleaved in time so a warm machine cannot favour either side, the same 20 rendered clips, segment 3 s, decode every 0.4 s, 4 threads, `pt_PT-tugão-medium`, and the session closed at the end of every sentence:

| Island request cadence | First partial | First stable | Final | p95 final | Decodes per sentence | Loop wall time per sentence | Final WER | Closes on silence |
|---|---|---|---|---|---|---|---|---|
| 600 ms | 935.0 ms | **1861.8 ms** | 2998.9 ms | 3331 ms | **5.0** | 1089.8 ms | **0.219** | 2 of 20 |
| **300 ms** | **784.4 ms** | 2041.9 ms | **2849.2 ms** | **3223 ms** | 5.3 | **975.0 ms** | 0.233 | 10 of 20 |

Reading: the cadence moves two things in opposite directions. Asking every 300 ms brings the first provisional text 150.6 ms sooner (16.0%) and the finished sentence 149.7 ms sooner (5.0%), and drops the p95 final by 108 ms, because the session now notices silence within 300 ms and ten sentences close on silence instead of two. The confirmed words arrive 180.1 ms later (9.7%), because the finer grid gave one extra decode on average (5.3 against 5.0 per sentence) and stability lands one decode later. The extra decodes cost 6.0% more recogniser calls per sentence, and the whole loop still ended 10.5% sooner (114.8 ms per sentence) because more sentences closed early. Quality is inside one word: 0.233 against 0.219 over 20 sentences, one final reads differently.

**Decision taken:** 300 ms stays. Someone dictating feels the release to text interval and the provisional words, both of which improved; the later first confirmation is the price, and one word in 20 sentences is within the spread of a recogniser this size.

### The latency the app itself measures

The island times the dictation itself: `performance.now() - releasedAt`, from letting go of the key to the sentence being ready, and sends that number with the insertion, where the server prints it as `the dictation landed in N ms after the key was released`. That path is exercised by `cargo test -p parlo-cli --test dictation_latency -- --ignored`, which starts the real `parlo serve` binary and drives it over HTTP the way the island does. Fixture `engines/cascade/tests/fixtures/timing/source.wav`, 2.8 s of European Portuguese speech, cascade engine with Parakeet TDT int8, 4 threads, temp data folder, default configuration (cleanup mode `auto`, `light`, no local polish server and no cloud key, so the cleanup stage runs the deterministic rules only):

| Path | Release to text | The server's own `latency_ms` |
|---|---|---|
| Polish off, streamed sentence | **2 ms** | 1 ms |
| Polish on, 150 ms model, streamed sentence | **2 ms to the raw text, polished text 155 ms later** | — |
| Polish on, insert and replacement recorded by the app's sink | raw write first, the cleaned text replaces it 159 ms later | — |
| Polish off, audio fallback | 362 ms | 352 ms |
| First dictation after start, streamed | **2 ms** | 1 ms |
| Polish on, 150 ms model, audio fallback | 503 ms | — |
| Polish on, 1.2 s model, the polish call itself | 1205 ms, past the 400 ms grace, so the raw text stands | — |

The island no longer transcribes the audio a second time when the stream has already closed the sentence. A sentence that ends on 0.45 s of silence is finalised while the person is still holding the key, so letting go sends that text and asks only for the cleanup: the answer comes back in single digit milliseconds, 319 ms sooner than the audio fallback. The audio path stays as the fallback, and it is still what runs when the stream has no final sentence, when the last words arrived after the close, or when the dictation is being translated, because a text body can only be written in the language it was spoken.

Cleanup never shortens the insert. The two streamed rows are one code path on one clip, and the 1 ms between them is run-to-run noise: with Polish off the insert carries the raw sentence, with Polish on it carries the same raw sentence and the cleaned one follows 154 ms later, which is the model's own time. No row here has the cleaned text arriving before the raw text.

The polish never sits in front of the text. The island writes the raw sentence, then waits up to 400 ms for the cleanup and rewrites the sentence it just wrote when the answer arrives, so a model that answers in 150 ms fills in behind an insertion that took 2 ms. Past the grace window the answer is dropped and the raw text stands, which is what happens with a deliberately slow model (a loopback server that answers after 1.2 s): the call still takes 1205 ms and the sentence in the field never waited for it. The model is warmed at server start, so the first dictation does not pay a load either: the test sees the cleanup stage called 3 times before the first dictation in the fast run.

Two things had to be fixed to get here, and both were real bugs rather than setup. With cleanup off, the intelligence route ignored the mode and still called a configured model, so Polish off waited 1549 ms for a model it was not supposed to use. And the deterministic cleaner read a clarification marker at the start of a sentence as a self-correction and deleted what came before it, so "Bom dia. Isto é uma prova" came back as "uma prova", which made every polished dictation lose its opening.

The replacement itself is exercised, not assumed. Insertion goes through one `Field` the server selects at start: the real one types into the captured window, and a recording one appends each write and erase to a file when `PARLO_FIELD_LOG` is set, so the test drives the real `parlo serve` without typing into any window. With the 150 ms model the log holds three events: the raw sentence at 0 ms, then an erase of one character and a write of `!` at 158 ms and 159 ms, and the field rebuilt from them is exactly the cleaned sentence asserted against the raw one. With the 1.2 s model the log holds the raw write alone, because the polish arrives at 1205 ms, past the grace. A sink that refuses the erase ("PARLO_FIELD_REJECT=1") leaves the same single write, so a failed replacement writes nothing extra and nothing twice.

The first dictation no longer pays the engine load where it hurts. The recogniser takes 8671 ms to load on this machine, and it loads while the person is speaking, because the stream reads the audio as it arrives; letting go then costs the same 5 ms as any later dictation. Only a dictation that arrives with the engine cold and cannot use the stream, such as a translated one, still meets the load.

All of it is on a 2.8 s clip followed by 0.6 s of silence, fed in 300 ms chunks with a 3 s stream window, the same cadence the island uses. The slow model is a local test server, not a real model, so its speed is the point and not its English.

Limit: the `/insert` request is not exercised by the test, because inserting would type into whichever window has the focus. The island's measurement ends before `/insert`, so the interval measured here is the one the app prints, minus that last round trip.

Limits: synthetic speech from one voice, no noise, no accents, no real speakers. The next section repeats the measurement on recordings.

### Recorded European Portuguese speech

Every number above replays one synthetic voice. This is the first measurement on people speaking. The recordings are **FalAR** (`inesc-id/FalAR`, CC-BY-4.0), European Portuguese parliamentary sessions: `scripts/falar_clips.py` takes a parquet shard, keeps the segments whose corpus character error rate is at or below 0.05 and whose duration sits between 2 and 12 s, and writes 16 kHz mono clips with a manifest. Ten segments, 66.6 s, four speakers.

Windows 11, 4 threads, decode every 0.4 s, segment window raised to 30 s so a long clip is not cut, Parakeet TDT 0.6B v3 int8 against Whisper base int8:

| Recogniser | First partial | First stable | Final | p95 final | Final WER | Stable coverage | Real time factor | Corrections |
|---|---|---|---|---|---|---|---|---|
| **Parakeet TDT 0.6B v3 int8** | 1077 ms | 2419 ms | 6506 ms | 11 949 ms | **0.243** | 84.4% | **1.023** | 2 |
| Whisper base int8 | 3530 ms | 2995 ms | 6841 ms | 11 818 ms | 0.377 | 78.3% | 3.274 | 7 |

Reading: parliamentary speech is cleaner than an office and harder than a read corpus. One voice at a time and no crosstalk, but long clauses, names, numbers and dates. Parakeet transcribes at about real time on this machine (1.023) and stays usable; Whisper base at 3.274 cannot keep up, and its first partial appears only at 3.5 s, later than its first stable words at 2.4 s, because its first decode outlasts the audio it is reading.

The mean hides a wide spread. Parakeet's per clip rate runs from 0.00 to 0.96 with a median of 0.125, so most segments are near perfect and two carry nearly all the error: a 11.7 s clip came back as one wrong phrase, and Whisper turned the same clip into a single phrase of its own. Whisper's median is 0.455, which summarises its run better than its mean.

Nothing accumulates for the recogniser that keeps up: Parakeet's decode time over the last third of the run is x0.84 of the first and its real time factor x0.80, both below one. Whisper's grew slightly (x1.095 and x1.136), which is the backlog of a recogniser already past real time.

```bash
python engines/cascade/scripts/falar_clips.py --parquet test-00000-of-00024.parquet --out out/falar/clips
python engines/cascade/scripts/stream_bench.py --audio-dir out/falar/clips --segment 30 --out out/falar/real.json
```

Limits: ten segments from one shard, one parliamentary register, one recording setup, no added noise and no office acoustics. The corpus transcripts carry no punctuation, which suits a word error rate and says nothing about capitalisation. The 30 s segment window is not the 12 s the product uses, so these real time factors compare inside this table and not with the synthetic ones above. Nemotron 3.5 ASR and Qwen3-ASR could not be measured here, for the reasons in `docs/ENGINES.md`, which also records the decision that follows.

### Latency across a whole stream

The G0 criterion is not one sentence's latency but that it does not grow. `stream_bench.py` now reports the drift: the mean of the first third of the run against the last third, for the decode time and for the real time factor, and it exits non-zero when the real time factor grows past 1.25 over the run.

20 sentences, Parakeet TDT 0.6B v3 int8, `pt_PT-tugão-medium`, Windows 11, 4 threads, decode every 0.4 s, 12 s segment:

| Measure | Value |
|---|---|
| Decode time, last third against first third | **x0.988** |
| Real time factor, last third against first third | **x0.971** |
| Real time factor, mean over the run | 1.222 |
| Final, first sentence then last | 3164 ms then 3763 ms |
| First partial, final and p95 final | 958.8 ms, 3601.5 ms, 4165 ms |
| Final WER, stable coverage, corrections | 0.222, 72%, 3 |

Reading: both ratios sit below one, so the work per second of audio did not grow as the run went on and nothing accumulated. The first and last final differ by about 600 ms because the sentences are not the same length; that is why the comparison is between the thirds of the run and not between two samples.

Limits: this is audio replayed as fast as the harness can feed it, not a live microphone, so it proves the pipeline does not grow its own backlog and says nothing about a device that drops frames. The audio is still synthetic; the real-speaker part of G0 remains open.

### A segment on the current backend

`python engines/cascade/scripts/soak.py out/voice/01.wav --minutes 2 --threads 4`, Windows 11 laptop, no GPU, 5.99 s of Portuguese synthetic speech at 48 kHz resampled to 16 kHz, recognition and voice synthesis included, 29 passes over the clip:

| Segments | Mean | Median | p95 | First ten | Last ten | Errors |
|---|---|---|---|---|---|---|
| 66 | **699 ms** | 698 ms | 940 ms | 730 ms | 717 ms | 0 |

The mean does not drift between the start and the end of the run. It is higher than the 420.7 ms published before, and those two are not a before and after: they were taken through the same harness around a different translation stage and a different voice arrangement. This is what the current program costs end to end on one clip, and the translation inside it is the 114 ms table above.

### Captions latency

Captions skip the synthesiser, so the wait is the window plus recognition and translation. Measured again on 1 November after translation moved off the Argos runtime, warm Parakeet, the 20 sentence PT-PT corpus, audio fed in 100 ms blocks:

| Window | Sentences | Processing mean | Median | Max | Caption after speech starts |
|---|---|---|---|---|---|
| 1.2 s | 20 | **444 ms** | 433 ms | 578 ms | **about 1.6 s** |
| 2.5 s | 20 | 844 ms | 835 ms | 1122 ms | about 3.3 s |

The window is what dominates: a caption cannot appear before the window closes, and the 1.2 s row puts one on screen at roughly 1.6 s, inside the two second target the earlier run missed. That earlier run measured **2.2 s** with the Argos translation stage taking about a second of it; the translation now costs about a tenth of that.

The number is window plus processing, not a stopwatch in front of a screen: processing is measured, the window is arithmetic, and a real microphone adds the capture buffer on top.

```bash
parlo captions --window 1.2 --seconds 20
```

### Cold start

The first start after a boot, Windows 11, with no model in memory: **18.1 s** from process start to the translated file being written, for one 6 s Portuguese clip from a laptop Realtek microphone.

```bash
time parlo translate out/voice/01.wav out/cold.wav --engine cascade
```

That figure contains spawning the Python sidecar, loading Parakeet TDT 0.6B v3 int8, Argos and Piper, and translating the clip. It is not a per segment number: in the warm steady state a segment costs 420.7 ms, as the soak above shows. The app keeps one warmed process for a whole conversation, so this describes the wait before the first sentence of a session, not how the translator feels once it is running.

Not measured yet, and blank on purpose: VRAM (there is no NVIDIA GPU here), perceived latency through a live microphone, BLEU and COMET, voice similarity. The test audio is synthetic speech from Piper, which the recogniser reads worse than a real voice; `Parlo` came out as `Palo`, which is what the glossary is for.

### English to Spanish, measured 7 December 2026

The `translate-en_es-1_0` pack installed in `engines/cascade/models/mt/` ran the 20 row `en-es` corpus through `mt_gate.py --direction en-es --pack` on Windows 11, 4 threads. Numbers, clocks, negations and completeness 1.000, names 0.950 (threshold 0.80), reference numbers 1.000 and names 0.950. The one name miss, `en-es-008`, is `Porto` rendered as `Oporto`, which matches the reference, so the model is right and the name check reads a translated place name as a loss. Raw output: `out/mt-en-es.json` (not committed). The Spanish references are the project's own and have not been read by a native speaker.

### Portuguese to Spanish, measured 7 December 2026

The `translate-pt_es-1_0` pack, installed today from the Argos index with `packs.install`, ran the 20 row `pt-es` corpus through `mt_gate.py --direction pt-es --pack` on Windows 11, 4 threads. Numbers, clocks, negations and completeness 1.000, names 0.900 (threshold 0.80), reference numbers 1.000 and names 0.900. The two name misses are `João` rendered as `Juan` and `Porto` as `Oporto`, both matching the reference. Raw output: `out/mt-pt-es.json` (not committed). The Spanish references are the project's own and have not been read by a native speaker.

### Spanish to Portuguese, measured 7 December 2026

The `translate-es_pt-1_0` pack, installed today from the Argos index with `packs.install`, ran the 20 row `es-pt` corpus through `mt_gate.py --direction es-pt --pack` on Windows 11, 4 threads. Numbers, clocks, negations and completeness 1.000, names 0.900 (threshold 0.80), reference numbers 1.000 and names 0.900. The two name misses are `Juan` rendered as `João` and `Oporto` as `Porto`, both matching the reference. Raw output: `out/mt-es-pt.json` (not committed). The Portuguese references are the project's own and have not been read by a native speaker.

### English to French, measured 7 December 2026

The `translate-en_fr-1_9` pack, installed today from the Argos index with `packs.install`, ran the 20 row `en-fr` corpus through `mt_gate.py --direction en-fr --pack` on Windows 11, 4 threads. Numbers, clocks, negations, names and completeness 1.000, reference numbers and names 1.000. Raw output: `out/mt-en-fr.json` (not committed). The French references are the project's own and have not been read by a native speaker.

### French to English, measured 7 December 2026

The `translate-fr_en-1_9` pack, installed today from the Argos index with `packs.install`, ran the 20 row `fr-en` corpus through `mt_gate.py --direction fr-en --pack` on Windows 11, 4 threads. Numbers, clocks, negations, names and completeness 1.000, reference numbers and names 1.000. Raw output: `out/mt-fr-en.json` (not committed). The English references are the project's own and have not been read by a native speaker.

### Changing the language pair

A new pair used to cost a restart: the session killed the engine process, started another one and loaded the recogniser again before it could hear the first word. `Session::switch` now asks the running engine for the pair, and rebuilds only when the engine or the recogniser changes.

Windows 11, 4 threads, the OPUS-MT packages read through CTranslate2 int8, warm Python processes, one 7.5 s Portuguese clip synthesised with `pt_PT-tugão-medium`:

| What | Value |
|---|---|
| `pair` round trip, sidecar already running | **0.50 ms**, and **0.38 ms** back |
| Loading a package that was not in memory | **454.8 ms** (`pt` to `en`), **391.2 ms** (`pt` to `es`) |
| First sentence after that load, then warm | 93.5 ms, then 70.8 ms |

Reading: the swap costs half a millisecond because it only changes the pair the engine is told to use, and the recogniser is not touched at either step. What a person waits for is the new package coming off disk, about 0.4 s, and now only the first time that language is used, because the dictation path keeps the language it just left.

The switch was measured end to end on 4 November 2026 at two threads, with one write before it, two after it, and one after switching back. Windows 11 Home, AMD Ryzen 5 3600, 6 cores and 12 threads, 16 GB of RAM, no GPU, Python 3.12.10, CTranslate2 4.8.4, ONNX Runtime 1.31.1, Parakeet TDT 0.6B v3 int8, the Portuguese to English package. The clip is 7.5 s of Portuguese synthesised with `pt_PT-tugão-medium`, 16 kHz mono PCM16. It is not in the repository: `parlo record out/clip.wav --seconds 8` makes an equivalent one from a microphone, which holds the same path without reproducing these numbers to the millisecond.

| What | Value |
|---|---|
| `hello`, sidecar up | 242.5 ms |
| Memory at `hello`, then with Parakeet loaded | 28.2 MB, then 838.0 MB |
| `dictate`, three calls | 4591.4, 1212.5, 1123.6 ms |
| `write` to English, first, then three warm | 2212.3 ms, then 1709.2, 1601.1, 1689.8 ms, median **1689.8 ms** |
| `pair` to Spanish, then back to English | 0.8 ms, then 1.2 ms |
| `write` after the switch to Spanish, first and second | 1963.1 ms, 1542.3 ms |
| `write` after switching back to English | 1636.6 ms |

Writing a sentence in the other language costs 1.7 s median on this clip, and none of that is the pair change. The switch is under a millisecond because it only tells the engine which pair to use; the Spanish package arrives on the first write that needs it, 1963.1 ms against 1542.3 ms on the next call, and once warm the sentence lands within 150 ms of the English path. Dictation pays 4591.4 ms once, for the recogniser, and about 1.2 s a sentence after that.

Limits. One 7.5 s synthetic clip, one machine, three warm calls, two threads, no music and no crosstalk. The transcript is not a quality result: the recogniser misheard words and those mistakes travel into the translation. Speech is not measured here: `translate` stopped with `the piper adapter stopped without answering`, which is the voice path, not the write path. Four threads could not run this on the day: with games and a browser holding most of 16 GB, the same command stopped with `bad allocation` inside ONNX Runtime, and a later attempt closed the sidecar with `Expecting value: line 1 column 1`. The earlier engine comparison put `write` at 992.7 ms median on a 5.085 s clip with four threads, so that row and this one are not comparable: different clip length and thread count.

```bash
.venv/Scripts/python.exe tools/benchmark_engines.py --wav .tmp-clip-pt.wav --models .tmp-models --cascade-dir engines/cascade --from pt --to en --switch-to es --threads 2 --runs 3 --json .tmp-bench-write-switch.json
```

`--switch-to` adds the pair change and the writes around it to any run, and `--warmup` keeps the sidecar's own warm-up so a restart can be measured the way the app used to pay for it.

### Speaking twice in one process, 4 November 2026

The voice answered once and then failed with `the piper adapter stopped without answering`; every later sentence in the same session repeated it, and the sidecar itself closed after the first failure. Four faults made that happen and each one is fixed:

- the client kept the process object of a dead adapter, so a crash was never followed by a restart, and `stderr` was sent to `NUL`, so the reason was thrown away;
- the adapter wrote its audio through a `wave` file whose format piper sets on the first chunk, and text that phonemises to nothing yields no chunk at all: closing the file raised `# channels not specified`, which is the sentence users saw;
- `engines/cascade/serve.py` let engine errors reach the process boundary, because `parlo_cascade.engine.EngineUnavailable` is not the class `parlo_hibiki.protocol` catches, so one failed sentence ended the sidecar and every later request met a closed pipe.

The proof that the voice now repeats is two `speak` calls in one sidecar, `PARLO_CASCADE_WARMUP=0`, two threads, the `pt_PT-tugão-medium` voice:

| Call | Audio returned |
|---|---|
| 1, `Bom dia, este e um teste.` | **2.17 s** |
| 2, `Boa tarde, outra frase.` | **1.93 s** |

The sidecar exited with 0 after both. Before the fix the first of those calls already failed, and `engines/cascade/tests/test_tts.py` now covers it: an adapter that answers once and exits must still answer the next sentence.

The same proof through the product's own binary, with no hand-started sidecar. `parlo serve` on 127.0.0.1:8733 with `PARLO_APP_GUARD=1` and the same two threads answered two `POST /v1/audio/speech` requests, both with HTTP 200 and 16 kHz mono WAV:

| Request | Text | Audio returned | Round trip |
|---|---|---|---|
| 1 | `Bom dia, este e um teste da voz do Parlo.` | **3.37 s** | 414 ms |
| 2 | `Boa tarde, outra frase para medir a voz.` | **3.09 s** | 242 ms |

Both requests ran inside one `parlo` process, against one cascade sidecar (pid 2776) and one piper adapter (pid 20432), and that process exited with 0 when its stdin closed. `parlo dub` covers the batch path the same way: a 15.9 s Portuguese clip (the 7.5 s clip played twice with 0.9 s of silence between), `--from pt --to en`, exited with 0, printed `[1/2]` and `[2/2]`, and wrote 12.61 s of English audio over two subtitle lines.

```bash
PARLO_APP_GUARD=1 PARLO_MODELS_DIR=.tmp-models target/debug/parlo.exe serve --port 8733 --token probe-token
curl -s -X POST http://127.0.0.1:8733/v1/audio/speech -H "Authorization: Bearer probe-token" -H "Content-Type: application/json" -d '{"input": "Bom dia, este e um teste da voz do Parlo.", "response_format": "wav"}' -o .tmp-speech-1.wav
curl -s -X POST http://127.0.0.1:8733/v1/audio/speech -H "Authorization: Bearer probe-token" -H "Content-Type: application/json" -d '{"input": "Boa tarde, outra frase para medir a voz.", "response_format": "wav"}' -o .tmp-speech-2.wav
target/debug/parlo.exe dub .tmp-clip-pt-long.wav --from pt --to en --out .tmp-dub-out.wav --srt .tmp-dub-out.srt
```

The regression test was checked in both directions on the reference commit. With `engines/cascade/parlo_cascade/tts.py` taken from the commit before the fix, `test_a_dead_adapter_is_replaced_for_the_next_sentence` fails with `parlo_cascade.tts.VoiceUnavailable: the piper adapter stopped without answering` and `FAILED (errors=1)`; with the fixed file back it prints `OK`, and the file is unchanged in the working tree afterwards.

### Dubbing three segments with one voice, 4 November 2026

`parlo dub` runs recognition, translation and voice one segment at a time, and the only part worth hiding is the voice's model load: piper spends 5 s loading `en_US-lessac-medium` before it can say anything, while the recogniser is already busy with the first segment. The load now starts in a thread when the batch begins, and one lock in `parlo_cascade/tts.py` keeps two threads from starting two adapters.

Clip: the 7.5 s Portuguese clip played three times with 0.9 s of silence between, 24.3 s in total, two threads.

| Batch | Wall | Adapter seen from | Segments | WAV | Exit |
|---|---|---|---|---|---|
| Before | 16.60 s | 5.78 s | 3 | 19.83 s | 0 |
| After | **11.75 s** | **0.78 s** | 3 | 20.00 s | 0 |

Both runs produced the same three translated lines, which is the only part of the output that can be compared: piper is not deterministic. One English sentence synthesised six times, three in each of two processes, came back as 7.6742 s, 8.0922 s, 7.8716 s, 8.2547 s, 7.8367 s and 7.7787 s, so the WAV moves by half a second between runs of the same text and the subtitle timings move with it.

One adapter means one `engines/tts-piper/serve.py` session for all three segments. On Windows that is two process ids: `.venv\Scripts\python.exe` is a redirector that starts the base interpreter. Both ids stayed alive for the whole batch in both runs and no second session appeared.

```bash
target/debug/parlo.exe dub .tmp-clip-pt-three.wav --from pt --to en --out .tmp-dub.wav --srt .tmp-dub.srt
```

The `translate` number is still not published, and this time memory is the whole reason. Windows 11 Home, AMD Ryzen 5 3600, 16 GB, games and a browser holding most of it, about 2.3 GB free: the recogniser refused to load (`Load model from .tmp-models\parakeet\encoder.int8.onnx failed: bad allocation`), CTranslate2 stopped with `mkl_malloc: failed to allocate memory`, and once inside the voice `onnxruntime` asked for 8 978 432 bytes and did not get them (`BFCArena::AllocateRawInternal Failed to allocate memory`). The same run with Whisper base instead of Parakeet held only 201 MB and still failed in `mkl_malloc`. Nothing here is a property of the fix: with the fix the failure arrives as one error reply and the sidecar stays alive, which is what the protocol tests assert.

When a machine has the memory, these two commands produce the numbers, the second of them over the voice path alone:

```bash
.venv/Scripts/python.exe tools/benchmark_engines.py --wav .tmp-clip-pt.wav --models .tmp-models --cascade-dir engines/cascade --from pt --to en --threads 2 --runs 3 --json .tmp-bench-translate.json
.venv/Scripts/python.exe tools/benchmark_engines.py --wav .tmp-clip-pt.wav --models .tmp-models --cascade-dir engines/cascade --from pt --to en --threads 2 --runs 3 --speak "Bom dia, este e um teste da voz do Parlo." --json .tmp-bench-speak.json
```

`--speak` is new: it says one sentence through the engine and reports the first call and the median of the warm ones, so the voice path can be measured without the recogniser.

### The translate memory wall, 4 November 2026

`parlo translate` reads the whole file, pushes it through the pipeline in 480 sample frames and writes back the audio it receives. At the start of the week it died here with `bad allocation` while 2.3 GB of the machine's 16 GB were free. With 6.7 GB free the same command finishes, and the memory it needs does not depend on the length of the file:

| Clip | Wall | Peak RSS | Exit |
|---|---|---|---|
| 24.30 s, three utterances | 32.37 s | 1128 MB | 0 |
| 49.50 s, six utterances | 56.57 s | 1133 MB | 0 |

The six utterance run holds that peak for 56 s without growing, so nothing is retained per segment. The memory is three models resident at once, and they stay until the process ends:

| Stage | RSS in the sidecar |
|---|---|
| interpreter and imports | 18 MB |
| engine object | 25 MB |
| parakeet int8 loaded | 720 MB |
| parakeet unloaded | 51 MB |
| translation model loaded | 154 MB |
| voice adapter started | 151 MB |
| voice and translator released | 61 MB |

The recogniser costs 695 MB and the translator 130 MB in the same process, and the piper adapter adds 220 MB in its own: 881 MB in the sidecar, 220 MB in the adapter, 18 MB of Rust, which is the 1128 MB measured.

They are resident together because the pipeline is a stream. Every segment is transcribed, translated and spoken before the next one starts, so the recogniser cannot be dropped while the translator and the voice are in use. Two passes over the file would fix it, transcribe everything, drop the recogniser, then translate and speak, and the peak would be about 750 MB instead of 1128 MB: 720 MB for the recogniser alone, then 350 MB for translator and voice.

That needs the offline path to hand the whole file to the engine, and that path is `translate` in `crates/parlo-cli/src/main.rs`, which pushes 480 sample frames one at a time; it now asks the engine for a flush when the loop ends, but the peak stays where it is because the work is the same and the three models still overlap in time. The smaller-looking alternative, unloading the recogniser between segments and reloading it for the next one, costs a reload every 2.5 s of audio and would make the live path unusable, so it was measured out instead of forced in.

The peak is not a threading artefact either: loading parakeet with 1, 2 and 4 threads settles at 713, 714 and 715 MB, so the threads do not buy memory back.

### The tail the pipeline used to drop, 4 November 2026

A 24.30 s clip is nine 2.5 s segments plus 1.80 s. The engine only translates once its buffer reaches `min_segment`, so the last 1.80 s waited in the buffer and died with the process. Feeding every frame of the clip to `CascadeEngine` in one process gives nine segments; calling the new `flush()` afterwards gives ten, the tenth being `Fatil libre works well.`

The `/translate` route now flushes at end of stream, and two runs of the clip on it took 6.09 s and 6.39 s wall with 1129 MB peak, producing 22.67 s and 24.60 s of audio from 24.30 s of input; the output length moves with the voice, which is not deterministic. The peak does not move: the flush drains an 80 KB buffer, while the 1128 MB is the recogniser, translator and voice adapter staying resident, as measured above.

`parlo translate` now drains that buffer too. The same 24.30 s clip takes 14.98 s and 16.40 s wall with 1124 MB and 1125 MB peak and writes 22.60 s and 22.96 s of audio, against the 32.37 s and 1128 MB recorded above; the three megabytes are run noise, not a saving, since the flush moves an 80 KB buffer.

The clearest proof is the tail alone. Its last 2.00 s is shorter than a segment, so before the change the command had nothing to write and failed, and now it exits 0, produces 1.82 s of audio in 9.21 s, and peaks at 1027 MB.

### The two passes that halve the peak, 5 November 2026

The sidecar warmed up recognition, translation and voice before the first request, so a whole-file translation paid for all three at once. `parlo translate` now starts its engine without warmup — `PARLO_CASCADE_WARMUP=0`, set by the sidecar spawn for that command only — and sends the file in one `translate_file` operation. The engine transcribes every 2.5 s segment first, calls `unload_unit("recognition")`, and only then loads the translator and starts the voice for the segments it already has.

| Clip | Passes | Wall | Peak RSS |
| --- | --- | --- | --- |
| 24.30 s, three utterances | one | 14.98–16.40 s | 1124–1125 MB |
| 24.30 s, three utterances | two | 15.55–20.76 s | 802–803 MB |

Two runs of the two-pass path on the same clip wrote 22.83 s and 22.41 s of audio and peaked at 802 MB and 803 MB. The peak is now the first pass alone: the recogniser holds about 720 MB inside the sidecar, and the translator (130 MB) and the voice adapter (220 MB, in its own process) only appear after it has been dropped. Ten segments come out of the clip, the last being `The one for Gafatil Libra works well.`

The live path is unchanged: the same clip posted to `/translate` still returns 22.77 s of audio in 6.24 s, with the tail in the transcript.

The stage split of that run is 6.24 s of recognition, 6.91 s of voice and 1.49 s of translation on a warm machine, both model loads included. The one cost that was ours to remove is the sample conversion: reading the clip's 388,803 samples from pcm16 was 185.1 ms in a Python loop and is now 0.94–1.04 ms through numpy, which also shortens every live segment by about 19 ms.

### The recogniser floor, 5 November 2026

The parakeet weights are `encoder.int8.onnx` at 622.0 MB, `decoder.int8.onnx` at 11.3 MB and `joiner.int8.onnx` at 6.1 MB, 639.4 MB together. Every lever below was measured on the same 24.30 s clip, in a fresh process, with the recogniser loaded on its own.

| Lever | Loaded | Peak RSS | Recognise |
| --- | --- | --- | --- |
| baseline, two threads | 720 MB | 762 MB | 7.08 s |
| intra-op threads 1 | 720 MB | 763 MB | 8.79 s |
| intra-op threads 2 | 720 MB | 763 MB | 6.98 s |
| intra-op threads 4 | 721 MB | 765 MB | 6.25 s |
| encoder session, ORT arena on | 709 MB | — | load 5.80 s |
| encoder session, ORT arena off | 710 MB | — | load 6.19 s |
| encoder re-quantized with `quantize_dynamic` | 732 MB | 765 MB | 5.77 s |

A second decode pass over the same segments leaves the process at 763 MB, so nothing accumulates between segments. Reusing one sherpa stream for every segment is not an option: it keeps the accepted audio, so the text changes and the run takes 15.75 s instead of 3.16 s.

`OfflineRecognizer.from_transducer` exposes `num_threads`, `provider` and `debug`, and no arena or memory-pattern switch; the two arena rows come from `onnxruntime` directly on the encoder and show what the switch is worth, which is one megabyte.

The re-quantization was run rather than assumed. `onnxruntime.quantization.quantize_dynamic` over `encoder.int8.onnx` finished in 9.3 s and wrote 622.1 MB against the 622.0 MB source, because that source already stores 588 of its tensors as uint8 and 612 as float32; the tool warned it could not touch the int4 tensors it found and left the rest alone. Loaded by sherpa in a fresh process it takes 732 MB, peaks at 765 MB and recognises the clip in 5.77 s, against 731 MB, 764 MB and 5.94 s for the shipped file, and the ten lines it returns are identical line by line to the stored baseline. A variant that changes neither the bytes nor the text is not worth a second file on disk, so the shipped encoder stays the default; the recipe is the one line above if a future model needs it.

The floor is the 709 MB of the encoder session, which is its weights plus the runtime around them; the 762 MB peak adds the decoder, the joiner and one segment's buffers. Twenty percent below 762 MB is 610 MB, less than the weights alone, so that bar is out of reach without a smaller recogniser, and a smaller recogniser changes the transcript. Both passes on the clip return the same ten lines, the last one `The one for Gafatil Libra works well.`

The translations below are the engine's own on the 24.3 s clip, chunked the way the command chunks it. This clip is synthetic and the recogniser mishears words on it, which the translations carry:

```
line 1: This is your copyright symbol.
line 2: And he's got to talk about Tilalphuminian Portugal, that's what it is.
line 3: til for free graphil or works well.
```

```bash
target/debug/parlo.exe translate .tmp-clip-pt-three.wav .tmp-translate.wav --engine cascade --from pt --to en
```

### Translation on the corpus

`benchmarks/corpus/translation.jsonl` holds 24 sentence pairs written for this project, 12 in each direction, with times, dates, numbers, negations, clitics, reported speech and idioms. `engines/cascade/scripts/mt_bench.py` runs one checkpoint over one direction and prints every row, so any number below arrives with the text that produced it.

```bash
python engines/cascade/scripts/mt_bench.py --model engines/cascade/models/mt/en-pt/ct2-fixed --direction en-pt --repetition-penalty 1.2 --no-repeat-ngram-size 3
python engines/cascade/scripts/mt_bench.py --model engines/cascade/models/mt/pt-en/ct2-fixed --direction pt-en --repetition-penalty 1.2 --no-repeat-ngram-size 3
```

Windows 11, 4 threads, CTranslate2 int8, beam 4.

| Direction | Checkpoint | Build | Prefix | Median | p95 | Leading clause right | Whole output clean |
|---|---|---|---|---|---|---|---|
| EN→PT | `opus-mt-tc-big-en-pt` | CT2 int8, converted here | none | 851 ms | 1665 ms | 11 of 12 | **0 of 12** |
| PT→EN | `opus-mt-ROMANCE-en` | CT2 int8, converted here | none | 1521 ms | 4338 ms | 9 of 12 | **0 of 12** |
| PT→EN | `opus-mt-ROMANCE-en` | CT2 int8, build already in the tree | `>>por<<` | 711 ms | 921 ms | 9 of 12 | **0 of 12** |

Every output begins with a correct or near-correct clause and then keeps going: the model paraphrases the same sentence again and again instead of stopping. That is not a translation quality problem, it is a generation that never reaches an end token, and it makes every row unusable as a sentence.

```
src  I'll send the invoice by Friday.
ref  Envio a fatura até sexta-feira.
out  Vou enviar a fatura até sexta-feira. Eu vou enviar a factura até sexta sexta- sexta.
     I envio a factura na sexta- feira. eu vou enviar até sexta..
```

**The checkpoint is not the problem.** The same weights run through transformers produce one clean sentence in all five probes:

| Probe | Hugging Face weights | CTranslate2 build |
|---|---|---|
| We don't have the budget for that. | Não temos orçamento para isso. | Spanish and repetition |
| The deadline is 31 December 2026. | O prazo é 31 de dezembro de 2026. | Fragments and repetition |
| Não faz sentido adiar outra vez. | It doesn't make sense to postpone it again. | Nine words, then garbage |
| O prazo termina a 31 de dezembro de 2026. | The deadline ends on 31 December 2026. | Correct clause, then garbage |
| A casa de banho fica ao fundo do corredor. | The bathroom is at the bottom of the hall. `>>by<<` | Correct clause, then garbage |

The CT2 builds in the tree were mis-converted: both were 79 MB, which cannot be right for a 300 M parameter model next to a 77 M one, and reconverting the EN→PT checkpoint from its own weights gives 235 MB. Both builds also lose the end token, so decoding runs until the length cap turns into invented paraphrases.

The mechanism, narrowed down on 1 November: the converted config starts decoding on `</s>` where the checkpoint starts on its pad token, and the pad token is missing from the shared vocabulary the converter wrote, although the weights still carry its row. Appending it by hand crashes the translator with a segmentation fault, which says the vocabulary size is baked into the model binary: the fix belongs in the conversion, not in a patched text file.

What this corrects, in the plan and in `docs/LICENSES.md`: EN→PT was recorded as a checkpoint that degenerates with every language prefix. It degenerates **after conversion**. In transformers the same weights answer five of five probes cleanly, which is the first working EN→PT evidence this project has. It is not yet a translated pair: five probes are not a corpus, and nothing is published as a pair until the conversion is fixed and the 12 sentence table comes back clean.

The leaked `>>by<<` on the PT→EN probe is the language prefix coming out the other side, which says the prefix placement is also still wrong.

### The same corpus on the original weights

`engines/cascade/scripts/mt_hf_bench.py` runs the same 24 sentences through the checkpoints with transformers, beam 4, 4 threads, Windows 11. This measures the models, not the conversion.

| Direction | Checkpoint | Prefix | Median | p95 | Complete sentences | Correct meaning, PT-PT wording |
|---|---|---|---|---|---|---|
| EN→PT | `opus-mt-tc-big-en-pt` | none | 1025 ms | 1130 ms | **12 of 12** | 9 of 12 |
| PT→EN | `opus-mt-ROMANCE-en` | `>>por<<` | 878 ms | 1185 ms | **12 of 12** | 12 of 12 |

This is the first time EN→PT produces a finished Portuguese sentence on every row of this corpus:

```
src  We don't have the budget for that.        →  Não temos orçamento para isso.
src  She said she would call back later.       →  Ela disse que ligaria mais tarde.
src  It costs 249.90 euros, VAT included.      →  Custa 249,90 euros, IVA incluído.
src  Can you confirm the meeting on Thursday?  →  Pode confirmar a reunião na quinta-feira?
```

Four things it gets wrong, all of them worth writing down:

- **Brazilian words and literal idioms.** `The train` becomes `O trem` where European Portuguese says `O comboio`, and `The lift is out of order` becomes `O elevador está fora de ordem`, which is the words in order rather than the Portuguese phrase `está avariado`.
- **`ship` as a verb becomes `navio`.** `Let's keep it simple and ship today` came back as `Vamos mantê-lo simples e navio hoje`: the core problem of a pair that is not curated, and the reason a human read is still part of every gate.
- **Names are translated.** `O João e a Maria` became `John and Mary`, which loses the only part of a sentence a person cannot guess.
- **The language prefix leaks on PT→EN.** Five of twelve outputs end in `>>by<<`, `>>per<<` or `>>for<<` after a correct sentence. Stripping the trailing prefix is a fix in the adapter, not in the model.

Reading: the checkpoint is good enough to be the EN→PT candidate and not good enough to be published as a validated pair. Nine of twelve idiomatic on twelve sentences written by the person who built the corpus is a direction, not a grade, and the three defects above are exactly what the plan's gates ask for: European vocabulary, preserved names, and no prefix left in the output.

Latency sets the other limit: about a second per sentence, four threads, beam 4. That is fine for dictation and too slow for Live, where the target is 2.5 seconds for the whole first utterance including recognition and voice.

Beam 1, same corpus, same threads:

| Direction | Beam 4 median | Beam 1 median | Beam 1 p95 | Complete sentences | Rows whose wording got worse |
|---|---|---|---|---|---|
| EN→PT | 1025 ms | **398 ms** | 500 ms | 12 of 12 | 1 of 12 |
| PT→EN | 878 ms | **450 ms** | 539 ms | 12 of 12 | 0 of 12 |

The only row that changed for the worse was `Let's keep it simple and ship today`: beam 4 gave `Vamos mantê-lo simples e navio hoje` and beam 1 gave `Vamos manter a simplicidade e navegar hoje`. Both mistranslate `ship`; beam 1 is more readable while still wrong, which is exactly the kind of improvement that must not be mistaken for correctness. Two and a half times faster for one paragraph worse in twelve is a trade worth taking for a caption and not yet justified for a sentence someone will send to a client.

Rule that survives this: a number from a broken build is worse than no number, because it closes a question that is still open.

### The installed OPUS-MT package, read without the Argos runtime

`parlo_cascade/mt.py` reads a package's CTranslate2 model and its SentencePiece vocabulary directly, so the model runs with no Argos code on the path. Same 24 sentence corpus, Windows 11 laptop with no NVIDIA GPU, 4 threads, beam 4, warm process:

```bash
python engines/cascade/scripts/mt_bench.py --pack --direction pt-en
python engines/cascade/scripts/mt_bench.py --pack --direction en-pt
```

| Direction | Package | Median | p95 | Complete sentences | Wording a person would accept |
|---|---|---|---|---|---|
| PT→EN | `translate-pt_en-1_9` | **114 ms** | 131 ms | 12 of 12 | 9 of 12 |
| EN→PT | `translate-en_pt-1_9` | **111 ms** | 128 ms | 12 of 12 | 10 of 12 |

The same corpus on the OPUS-MT weights through transformers takes 450 and 398 ms at beam 1, and the CTranslate2 builds converted in the tree repeat themselves until the length cap. The package is about four times faster than the weights it was built from and, unlike that conversion, stops at the end of the sentence.

What it still gets wrong, four rows out of twenty four:

- **Names.** `O João e a Maria vão chegar atrasados.` → `John and Maria are gonna be late.`
- **A dropped clause.** `Fica combinado: encontramo-nos à porta às 9h.` → `We'll meet at the door at 9:00.`
- **A guessed pronoun.** `Enviei-lhe o ficheiro por correio eletrónico.` → `I e-mailed him the file.`, where the sentence says `you`.
- **Old spelling.** `I'll send the invoice by Friday.` → `Mando a factura até sexta-feira.`

Reading: about 110 ms per sentence, model alone, is the first translation figure this project has that fits Live, where the whole first utterance with recognition and voice targets 2.5 s. It is not a pipeline number and it says nothing about a cold process. The package licence is CC BY 4.0 with the authors named in `catalog/models.json`; the runtime that ships it is not needed and not used.

### The 100 sentence gate

`benchmarks/corpus/translation.jsonl` holds 100 original sentences, 50 in each direction, written for this project with numbers, negations, names, dates and times throughout. `engines/cascade/scripts/mt_gate.py` runs a package over the corpus and fails below a threshold:

```bash
python engines/cascade/scripts/mt_gate.py --pack --direction pt-en
python engines/cascade/scripts/mt_gate.py --pack --direction en-pt
```

Windows 11 laptop, no GPU, 4 threads, beam 4, warm process, the installed `1.9` packages:

| Direction | Numbers | Clock | Negation | Names | Complete | Gate |
|---|---|---|---|---|---|---|
| PT→EN | 1.000 | 1.000 | 1.000 | 0.980 | 1.000 | passes |
| EN→PT | 1.000 | 0.980 | 1.000 | 0.980 | 1.000 | passes |

Numbers, negations and completeness are clean in both directions. Two things are not:

- **PT→EN used to lose the half of the day.** `15h30` → `3:30`, `18h` → `6:00`, `17h` → `5:00` (pt-en-001, 016, 043). The hour was right and the reader could not recover the rest. The backend now restores the marker when the source states a 24 hour afternoon time and the translation carries the same clock without one; that is a rule in `parlo_cascade/mt.py` with six tests behind it, not a change in the model. The table above is measured after it.
- **Names get translated.** `O João` → `John` and `a Maria` → `Mary` in pt-en-003, the only row that still loses a name. An earlier run counted four, and three of them (017, 019, 044) were a defect in the gate, not in the model: it ignored the first word of every sentence, so an output that opened with the name was scored as if the name had vanished. The gate now reads the names found in the source as context, and `engines/cascade/tests/test_mt_gate.py` covers the case.

The check reads value, not typography: `four hours`, `3.000 euros` and `7.05` → `7h05` all count as preserved, because the same quantity arrives. `8.30` → `20h30` (en-pt-035) is a real error and is counted as one. Thresholds were set before the run and left alone: numbers 0.95, clock 0.95, negation 0.90, names 0.80, complete 1.00.

**On the Argos copy the gate passes on both sides; on the copy Parlo installs it fails, as the next subsection records.** The pair is still not declared validated either way. Five automatic properties are not a reading: one PT→EN row still translates a name (`O João` → `John`), and an idiom can pass every count while being wrong. Declaring the pair approved is the competent-speaker step the plan asks for, and it has not been done.

### The same corpus on the copy Parlo installs

`parlo_cascade.mt.find_pack` used to search the Argos application's package folders before the folder Parlo installs into, so the two tables above described the Argos copy. `pack_roots` now reads Parlo's own folder first, and the pair was measured again on the copy `packs.install` produces, downloaded from the index it uses, `translate-pt_en-1_9`, Windows 11, 4 threads, beam 4:

| Direction | Numbers | Clock | Negation | Names | Complete | Gate |
|---|---|---|---|---|---|---|
| PT→EN, Parlo's copy | 1.000 | 1.000 | 1.000 | 0.980 | 1.000 | passes |
| EN→PT, Parlo's copy | 1.000 | 0.980 | 1.000 | 0.980 | 1.000 | passes |

Neither direction loses a number on this copy. PT→EN loses a name in pt-en-003 (`O João` → `John`) and EN→PT in en-pt-017; EN→PT loses the clock on en-pt-035 (`8.30` → `20h30`), which the 0.95 threshold tolerates and which stays a real error.

The first reading of this same copy scored numbers 0.840 and negation 0.880, and the cause was not the model: `MarianTranslator` joined a hypothesis's pieces with spaces before decoding them, which turns `2026` into `20 26` and `1.250,50` into `1.2 50 , 50`. Decoding the piece list instead of a rebuilt string restores every quantity in both directions. The provenance finding stands — the gate was reading the Argos copy and now reads Parlo's — but the two folders carry the same build for `en-pt`, and the product measures the same on its own folder once the decoder stops inserting spaces.

**These are the numbers to quote for the product.** The pair is still not declared validated, because five automatic properties are not a reading and both directions still lose one name.

### Portuguese to German, through English

The plan makes PT→DE the central gate of v0.5, and the index Parlo installs from carries no `pt` to `de` package at all (100 entries, zero for that pair). What can be measured today is the pivot the plan allows but requires to be declared: PT→EN, then EN→DE, which `--pivot` prints as part of the route.

20 Portuguese business e-mail sentences, `translate-pt_en-1_9` then `translate-en_de-1_3`, Windows 11, 4 threads, beam 4:

| Numbers | Clock | Negation | Names | Complete | Gate |
|---|---|---|---|---|---|
| 1.000 | 1.000 | 1.000 | 0.950 | 1.000 | passes |

That table is not a verdict and the pair is **not** declared working:

- The German references were written by the project and have not been read by a native speaker, so the corpus is unverified material checked by unverified material.
- The output is visibly wrong where the counts cannot see it: pt-de-016 turns *esteve em baixo durante 2 horas* into `Der Server ist seit zwei Stunden ausgefallen` (since, not for), and pt-de-018 turns *o escritório do Porto tem 5* into `Das Büro in Porto ist 5`, which is not German.
- pt-de-003 loses both names, the defect PT→EN shows on its own row.

```bash
python engines/cascade/scripts/mt_gate.py --pack --direction pt-de --pivot
```

A direct model was attempted and is not usable yet. Helsinki-NLP publishes `es-de`, `fr-de` and `it-de` but no `pt-de`, so the candidate was `facebook/m2m100_418M` (MIT), which the plan itself names. It converts to CTranslate2 int8 in 471 MB and answers, and every sentence degenerates into repeated tokens: `Ich habe das Tre Tre Tre Tre …`, `12 12 12 Tage bis bis bis zum Term Term Term`. The behaviour is the same with beam 4 and greedy, with the repetition penalty and the no-repeat n-gram rule the Marian path uses set to off, and with or without the source language token. A `float32` conversion of the same checkpoint, 1.9 GB, degenerates in the same way (`beam 1: Ich habe die Konfer Konfer Konfer …`), so the quantisation is not the cause. What is left to test is the converter itself, and it was tested: with `transformers` 4.44.2, `tokenizers` 0.19.1 and `huggingface-hub` 0.24.6 shadowing the environment, `TransformersConverter` stops with `M2M100ForConditionalGeneration.__init__() got an unexpected keyword argument 'dtype'`, because the converter passes an argument only the 5.x convention accepts; under `transformers` 5.22.1 the same call completes and produces the repeating weights. `ctranslate2` 4.8.4 therefore converts M2M100 into a model that cannot translate, and neither installed `transformers` converts it into one that can. Until the converter agrees with a released `transformers`, M2M100 stays out and PT→DE keeps using the pivot.

A second direct attempt was made on 3 November with `Helsinki-NLP/opus-mt-tc-bible-big-mul-deu_eng_nld` (Apache-2.0), and this one separates the model from the tooling.

**The checkpoint is good.** In float32 `transformers`, with the target tag `>>deu<<` (id 692 in a 58,434 piece vocabulary) prepended to the source ids, three of three business sentences come back as correct German: `die Lieferfrist ist der dreiundzwanzigste Tag des März`, `Wir brauchen die Rechnung bis Freitag.` and `Das Büro in Porto hat fünf Personen.`

**The conversion is not.** Three CTranslate2 int8 builds of it produce the same 242,000,347 byte `model.bin` and the same broken text, `die Liefer Liefer Liefer …` and `Rechnung Rechnung …`, at beam 4 on four threads and about 1.3 s per sentence. The builds were: the converter in the installed environment, a second run of the same tool, and a run against `transformers` 4.46.3 with the converter's `dtype=` kwarg translated to `torch_dtype=`, which is the only argument that version rejects. Reconverting changes nothing, so the defect is in how this toolchain exports the Marian weights, not in the weights.

Two details correct an earlier reading of this model. The checkpoint's `source.spm` and `target.spm` hold 32,000 pieces and contain none of the language tags, so the tag has to be passed to the translator as a token of the shared vocabulary (`>>deu<<`, `>>eng<<`, `>>nld<<`) rather than folded into the text and tokenised; doing that is what turns `delivery delivery …` into `die Liefer Liefer …`, which is why the model cannot be dismissed as untranslatable. And the first build was measured with the wrong tokenizer, so its output said nothing about the model at all.

The pair stays out, `mt_gate.py` keeps refusing converted checkpoints, and PT→DE still runs through the pivot. What would change that is a conversion path that survives its own probe — ONNX export or a fixed converter — because the model itself already answers.

A second checkpoint shows the same split. `Helsinki-NLP/opus-mt-tc-bible-big-roa-deu_eng_fra_por_spa` (Apache-2.0, Romance sources including Portuguese, 45,245 pieces, `>>deu<<` at id 710) answers `die Lieferfrist ist der 23. März`, `Wir brauchen die Rechnung bis Freitag.` and `Das Büro des Hafens hat fünf Personen` in float32 `transformers`, and its CTranslate2 int8 build repeats words instead (`die Liefer Liefer Liefer …`, `Freitag Freitag Freitag`) at 0.45 s per sentence. Two checkpoints, five builds, one pattern: the conversion is what fails, and neither model is judged by it.

ONNX does work, with a pinned toolchain. In its own environment — `torch` 2.4.1+cpu, `optimum[onnxruntime]` 1.24.0, `transformers` 4.46.3 — `main_export` writes `encoder_model.onnx` (491,946,979 bytes) and `decoder_model.onnx` (778,438,780 bytes) in 73 s, with no `decoder_with_past`, so inference runs with `use_cache=False`. Dynamic int8 quantisation brings the pair to 123,405,098 and 195,511,116 bytes and keeps the meaning of all four probes, at the cost of casing and some wording: `Liefer die frist ist am 23. märz`, `Wir Wir brauchen die Rechnung bis Freitag`, `büro von port hat fünf personen`, and one clean sentence, `Der Vertrag wurde von der Finanzdirektorin unterzeichnet.` The float32 ONNX build matches `transformers` on three of three.

Latency is the catch. The int8 build turns a sentence around in 1.42 s on four threads, against about 0.79 s for the pivot's two stages and 0.45 s for the CTranslate2 build of the same checkpoint, which is fast but repeats words. A direct pair is therefore reachable — the first one this project can run end to end from Portuguese — but it is not yet better than the pivot. The next steps are a decoder exported with past key values and a quantisation that keeps casing, since the current one is slower and rougher than the route it would replace.

With the decoder exported **with past key values** (`text2text-generation-with-past`), the same int8 build runs the gate's 20 Portuguese to German sentences directly. Windows 11, four threads, beam 4, warm process, `Helsinki-NLP/opus-mt-tc-bible-big-roa-deu_eng_fra_por_spa` as ONNX int8:

| Numbers | Clock | Negation | Names | Complete | Gate |
|---|---|---|---|---|---|
| 1.000 | 1.000 | 1.000 | 0.850 | 1.000 | passes |

Median **601.6 ms**, p95 **750.3 ms** per sentence, against about 0.79 s for the two-stage pivot. Three rows the pivot got wrong come back right: `Das Team hat 8 Personen und das Porto-Büro hat 5.` where the pivot produced `Das Büro in Porto ist 5`, `Die Zahlung erfolgte am 15. Oktober, nicht am 20.` and `Wir haben nie solche Beschwerden erhalten.` The one name miss is the same `John`/`Mary` row the PT→EN gate loses. The counts come from the gate's own metric functions, but this was a probe, not `mt_gate.py --pack`: the gate still refuses converted checkpoints, and the engine speaks CTranslate2, so the pair is measured and not yet installable. What remains is an ONNX path in the engine, or a conversion that stops repeating words.

The run is repeatable from the repository:

```bash
python engines/cascade/scripts/mt_gate.py --direction pt-de --onnx <folder> --tag '>>deu<<'
```

It needs `torch`, `optimum` and `transformers` in a separate environment; without them the gate refuses with one sentence instead of a traceback.

**And the finding that matters more than the German pair.** `mt.find_pack` searched the Argos application's own package folders before the folder Parlo installs into, so the two tables above described the Argos copy. `pack_roots` reads Parlo's folder first now. The stale folder at `engines/cascade/models/mt/pt-en` still decodes the first corpus sentence into `I set the meeting for 3 .30 pm p . m .30 on Thursday Thursday . .` and keeps going; its layout (`ct2/` and `hf/`) is not what `packs.install` writes, and `find_pack` ignores it by name. What it exposed was the decoder, not the model: joining the hypothesis pieces with spaces split `2026` into `20 26`. With that fixed, the folders the product installs pass the gate in both directions.

The mechanical gate scored that output at numbers 0.950, clocks 0.950, negations 0.950, names 0.950, completeness 1.000, which is the clearest demonstration of what the gate is worth: it counts quantities and punctuation, and cannot hear that the sentence is broken. Nothing from that run is published as a result, and PT→DE still runs only through English.

### The Rust engine against the Python engine

The Rust engine already answers dictation. The useful question is what a replacement would cost and buy. One 8.05 s clip went to all three engines through the same JSON line protocol, with Parakeet TDT 0.6B v3 int8 on four threads and three runs each. The clip is Microsoft Zira reading an English sentence, so the comparison is between engines. The text came back word for word identical.

The Python source ran under Python 3.12.10, the bundled engine is the 0.2.4 PyInstaller folder, and the Rust engine is `parlo-engine` 0.2.1+3 with its three DLLs, a prototype outside the workspace.

| | Python, source | Python, bundled | Rust |
|---|---|---|---|
| `hello`, warm | 229 ms | 403 to 439 ms | **33 ms** |
| RSS at `hello` | 28.1 MB | 37.5 MB | **8.9 MB** |
| RSS with Parakeet loaded | 844.8 MB | 854.0 MB | **809.9 MB** |
| `dictate`, warm median | **1090.4 ms** | 1265.3 ms | 1152.1 ms |
| First `dictate`, load included | 5680.5 ms | 6166.5 ms | 6178.9 ms |
| Installed size | 182 MB, 477 files | 182 MB, 477 files | **23 MB, 4 files** |

The first launch of the freshly built bundle took 15.5 s. The next three took 0.40 to 0.44 s, so that first figure is disk and antivirus work on a new executable, not the startup a user meets on later launches. A Python start that warms every model before answering `hello` took 12.08 s and held 993.4 MB.

The warm segment stays between 1.09 and 1.27 s in all three, which is the recogniser's cost. Rust moves startup from 0.40 to 0.44 s down to 33 ms, saves 35 to 45 MB with Parakeet loaded and cuts the bundle from 182 MB to 23 MB, but it does not make a segment faster. The 23 MB bundle carries the recogniser and the dictation path, not translation or speech synthesis, so it is not the size of a complete engine.

```bash
python tools/benchmark_engines.py --wav out/voice.wav --models "$LOCALAPPDATA/parlo/models" --cascade-dir engines/cascade --bundled build/installer/payload/parlo-engine/parlo-engine.exe --rust crates/parlo-engine-rs/target/release/parlo-engine.exe --from en --to pt
```

The Rust executable needs `sherpa-onnx-c-api.dll`, `sherpa-onnx-cxx-api.dll` and `onnxruntime.dll` beside it, as the build notes in [ENGINES.md](ENGINES.md) describe.

### Voice and translation on one Portuguese clip

A 5.085 s Portuguese clip, synthesised with the `pt_PT-tugão-medium` Piper voice, 16 kHz mono PCM16, went to both engines with the Parakeet TDT 0.6B v3 int8 recogniser, the OPUS-MT PT→EN package and the same Piper voice on four threads. The harness ran three calls after the first one, which loads the models; the table reports the median of those warm calls and the first call separately.

| | Python source | Rust |
|---|---:|---:|
| `hello` | 227.3 ms | **34.5 ms** |
| RSS at `hello` | 28.1 MB | **9.2 MB** |
| RSS with recognition loaded | 806.1 MB | **771.2 MB** |
| `dictate`, median | 704.8 ms | **645.5 ms** |
| `write`, first / median | 1478.1 / **992.7** ms | 4096.1 / 3248.1 ms |
| `translate`, first / median | 7866.5 / **1469.4** ms | 7268.5 / 3849.2 ms |
| Audio returned | 6.409 s at 16 kHz | 5.608 s at 22.05 kHz |

The Rust engine still starts faster and uses less memory with the recogniser loaded. It does not win translation or speech: `write` is about 3.3 times slower and `translate` about 2.6 times slower at the median. Both transcripts misheard “Rust” as “rosto” (Python) and “russo” (Rust), so the translated sentences are not a quality result. That is why the Python engine remains the default and the Rust engine stays opt-in.

```bash
.venv/Scripts/python.exe tools/benchmark_engines.py --wav .tmp-clip.wav --models .tmp-models --voice .tmp-models/pt_PT-tugão-medium.onnx --espeak-data .venv/Lib/site-packages/piper/espeak-ng-data --cascade-dir engines/cascade --rust crates/parlo-engine-rs/target/x86_64-pc-windows-msvc/release/parlo-engine.exe --from pt --to en --threads 4 --runs 3 --json .tmp-bench.json
```

## Per-language recognition and translation

The reference machine (12 core CPU, no GPU, Windows 11, Python 3.12, Parakeet TDT 0.6B v3 int8 on 4 threads, Piper medium) has been measured for Portuguese. The other first-class languages do not have installed models on this machine, so their numbers are blank on purpose until someone runs the command against real audio.

| Language | Recogniser | RTF | First partial | Translation direction | Median | p95 |
|---|---|---|---|---|---|---|
| pt (PT-PT) | Parakeet v3 | 0.113 | 849 ms | pt→en | 114 ms | 131 ms |
| en | Parakeet v3 | not measured yet | not measured yet | en→pt | 111 ms | 128 ms |
| es | Parakeet v3 | not measured yet | not measured yet | es→en | installed, latency not measured | - |
| fr | Parakeet v3 | not measured yet | not measured yet | fr→en | installed, latency not measured | - |
| de | not installed | - | - | de→en | not installed | - |
| it | not installed | - | - | it→en | not installed | - |
| nl | not installed | - | - | nl→en | not installed | - |

The numbers above are not promises: they come from a synthetic Piper voice on one machine, so a real speaker will read differently. To measure your own machine:

```bash
# Recognition battery on any language (replace xx):
python engines/cascade/scripts/battery.py --stt parakeet --lang xx --out out/battery-xx.json

# Translation gate on any installed pair:
python engines/cascade/scripts/mt_gate.py --pack --direction xx-en
python engines/cascade/scripts/mt_gate.py --pack --direction en-xx

# Live stream bench:
python engines/cascade/scripts/stream_bench.py --audio-dir out/voice/xx --segment 12 --out out/stream-xx.json
```

The first-class languages are en, es, fr, de, it and nl because each has a Piper voice and a recogniser path; pt is kept because it is the reference pair the gates were built on. None of the six is declared validated until a competent speaker reads the output and the corpus comes back clean.

## Every translation pair the index can serve, 7 December 2026

`scripts/mt_matrix.py` installed each package the Argos index carries and translated twenty sentences through it. The source sentences for the `en` directions are the twenty English rows of `benchmarks/corpus/translation.jsonl`; no native speaker wrote a reference for the directions that did not already have one, so the run checks that every number, clock, negation and name survives and that the sentence ends, and it does not check whether the sentence reads well. Conditions: Windows 11, AMD RX 6500 XT present but unused because this build has no graphics backend, four threads, `float32` for the packages that carry `bpe.model` and `int8` for the rest.

| Direction | Numbers | Clock | Negation | Names | Complete | State |
|---|---|---|---|---|---|---|
| pt→en | 1.000 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→pt | 1.000 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| pt→es | 1.000 | 1.000 | 1.000 | 0.900 | 1.000 | passes |
| es→pt | 0.950 | 1.000 | 1.000 | 0.900 | 1.000 | passes |
| es→en | 0.950 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→es | 1.000 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→fr | 1.000 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→it | 0.950 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→pl | 0.950 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→sv | 0.950 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→cs | 0.950 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→da | 0.950 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→el | 0.950 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→ro | 0.950 | 1.000 | 1.000 | 0.950 | 1.000 | passes |
| en→hu | 0.950 | 1.000 | 0.950 | 0.950 | 1.000 | passes |
| en→tr | 0.950 | 1.000 | 0.950 | 0.950 | 1.000 | passes |
| en→uk | 0.950 | 1.000 | 0.950 | 0.950 | 1.000 | passes |
| en→fi | 0.900 | 1.000 | 1.000 | 0.950 | 1.000 | below the 0.950 bar on numbers |
| en→ca | 0.900 | 1.000 | 1.000 | 0.950 | 1.000 | below the 0.950 bar on numbers |

Seventeen directions pass and two do not, and the two that fail are published with the evidence: Finnish loses the number word in “the budget covers two more people” and Catalan turns `1,250.50` into `1, 2,50`. Both stay installable and experimental, and neither is advertised as supported.

The four fixes this run needed were in the harness, not the models, and each one had made a working pair look broken:

- The gate read the negations of the row's target language rather than of the direction being measured, so English to Italian looked for Portuguese negation words.
- It compared `1.250,50` with `1,250.50` as strings, so every European decimal looked like a lost number.
- Greek writes its question mark as `;`, which the completeness check read as a sentence that never ended.
- Packages that ship `bpe.model` instead of `sentencepiece.model` were refused at install, and once installed were run in `int8`, which turned Spanish to English into a loop of `mainstre@@Tajik@@Miscell@@`. In `float32` the same package returns “The meeting is at 3.30 pm.”

The run is reproducible with `python engines/cascade/scripts/mt_matrix.py --limit 20 --out out/mt-matrix.json`.

## Kokoro against the Portuguese voice

Kokoro 82M is the permissive synthesiser the project keeps considering, and it now has a measurement instead of an expectation. Both files read one sentence, `Hoje está um dia bonito em Lisboa e apetece passear à beira do rio.`, on the reference machine above: CPU only, Windows 11, Python 3.12, piper-tts 1.8.0 and kokoro-onnx 0.6.1 on onnxruntime 1.31.1. The recogniser is Parakeet TDT 0.6B v3 int8 on four threads, the same build the cascade uses.

| Voice | Sample rate | Audio | Warm synthesis | Real time factor | Words recovered |
|---|---|---|---|---|---|
| Piper `pt_PT-tugão-medium` | 22 050 Hz | 3.18 s | 0.22 s | 0.070 | 0.710 |
| Kokoro `pf_dora` | 24 000 Hz | 3.84 s | 1.50 s | 0.390 | 0.929 |

"Words recovered" is the difflib ratio between the lowercase word tokens of the sentence and of the recogniser's transcript of the same audio a listener would hear. It says how much of the sentence survives synthesis and recognition, it is not a naturalness score, and nobody listened to the files to rate them. The transcripts are in `benchmarks/piper-pt-pt.json` and `benchmarks/kokoro-pt-br.json`, next to the audio, so both the number and the sound can be checked again.

Kokoro is the more intelligible of the two here and it is still not the voice this product can adopt. Its Portuguese is Brazilian: the model ships `pf_dora`, `pm_alex` and `pm_santa`, and its card lists `pt-BR`. It is also 5.6 times slower on the same CPU, needs a 311 MB model and 27 MB of voices against 63 MB, and `kokoro-onnx` requires `phonemizer`, which is GPL-3.0, and `espeakng-loader`, which carries espeak-ng: the licence the optional Piper adapter exists to keep out of the package. Apache-2.0 weights do not make the deployment permissive.

The gap named in the roadmap was therefore unchanged at that time. The European Portuguese voice the app offers is the only one Piper publishes, and the recogniser recovers 0.710 of the words from it against 0.929 from the Brazilian one. That is why Portuguese keeps Piper as its first choice even after the run below: Kokoro's Portuguese is Brazilian, and a Portuguese product that silently switches accent is worse than one that is slightly less intelligible to a machine.

## Kokoro across five languages

The same harness, `parlo eval --voice V --language L`, on the same machine and the same build, after the `kokoro-onnx` package was installed in the project virtualenv and the 55 voices unpacked. Each language uses a Kokoro voice that ships for it; nothing was tuned per sentence. Conditions: Windows 11, 12 cores, 15 GB of memory, no GPU used, Parakeet TDT 0.6B v3 int8 on four threads as the ear, `parlo` 0.3.0 built from the working tree that added the voice preference (base commit d90246e plus those edits, not yet a release).

| Language | Voice | Sentences | Mean WER | Slowest synthesis | Slowest recognition |
|---|---|---|---|---|---|
| English | `af_heart` | 6 | 0.000 | 1.33× | 1.28× |
| Spanish | `ef_dora` | 3 | 0.026 | 1.45× | 1.30× |
| Italian | `if_sara` | 3 | 0.033 | 1.43× | 1.77× |
| French | `ff_siwis` | 3 | 0.163 | 1.56× | 2.64× |
| Portuguese (Brazilian voice) | `pf_dora` | 6 | 0.064 | 1.41× | 1.94× |

Times are multiples of the audio's own length, so below 1 is faster than real time; the slowest sentence is the one that matters, because a mean hides it. WER is the recogniser's word error against the sentence that was synthesised, which measures how much of the sentence survives being spoken and heard, not how natural it sounds; nobody rated these files by ear.

Piper was read the same six Portuguese sentences on the same machine for comparison: mean WER 0.262 with a 0.50× to 2.28× synthesis time. Kokoro's Brazilian voice is more intelligible there, and the European voice is not Kokoro's to offer.

What this changed in the product: `parlo` now chooses the best installed voice for a language instead of the default engine, in the order Kokoro, Pocket TTS, sherpa-onnx, Piper, with Portuguese taking Pocket TTS for the reason above. A build with no Kokoro weights behaves exactly as before. The gain is not speed; it is that eight languages now answer in a voice that a recogniser can read back almost perfectly, on a CPU, under Apache-2.0 weights.

## Pocket TTS

Pocket TTS is the Kyutai neural voice the project already carried for narration (`parlo voice say`), now wired as a reading engine so its voices stand beside Kokoro's in the catalogue. It runs on the processor without a graphics card, speaks English, Portuguese, French, German, Spanish, Italian and Dutch, and its weights download on first use; German and Dutch are two languages no other neural engine in this build reads.

Measured on the same machine (Windows 11, 12 core CPU, no GPU, Python 3.12, `pocket-tts` installed into the project virtualenv), one process per language model, the voice `rafael` in Portuguese:

| Voice | Sample rate | Audio | Model load | Generation | Real time factor |
|---|---|---|---|---|---|
| Pocket `rafael` (pt) | 24 000 Hz | 4.24 s | 1.60 s, first use only | 2.17 s | 0.51 |
| Pocket `rafael` (pt) | 24 000 Hz | 2.72 s | already loaded | 1.44 s | 0.53 |

The sentence is the same fixed one the Kokoro section uses (`Hoje está um dia bonito em Lisboa e apetece passear à beira do rio.`), and the second row is a second fixed sentence on the warm model, so the load is paid once per language in a persistent process and never per sentence. The pace is stretched by the client at the rate the audio really has, because the model takes no pace of its own.

What this changed in the product: read aloud takes Pocket TTS in German and Dutch, where it is the only neural voice, and offers it second in Portuguese: on the listening sheet the maintainer heard every one of its twenty Portuguese voices read with a Brazilian accent, so `Parlo Portugal` from Piper keeps the European default and this page does not call the Pocket voice European.

Digits are a second thing the ear caught on that sheet: the model read `12 euros` badly. `engines/tts-pocket/spoken.py` now expands numbers (including millions and thousands separators), hours, percentages, currency amounts in euros, dollars and pounds, and ordinals into words before the model sees them, in the seven languages the Pocket voices read: Portuguese, English, French, Spanish, Italian, German and Dutch. Other engines handle their own text (Kokoro normalizes through its phonemizer), so this is Pocket only. `parlo voice say` and the sheet both take the same expansion.

The maintainer rated all twenty Portuguese voices by ear on that sheet (two sentences each, `docs/eval/runs/2026-12-07-pocket-pt-sheet.json`). Two ratings per voice is below the five-rating minimum the panel score requires, so no mean score with interval is claimed; the per-voice means below are descriptive only. Best rated: Charles (4.5), George, Jean and Michael (4.0 each). Worst: Cosette and Fantine (1.0 each). And the maintainer's verdict on all twenty is the same one this page already held: they read with a Brazilian accent, not a European one. A read-back word error rate for Pocket is also still unpublished, so the naturalness claim stays where it was: a neural voice instead of a small one, not a human.

## Voice quality, in numbers a machine can read

`parlo eval` now carries four acoustic numbers per sentence beside the word error rate: the loudest peak, the share of samples that clip, the share that are silence, and the movement of the energy between 256-sample frames. Together they describe the shape of an output without asking anyone to listen: a clipped, silent or flat-energy take is not a human voice whatever the word error rate says. The run prints a `voice quality` line with the worst peak, the worst clipping, the worst silence and the flattest energy movement of the corpus, and the run file carries all four per sentence for a closer look.

The sheet at `out/voice-sheet/` (generated by `tools/voice_sheet.py`) is the other half: one sample per Portuguese Pocket voice beside a 1 to 5 rating, downloadable as the ratings JSON `parlo eval --run` turns into a mean score with its interval. Five ratings per voice is the minimum before that score exists; the maintainer's two-per-voice ratings of 2026-12-07 are published as a run file with their conditions, below the minimum, so this page still claims no panel score for Pocket naturalness.

## Every engine on every device

`parlo bench` runs what this machine can run and says what it cannot, one row per engine and device, with the hardware, the profile and the commit beside every number.
The table below is its output, and `docs/benchmarks.json` is the same run as data; regenerate both with `parlo bench` and `parlo bench --json`, and never type a row by hand.

The cascade row is measured by `engines/cascade/scripts/benchmark.py` on a committed 2.8 s recording of a spoken Portuguese sentence, with the models folder this machine uses, so a machine without Parakeet reports that instead of a number.

<!-- bench:start -->

| Engine | Device | Result | RTF | Frames | Hardware | Commit |
|---|---|---|---|---|---|---|
| cascade | cpu | measured on this machine | 0.170 | 1 | 12 cores, 15 GB of memory, no gpu | d187a7c |
| cascade | gpu | no gpu on this machine | - | 0 | 12 cores, 15 GB of memory, no gpu | d187a7c |
| echo | cpu | measured on this machine | 0.002 | 125 | 12 cores, 15 GB of memory, no gpu | d187a7c |
| echo | gpu | no gpu on this machine | - | 0 | 12 cores, 15 GB of memory, no gpu | d187a7c |
| hibiki | cpu | not in this build | - | 0 | 12 cores, 15 GB of memory, no gpu | d187a7c |
| hibiki | gpu | no gpu on this machine | - | 0 | 12 cores, 15 GB of memory, no gpu | d187a7c |
| cloud | cpu | not in this build | - | 0 | 12 cores, 15 GB of memory, no gpu | d187a7c |
| cloud | gpu | no gpu on this machine | - | 0 | 12 cores, 15 GB of memory, no gpu | d187a7c |

<!-- bench:end -->

## What others published

No cell in this section came from this machine. Each row carries the set, the conditions and the name of whoever ran it, and the numbers stay theirs. A row exists only where the author or an independent team published a value with a set attached; a model whose card states no quality number has no row here.

| Model | Measured | Value | Conditions | Who ran it |
|---|---|---|---|---|
| Parakeet TDT 0.6B v3 | WER, LibriSpeech test-clean | 1.93% | greedy transducer, no external language model, punctuation and capitalisation stripped before scoring | NVIDIA, model card, 2025 |
| Parakeet TDT 0.6B v3 | WER, LibriSpeech test-other | 3.59% | the same run | NVIDIA, model card |
| Parakeet TDT 0.6B v3 | WER, FLEURS, average of 24 languages | 11.97% | the same decoding; the comparison chart leaves Latvian out because two models beside it do not support it | NVIDIA, model card |
| Parakeet TDT 0.6B v3 | WER, FLEURS, Portuguese | 4.76% | the same run; the card notes the training audio is European Portuguese | NVIDIA, model card |
| Parakeet TDT 0.6B v3 | WER, FLEURS, English | 4.85% | the same run | NVIDIA, model card |
| Parakeet TDT 0.6B v3 | WER, Open ASR Leaderboard average | 6.34% | the leaderboard's English sets, scored by the leaderboard | NVIDIA, model card |
| Kokoro-82M, voice af_heart | UTMOS | 4.52, interval ±0.003 | 200 held-out WikiText-103 sentences, fp32 ONNX, Apple M4 Pro | Paradee authors, independent, arXiv:2610.06817, October 2026 |
| Kokoro-82M, voice af_heart | Whisper WER, Whisper base as the reader | 5.7% | the same 200 sentences | the same paper |
| Kokoro-82M, voice af_heart | Speed, PyTorch, one CPU thread | 7.6 times real time | the same machine | the same paper |
| Piper, en_US-lessac-medium | UTMOS | 4.36, interval ±0.02 | the same 200 sentences and machine, one harness for both voices | the same paper |
| Piper, en_US-lessac-medium | Whisper WER | 8.8% | the same run | the same paper |
| Piper, en_US-lessac-medium | Speed, PyTorch, one CPU thread | 15.4 times real time | the same run | the same paper |
| Chatterbox, 0.5B | Speaker similarity, WER, UTMOS | 0.707, 1.99%, 4.29 | LibriSpeech-PC test-clean, zero-shot cloning from a reference clip | Chatterbox-Flash authors, arXiv:2605.30748 Table 1, May 2026 |
| Chatterbox, 0.5B | Speaker similarity, WER, UTMOS | 0.685, 2.20%, 4.10 | Seed-TTS test-en | the same paper |

Reading: the Kokoro and Piper rows share one harness, so they can be held against each other. On 200 English sentences Kokoro transcribes back more accurately (5.7% against 8.8%) and Piper runs about twice as fast, with UTMOS 0.16 apart. Their Kokoro runs PyTorch on a single thread of an Apple M4 Pro; the Kokoro row measured here runs onnxruntime across twelve cores, which is why the speed there and the speed above disagree. Rows from different papers never compare, whatever the metric is called, and none of these numbers says what a voice costs on another machine.

What no one published for these voices is a listening result in Portuguese. That gap is why the Portuguese rows on this page were produced here, sentence by sentence, instead of borrowed.

## What gets measured

| Metric | Method |
|---|---|
| Latency | Timestamp the first captured audio frame and the first translated output frame, subtract, repeat at least 20 times, report median and 95th percentile. |
| Translation quality | Fixed test set, standard BLEU and COMET. Report the set, not just the score. |
| Voice similarity | Speaker embedding cosine similarity between input and output. |
| Resources | Peak resident memory, GPU memory, average CPU during a 5 minute call, and battery drain on a laptop. |
| Throughput | Frames processed per second with the echo engine, to prove the pipeline is not the bottleneck. |

## Hardware profiles

Design targets, measured before publishing. The reference machine for the project is an ordinary PC without an NVIDIA GPU, on purpose: if Parlo is good there, it is good for most people.

| Profile | Reference hardware | Mode | Latency target |
|---|---|---|---|
| Ultra | NVIDIA 12 GB or more, or recent Apple Silicon | Cascade level 3, or Hibiki-Zero | 2 to 3 s |
| High | Any GPU with 6 GB or more, or Apple Silicon | Cascade level 2 to 3 | 2.5 to 4 s |
| Medium | 8+ core CPU, 16 GB RAM, weak or no GPU | Cascade on CPU, level 1 to 2 | 3 to 5 s |
| Basic | 4 core CPU, 8 GB RAM, older laptop | Captions or light neutral voice | Captions under 2 s, voice 5 to 8 s |

Detection happens on first run. The current prototype reads CPU cores only, and says so in `parlo profile`; GPU and memory detection arrive with v0.2. Reporting a high profile on basic hardware is the fastest way to lose trust.

## Dictation cleanup, rules only

The deterministic layer in `corrections.py` runs before any model and in every mode, so it has to be invisible in the latency budget. Ten sentences in European Portuguese and English, 8 to 18 words each, every one carrying at least one self-correction, hesitation or repetition:

| Metric | Value |
|---|---|
| Mean per sentence | **61.9 µs** |
| Median | 55.6 µs |
| p95 | 102.1 µs |

10 000 runs of `clean(text, "light", "pt")`, Windows 11 laptop, Python 3.12, 4 threads, no GPU, warm process. At 62 µs a sentence the layer is four orders of magnitude below the 420 ms a segment already costs, which is why it is never traded away for speed. The cloud route is not measured here and has no published latency: no request to a real provider was made.

## Reproduce the pipeline benchmark

The echo engine needs no model and no microphone:

```bash
cargo run --release -p parlo-cli -- demo out/demo.wav
```

On the reference machine used for development this processes 125 frames of 20 ms audio in well under a second, which confirms the pipeline itself adds no meaningful delay. The number that matters is the engine's, and that is what the table above will record.

## Submitting a result

Open a hardware report issue with your `parlo doctor` output, the command you ran, and the raw timings. Results are added here with the contributor's hardware named, because a benchmark without its hardware is a rumour.

## Installed voice check

The European Portuguese Piper voice on this machine, asked for as `voice-pt`, with the recogniser reading the same file back, on 2026-11-06:

| What | Result |
|---|---|
| Audio | 16 kHz mono 16-bit wav, **3.67 s**, **58700** frames, kept in [d10-speech.wav](benchmarks/d10-speech.wav) |
| Level | RMS **7171**, peak **32732**, last 20 ms RMS **1389** |
| Spoken | `Hoje está um dia bonito em Lisboa e apetece passear à beira do rio.` by the Portuguese voice, untouched by the dictionary |
| Read back | `Ojista tem um dia vomitÃª no Lisboa e apetece passear a tilbeira do rio.` |

The audio is a plain Portuguese sentence, so anyone can check it by ear: it starts with a RIFF/WAVE header, carries 3.67 s of speech at 16 kHz and decays to a fifth of its level over the last 20 ms. An earlier recording of a name-heavy sentence sounded weak because `/v1/audio/speech` ignored `model` and `voice` and read Portuguese text with the session's English voice; the route now builds the engine for the voice the request names. The recogniser is English only and recovers most of the words, which is enough to show the audio carries speech and not noise; the facts are stored in [d10-speech.json](benchmarks/d10-speech.json) and checked by `cargo test -p parlo-cli --test d10`.

## Server soak

`parlo soak --seconds N --interval S` starts `parlo serve`, samples the working set of that process every interval, stops it and reads `sessions.jsonl` back, so a long run leaves a number instead of a claim. The sample interval is 15 seconds by default and a run stops at 480 samples.

| What | Result |
|---|---|
| Run | 180 s asked, **184 s measured** |
| Memory | **11.8 MB** first, **11.7 MB** last, **11.8 MB** peak |
| Samples | 12, one every 15 s |
| Sessions | 1 recorded, **0 crashed**, 100.0% crash free |

Measured on 2026-11-06 on the Windows 11 reference laptop with a debug build, the echo engine and no models loaded, so the number describes the server loop rather than the recogniser. The two-hour window with the app beside the server has not been run.

## Per-engine run on this machine

`parlo bench --json` writes one row per engine and device. The run on this machine was made on 2026-11-06 and is stored verbatim in [docs/benchmarks/machine-2026-11-06.json](benchmarks/machine-2026-11-06.json), so a row can be checked against the command that produced it.

| Engine | Device | Result |
|---|---|---|
| echo | cpu | **0.0031 real time, 7.9 ms, 125 frames** |
| cascade | cpu | **0.23 real time**, 0.64 s for the 2.5 s sentence, 1 frame |
| cascade, echo, hibiki, cloud | gpu | no number: this machine has no gpu |
| hibiki, cloud | cpu | not in this build |
| moss | cpu | not measured: the MOSS-TTS-Nano package is not installed on this machine |
| supertonic | cpu | not measured: the Supertonic package and its weights are not installed on this machine |
| kitten | cpu | not measured: the kittenml package and its weights are not installed on this machine |
| gpt-sovits | cpu | not measured: the GPT-SoVITS server and its weights are not installed on this machine |
| dots | gpu | not measured: this machine has no gpu and the dots.tts weights are not installed |
| indextts | gpu | not measured: this machine has no gpu and the IndexTTS-2 weights are not installed |
| ming | gpu | not measured: this machine has no gpu and the Ming-3.0-tts weights are not installed |
| confucius | gpu | not measured: this machine has no gpu and the Confucius4-TTS weights are not installed |
| moss-v15 | cpu | not measured: the MOSS-TTS-v1.5 weights are not installed on this machine |
| dia | gpu | not measured: this machine has no gpu and the Dia-1.6B weights are not installed |
| csm | gpu | not measured: this machine has no gpu and the gated CSM-1B weights are not installed |
| melotts | cpu | not measured: the melo package and its six checkpoints are not installed on this machine |
| outetts | gpu | not measured: this machine has no gpu and the OuteTTS weights are not installed |
| qwen3, omnivoice, fish | gpu | not measured: this machine has no gpu and their weights are not installed |
| parlo-v1 | cpu, gpu | not measured: no checkpoint is published, so there is nothing to run |

Conditions: Windows 11 reference laptop, 12 cores, 15 GB of memory, no gpu, build `5b2b7ef`, debug profile, Parakeet 0.6B v3 and the European Portuguese Piper voice on disk. The echo row measures the frame path without a recogniser, so it is not a dictation speed; the cascade row is one 2.5 s sentence through the installed recogniser.

## A designed voice and an acted read, 14 December 2026

Windows 11, Ryzen 5 3600 (6 cores, 12 threads), 15.9 GB, no card in use, debug
build, OmniVoice from `engines/cascade/models/omnivoice` on the processor with
six threads, one process per engine. The designed voice is
`design-female-middle-aged-very-low-british` (`female, middle-aged, very low
pitch, british accent`), English, through `POST /v1/audio/speech`.

| Read | Steps | Time | Bytes |
|---|---|---|---|
| `Good morning. This is Parlo, reading in a designed voice.` (two parts) | 32 | 64.0 s | 172 844 |
| The same text again | 32 | 0.026 s | 172 844, the cache |
| `A good evening to you.` | 8 | 8.1 s | 66 284 |

The step count travels with the request, so the Detail dial changes the wait
without a restart, and the read is cached under engine, voice, language, speed
and steps. The catalogue held 1 158 voices after the OmniVoice licence was
accepted: 1 098 built from tags, 55 Kokoro, 4 Piper and one IndexTTS-2
reference. A designed voice reads only after its licence is accepted, and the
Voices page names the number that waits behind it.

IndexTTS-2 on the same machine, through `engines/tts-indextts/.venv` and 16
steps: `[excited] Hello there.` read 0.73 s of audio at 22 050 Hz in 28.6 s
(RTF 39.1), and its log says `Use the specified emotion vector`. The reference
was the sample it made of `voice-kokoro-af-heart`, which is now kept for any
voice in the catalogue.

With `parlo serve` running, the same load ended in a segfault (exit 139) after
24 s, twice. That is the memory of this machine, not the plumbing: the engine
reads when it is the only large process, and does not fit beside Parlo here.
The read then answered 200 in 58.7 s with 42 028 bytes of the same voice, and
`x-parlo-emotion-note` carried `IndexTTS-2 holds about 9 GB of memory and could
not load, so this part reads without the emotion`, so the words still play and
the app says why the voice is flat.

Chatterbox, MIT, English, `voice-chatterbox-en`, two sentences: the first read
took 55.8 s with the load, and a warm read 20.0 s at emotion 0.4 against 121 004
bytes and 132 524 bytes at 1.6, so the level changes the audio and the cache
keeps the two apart. Chatterbox is the engine that acts an emotion on this
machine while IndexTTS-2 does not fit.

## OmniVoice on a processor, 13 December 2026

On Windows 11 with a Ryzen 5 3600 (6 cores, 12 threads), 15.9 GB of memory and
no card in use, OmniVoice from `engines/cascade/models/omnivoice` through
`engines/tts-omnivoice/.venv` (torch 2.15.0+cpu), 16 steps in these rows, one
thread per physical core, a 10.3 s Windows voice recording as the reference, the
sentence `Good morning.` (13 characters, 1.0 s of audio), and the peak taken
from the process with `psutil`. The default is 32 steps: the clone check further
down shows what fewer steps cost the voice.

| Step | Full precision | Bfloat16 |
|---|---|---|
| Load the weights | 8.6 s, 3.75 GB | 12.1 s, 2.53 GB |
| Build the clone prompt of a new reference | 46.5 s, 9.93 GB | 31.0 s, 8.82 GB |
| Build it again when the reference cannot be transcribed | 2.6 s, 6.70 GB | not measured |
| Load again with the prompt on disk | 0.0 s, 3.75 GB | 0.0 s, 2.53 GB |
| Read `Good morning.`, 16 steps | 43.8 s, 3.97 GB | 324.1 s, 2.68 GB |
| The same read, 8 steps | 22.0 s, 3.98 GB | not measured |

A longer sentence (`Good morning. This is a test of the reading voice, in
English.`) at full precision, same reference, through `POST /voice/clone`, each
row a fresh server so it includes the load of the weights. The last column is
`X-Parlo-Match`: the cosine between the speaker embedding of the reference and
of the take, made by the cascade speaker model on the same machine.

| Steps | Request | Similarity |
|---|---|---|
| 32 | 229.7 s | 0.72 |
| 16 | 104.8 s | 0.58 |
| 8 | 67.9 s | 0.13 |
| 4 | 51.2 s | 0.06 |

`POST /voice/match` repeats one row on demand on the person's own reference: it
reads a short sentence at the count in `steps`, measures the similarity itself
and keeps the take, so the answer is this table for that voice instead of a guess.
With `denoise: true` it gates the reference first, which is the before and after
this table still needs: no pair has been measured with a gate in front of it, so
the gate stays off until a run here shows it keeps the similarity.

The cost is the number of steps and almost nothing else: half the steps, half
the time. The price is the voice: below 32 steps the take stops sounding like
the reference, and at 8 steps it is nearly gone. The default is therefore the
model's own 32, and `PARLO_OMNIVOICE_STEPS` is the only way down. Turning the
guidance off measured no change (52.6 s against 51.8 s), so it stays on. Twelve
threads measured 28.4 s where six measured 26.0 s, so the processor's physical
cores stay the default. A reference cut to 6 s measured 18.0 s where the 10.3 s
reference measured 23.2 s at 8 steps; Parlo keeps the reference a person
recorded.

Full precision is 7.4 times faster than bfloat16 on this processor, which has no
bfloat16 arithmetic: every bfloat16 multiply is done in software. Full precision
is therefore the default on a processor and half precision is used on a card,
where the arithmetic is native.

Through `parlo serve`, with a saved profile whose prompt was already on disk:
`POST /warm` answered in 0.0 s and loaded the engine. With a 15 s reference and
16 steps, the first `POST /v1/audio/speech` of `Good morning.` answered 200 with
76 844 bytes of wav in 43.8 s, and the same request again answered 200 with the
same bytes in 0.0 s from the read cache. With the same 15 s reference at 8 steps,
that first read took 31.8 s and 78 764 bytes, and its repeat took 0.0 s. The log
held no line about a restart in either run.

The clone prompt uses the transcript of the reference, and making that transcript
loads Whisper-large-v3-turbo: that is the 46 s and the 9.9 GB row. It is paid
once per voice and never again, because the prompt is written beside the
reference as `<reference>.prompt`, and the recogniser is freed as soon as the
prompt exists, so an engine that sits loaded holds 3.97 GB and not 9.9 GB.

When the machine cannot load the recogniser, the engine says so in its log and
builds the prompt without the transcript: 2.6 s and 6.70 GB. That is the row
that matters on this machine, where Windows answered the 9.9 GB load with
`the paging file is too small for this operation to complete (os error 1455)`
while other programs were open. A larger paging file raises that ceiling, and
`PARLO_TTS_DEVICE` and `PARLO_TTS_DTYPE` are how a run picks its own.

## Speech engines that run as a command

Fifteen engines are programs run by `engines/tts-command` rather than Python
packages: `espeak-ng`, `espeak`, `flite`, `festival`, `pico2wave`, `mimic3`,
`mimic`, `rhvoice`, `ekho`, `balcon`, `sapi`, `say`, `coqui`, `kokoro-cli` and
`mbrola`. The table records, for each one, whether the program is installed on
this Windows machine and the command the adapter builds; a row changes only
after `PARLO_TTS_ENGINE=<id> python engines/tts-command/serve.py` answers a
`speak` with samples here.

| Engine | Installed here | Command the adapter runs | Result |
|---|---|---|---|
| espeak-ng | no | `espeak-ng -v pt -s 175 -w out.wav TEXT` | not run |
| espeak | no | `espeak -v en -s 175 -w out.wav TEXT` | not run |
| flite | no | `flite -voice slt -t TEXT -o out.wav` | not run |
| festival | no | `text2wave -o out.wav -eval (voice_kal_diphone)` with the text on stdin | not run |
| pico2wave | no | `pico2wave -l es-ES -w out.wav TEXT` | not run |
| mimic3 | no | `mimic3 --voice en_US/vctk_low --output-wav out.wav TEXT` | not run |
| mimic | no | `mimic -t TEXT -o out.wav` | not run |
| rhvoice | no | `RHVoice-test -p Anna -o out.wav` with the text on stdin | not run |
| ekho | no | `ekho -v Mandarin -o out.wav TEXT` | not run |
| balcon | no | `balcon -t TEXT -w out.wav -n "Microsoft Zira Desktop"` | not run |
| sapi | powershell yes, voice not checked | `powershell -NoProfile -Command Add-Type System.Speech; ... Speak` | not run |
| say | no, macOS only | `say -v Samantha -o out.wav --data-format=LEI16@22050 TEXT` | not run |
| coqui | no | `tts --text TEXT --out_path out.wav --model_name tts_models/en/ljspeech/tacotron2-DDC` | not run |
| kokoro-cli | no | `kokoro-tts text.txt out.wav --voice af_heart` | not run |
| mbrola | no | `espeak-ng -v mb-pt1 -s 175 -w out.wav TEXT` | not run |

The error every one of these rows produces today is the same shape, with the
exact program that is missing: `the espeak-ng command is not installed here,
so espeak-ng cannot speak: the adapter would run `espeak-ng -v pt -s 175 -w
out.wav ola``. The adapter itself is proved by `engines/tts-command/test_serve.py`,
which runs a fake program that writes a WAV, one that exits non zero and one
that writes a file that is not WAV.

## Stem separation

`demucs` 4.1.0 with `htdemucs` on the CPU, run through the dub separator, on 3 December 2026. The source is the committed 5.85 s fixture `engines/cascade/tests/fixtures/separation/centered-speech.wav`: a synthetic voice at the centre and two tones on the sides. The weights, 83.9 MB, were already in the Hugging Face cache.

| What | Result |
|---|---|
| Wall time | **9.6 s** for 5.85 s of audio, 1.64 real time |
| Report state | `stems` |
| Voice left in the kept background | correlation **0.01** with the voice fixture |
| Voice in the separated stem | correlation **0.99** with the voice fixture |
| Mono source | `stems`, same path, no special case |
| First run | downloads 83.9 MB of weights, unauthenticated |

Conditions: Windows 11, 12 threads, `torch` 2.15.0+cpu, Python 3.12, no graphics card, weights warm, one file. The fixture is synthetic tones and a synthetic voice, so this measures speed and that the separation path exists; it is not a music-quality score. A 15-minute file, a real recording, and the timeout margin on a slow machine are `not measured`.

## Evaluation harness

`parlo eval --run FILE` reads one run file and prints four numbers, each with the corpus and the conditions it was measured under. A section with no measurement prints `not measured`; the report never fills a gap.

The corpus is [docs/eval/corpus-v1.json](eval/corpus-v1.json), version v1, fixed on 3 December 2026: six fixed sentences, three Portuguese and three English. The text is fixed; the audio is not committed. Every run writes its own machine, models, thread count and recording conditions in the run file's `conditions` field, and the report prints that line before any number.

- Word error rate per recogniser: word level Levenshtein edits divided by the words of the reference line, after lowercasing and splitting on anything that is not a letter, a digit or an apostrophe. A reference line with no words is refused instead of scoring zero.
- Speaker similarity per clone: the cosine between the reference and the cloned speaker embedding. Two embeddings of different lengths, or one of zeros, are refused instead of compared.
- MOS proxy per synthesiser: the mean of a listening panel's ratings on a 1 to 5 scale, with a 95% interval, and a panel of fewer than five ratings is refused. It is a small panel proxy for naturalness, not ITU-T P.800 MOS, and no release calls it MOS.
- Drift per dubbed line: the absolute distance between the planned and the measured line time in milliseconds, reported as mean, p95 and max over the lines of one dub.

| Metric | Value | Conditions |
|---|---|---|
| Word error rate per recogniser | 0.014 English and 0.111 Portuguese on the live corpus of 5 December 2026; 0.077 English, 0.111 and 0.222 Portuguese over two takes on corpus v1 | Parakeet int8, cascade pipeline, 4 December 2026, three sentences per language, piper reading the fixed text at speed 1.0 (`en_US-lessac-medium`, `pt_BR-faber-medium`), resampled to 16 kHz mono, no noise. Synthetic speech with one voice per language, so this measures the recogniser on clean synthetic input and is not a human-speech number. Every edit is in the run file. |
| Speaker similarity per clone | not measured | no clone has been run here |
| MOS proxy per synthesiser | not measured | no listening panel has rated a run |
| Drift per dubbed line | not measured | no dubbed file has been timed against its plan |

### Parlo's own engine, 5 December 2026

`parlo eval --voice voice-native-pt` on the same six Portuguese sentences, read
back by the same parakeet int8 through the same cascade:

| What | Result |
|---|---|
| Mean word error rate | **1.000** |
| Transcript per sentence | empty, all six |
| Synthesis | 0.09x to 0.30x of real audio |
| The same wave twice | byte for byte the same |
| Wave level | 0.078 root mean square of full scale, 0.82 peak |

The rule based engine measured here, which no longer ships, was rules and resonance: letters to phonemes,
a glottal pulse train and shaped noise through three band pass resonators tuned
to the formants of each phoneme, a falling pitch and a stress on the first vowel
of each word. The wave it produces is not silent and Parlo's own voice gate
counts its frames as voiced, but a recogniser that hears people every day
recovers no word from it. A synthesiser made of rules can always speak and never
downloads anything; it is not yet a voice anyone would choose, and the empty
transcripts are how that is known rather than argued.

The run is `docs/eval/runs/2026-12-05-native-pt.json`. Nothing here measures a
human listener's understanding, because no listening panel has heard it.

### A run without a file, 5 December 2026

`parlo eval` now makes the run as well as reading it: with no `--run` it reads a fixed corpus with the voice installed here, hands every wave back to the recogniser, and writes the file `parlo eval --run` prints. `parlo eval --language pt-br --out FILE` is the whole harness, with nothing between the numbers and the reader but one command.

The corpus lives in `crates/parlo-cli/src/evaluation.rs`: six Portuguese sentences and six English ones, three Spanish, three French and three German, written with their own accents. No digits and no abbreviations, so a recogniser that spells a number out is not counted as a voice error.

| What | pt-BR | en | Conditions |
|---|---|---|---|
| Mean word error rate | **0.172**, and **0.111** on an earlier take | **0.014** | parakeet int8 through cascade `dictate`, six sentences per language |
| Synthesis, warm | **0.38x to 0.47x** | **0.36x to 0.45x** | piper `pt_BR-faber-medium` and `en_US-lessac-medium` at 22050 Hz, one sentence at a time |
| First sentence | 2.35x | 1.65x | the engine start and the weights, paid once |
| Recognition, warm | **0.13x to 0.14x** | **0.13x** | the same wave resampled to 16 kHz mono, no noise |

Every edit is in the run files, `docs/eval/runs/2026-12-05-corpus-v2-live.json` and `-en.json`, under `measurements`. In the committed Portuguese take: `frase` came back as `fase`, `O comboio` as `O combo eu`, `caiu` as `chucaiu`, `entradas` as `encadas`, `concerto` as `conceito`, `levanto-me` as `levando-me`, and `às sete e meia` as `às 7h30` — the same meaning, three edits by the letter, which alone is most of that sentence's 0.455. In English the only edit was `this` heard as `the` in the first line, the one that also carries the engine start.

The two Portuguese takes of the same corpus with the same binary scored **0.172** and **0.111**, and the edits differ between them (`Queria` heard as `Teria` and `A chuva caiu` as `A chucai` on the first), because piper draws a fresh noise every time it reads the text. Handing one wave to the recogniser twice returns the same sentence both times, so the spread is the take, not the ear. One number from one take would have hidden that.

Conditions: Windows 11, 12 threads, no graphics card (this build has no backend for the AMD RX 6500 XT), piper and parakeet on the CPU, weights warm after the first sentence, one run per language. A human voice, a cloned voice, a designed voice and a graphics card are still `not measured` here.

The recogniser row below comes from `docs/eval/runs/2026-12-04-corpus-v1-synthetic.json`, made with `python tools/corpus_run.py` against two running servers. The English errors are `eight` read as `8` and `three` read as `3`, and the Portuguese ones are `parte` heard as `pates`, `Deixei` as `Deixe` and the accents of `três`, `Amanhã`, `manhã` and `pão`. The same English take scored 0.077 twice; the Portuguese one scored 0.111 on a first take and 0.222 on the committed one, because piper draws a fresh noise every time it reads the text and the recogniser hears the difference. Handing the same wav to the recogniser twice returned the same sentence both times, so the spread is the take, not the recogniser field. The other three rows say `not measured` because no run exists for them; a row changes only when a run file produced by `parlo eval` exists for it, and it then carries its conditions beside it in the same table.

## Time until a sentence can be played, 8 December 2026

`/v1/audio/speech` sends the whole WAV in one response, so the moment its body
starts is the moment the file is complete and can play. Measured with
`curl --write-out %{time_starttransfer}` against a local server on the same
machine, five runs per voice after one warm-up, reading the sentence "Parlo
reads this sentence on the computer it runs on." (55 characters) with
`response_format: wav`.

| Voice | Engine | Runs (s) | Median |
|---|---|---|---|
| `voice-kokoro-af-heart` | Kokoro 82M | 2.73, 3.02, 3.21, 3.25, 6.46 | **3.21 s** |
| `voice-pt` | Piper pt_PT medium | 1.13, 1.17, 1.19, 1.20, 1.24 | **1.19 s** |
| `voice-br` | Piper pt_BR medium | 1.26, 1.37, 1.77, 2.26, 7.11 | **1.77 s** |

Conditions: Windows 11, 12 logical CPUs, this build compiled with no graphics
backend, so both engines ran on the CPU, weights warm, server and client on the
same machine. Each number is the whole file, not a first streaming chunk: there
is no streaming path for this endpoint, so a longer sentence waits longer. The
two slow runs (6.46 s and 7.11 s) happened while the same machine was busy with
other work, which is why the median of five is reported instead of the mean.

## Zonos3-Mini, 14 December 2026

Zonos3-Mini is the first engine here that reads with an emotion, a whisper and a pace in one Apache-2.0 checkpoint, so it was built and measured before any Parlo code for it was written. Conditions: Ryzen 5 3600, 15.9 GB of memory, Windows 11, the processor only, the `ggml` server of the Zonos3-Mini sources with its Q4_0 backbone, the `keep2` decoder, the speaker encoder and the steering bundle, batch 8, 4 decoder threads, 44 100 Hz. One warm-up run is excluded, and the seed is 1.

| Read | Audio | Time | Real time factor |
|---|---|---|---|
| Portuguese, 95 characters, `pt_br`, the shipped Portuguese voice | 7.80 s | 6.40 s, then 6.71 s | 0.86 |
| Portuguese, one sentence, `pt_br` | 4.33 s | 3.51 s | 0.81 |

The server warms its backbone in 3 991 ms before it answers. The same text with the same seed returns byte identical audio, so a cached read stays valid. A control reaches the model as a field of the request: `mood.valence`, `mood.arousal`, `emotions.happy`, `emotions.angry`, `emotions.sad`, `delivery.tempo` and `delivery.whisper` inside a `control_spans` entry all answered 200; a preset name sent as a control key, `{"happy": 4}`, is refused with 400.

Not measured: the ear, the word error rate, the time to the first streamed chunk, and the same run on a graphics card. Nothing is claimed for those.

### English through the app, 14 December 2026

The same engine, reached the way a person reaches it: `POST /v1/text-to-speech/voice-zonos3-en` on a running Parlo server, the English voice installed from the models page, the default MP3 output, the engine already warm. Conditions: Ryzen 5 3600, 15.9 GB of memory, Windows 11, processor only, 44 100 Hz, seed 1, one read each, no cache.

| Sentence | Audio | Time | Real time factor |
|---|---|---|---|
| The kettle boiled while she read the last page of the book. | 2.80 s | 3.91 s | 1.40 |
| Numbers matter: the train leaves at 7:45 from platform nine. | 4.33 s | 3.89 s | 0.90 |
| He said, quietly, that the whole town had been waiting for the rain. | 3.93 s | 3.28 s | 0.83 |

The first read of a session took 11.83 s for 2.73 s of audio, because it starts the server and warms the backbone. The same sentence asked again came back in 0.22 s from the read cache. The app levels each part and encodes the file, which is why the first row is slower than the 0.86 measured against the engine alone.

### Eight tones, one sentence, 14 December 2026

The published presets span 14 dB and 1.6 s on one sentence, which is a jump a listener hears as a fault, not as acting. The doses the adapter sends were cut to keep the level and the length near the plain read. Conditions: the `ggml` server alone (no app levelling), the English voice, the sentence "A grey cat slept on the warm stone by the open door.", seed 1, 44 100 Hz, processor only.

| Tone | Controls | Audio | Mean level |
|---|---|---|---|
| plain | none | 3.27 s | -22.5 dB |
| happy | `emotions.happy` 2 | 3.60 s | -21.7 dB |
| excited | `emotions.happy` 2, `mood.arousal` 1.5 | 3.73 s | -22.0 dB |
| warm | `emotions.content` 2, `mood.valence` 1 | 3.93 s | -22.3 dB |
| calm | `emotions.serene` 4 | 4.27 s | -23.1 dB |
| serious | `emotions.interested` 2, `mood.arousal` -1 | 3.93 s | -22.2 dB |
| sad | `emotions.sad` 2 | 3.47 s | -24.2 dB |
| angry | `emotions.angry` 2, `mood.arousal` 1 | 3.47 s | -19.5 dB |
| dramatic | `emotions.surprised` 1.5, `mood.arousal` 1 | 3.93 s | -21.2 dB |

Every tone now sits within 4.7 dB of the plain read and within 1.0 s of its length, and each one still changes the delivery: the same words at the same seed come back with a different length and a different level for every tone. The two quiet tones are deliberate: `tender` and `tired` add `delivery.whisper`.


### Pace, 14 December 2026

The pace the caller asks for reaches the model, it is not a stretch of the wave afterwards. Conditions: the app, the English voice, the sentence "The train should leave at nine, but the driver was still pouring his coffee.", warm engine, processor only.

| Asked pace | Audio |
|---|---|
| 0.5 | 9.67 s |
| 0.75 | 5.13 s |
| 1.0 | 3.93 s |
| 1.5 | 2.87 s |

A pace of 2.0 is refused with "the speed must be between 0.5 and 2.0", because 2.0 is the edge of the range and the conversion is strict there. The table stops at 1.5, which the engine answers.

Word error rate is not claimed. The transcription route on this machine answered one of the three sentences word for word and dropped the leading clause of the other two, while the audio carries speech from the first tenth of a second (mean level -21.0 dB over the first 1.2 s), so the route is not a measuring instrument for this voice yet.

## Registry audit, 15 December 2026

Every voice's declared capabilities were checked against what its adapter actually does with a catalogue voice (no reference recording on disk). Seven voices claimed to speak on their own but their adapters drop them without a reference: `voice-xtts-multi`, `voice-indextts-clone`, `voice-moss-nano`, `voice-gpt-sovits-clone`, `voice-dots-clone`, `voice-ming-clone` and `voice-confucius-clone`. They are clone-only now, so automatic reading never picks them and never fails at runtime asking for a reference that was never given. MOSS-TTS-Nano left both reading lists (the general preference and the European Portuguese one; MOSS-v15, which needs no reference, stays). OuteTTS joined the general list because its adapter loads a built in speaker without a reference, so it reads autonomously behind its licence gate. A regression test pins the seven to clone-only and OuteTTS to speak plus clone.

Local re-measurement was attempted on this machine the same day and could not be completed: Zonos3 weight allocation failed (`CPU_REPACK` buffer of 424,673,280 bytes) with about 2.2 GB free of 16.7 GB, the Parakeet encoder load failed the same way, and `qwen_tts` is not installed here, so the Qwen3 preset failed with `qwen_missing`. The last known good Zonos3 numbers on this machine are the 14 December rows above (RTF 0.79 to 0.97 warm); nothing older is restated as fresh.

## Phonon 31M, 17 December 2026

Phonon 31M is the Apache-2.0 English checkpoint from Gradium, read through the
`ptts` runtime. It is the first reading choice for English because it is small
(64.5 MB of q8 weights), loads quickly and reads faster than real time on a
processor. The registry entry is `phonon`, the voice rows are `voice-phonon-en`
and six catalog voices, and `engines/tts-phonon` is the adapter.

Conditions: Windows 11, Ryzen 5 3600 (6 cores, 12 threads), 15.9 GB of memory,
processor only, no card, `ptts` 0.9.0, q8_0 weights, 12 threads (the runtime
default), 24 kHz mono output. The weights and the seven catalog voices were
installed with `setup_models.py --only voice-phonon-en` into a fresh models
folder, so the files are the ones a user downloads.

| Test | Text | Audio | Time | Real time factor |
|---|---|---|---|---|
| Adapter, first sentence of a fresh process | 78 characters, voice `voice-phonon-en` (Zoey) | 4.64 s | 1.88 s | **0.40** |
| Adapter, second sentence, new voice | 90 characters, voice `voice-phonon-easton` | 5.12 s | 1.46 s | **0.29** |
| Direct runtime on a local folder | 78 characters, voice Zoey | 4.56 s | 1.39 s | **0.31** |

The adapter started, sent `hello` with all seven voices listed and answered in
about 0.1 s. A local q8 folder loaded in 0.09 s. The first run through the
default Hub download, with f32 weights and a first voice fetch, loaded in
9.84 s and read 4.16 s of audio in 3.05 s (0.73 real time); the q8 local folder
above is the path the app uses.

What has not been measured: no listener panel has judged naturalness or
expressiveness against another engine, and no word error run exists for it.
The claim here is speed and footprint, not a quality ranking. The 40M
multilingual Phonon checkpoints (English, French, German, Spanish, Portuguese,
CC BY-NC 4.0, gated on Hugging Face) are not wired, because they are non
commercial and need a Hugging Face token; Parlo reads those five languages with
Supertonic-3, Kokoro and Zonos3-Mini today.

