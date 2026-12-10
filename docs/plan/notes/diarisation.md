# Diarisation

Diarisation answers one question about a recording: who spoke, and when. In
Parlo it is not a feature of its own yet. It is how a meeting gets a speaker on
every line, so the work lives beside the meeting pipeline and not in a separate
page.

## What the reference does

The reference has a Diarisation type page with two models and a search field.
Both rows are unavailable, and neither hides it:

- **pyannote 3.1** says that Hugging Face access is needed before the model can
  be installed, and offers the bundle install.
- **Sortformer v1** runs through audio.cpp, and its row says the same about a
  bundle that is not present.

A banner above the list states the same thing once, with a link to the place
that fixes it. The honest blocked state is the product decision there: nothing
pretends to work, and the reason says where to go.

## What we do today

Diarisation in Parlo is speaker embeddings, not a diarisation model.
`engines/cascade/parlo_cascade/speakers.py` loads
`3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx` through sherpa-onnx and
turns a window of speech into a vector. `crates/parlo-cli/src/serve/session/stream.rs`
cuts the recording into two second windows that jump by 1.25 s, embeds the loud
ones, and `crates/parlo-cli/src/diarize.rs` groups the vectors by cosine
distance into numbered speakers. `crates/parlo-cli/src/speakers.rs` keeps that
grouping online while a meeting runs, so a line gets its number as it arrives
and keeps it.

That path is measured, runs on the processor, and needs one 28 MB file. It is
not pyannote and it is not Sortformer, and the model rows must not suggest
otherwise.

## Rounds

1. pyannote 3.1: `pyannote-3.1`, MIT, installable from the Model library. The
   installer needs the read token the Settings page already stores, writes the
   five files under `models/pyannote/`, and points the pipeline configuration at
   the local segmentation and embedding folders. The adapter in
   `parlo_cascade/diarisation.py` runs through `pyannote.audio` when that package
   is installed, and says so when it is not. `GET /models` reports the row from
   the files on disk. Done.
2. Sortformer v1: listed as `sortformer-v1`, CC-BY-NC-4.0, with the runtime it
   needs (`https://github.com/ggml-org/audio.cpp`). The licence forbids
   commercial use, and the weights only load through that runtime.

Both rows carry `gate` in `/models`, which is the address a person has to reach,
and neither is ever reported as installed. When a runtime round lands, the row
gains a download and the `gate` field is replaced by the state of the files.

## Decisions

- **A row that cannot run says so, in the list.** A hidden model looks like an
  oversight; a model with a reason and an address is a task a person can finish.
- **No token, no download.** The installer stops before it writes anything and
  names the two steps: accept the card, save the token.
- **The meeting path keeps its fallback.** `/meeting/diarize` asks pyannote
  first and uses the embedding path when pyannote is absent or refuses, so a
  machine without the package still gets numbered speakers.
- **Language is not claimed per model.** pyannote's card names no language and
  the pipeline is trained to separate voices, not to read them; the row says
  `mul` and claims nothing.
