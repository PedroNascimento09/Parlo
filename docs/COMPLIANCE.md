# Compliance checklist

Internal record of what Parlo verifies before a release. It is not legal advice and does not claim legal compliance; it separates what is verified, what is pending, and what needs interpretation. The project is personal, free, open source and non-commercial, which reduces exposure but does not remove obligations.

Status legend: **verified** means the evidence exists in the repository; **pending** means the work is known and not done; **interpretation** means the answer depends on a legal reading that documentation alone does not settle.

## 1. Licences and attribution

| Item | Requirement | Evidence | Status |
|---|---|---|---|
| Original code | AGPL-3.0-only text | `LICENSE`, `NOTICE` | verified |
| Releases up to v0.1.7 | MIT text preserved, no retroactive change | `licenses/MIT-Parlo-0.1.x.txt` | verified |
| Third-party components | Notices and attribution | `THIRD_PARTY_NOTICES.md` | verified |
| Dependency inventory | Machine-readable SBOM per release | CycloneDX artefact in `release.yml` | verified |
| Licence gate | Build fails on missing, denied or unpinned licence | `tools/licenses.py`, `tools/license-policy.json` | verified |
| Per-module index | Code, weights and voice licences separated | `LICENSES.md`, `docs/MODEL_LICENSES.md` | verified |
| Model artefacts | Licence, hash and state per checkpoint | `catalog/models.json` | verified, one artefact pending |
| OPUS-MT packages | Licence of the packaged translation data | `catalog/models.json` and `parlo.json` in each install | verified: CC BY 4.0 declared by the package, attribution recorded |
| Copyleft boundary | No GPL or AGPL code inside the core | `engines/tts-piper` external adapter only | verified |
| Combined-work question | Whether shipping a GPL adapter beside the core creates a combined work | analysis in plan section 80 | interpretation |

## 2. Voices and consent

| Item | Requirement | Evidence | Status |
|---|---|---|---|
| Consent screens before creation | Explanation of cloning, storage, purpose, deletion | `docs/CLONING.md`, the Cloning tab | verified: the tab explains the sample, the storage and the deletion before a voice is added |
| Consent before profile creation | Explicit declaration with purpose and scope | `crates/parlo-cli/src/voice.rs`, `POST /voice/consent` | verified: a third-party profile is refused without the permission, and the spoken permission stays beside the sample |
| Declared origin | Own voice or authorised third-party voice, recorded per profile | `crates/parlo-cli/src/voice.rs` (`consent.origin`) | verified |
| Contextual notices | Seven defined moments, no needless repetition | plan section 5.5 | pending: not implemented |
| Revocation | Future use revoked and profile deleted with derived data | `POST /voice/revoke`, `POST /voice/delete` | verified: a revoked profile is refused by name |
| Consent record | Local, dated, tied to profile and notice version | `voice.rs`, `POST /voice/consent`, `POST /voice/consent/play` | verified: the date and the clip stay with the profile |
| Third-party voices | Authorisation required, deception forbidden | `ACCEPTABLE_USE.md`, `docs/CLONING.md` | verified as policy and as a server refusal |
| Deletion | Sample, embeddings, prompts and caches removed together | `POST /voice/delete`, `parlo voice forget` | verified: the profile and its recording go together |
| Bundled voices | No third-party voice profiles shipped | repository contains none | verified |
| Example audio in docs | Only synthetic or author's own | repository contains none | verified |

## 3. Privacy and data protection

| Item | Requirement | Evidence | Status |
|---|---|---|---|
| Local by default | No audio, transcript or profile leaves the device | `docs/PRIVACY.md` | verified |
| Telemetry | None, with no opt-in path that collects by default | code and docs | verified |
| Network calls | Only the release and catalogue check, carrying no content or identifiers | plan sections 37 and 46 | verified for updates, pending for catalogue client |
| Retention | User-controlled, deletable per artefact | `GET/POST /retention`, Settings > Data | verified |
| Meeting sound | A live call keeps one mixed recording beside uploaded recordings; old meetings may keep one clip per line; all stay on this computer and leave with the meeting | `POST /meeting/track`, `POST /meeting/audio`, `GET /meetings/<id>/audio`, `GET /meeting/clip/` | verified: the recording and clips leave with the meeting |
| Voice representations | Treated as personal data; biometric qualification depends on purpose | plan section 38 | interpretation |
| Training | No use of user audio for training | docs and code | verified |

## 4. European AI Act, Article 50

Transparency duties apply from 2 August 2026. The project documents them and does not assume that being open source removes them.

| Item | Who it applies to | What Parlo does | Status |
|---|---|---|---|
| Inform that output is synthetic | Provider | The interface labels a generated take, and the WAV carries the sentence in its metadata | verified for WAV; the compressed exports are not written yet |
| Machine-readable marking | Provider of generative systems | `crates/parlo-cli/src/narration.rs` writes `synthetic narration; engine=…; voice=…; language=…` | verified for WAV, pending for MP3 and other containers |
| Deepfake disclosure | Deployer who publishes the content | Warning and reminder at export | interpretation: exact form for each medium |
| Watermarking | Provider, where technically available | Only when the engine offers it, verified, never simulated | pending: Chatterbox ships a watermarker, and Parlo does not call it yet |
| Provenance metadata | Provider of generative systems | Engine, voice, language and date written into the WAV | verified for WAV, pending for the compressed exports |
| Limitations disclosure | Provider | Documented per mode and language | verified |

## 5. Distribution

| Item | Requirement | Evidence | Status |
|---|---|---|---|
| Installer without weights | Model files never inside release archives | `release.yml`, plan section 45 | verified |
| Release hashes | SHA-256 published per artefact | release workflow | verified |
| Windows signing | Authenticode not available | documented limitation | pending: no certificate; see [Windows code-signing reality](WINDOWS_SIGNING_REALITY.md) and [Code signing policy](CODE_SIGNING_POLICY.md) |
| Manifest signing | Ed25519, public key in the application | plan section 53 | pending: not implemented |
| Downloads | Explicit consent, provenance and integrity checked | plan section 46 | verified as rule, pending as code |

## 6. Review before each release

- Run the licence gate, the notices generator and the index check; all three must pass.
- Confirm no new dependency entered without a licence in the allow list for its scope.
- Confirm no weights, voices or private audio entered the repository or the archive.
- Confirm the installer size is within 100 MB, or record the deviation and its cause.
- Confirm the catalogue is signed and the client rejects an unsigned manifest.
- Confirm every model listed as installable has licence, hash and state.
- Confirm privacy documentation matches the behaviour actually shipped.
- Confirm no voice profile can be created without a recorded consent and a declared origin.
- Confirm every exported synthetic audio carries provenance metadata, or says why it does not.
- Confirm no document claims watermarking or detection that the shipped engines do not provide.
- Record new risks or interpretation questions here instead of in a release note.

## 7. When to seek advice

Only when a concrete and material question cannot be answered from the official licence text, the applicable documentation or reasonable technical analysis. Current candidates: distributing a GPL adapter in the same download as the core, the disclosure form required for generated speech, and the biometric qualification of voice embeddings for a specific feature. None of them blocks development; each is recorded above with the reasoning that exists today.
