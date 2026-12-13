# Speed of an acted read

The emotion engine is slower than the reading engines by a wide margin, and the
gap is the model, not the plumbing. This note measures what this machine does,
then lists every lever that could shorten the wait, with what each lever costs
and what it is known to give.

## Measured here

Machine: 16 GB of memory, AMD RX 6500 XT, Windows, `torch` 2.8.0+cpu, Python
3.11.9. `torch.cuda.is_available()` is `False`; `fp16` is forced off by the
engine itself when the device is not a GPU.

- Load, with the weights read from disk by `mmap`: 28.5 s. Without `mmap` the
  free memory fell from 8.6 GB to 0.3 GB and the process died, because the
  loader holds the 3.4 GB checkpoint and its copy in the model at the same
  time.
- Speak, one sentence: 2.51 s of audio in 77.2 s, 3.34 s of audio in 86.5 s, at
  22 050 Hz. That is about 30 times the length of what it reads.
- The numbers are single runs on a machine with other apps open. They are
  enough to rank the levers, not to promise a number.

For comparison, the reading engines on the same machine: Piper and Kokoro are
faster than real time, and Pocket measured a warm real-time factor of 0.51 in
Portuguese on 12 cores.

## Every lever, cheapest first

1. Do less work.
   - Sentences already go out one at a time downstream, so the first sentence
     can be heard while the rest is written.
   - Cache the audio of a sentence that was read before with the same voice and
     the same tone. A repeated read then costs nothing. This needs a key of
     text, voice and tone, and a size cap.
   - Keep the engine resident between reads. Parlo already keeps a sidecar
     alive, so only the first read of a session pays the 28.5 s load.
   Cost: our code. Gain: the whole wait for a repeat, and the load for every
   read after the first.

2. Tune the CPU path.
   - Thread count: `torch.set_num_threads` near the physical core count. The
     default already uses the machine, so the gain is small and must be
     measured per machine.
   - `torch.compile` is exposed by the engine (`use_torch_compile`) and needs a
     C++ toolchain on Windows. It is known to help large batched work and to
     hurt short autoregressive steps because of guard and shape overhead; it
     must be measured on one sentence.
   - Dynamic int8 quantization of the linear layers (`torch.ao.quantization`)
     cuts memory by about 4 times and often gives 1.5 to 3 times on CPU for
     transformer blocks. The published numbers come from AMD's int8 work on
     Llama-class models, where compile plus int8 gave 1.3 to 1.4 times over
     compile alone. Quality must be listened to, not assumed.
   Cost: our code plus a listening pass. Gain: the only lever that can reach
   single-digit seconds per sentence without new hardware.

3. Use this graphics card through DirectML.
   - `torch-directml` runs PyTorch on any DirectX 12 GPU, the RX 6500 XT
     included, and is the only supported path for RDNA2 on Windows today.
     Microsoft keeps DirectML in maintenance mode, and the package pins an
     older `torch` (2.4.x), so it needs its own virtual environment beside the
     engine.
   - Risk: operators the model needs may fall back to CPU or fail. The engine
     mixes a GPT decoder, a diffusion decoder and a vocoder, so coverage has to
     be proven by running a sentence, not by reading a table.
   Cost: a second environment and one run. Gain: unknown until measured; this
   is the cheapest experiment that can move the work off the CPU.

4. Native ROCm or ZLUDA on this card.
   - AMD's HIP SDK support matrix for Windows lists RDNA2 as runtime-only:
     gfx1030 (RX 6800/6900) has the SDK, gfx1031 and gfx1032 (RX 6600/6650) do
     not, and the RX 6500 XT is gfx1032. ROCm's official Windows support starts
     at RDNA3.
   - Someone did build ROCm 7.11 with PyTorch 2.9 from source for a 6650 XT and
     measured only 1.7 to 2.0 times over CPU on a 0.6B model, with low GPU use,
     because batch 1 autoregressive decode leaves the card idle.
   Cost: a from-source build of ROCm and PyTorch, with no official support.
   Gain: too small to be worth it for a 2B model, and the card would still
   spend most of a sentence waiting on one token at a time.

5. Change the model, not the machine.
   - A smaller acting engine: Chatterbox is 500M and runs on CPU; Fish S2-Pro
     covers the wider languages; Kokoro and Pocket read plainly in real time.
   - A published int8 or distilled checkpoint of the emotion engine, if the
     authors ship one. None is published today.
   - A GPU the frameworks support: an NVIDIA card, or an RX 7000/9000 on
     Windows with ROCm, which is the only route that keeps this model and makes
     it fast.
   Cost: a download, or different hardware. Gain: the largest, and the only one
   that settles the question.

## What the engine already does about it

The sidecar picks the fastest device the engine can use, in this order: an
NVIDIA card through CUDA, an Apple GPU through MPS, an Intel GPU through XPU,
any DirectX 12 card through DirectML when `torch-directml` is installed, and the
CPU last. Half precision is on for every device except the CPU, because the
engine forces it off there. `PARLO_TTS_DEVICE` overrides the pick, so a machine
with two cards is not stuck with the wrong one. On the CPU the sidecar leaves
one core for the app.

DirectML was measured on this machine, on the RX 6500 XT, and it does not fit:
`torch-directml` 0.2.5 with `torch` 2.4.1 sees the card, the engine starts to
place its weights, and the load stops with "Could not allocate tensor with
26214400 bytes. There is not enough GPU video memory available". The card does
not hold the model next to its working set. CUDA and MPS were not measured: this
machine has no card either framework can use.

## What this means

The licence of an acted read is asked before the engine loads: a read that names
an emotion and would use a non commercial engine answers 403 with the exact
licence text, the app shows its dialog, and the receipt is pinned to that text
(`serve/routes/audio_api/speech.rs`, `serve/session/speech.rs`). The read page
says which engine acts the emotion, or that its licence is missing, from the
`accepted` field of `/engines`.

## Warm engine and repeated reads, measured

The bench is `crates/parlo-cli/benches/measure_acted_read.py`. It starts
`parlo serve` on a throwaway data folder, accepts the engine licence, copies a
reference recording, and times the HTTP answer of `/v1/audio/speech` with the
text `[excited] Hello there.`, the voice `voice-kokoro-af-heart`, English. Same
machine as above: 16 GB, AMD RX 6500 XT present and unusable by this build, so
torch runs on the CPU.

| Read | Seconds | What pays for the wait |
| --- | --- | --- |
| First, the engine cold | 84.8 | Model load, voice conditioning and the sentence |
| First, after `POST /warm` finished | 38.7 | The sentence only |
| Second, other text, engine resident | 40.8 | The sentence only |
| Third, the first text again | 0.04 | The cache, from disk |

An earlier run of the same bench, before the voice file got a stable path, read
70.6 s then 77.5 s then 0.04 s. The second read is now 39 percent faster than in
that run, and the change is one line of policy: the reference recording of a
voice keeps one path under `<data>/emotion-references`, so the engine finds its
cached speaker conditioning instead of preparing the voice again
(`serve/session/speech.rs`, `reference_file`). Before, each read wrote the same
bytes to a new temporary name and threw that cache away.

The third read is 1765 times faster than the first and returns the exact same
bytes, because the key is text, voice, tone and engine together
(`serve/session/read_cache.rs`). A resident engine still spends about 47 s on
one short sentence, so the cache is the lever that changes a repeated read, and
a card or a smaller engine is the lever for a new one.

`POST /warm` answers in 0.20 s and the load runs behind it, in a thread, so the
page never waits. Once that load has finished, the first read is 41.0 s instead
of 84.8 s: the load and the voice conditioning are already paid. A poll of
`/engines` returns as soon as the engine process exists, before its model is
loaded, so the bench waits for the server line that says the engine is loaded;
the earlier 99.2 s in this note was a read that arrived while the model was
still loading, not a second load.

The diffusion stack runs 16 steps on the CPU instead of the 25 it ships with.
The sidecar wraps `s2mel.models['cfm'].inference` and sets `n_timesteps`
(`tune` in `engines/tts-indextts/serve.py`); `PARLO_TTS_STEPS` overrides the
number, and a GPU keeps 25. On one 1.4 s sentence the s2mel stage fell from
18.7 s to 10.5 s at 12 steps, with the same voice and the same tone. The whole
read moves less than that stage, because the auto-regressive part and the voice
conditioning take the rest.

The CPU runs one thread per physical core, six here, not one per logical core,
twelve. On one sentence the two compute stages took 30.4 s for each second of
audio with eleven threads and 24.3 s with six, a fifth less work, and the load
is a little shorter too (`threads_for`, `PARLO_TTS_THREADS` overrides it).

Dynamic `int8` was tried twice and dropped. On the s2mel stack of a 0.8 s
sentence it gave 45.3 s against 41.2 s in fp32; on the gpt stack it gave 38.2 s
against 44.0 s on a longer sentence, and the length of what the model generated
moved more than the gain. The engine is memory bound here, not matmul bound.

## Only the acted stretch pays for the emotion

A read is split into runs of consecutive segments that share a tone. A run with
a tone goes to the emotion engine; a run without one reads with the voice the
page chose, in its own engine. A paragraph with one acted sentence therefore
pays the emotion engine once, for that sentence, not for the paragraph
(`serve/session/speech.rs`, `runs_of`). The two engines work at different rates,
22 050 Hz for IndexTTS-2 and 24 000 Hz for the reading engines, so the parts are
joined at the higher rate with a cubic resampler (`resample`, `join_runs`).

The split is tested on its own. It is not measured end to end on this machine,
because no reading engine here has its runtime installed: Kokoro has its 55
voice models and Pocket its 26, but `kokoro_onnx` and `pocket_tts` are missing,
and `piper` is not installed either. A plain part therefore answers 500 with the
name of the missing package, which is what the app shows today.

With Kokoro installed for the plain part, a read of twenty plain words and one
acted sentence took 34.8 s; the acted sentence alone took 29.5 s, so the plain
part cost about 5 s where the emotion engine would have taken tens. The same
text asked again came from the cache in 0.04 s.

`POST /warm` answers in 374 ms on a server started on an empty data folder
(114 ms on the second call). The 21 s seen in one bench run came from the bench
itself, which starts the server and calls warm in the same second, not from the
endpoint.

On this machine, with this card, an acted read stays at tens of seconds per
sentence. The levers that fit today are the cheap ones: keep the engine
resident, cache repeated sentences, and measure int8. The levers that change
the order of magnitude are DirectML (unknown, one experiment), and a supported
GPU or a smaller engine (certain, but not free).
