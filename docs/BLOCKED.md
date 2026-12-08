# Blocked work

What the plan still asks for, why it is not done, and what would unblock it.

## Word timestamps from a transcript

`parlo transcribe` answers one string per segment. Both recognisers behind it
(`parakeet` through sherpa-onnx, `whisper` through faster-whisper) are asked for
text only, and the engine interface returns `str`. Word timings need a
recogniser that returns tokens with their start and end, a change in the engine
protocol and in the answer of the API, and a measured run per installed model
before any number is written down. Until that exists, transcripts carry no
per-word times.

## Voice isolation with DeepFilterNet

`--keep-background` removes the original voice with Demucs when it is installed,
and says so when it is not. DeepFilterNet would isolate the voice instead of the
music, but its weights are not on this machine, so nothing about its quality,
speed or licence could be measured here. The model would have to be installed
first, and then compared against Demucs on the same file.

## Code signing

Windows and macOS builds are unsigned. Signing needs a paid certificate and a
hardware token for the private key, neither of which is on this machine; the
policy, the steps and the posture until then are in
[CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

## A published release

The next release number advances one step from the last published tag, and a
release is published only when the batch contains something a person using the
app would notice. Nothing here decides that moment by itself.
