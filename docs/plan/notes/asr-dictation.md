# ASR and dictation

Recognition in Parlo is a list of recognisers, not a list of engines: each row
in `crates/parlo-cli/src/registry/models/hearing.rs` names one set of weights,
and `crates/parlo-cli/src/config.rs` maps the chosen row to the runtime that
loads it. The cascade sidecar (`engines/cascade/parlo_cascade/engine.py`) is the
only process that reads audio, so a recogniser is real only when four things
agree: the row, the `RECOGNISERS` entry, the sidecar backend, and the download
that puts the files where the sidecar looks.

## The VoiceStudio list

| Group | Runtime | Platform | Parlo today |
|---|---|---|---|
| Faster-Whisper, six sizes | CTranslate2 | Windows, Linux, macOS | Six rows, `whisper-tiny` to `whisper-distil-large-v3` |
| Faster-Whisper, crash-isolated subprocess | CTranslate2 in a child | Windows, Linux, macOS | Same weights and rows; the child is how the sidecar already runs |
| WhisperX | faster-whisper plus wav2vec2 alignment | Windows, Linux, macOS | Added, English alignment only |
| PyTorch Whisper large-v3 and turbo | transformers | Windows, Linux, macOS | Both added, CPU or CUDA |
| Sherpa-ONNX dictation | sherpa-onnx | Windows, Linux, macOS | Streaming (`sherpa-stream-en`, `sherpa-stream-paraformer`, `sherpa-stream-zh`, `sherpa-stream-zh-en`) and offline (Parakeet v2, Moonshine, SenseVoice, `sherpa-whisper-tiny`) |
| Moonshine base and tiny | ONNX | Windows, Linux, macOS | Both added |
| FunASR SenseVoice | FunASR | Windows, Linux, macOS | Added, five languages only |
| OpenAI-compatible | remote HTTP | any | Added, opt in |
| whisper.cpp | GGML binary | Windows, Linux, macOS | Added on Windows x64; other systems need the binary on PATH |
| MLX Whisper, three sizes | MLX | Apple Silicon only | Listed in the library, not installable here |
| Parakeet TDT v3 | sherpa-onnx | Windows, Linux, macOS | `parakeet`, the default |
| Parakeet TDT v2 | sherpa-onnx | Windows, Linux, macOS | Added, `parakeet-v2` |
| Parakeet TDT v3, MLX | MLX | Apple Silicon only | Listed in the library, not installable here |

The six Whisper sizes, the two Whisper transports (in process and isolated),
Parakeet v3 and the two streaming recognisers are therefore already covered. A
row that only renames a runtime Parlo already runs is not parity; it is a
control the settings do not have.

## What a round must include

1. One row per model, with the licence and the languages the model card
   declares. No language and no rate that the card does not state.
2. The `RECOGNISERS` entry and the `recogniser()` mapping, plus the engine
   variables the sidecar reads.
3. The sidecar backend, the folder it reads and the missing-file message.
4. A download path in `setup_data.py` and `setup_install.py`, a unit in
   `UNITS`, and a file check in `models/mod.rs` so the library can say
   installed or missing.
5. A catalogue entry and a manifest with the real digests.
6. `docs/FEATURES.md`, `docs/ENGINES.md`, the licence tables, and a benchmark
   row only when a number was measured. A new row with no run says so.
7. `cargo fmt --check`, `cargo test`, and a `/models` proof.

Non-commercial weights are accepted explicitly; permissive weights are not
hidden behind a switch they do not need.

## Rounds

1. Parakeet TDT 0.6B v2: English with punctuation, same sherpa-onnx folder
   shape as v3, no new dependency. Done.
2. Moonshine base and tiny: the small English recognisers, four ONNX files and
   the tokens, through the sherpa-onnx Moonshine path. Done.
3. SenseVoice Small: five languages, one ONNX model and the tokens, through
   the sherpa-onnx SenseVoice path. The card says five languages, not fifty.
   Done.
4. PyTorch Whisper large-v3-turbo and large-v3: the transformers path, which
   gives AMD and ROCm cards a GPU route. Done.
5. WhisperX base: faster-whisper base plus one English wav2vec2 alignment
   model, downloaded by the installer. The whisperx package is installed
   separately. Done.
6. Sherpa-ONNX offline: already covered. Parakeet, Moonshine and SenseVoice are
   non-streaming sherpa-onnx recognisers; the streaming rows are the extra.
7. OpenAI-compatible remote: configuration, not weights, and audio leaves the
   machine only when the person sets it up. Done: address, model and key in
   the settings, a panel in Settings, Licences with the notice, and a
   multipart POST to `/audio/transcriptions`. It is not a model row.
8. whisper.cpp base: a second CPU path that needs no Python package. The
   Windows x64 binary is pinned to the b5907 build; other systems use a binary
   on PATH. Done.
9. MLX Whisper and Parakeet MLX: Apple Silicon only. Their catalogue entries
   say so; this build does not offer them for install on Windows or Linux.
10. Whisper Tiny through sherpa-onnx: the int8 encoder and decoder that
    sherpa-onnx runs itself, so the smallest Whisper reads in a sidecar that
    already has numpy and sherpa-onnx. It is offline, so it stays on the
    reprocess path; the language is the one in the pair. Done.

Crash isolation for faster-whisper is a control over an existing row, so it
gets its own round after the models, not a duplicate row.

## Boundaries

- Portugal is not the priority: a mode needs one model that speaks many
  languages, and Whisper already provides it. Parakeet v2 is added for English
  punctuation, not as the multilingual default.
- A recogniser row must not make `models::ready()` require an optional model.
  Parakeet v2 is installed from its own row.
- The streaming rows keep `stream_mode = online`; everything added here stays
  on the reprocess path until a runtime proves it streams.
