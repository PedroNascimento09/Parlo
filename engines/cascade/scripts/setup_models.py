# SPDX-License-Identifier: AGPL-3.0-only
import argparse
import hashlib
import os
import json
import sys
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from parlo_cascade.models import models_dir

MODELS = models_dir()
API = "https://huggingface.co/api/models"
CHUNK = 1024 * 1024
PARAKEET_REPO = "csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8"
VOICE_REPO = "rhasspy/piper-voices"
VOICES = {
    "pt_BR-faber-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/pt/pt_BR/faber/medium/pt_BR-faber-medium.onnx",
        "pt/pt_BR/faber/medium/pt_BR-faber-medium.onnx",
    ),
    "en_US-lessac-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/lessac/medium/en_US-lessac-medium.onnx",
        "en/en_US/lessac/medium/en_US-lessac-medium.onnx",
    ),
    "pt_PT-tugão-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/pt/pt_PT/tug%C3%A3o/medium/pt_PT-tug%C3%A3o-medium.onnx",
        "pt/pt_PT/tugão/medium/pt_PT-tugão-medium.onnx",
    ),
    "de_DE-thorsten-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/de/de_DE/thorsten/medium/de_DE-thorsten-medium.onnx",
        "de/de_DE/thorsten/medium/de_DE-thorsten-medium.onnx",
    ),
    "fr_FR-siwis-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/fr/fr_FR/siwis/medium/fr_FR-siwis-medium.onnx",
        "fr/fr_FR/siwis/medium/fr_FR-siwis-medium.onnx",
    ),
    "es_ES-davefx-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/es/es_ES/davefx/medium/es_ES-davefx-medium.onnx",
        "es/es_ES/davefx/medium/es_ES-davefx-medium.onnx",
    ),
    "it_IT-paola-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/it/it_IT/paola/medium/it_IT-paola-medium.onnx",
        "it/it_IT/paola/medium/it_IT-paola-medium.onnx",
    ),
    "nl_NL-mls-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/nl/nl_NL/mls/medium/nl_NL-mls-medium.onnx",
        "nl/nl_NL/mls/medium/nl_NL-mls-medium.onnx",
    ),
    "ru_RU-irina-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/ru/ru_RU/irina/medium/ru_RU-irina-medium.onnx",
        "ru/ru_RU/irina/medium/ru_RU-irina-medium.onnx",
    ),
    "pl_PL-gosia-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/pl/pl_PL/gosia/medium/pl_PL-gosia-medium.onnx",
        "pl/pl_PL/gosia/medium/pl_PL-gosia-medium.onnx",
    ),
    "sv_SE-lisa-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/sv/sv_SE/lisa/medium/sv_SE-lisa-medium.onnx",
        "sv/sv_SE/lisa/medium/sv_SE-lisa-medium.onnx",
    ),
    "cs_CZ-jirka-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/cs/cs_CZ/jirka/medium/cs_CZ-jirka-medium.onnx",
        "cs/cs_CZ/jirka/medium/cs_CZ-jirka-medium.onnx",
    ),
    "da_DK-talesyntese-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/da/da_DK/talesyntese/medium/da_DK-talesyntese-medium.onnx",
        "da/da_DK/talesyntese/medium/da_DK-talesyntese-medium.onnx",
    ),
    "fi_FI-harri-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/fi/fi_FI/harri/medium/fi_FI-harri-medium.onnx",
        "fi/fi_FI/harri/medium/fi_FI-harri-medium.onnx",
    ),
    "el_GR-joy-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/el/el_GR/joy/medium/el_GR-joy-medium.onnx",
        "el/el_GR/joy/medium/el_GR-joy-medium.onnx",
    ),
    "ro_RO-mihai-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/ro/ro_RO/mihai/medium/ro_RO-mihai-medium.onnx",
        "ro/ro_RO/mihai/medium/ro_RO-mihai-medium.onnx",
    ),
    "hu_HU-anna-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/hu/hu_HU/anna/medium/hu_HU-anna-medium.onnx",
        "hu/hu_HU/anna/medium/hu_HU-anna-medium.onnx",
    ),
    "tr_TR-dfki-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/tr/tr_TR/dfki/medium/tr_TR-dfki-medium.onnx",
        "tr/tr_TR/dfki/medium/tr_TR-dfki-medium.onnx",
    ),
    "uk_UA-tetiana-high": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/uk/uk_UA/tetiana/high/uk_UA-tetiana-high.onnx",
        "uk/uk_UA/tetiana/high/uk_UA-tetiana-high.onnx",
    ),
    "ca_ES-upc_ona-medium": (
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/ca/ca_ES/upc_ona/medium/ca_ES-upc_ona-medium.onnx",
        "ca/ca_ES/upc_ona/medium/ca_ES-upc_ona-medium.onnx",
    ),
}

DEFAULT_VOICES = ("pt_PT-tugão-medium", "en_US-lessac-medium")
OPTIONAL_VOICES = {"pt_br": ("pt_BR-faber-medium",)}
PAIR_UNITS = (
    ("mt-pt-en", "pt", "en"),
    ("mt-en-pt", "en", "pt"),
    ("mt-pt-es", "pt", "es"),
    ("mt-es-pt", "es", "pt"),
    ("mt-pt-fr", "pt", "fr"),
    ("mt-fr-pt", "fr", "pt"),
    ("mt-pt-it", "pt", "it"),
    ("mt-pt-nl", "pt", "nl"),
    ("mt-pt-ru", "pt", "ru"),
    ("mt-en-es", "en", "es"),
    ("mt-en-fr", "en", "fr"),
    ("mt-en-it", "en", "it"),
    ("mt-de-en", "de", "en"),
    ("mt-fr-de", "fr", "de"),
    ("mt-es-en", "es", "en"),
    ("mt-en-pl", "en", "pl"),
    ("mt-en-sv", "en", "sv"),
    ("mt-en-cs", "en", "cs"),
    ("mt-en-da", "en", "da"),
    ("mt-en-fi", "en", "fi"),
    ("mt-en-el", "en", "el"),
    ("mt-en-ro", "en", "ro"),
    ("mt-en-hu", "en", "hu"),
    ("mt-en-tr", "en", "tr"),
    ("mt-en-uk", "en", "uk"),
    ("mt-en-ca", "en", "ca"),
    ("mt-pl-en", "pl", "en"),
    ("mt-sv-en", "sv", "en"),
    ("mt-cs-en", "cs", "en"),
    ("mt-da-en", "da", "en"),
    ("mt-fi-en", "fi", "en"),
    ("mt-el-en", "el", "en"),
    ("mt-ro-en", "ro", "en"),
    ("mt-hu-en", "hu", "en"),
    ("mt-tr-en", "tr", "en"),
    ("mt-uk-en", "uk", "en"),
    ("mt-ca-en", "ca", "en"),
    ("mt-it-en", "it", "en"),
    ("mt-nl-en", "nl", "en"),
    ("mt-ru-en", "ru", "en"),
)

DIRECTIONS = (
    ("pt", "en"),
    ("en", "pt"),
    ("pt", "es"),
    ("es", "pt"),
    ("pt", "fr"),
    ("fr", "pt"),
    ("pt", "it"),
    ("pt", "nl"),
    ("pt", "ru"),
    ("en", "es"),
    ("en", "fr"),
    ("en", "it"),
    ("de", "en"),
    ("fr", "de"),
    ("es", "en"),
    ("en", "pl"),
    ("en", "sv"),
    ("en", "cs"),
    ("en", "da"),
    ("en", "fi"),
    ("en", "el"),
    ("en", "ro"),
    ("en", "hu"),
    ("en", "tr"),
    ("en", "uk"),
    ("en", "ca"),
    ("pl", "en"),
    ("sv", "en"),
    ("cs", "en"),
    ("da", "en"),
    ("fi", "en"),
    ("el", "en"),
    ("ro", "en"),
    ("hu", "en"),
    ("tr", "en"),
    ("uk", "en"),
    ("ca", "en"),
    ("it", "en"),
    ("nl", "en"),
    ("ru", "en"),
)
PARAKEET_BASE = f"https://huggingface.co/{PARAKEET_REPO}/resolve/main"
PARAKEET_FILES = ("encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt")
SPEAKER_FILE = "3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx"
SPEAKER_URL = (
    "https://github.com/k2-fsa/sherpa-onnx/releases/download/"
    "speaker-recongition-models/" + SPEAKER_FILE
)
SHERPA_BASE = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models"
SHERPA_BUNDLES = {
    "voice-sherpa-pt": (
        "vits-piper-pt_PT-tugao-medium-int8",
        "8f4c5e4a5994d0d1a2c10fb3035631add0460ea5c776f5ea40d3d6051140dbc3",
        21253211,
    ),
    "voice-sherpa-en": (
        "vits-piper-en_US-amy-low-int8",
        "93070ac9fadf512e56c46bdd0c5d2ce96b424fdc4e683d560167410bd2c4df7d",
        21099246,
    ),
}
KOKORO_BASE = "https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0"
KOKORO_FILES = (
    ("kokoro-v1.0.onnx", "7d5df8ecf7d4b1878015a32686053fd0eebe2bc377234608764cc0ef3636a6c5", 325532387),
    ("voices-v1.0.bin", "bca610b8308e8d99f32e6fe4197e7ec01679264efed0cac9140fe9c29f1fbf7d", 28214398),
)
XTTS_REPO = "coqui/XTTS-v2"
XTTS_BASE = f"https://huggingface.co/{XTTS_REPO}/resolve/main"
XTTS_FILES = (
    ("config.json", "ef262b1454dd2a77e1461b0b2cd53e19b8a7624cc131b837d36df67356bc75e8", 4368),
    ("hash.md5", "ef2e25fc4639bb81c6c5048740c1ee8268606a160548abaa2e2fe03b12278c54", 32),
    (
        "vocab.json",
        "928260878a59da8a72a2a5b7687fea29d5106137669d90945430fe17e415304a",
        361219,
    ),
    (
        "dvae.pth",
        "b29bc227d410d4991e0a8c09b858f77415013eeb9fba9650258e96095557d97a",
        210514388,
    ),
    (
        "mel_stats.pth",
        "1f69422a8a8f344c4fca2f0c6b8d41d2151d6615b7321e48e6bb15ae949b119c",
        1067,
    ),
    (
        "speakers_xtts.pth",
        "f0f6137c19a4eab0cbbe4c99b5babacf68b1746e50da90807708c10e645b943b",
        7754818,
    ),
    (
        "model.pth",
        "c7ea20001c6a0a841c77e252d8409f6a74fb423e79b3206a0771ba5989776187",
        1867929118,
    ),
)
CHATTERBOX_REPO = "ResembleAI/chatterbox"
CHATTERBOX_BASE = f"https://huggingface.co/{CHATTERBOX_REPO}/resolve/main"
CHATTERBOX_FILES = (
    ("conds.pt", "6552d70568833628ba019c6b03459e77fe71ca197d5c560cef9411bee9d87f4e", 107374),
    (
        "t3_cfg.safetensors",
        "914cb1696f47527fe8852ca8f1fe1fa63cb34f76f9c715e84e067b744dd0da81",
        2129653744,
    ),
    (
        "s3gen.safetensors",
        "2b78103c654207393955e4900aac14a12de8ef25f4b09424f1ef91941f161d4e",
        1056484620,
    ),
    ("ve.safetensors", "f0921cab452fa278bc25cd23ffd59d36f816d7dc5181dd1bef9751a7fb61f63c", 5695784),
    (
        "tokenizer.json",
        "d71e3a44eabb1784df9a68e9f95b251ecbf1a7af6a9f50835856b2ca9d8c14a5",
        25470,
    ),
)


QWEN_REPOS = (
    ("Qwen/Qwen3-TTS-12Hz-0.6B-Base", "qwen3/base"),
    ("Qwen/Qwen3-TTS-12Hz-0.6B-CustomVoice", "qwen3/custom"),
)
OMNIVOICE_REPO = "k2-fsa/OmniVoice"
OMNIVOICE_TERMS = "https://huggingface.co/k2-fsa/OmniVoice"
FISH_REPO = "fishaudio/s2-pro"
FISH_TERMS = "https://huggingface.co/fishaudio/s2-pro"


def metadata(repo: str, path: str) -> tuple[str | None, int]:
    directory = path.rsplit("/", 1)[0] if "/" in path else ""
    url = f"{API}/{repo}/tree/main/{directory}" if directory else f"{API}/{repo}/tree/main"
    with urllib.request.urlopen(url, timeout=30) as response:
        entries = json.load(response)
    for entry in entries:
        if entry.get("type") != "file" or entry.get("path") != path:
            continue
        lfs = entry.get("lfs") or {}
        digest = lfs.get("oid")
        size = int(lfs.get("size") or entry.get("size") or 0)
        return (digest, size)
    raise LookupError(f"{repo} does not publish {path}")


def expected(repo: str, path: str, target: Path) -> tuple[str | None, int | None]:
    try:
        digest, size = metadata(repo, path)
    except Exception as error:
        print(f"warning   cannot read the published digest of {target.name}: {error}", file=sys.stderr)
        return (None, None)
    return (digest, size)


PROGRESS = MODELS / ".setup-progress.json"


def size_words(count: float) -> str:
    for unit in ("B", "KB", "MB", "GB"):
        if count < 1024 or unit == "GB":
            return f"{count:.1f} {unit}" if unit != "B" else f"{int(count)} B"
        count /= 1024
    return f"{count:.1f} GB"


def progress(target: Path, written: int, size: int | None, done: bool = False) -> None:
    """Show the bytes moving, and leave the same numbers where the window reads them."""
    share = f"{written * 100 / size:.0f}%" if size else size_words(written)
    total = f" of {size_words(size)}" if size else ""
    print(f"download  {target.name} {share}{total}", flush=True)
    try:
        PROGRESS.write_text(
            json.dumps(
                {
                    "file": target.name,
                    "written": written,
                    "total": size or 0,
                    "done": done,
                    "at": int(time.time()),
                }
            ),
            encoding="utf-8",
        )
    except OSError:
        pass


def download(url: str, target: Path, sha256: str | None = None, size: int | None = None) -> None:
    if target.exists() and target.stat().st_size > 0:
        if size is None or target.stat().st_size == size:
            print(f"present   {target.name}")
            return
        print(f"repairing {target.name}, {target.stat().st_size} bytes is not the published {size}")
    target.parent.mkdir(parents=True, exist_ok=True)
    part = target.with_suffix(target.suffix + ".part")
    held = part.stat().st_size if part.exists() else 0
    if size is not None and held > size:
        part.unlink()
        held = 0
    if held and size is not None and held == size:
        print(f"checking  {target.name}, every byte is already here")
        verify(part, target, held, sha256, size)
        return
    print(f"download  {target.name}" + (f", resuming at {held} bytes" if held else ""))
    digest = hashlib.sha256()
    if held:
        with part.open("rb") as existing:
            for block in iter(lambda: existing.read(CHUNK), b""):
                digest.update(block)
    headers = {"Range": f"bytes={held}-"} if held else {}
    written = held
    try:
        request = urllib.request.Request(url, headers=headers)
        with urllib.request.urlopen(request, timeout=60) as response:
            resumed = held > 0 and getattr(response, "status", None) == 206
            if held and not resumed:
                written = 0
                digest = hashlib.sha256()
            last = 0.0
            with part.open("ab" if resumed else "wb") as sink:
                while True:
                    block = response.read(CHUNK)
                    if not block:
                        break
                    digest.update(block)
                    sink.write(block)
                    written += len(block)
                    now = time.monotonic()
                    if now - last >= 2.0 or (size is not None and written == size):
                        last = now
                        progress(target, written, size)
        if size is not None and written != size:
            print(f"kept      {written} bytes in {part.name}, run again to resume")
            raise SystemExit(
                f"{target.name} stopped at {written} bytes of the {size} published; "
                "nothing was installed, run again to pick up where it stopped"
            )
        verify(part, target, written, sha256, size)
        progress(target, written, size, done=True)
    except SystemExit:
        raise
    except BaseException:
        if written:
            print(f"kept      {written} bytes in {part.name}, run again to resume")
        raise


def verify(part: Path, target: Path, written: int, sha256: str | None, size: int | None) -> None:
    if sha256 is not None:
        digest = hashlib.sha256()
        with part.open("rb") as held:
            for block in iter(lambda: held.read(CHUNK), b""):
                digest.update(block)
        if digest.hexdigest() != sha256:
            part.unlink(missing_ok=True)
            raise SystemExit(
                f"{target.name} does not match the digest the server published; "
                "nothing was installed, run again"
            )
    if size is not None and written != size:
        raise SystemExit(
            f"{target.name} arrived with {written} bytes, the server published {size}; "
            "nothing was installed, run again"
        )
    part.replace(target)


STREAM_BASE = "https://huggingface.co/csukuangfj/sherpa-onnx-streaming-zipformer"

STREAM_FILES = {
    "stream-en": (
        "en",
        f"{STREAM_BASE}-en-2023-06-26/resolve/main",
        (
            (
                "encoder-epoch-99-avg-1-chunk-16-left-128.int8.onnx",
                "encoder.int8.onnx",
                "563fde436d16cf7607cf408cd6b30909819d03162652ef389c2450ced3f45ac1",
                71083163,
            ),
            (
                "decoder-epoch-99-avg-1-chunk-16-left-128.int8.onnx",
                "decoder.int8.onnx",
                "98da299f471e38bb4e1a8df579b8cc9122d6039576a77e357b3c60f17dd83b02",
                1307236,
            ),
            (
                "joiner-epoch-99-avg-1-chunk-16-left-128.int8.onnx",
                "joiner.int8.onnx",
                "d944208d660d67c8d72cd2acaeac971fa5ceb8c80e76c1968148846fedd6e297",
                259335,
            ),
            (
                "tokens.txt",
                "tokens.txt",
                "49e3c2646595fd907228b3c6787069658f67b17377c60aeb8619c4551b2316fb",
                5048,
            ),
        ),
    ),
    "stream-zh-en": (
        "zh-en",
        f"{STREAM_BASE}-bilingual-zh-en-2023-02-20/resolve/main",
        (
            (
                "encoder-epoch-99-avg-1.int8.onnx",
                "encoder.int8.onnx",
                "8fa764187a261844f859d7143ebaa563af5d10adfece4c18a8f414c88cba2a9b",
                181895032,
            ),
            (
                "decoder-epoch-99-avg-1.int8.onnx",
                "decoder.int8.onnx",
                "1a70c593d71e53f023f5f55b0b4cfff5055abb786ee3992e5f63dc2e273cc4fa",
                13091040,
            ),
            (
                "joiner-epoch-99-avg-1.int8.onnx",
                "joiner.int8.onnx",
                "1ed689c5ed19dbaa725d9d191bb4822b5f4855a39e1ffd28cbc1f340d25b2ee0",
                3228404,
            ),
            (
                "tokens.txt",
                "tokens.txt",
                "a8e0e4ec53810e433789b54a5c0134a7eaa2ffca595a6334d54c00da858841d3",
                56317,
            ),
        ),
    ),
}


def install_stream(units) -> None:
    from_mirror = bool(os.environ.get("PARLO_MODELS_SOURCE", "").strip())
    for unit in units:
        folder, base, files = STREAM_FILES[unit]
        for remote, local, digest, size in files:
            download(
                mirrored(f"{base}/{remote}"),
                MODELS / "stream" / folder / local,
                None if from_mirror else digest,
                None if from_mirror else size,
            )
        print(f"installed {unit} in {MODELS / 'stream' / folder}")


def install_voices(names=None) -> None:
    for name in DEFAULT_VOICES if names is None else names:
        url, path = VOICES[name]
        files = (
            (path, f"{name}.onnx", url),
            (path + ".json", f"{name}.onnx.json", url + ".json"),
        )
        for remote, local, source in files:
            target = MODELS / local
            digest, size = expected(VOICE_REPO, remote, target)
            download(source, target, digest, size)


def install_parakeet() -> None:
    for name in PARAKEET_FILES:
        target = MODELS / "parakeet" / name
        digest, size = expected(PARAKEET_REPO, name, target)
        download(f"{PARAKEET_BASE}/{name}", target, digest, size)


def install_speakers() -> None:
    download(SPEAKER_URL, MODELS / SPEAKER_FILE)


PINNED = Path(__file__).resolve().parents[3] / "catalog" / "hashes.json"


def pinned(name: str) -> list[tuple[str, int]]:
    """Every digest the catalogue pins for this file name."""
    try:
        table = json.loads(PINNED.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return []
    return [
        (pin["sha256"], int(pin["bytes"]))
        for pin in (table.get("files") or {}).get(name, [])
    ]


def known(name: str, digest: str | None, size: int | None) -> tuple[str | None, int | None]:
    """What to enforce: the published digest when one was given, and the
    catalogue's pin when this file has no published one, so a download is never
    accepted on the network's word alone when the build already knows better."""
    if digest is not None:
        return (digest, size)
    pins = pinned(name)
    return pins[0] if len(pins) == 1 else (None, size)


def install_kokoro() -> None:
    for name, digest, size in KOKORO_FILES:
        digest, size = known(name, digest, size)
        download(f"{KOKORO_BASE}/{name}", MODELS / name, digest, size)


def repo_files(repo: str) -> list:
    url = f"{API}/{repo}/tree/main?recursive=true"
    with urllib.request.urlopen(url, timeout=30) as response:
        entries = json.load(response)
    files = []
    for entry in entries:
        if entry.get("type") != "file":
            continue
        lfs = entry.get("lfs") or {}
        files.append(
            (
                entry["path"],
                lfs.get("oid"),
                int(lfs.get("size") or entry.get("size") or 0),
            )
        )
    return files


def install_repo(repo: str, target: Path) -> None:
    for path, digest, size in repo_files(repo):
        download(
            mirrored(f"https://huggingface.co/{repo}/resolve/main/{path}"),
            target / path,
            digest,
            size or None,
        )


def gated(name: str, terms: str, accept: bool) -> None:
    if accept:
        return
    raise SystemExit(
        f"the {name} weights may not be used commercially and are never shipped with Parlo. "
        f"Accepting does not make commercial use allowed, and the responsibility for the use is yours. "
        f"Read {terms} and run again with --accept-non-commercial."
    )


def install_qwen() -> None:
    for repo, folder in QWEN_REPOS:
        install_repo(repo, MODELS / folder)


def install_omnivoice(accept: bool) -> None:
    gated("OmniVoice", OMNIVOICE_TERMS, accept)
    install_repo(OMNIVOICE_REPO, MODELS / "omnivoice")


def install_fish(accept: bool) -> None:
    gated("Fish S2-Pro", FISH_TERMS, accept)
    install_repo(FISH_REPO, MODELS / "fish")


def install_chatterbox() -> None:
    for name, digest, size in CHATTERBOX_FILES:
        digest, size = known(name, digest, size)
        download(
            f"{CHATTERBOX_BASE}/{name}?download=true",
            MODELS / "chatterbox" / name,
            digest,
            size,
        )


def mirrored(url: str) -> str:
    """Where a file is fetched from: the published source, or a local mirror.

    PARLO_MODELS_SOURCE exists for the tests, which need a download they can stop
    and resume without gigabytes of weights; with it set the published digest is
    not checked, because the bytes are not the published ones.
    """
    base = os.environ.get("PARLO_MODELS_SOURCE", "").strip().rstrip("/")
    return f"{base}/{url.rsplit('/', 1)[-1]}" if base else url


def install_xtts(accept: bool) -> None:
    if not accept:
        raise SystemExit(
            "the xtts weights are CPML: non commercial use only, and the output carries the "
            "same limit. Read https://coqui.ai/cpml and run again with --accept-non-commercial."
        )
    from_mirror = bool(os.environ.get("PARLO_MODELS_SOURCE", "").strip())
    if from_mirror:
        print("the weights come from PARLO_MODELS_SOURCE, so the published digests are not checked")
    for name, digest, size in XTTS_FILES:
        download(
            mirrored(f"{XTTS_BASE}/{name}"),
            MODELS / "xtts" / name,
            None if from_mirror else digest,
            None if from_mirror else size,
        )


def install_sherpa(units) -> None:
    import tarfile

    for unit in units:
        bundle, digest, size = SHERPA_BUNDLES[unit]
        target = MODELS / "sherpa" / bundle
        if any(target.glob("*.onnx")):
            print(f"present   {bundle}")
            continue
        archive = MODELS / "sherpa" / f"{bundle}.tar.bz2"
        download(f"{SHERPA_BASE}/{bundle}.tar.bz2", archive, digest, size)
        with tarfile.open(archive) as handle:
            handle.extractall(MODELS / "sherpa", filter="data")
        archive.unlink()
        print(f"unpacked  {bundle}")


def install_pack(source: str, target: str) -> None:
    from parlo_cascade import packs

    try:
        installed = packs.install(source, target)
    except packs.PackError as error:
        raise SystemExit(f"cannot install the {source}->{target} package: {error}")
    print(f"installed {source}->{target} in {installed}")


def warm_whisper(size: str) -> None:
    from faster_whisper import WhisperModel

    WhisperModel(size, device="cpu", compute_type="int8")
    print(f"whisper   {size} cached")


def warm_translation(source: str, target: str) -> None:
    from parlo_cascade import mt

    translator = mt.from_environment(source, target)
    if translator is None:
        raise SystemExit(f"no translation package installed for {source}->{target}")
    translator("Hello, this is a test.")
    print(f"cached    sentence model for {source}->{target}")


UNITS = (
    "parakeet",
    "voice-pt",
    "voice-br",
    "voice-en",
    "voice-de",
    "voice-fr",
    "voice-es",
    "voice-it",
    "voice-nl",
    "voice-ru",
    "voice-pl",
    "voice-sv",
    "voice-cs",
    "voice-da",
    "voice-fi",
    "voice-el",
    "voice-ro",
    "voice-hu",
    "voice-tr",
    "voice-uk",
    "voice-ca",
    "voice-kokoro-en",
    "voice-chatterbox-en",
    "voice-xtts-multi",
    "voice-qwen3-base",
    "voice-qwen3-vivian",
    "voice-qwen3-serena",
    "voice-qwen3-dylan",
    "voice-qwen3-eric",
    "voice-qwen3-ryan",
    "voice-qwen3-aiden",
    "voice-qwen3-ono-anna",
    "voice-qwen3-sohee",
    "voice-qwen3-uncle-fu",
    "voice-omnivoice",
    "voice-fish",
    "voice-sherpa-pt",
    "voice-sherpa-en",
    "mt-pt-en",
    "mt-en-pt",
    "mt-pt-es",
    "mt-es-pt",
    "mt-pt-fr",
    "mt-fr-pt",
    "mt-pt-it",
    "mt-pt-nl",
    "mt-pt-ru",
    "mt-en-es",
    "mt-en-fr",
    "mt-en-it",
    "mt-de-en",
    "mt-fr-de",
    "mt-es-en",
    "mt-en-pl",
    "mt-en-sv",
    "mt-en-cs",
    "mt-en-da",
    "mt-en-fi",
    "mt-en-el",
    "mt-en-ro",
    "mt-en-hu",
    "mt-en-tr",
    "mt-en-uk",
    "mt-en-ca",
    "mt-pl-en",
    "mt-sv-en",
    "mt-cs-en",
    "mt-da-en",
    "mt-fi-en",
    "mt-el-en",
    "mt-ro-en",
    "mt-hu-en",
    "mt-tr-en",
    "mt-uk-en",
    "mt-ca-en",
    "mt-it-en",
    "mt-nl-en",
    "mt-ru-en",
    "speakers",
    "whisper",
    "stream-en",
    "stream-zh-en",
)


def main(argv=None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--stt", choices=["parakeet", "whisper", "both"], default="parakeet")
    parser.add_argument("--voice", choices=["", "pt_br"], default="")
    parser.add_argument(
        "--whisper",
        choices=[
            "tiny",
            "base",
            "small",
            "medium",
            "large-v2",
            "large-v3",
            "large-v3-turbo",
            "distil-large-v3",
        ],
        default="base",
    )
    parser.add_argument("--only", nargs="+", choices=list(UNITS), default=None)
    parser.add_argument(
        "--accept-non-commercial",
        action="store_true",
        help="accept the non commercial terms before weights that carry them arrive",
    )
    args = parser.parse_args(argv)

    only = set(args.only) if args.only else None

    def wanted(unit: str) -> bool:
        return only is None or unit in only

    voices = []
    if only is None:
        voices = list(DEFAULT_VOICES) + list(OPTIONAL_VOICES.get(args.voice, ()))
    else:
        if "voice-pt" in only:
            voices.append("pt_PT-tugão-medium")
        if "voice-br" in only:
            voices.append("pt_BR-faber-medium")
        if "voice-en" in only:
            voices.append("en_US-lessac-medium")
        if "voice-de" in only:
            voices.append("de_DE-thorsten-medium")
        if "voice-fr" in only:
            voices.append("fr_FR-siwis-medium")
        if "voice-es" in only:
            voices.append("es_ES-davefx-medium")
        if "voice-it" in only:
            voices.append("it_IT-paola-medium")
        if "voice-nl" in only:
            voices.append("nl_NL-mls-medium")
        if "voice-ru" in only:
            voices.append("ru_RU-irina-medium")
        if "voice-pl" in only:
            voices.append("pl_PL-gosia-medium")
        if "voice-sv" in only:
            voices.append("sv_SE-lisa-medium")
        if "voice-cs" in only:
            voices.append("cs_CZ-jirka-medium")
        if "voice-da" in only:
            voices.append("da_DK-talesyntese-medium")
        if "voice-fi" in only:
            voices.append("fi_FI-harri-medium")
        if "voice-el" in only:
            voices.append("el_GR-joy-medium")
        if "voice-ro" in only:
            voices.append("ro_RO-mihai-medium")
        if "voice-hu" in only:
            voices.append("hu_HU-anna-medium")
        if "voice-tr" in only:
            voices.append("tr_TR-dfki-medium")
        if "voice-uk" in only:
            voices.append("uk_UA-tetiana-high")
        if "voice-ca" in only:
            voices.append("ca_ES-upc_ona-medium")
    install_voices(voices)

    if only is None:
        install_parakeet() if args.stt in ("parakeet", "both") else None
        warm_whisper(args.whisper) if args.stt in ("whisper", "both") else None
    elif "parakeet" in only:
        install_parakeet()
    elif "whisper" in only:
        warm_whisper(args.whisper)

    streams = [unit for unit in (only or ()) if unit.startswith("stream-")]
    if streams:
        install_stream(streams)

    if only and "speakers" in only:
        install_speakers()

    if only and "voice-kokoro-en" in only:
        install_kokoro()

    if only and "voice-chatterbox-en" in only:
        install_chatterbox()

    if only and "voice-xtts-multi" in only:
        install_xtts(args.accept_non_commercial)

    if only and any(unit.startswith("voice-qwen3-") for unit in only):
        install_qwen()

    if only and "voice-omnivoice" in only:
        install_omnivoice(args.accept_non_commercial)

    if only and "voice-fish" in only:
        install_fish(args.accept_non_commercial)

    if only:
        install_sherpa([unit for unit in SHERPA_BUNDLES if unit in only])

    directions = []
    if only is None:
        directions = list(DIRECTIONS)
    else:
        for unit, source, target in PAIR_UNITS:
            if unit in only:
                directions.append((source, target))
    for source, target in directions:
        install_pack(source, target)
    for source, target in directions:
        warm_translation(source, target)

    if wanted("parakeet"):
        print("parakeet is in place")
    print("models ready")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
