# Threat model

An initial model, written against the code as it is, not as it might be. It names what is protected, who could reach it, what the code already enforces, and what it does not.

## What this protects

- **The microphone and the machine's audio.** Captured on the machine, processed there, written there, and never uploaded.
- **The local API.** Anything that can reach `127.0.0.1` on the port the server chose.
- **The models and the binary.** Both are replaced from files downloaded over the network, so a wrong archive is code execution on the next start.
- **The session token.** It is the only thing standing between a local request and the translation and update endpoints.

## Who could attack, and how

- **A web page in the user's browser.** It can address `127.0.0.1` on any port, so it can send requests to the local server whether or not the user meant it to.
- **Another process running as the same user.** It can read the process command line, the terminal output and files such as `parlo.previous`.
- **A compromised release.** `parlo update` downloads an archive and replaces the running binary with it, so whoever controls the release feed controls the next start.
- **A hostile model download.** The recogniser and voice files come from a remote host and are loaded by a Python process with the user's rights.
- **A corrupted audio file.** `parlo translate` reads a file the user picked, and the API reads a body the caller sent.

## What is in place

- The default listener binds to `127.0.0.1`. Network sharing and the separate TLS server are opt-in and can listen on the network.
- Every route requires the token, sent as `Authorization: Bearer` or `x-parlo-token`, except the static pages, `/health` and `/.well-known/parlo`; local mode enforces the token too, and the share listener requires its PIN. Tokens are compared with a constant-time comparison that does not return early on the first different byte (`serve::authorised`, `serve::constant_time_eq`). Eight wrong tokens in a minute lock the local and remote listeners for one minute.
- The standalone server and WebSocket tickets use random tokens from the Rustls cryptographic provider. The app generates a separate token from the operating system random source at startup, passes it to the server in its environment and includes it in the page URL. The standalone server prints its token; the app-managed server does not print it to the engine log.
- Requests are bounded: 16 KiB of headers, 20 MiB of body, 10 second read timeout and 30 second write timeout per connection (`serve::MAX_HEAD`, `serve::MAX_BODY`).
- Audio is validated before use: RIFF/WAVE header, PCM16 only, chunk sizes checked against the buffer, even data length (`parlo_core::wav::read_pcm16`), and the API additionally requires 16 kHz mono.
- JSON bodies are escaped before they are written, including control characters (`serve::json_string`), so a Windows path or a tab in an error message cannot break the response.
- The page talks to two places only: the local server, and `https://api.github.com/repos/PedroNascimento09/Parlo/releases/latest` for the update check. It loads no font, script or image from anywhere else. The local server sends a Content-Security-Policy on every response and allows only the inline styles, data images, blob audio and blob audio worklets the interface uses.
- There is no telemetry and no analytics. The release feed, the archive download, the archive SHA-256 check and the archive unpack use Rust code; no platform archive tool runs. Audio is not part of any request except the loopback one that translates it.
- Model downloads are verified. `setup_models.py` asks the Hugging Face API for the sha256 it publishes for every file, streams the download into a `.part` file while hashing it, compares the size as well, and only renames it into place when both match. A mismatch deletes the part file and stops the install. When the metadata call itself fails, it warns once and falls back to the size check, so an offline-ish install still works.

## What is not in place yet

- **Network sharing uses a self-signed certificate.** The share listener speaks HTTPS with a self-signed certificate generated on first use and kept with private permissions in the data folder, so the traffic is encrypted, but clients must trust that certificate or accept a browser warning. The PIN is exactly eight digits; eight wrong PINs in a minute lock the share port for one minute, and the share listener serves only pages, translation, speech, live audio and the OpenAI compatible routes, never settings, history, files, models or updates.
- **Release checksums are not signatures.** The updater checks the archive against `SHA256SUMS.txt` from the selected release before extraction. Someone who can replace both files can still supply a malicious update; the Windows builds are unsigned unless a signing certificate is configured.
- **The model integrity check trusts the transport and the API.** The sha256 comes from the same host over HTTPS, so an attacker who can lie about the file can usually lie about the digest too. It catches a corrupted or truncated download, a mirror serving the wrong bytes, and a file replaced on disk; it does not catch a compromised Hugging Face account. A digest pinned in the repository, published with each release, would close that gap.
- **Page and API share one origin.** The interface is served by the same server as the API, so there is no browser-enforced separation between them.
- **No request rate limit.** Wrong token and PIN attempts lock for one minute after eight failures, but nothing limits repeated translation or dictation requests from an already authenticated client.
- **The token lives in a URL.** It appears in the browser address bar, in history, and in anything that logs URLs. It is not rotated, and every start of `parlo app` produces a new one only because the process restarts.
- **The sidecar trusts the Python on disk.** `SidecarEngine::spawn` runs `serve.py` with the interpreter it finds (`PARLO_PYTHON`, then `.venv`, then `python`), so a modified script or a shadowed interpreter runs with the user's rights.
- **Rollback is manual.** The updater copies the previous payload to `parlo.previous` before replacing it, and `parlo update --rollback` restores that copy. It does not detect by itself that the new version failed to start.

## What you can do

- Keep the token to yourself: do not paste the app URL into a chat, a screenshot or an issue.
- Close the terminal, or stop the process, when you are done. The server does not outlive your session by design.
- Refuse an update you did not expect, and check the version and notes in the banner before pressing **Install update**.
- Point `PARLO_PYTHON` at an interpreter you trust if the machine has several.
- Treat the repository and the release page as the source of truth: anything claiming to be a Parlo build from somewhere else is not one.

## Reporting a problem

Follow [SECURITY.md](../SECURITY.md): private GitHub security advisories, never a public issue, with what the issue allows, the version or commit, the smallest reproduction, and your operating system. Acknowledgement within 72 hours, assessment within 7 days.
