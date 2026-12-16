# Blocked work

What the plan still asks for, why it is not done, and what would unblock it.

## Word timestamps for the Rust engine build

The Python cascade adapter used by this build answers `verbose_json` with the
start and end of every word, measured in
[eval/runs/2026-12-08-word-times.json](eval/runs/2026-12-08-word-times.json).
The separate `parlo-engine-rs` crate is excluded from this workspace and does
not build on this machine: `ct2rs` fails in CMake under MinGW before any of our
code compiles, so its `dictate` still answers text only and the client falls
back to an empty word list. It needs a machine where that crate builds before
the same tokens are exposed there.

## Code signing

Windows and macOS builds are unsigned. A paid certificate and a hardware token
for the private key are not on this machine, and the project has not applied
to a free signing route. SignPath Foundation signs qualifying open-source
projects at no cost, but acceptance is discretionary and the project has not
been approved; Microsoft Store distribution (MSIX) is the other path where
Microsoft re-signs the package. Both are described in
[WINDOWS_SIGNING_REALITY.md](WINDOWS_SIGNING_REALITY.md), and the policy and
steps until then are in [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

## A published release

The next release number advances one step from the last published tag, and a
release is published only when the batch contains something a person using the
app would notice. Nothing here decides that moment by itself.
