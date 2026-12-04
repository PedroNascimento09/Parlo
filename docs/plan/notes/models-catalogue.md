# A catalogue with hashes, and who enforces them

D1 asked for one offline table of the weights Parlo installs — url, size,
sha256, quantisation, licence, metric — that `parlo models verify` recomputes
and that the installer uses, so a wrong download is refused instead of loaded.

## What already existed before this pass

- `catalog/manifests/*.json`, 28 manifests, each with `id`, `task`, `url`,
  `license`, `resources.quantization` and a `files` list. 70 of those file
  entries carried a `sha256` and a `bytes`, taken from the publisher the day the
  model was added; the rest carried only a name.
- `engines/cascade/scripts/setup_models.py` verified while downloading: it
  streams to a `.part`, hashes as it writes, compares with the published digest
  and the published length, and on a mismatch it deletes the `.part` and exits
  with "does not match the digest the server published; nothing was installed".
  The tests for both the accepted and the refused path existed: a matching file
  is installed, a wrong digest installs nothing, a short transfer keeps its
  bytes for the next attempt and installs nothing.
- `parlo models verify` hashed what was on disk and compared it with a receipt
  it wrote itself. That receipt catches a truncated file or a swapped weight
  after the fact, but the first run has nothing to compare against, so it was a
  record, not a verdict.
- The digest the installer enforced came from the network: Hugging Face's LFS
  `oid` in the tree listing, or an inline tuple in the script. Two places, both
  written by hand, neither checked against the manifests.

## What this pass added

1. `scripts/catalog_hashes.py` reads every manifest and writes
   `catalog/hashes.json`: 67 file names, 70 pins, each pin a
   `sha256`/`bytes`/`manifest` triple. A name can carry more than one pin,
   because `pytorch_model.bin` is published by two different repositories with
   different contents. `--check` fails when the file is stale, and a test runs
   that check, so a release cannot drift from its pins.
2. `crates/parlo-cli/src/models/catalog.rs` embeds that file with
   `include_str!`, so the binary carries its own truth and needs no network to
   answer. `verdict(name, sha256, bytes)` says `Ok`, or names what the
   catalogue expected, or says nothing when the build pins nothing under that
   name.
3. `parlo models verify` now asks the catalogue first, for every file on disk.
   A file whose digest or length disagrees is **removed** and the command fails
   with "the weights on disk are not the ones the catalogue pins", naming the
   file and what the manifest said. The receipt comparison still runs after
   that, so a change the catalogue cannot see (a file no manifest names) still
   shows up. The success line says how many files were checked against the
   catalogue.
4. The installer takes a pin from the catalogue when the script has none:
   `known(name, digest, size)` returns the published digest when one was given,
   the catalogue's single pin when it was not, and nothing when the catalogue
   has two candidates for the name. `install_kokoro` and `install_chatterbox`
   go through it, so those downloads are now checked against the manifests
   rather than against a tuple that could rot.

## Proven by test

- `catalog::tests` — the shipped catalogue is non-empty, every pin is 64 hex
  characters with a positive length and a manifest id, a pinned file passes, a
  digest or a length that disagrees is refused, an unpinned name is silent, and
  `reject` removes the file and says so.
- `CatalogueTest` in the Python suite — `catalog/hashes.json` is current, every
  manifest digest appears in it with the same length and manifest id, the
  installer takes a pinned digest from the catalogue when it has none
  (`kokoro-v1.0.onnx`), an unpinned name keeps the published digest, and a
  download whose bytes do not match a catalogue pin exits with "digest" and
  leaves neither the target nor a `.part`.
- Existing download tests still pass: a matching download installs, a wrong
  digest installs nothing, a short transfer leaves no usable file.

## What still needs a person, or a network

- No real multi-gigabyte download was run in this pass. The download code paths
  were exercised against small local files, which is what the tests do; the
  happy path over the network for a catalogue entry is the same code, but it was
  not re-run here.
- `parlo models verify` was exercised on temporary files in tests, not on a
  folder full of real weights, because this machine has no model folder.
  A person with an install can run `parlo models verify` and should see
  "exactly as recorded, N against the catalogue"; if a pinned file disagrees,
  it is deleted, which is intended but worth seeing once by hand.
- Pins exist for 70 of the files the manifests name. The rest carry no digest
  from their publisher, so they are installed on length alone and reported as
  unpinned by the count in the verify line.
