# Devices

Reference read: `backend/core/device_caps.py`, `backend/core/health_device.py`,
`electron/src/main/compute-device-pref.ts`, `backend/services/gpu_gateway.py`,
`docs/remote-gpu.md`.

## What the reference does

- One probe, `detect_host_caps()`, is the single source of truth for what the
  machine can accelerate on, and every routing decision reads it: the engine
  compatibility matrix, the preflight screen, the diagnostics page and the
  synth-time gating. A separate probe would drift from the loader.
- The probe never raises to a caller. A broken driver or a crash degrades to a
  cached CPU-only result with `probe_ok=False`, and the app stays usable.
- It makes no network call and allocates no tensor: driver files and a couple
  of sysctl reads only, so a cold start stays cheap.
- Families are `cuda`, `rocm`, `mps`, `xpu`, `npu`, `cpu`, with an accelerator
  priority order of cuda, rocm, xpu, npu, mps.
- ROCm is reported as its own family even though it presents through the CUDA
  API, and consumer Radeon parts are remapped onto an architecture the
  installed build ships instead of being rejected.
- A GPU the installed runtime cannot drive is marked as present but unusable,
  so the owner of a Radeon card with a CUDA build is told why, instead of
  "no GPU".
- The chosen device is a user preference stored with the other settings, and a
  stored environment override beats it. Clearing the preference is how a
  crashed GPU run is moved back to the CPU.
- The health label comes from engine execution evidence, and the label is
  `unknown` when the runtime never verified a device, so a timeout is never
  presented as proof of CPU.

## Limits and numbers

- Device probe result is cached for the process, because a driver cannot
  change while the app runs.
- Memory is the actual figure the driver reports, never a marketing number, and
  a card whose driver will not report memory is shown without one.

## Failures

- No accelerator: the app runs on the processor and says so once.
- Accelerator present, runtime cannot use it: the CPU is used and the reason
  names the card.
- Preference names a device this machine does not have: the CPU is used, the
  preference is kept so the choice returns when the device does.

## Our version

- `crates/parlo-cli/src/devices.rs` holds the probe and the decision. It never
  fails: a command that is missing, crashes or prints nonsense contributes no
  card, and the result is still a report with the processor and the memory.
- Families: `cuda` from `nvidia-smi`, `rocm` from `rocm-smi`, `metal` on macOS,
  `vulkan` when the loader is installed and no driver reported a card, `cpu`
  always. Names come from the driver query; a card the OS lists but no runtime
  reports is marked not usable.
- The per-engine preference reuses the existing `compute` setting, so a user
  who chooses the processor keeps every engine on it.
- `parlo doctor` prints the chosen device per engine, the reason (no card, a
  card the runtime cannot use, or the setting), and the memory budget against
  the installed voice models.
- The pool enforces that budget instead of only printing it: a resident engine
  weighs the installed voices it declares, one idle for 30 minutes is released,
  and an engine that would not fit releases the residents used longest ago,
  with a line naming the budget. A device with no reported memory releases
  nothing for size.
- We drop the reference's per-architecture remapping and its remote GPU path:
  Parlo has no remote compute and no ROCm build to remap onto.

## The preference, decided 3 December 2026

- `engine_devices` in the settings maps an engine id to one value. `auto`
  leaves the choice to the setting every engine shares; `cpu` keeps that one
  engine on the processor; a family id asks for that family.
- `check_device` accepts automatic, processor, cuda, rocm, vulkan and metal,
  and refuses anything else with the list.
- `devices::pick` reads the preference first and records why it could not
  honour it: the engine does not offer that device, no installed runtime
  reports the card, or the machine has none.
- A preset probe is not built. No preset is saved, because a profile comes
  from the measured probe, so nothing could be refused before saving. The
  probe returns with the first preset a user can save.

## Speech inference, decided 4 December 2026

- The recogniser is the piece that needs the card and it runs in the cascade
  sidecar, so the decision is Rust's and the request reaches the engine as
  `PARLO_CASCADE_DEVICE`. `crates/parlo-cli/src/inference.rs` holds it: `choose`
  answers from the report and the `inference` setting, `configure` also sets the
  variable and prints one line, and `built()` says which backends the binary was
  compiled to ask for.
- `auto` prefers CUDA when the driver reports an NVIDIA card, then DirectML and
  then Vulkan for every other card, and the processor when nothing is present. A
  build compiled without a backend names that in the reason instead of asking.
- The sidecar maps the request per recogniser: `sherpa-onnx` providers for
  parakeet, the `WhisperModel` device for whisper. A backend the recogniser has
  no provider for never reaches a model, and a provider that does not open falls
  back to the processor with one line on the error stream, keeping the words
  coming.
- Features `gpu-cuda`, `gpu-directml`, `gpu-vulkan` and `gpu` gate what a build
  may ask for. The default build asks for nothing and says so in the reason.
- `parlo doctor` prints the same choice and its reason beside the synthesis
  devices.
- The reference's remapping of consumer Radeon parts onto an architecture its
  build ships is not copied: there is no ROCm build here to justify it, and
  DirectML is the Windows answer for those cards.

## Open questions

- The first engine that really runs on a GPU has to prove the fallback: start
  on the chosen device, fall back to the processor when the model fails to
  load, and record why. That belongs with the engine in P2.
- Whether the Vulkan loader alone is worth a line in the doctor. It is a
  runtime, not a card, so for now it is only named when nothing else is.
## Our capture, 4 December 2026

- One microphone is chosen for the whole app (`microphone` in the config,
  `parlo config --microphone`, the Microphone settings panel), and one profile
  can name its own in `input` (`POST /profiles`), so a headset for the chat
  window and the built in array elsewhere is one line each. Empty means the
  system default, and `Default` or `auto` also clear it.
- The name is trimmed, capped at 120 characters and refuses control
  characters, so a paste cannot put a newline into the config. A wrong name
  costs nothing: the island looks the name up in `enumerateDevices`, and when
  it is not there it says so in one sentence and uses the default, which is
  what happens when AirPods go back in their case.
- `always_on` (config, `parlo config --always-on on|off`, the "Always
  listening" box) opens the microphone when the island loads and keeps one
  streaming session open instead of one session per press. The engine closes
  each utterance with the VAD it already runs for `/listen/stream`, and the
  island writes the finished text and keeps going.
- Sleep and a closing lid look the same from the page: the audio callback
  stops. A watchdog notices 2.5 s without audio while listening, sends the
  audio it has, calls `/listen/stream-end` so the in-flight utterance is
  finished rather than dropped, stops the tracks, says in one sentence that
  the computer slept, and opens the microphone again by the same name.

## What was proven here, and what was not

Proven by tests: the config defaults (`always_on` off, no microphone), a JSON
round trip that keeps `microphone` and `always_on`, a profile that keeps
`input`, the name check (trimmed, `Default` and `auto` clear it, 121
characters and a tab are refused), and the `intelligence` guards that already
existed.

Proven on a running server: `GET /settings` answered `microphone: ''` and
`always_on: false`, `POST /settings` with a name and `true` was read back on
the next `GET`, a name with a tab was refused with 400 and the sentence "that
microphone name has characters Parlo cannot use", and `POST /profiles` stored
`input: Headset Mic` and returned it.

Not physically exercised, so not claimed: real AirPods, a real headset and a
real lid close on this machine. The browser code that resolves the device and
the watchdog that flushes on a sleep were written and syntax checked, but no
browser session was run here, so the first hardware pass still has to watch
that the island reopens the right device after a sleep and prints the sentence
when a device disappears. That is the one check a person with the hardware has
to do.

