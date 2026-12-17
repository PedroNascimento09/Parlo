# SPDX-License-Identifier: AGPL-3.0-only

import argparse

from setup_data import *
from setup_fetch import *
from setup_install import *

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

    if only and "parakeet-v2" in only:
        install_parakeet_v2()

    for folder in MOONSHINE_REPOS:
        if only and f"moonshine-{folder}" in only:
            install_moonshine(folder)

    if only and "sensevoice" in only:
        install_sensevoice()

    for name in TORCH_WHISPER_REPOS:
        if only and f"whisper-torch-{name}" in only:
            install_torch_whisper(name)

    if only and "whisperx" in only:
        install_whisperx()

    if only and "whispercpp" in only:
        install_whispercpp()

    if only and "sherpa-whisper-tiny" in only:
        install_sherpa_whisper()

    streams = [unit for unit in (only or ()) if unit.startswith("stream-")]
    if streams:
        install_stream(streams)

    if only and "speakers" in only:
        install_speakers()

    if only and "pyannote-3.1" in only:
        install_pyannote()

    if only and any(unit.startswith("voice-zonos3-") for unit in only):
        install_zonos3()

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

    if only and "voice-moss-nano" in only:
        install_moss()

    if only and "voice-supertonic-3" in only:
        install_supertonic()

    if only and "voice-phonon-en" in only:
        install_phonon()

    if only and "voice-kitten-mini" in only:
        install_kitten()

    if only and "voice-gpt-sovits-clone" in only:
        install_gpt_sovits()

    if only and "voice-dots-clone" in only:
        install_dots()

    if only and "voice-indextts-clone" in only:
        install_indextts(args.accept_non_commercial)

    if only and "voice-ming-clone" in only:
        install_ming()

    if only and "voice-confucius-clone" in only:
        install_confucius()

    if only and "voice-moss-v15" in only:
        install_moss_v15()

    if only and "voice-dia-en" in only:
        install_dia()

    if only and "voice-csm-1b" in only:
        install_csm()

    if only and "voice-melotts-multi" in only:
        install_melotts()

    if only and "voice-outetts-clone" in only:
        install_outetts(args.accept_non_commercial)

    if only and "voice-voxcpm-clone" in only:
        install_voxcpm()

    if only and "mt-nllb-200" in only:
        install_nllb(args.accept_non_commercial)

    if only and "mt-m2m100-418m" in only:
        install_m2m100()

    if only and "mt-opus-mul-en" in only:
        install_opus_mul_en()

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
