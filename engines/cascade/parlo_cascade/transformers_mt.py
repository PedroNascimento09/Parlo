# SPDX-License-Identifier: AGPL-3.0-only
import os
from pathlib import Path

from .mt import MissingModel

NLLB_TAGS = {
    "ar": "arb_Arab",
    "ca": "cat_Latn",
    "cs": "ces_Latn",
    "da": "dan_Latn",
    "de": "deu_Latn",
    "el": "ell_Grek",
    "en": "eng_Latn",
    "es": "spa_Latn",
    "fi": "fin_Latn",
    "fr": "fra_Latn",
    "hi": "hin_Deva",
    "hu": "hun_Latn",
    "it": "ita_Latn",
    "ja": "jpn_Jpan",
    "ko": "kor_Hang",
    "nl": "nld_Latn",
    "pl": "pol_Latn",
    "pt": "por_Latn",
    "ro": "ron_Latn",
    "ru": "rus_Cyrl",
    "sv": "swe_Latn",
    "tr": "tur_Latn",
    "uk": "ukr_Cyrl",
    "zh": "zho_Hans",
}
ISO_TAGS = {
    "ar": "ar",
    "ca": "ca",
    "cs": "cs",
    "da": "da",
    "de": "de",
    "el": "el",
    "en": "en",
    "es": "es",
    "fi": "fi",
    "fr": "fr",
    "hi": "hi",
    "hu": "hu",
    "it": "it",
    "ja": "ja",
    "ko": "ko",
    "nl": "nl",
    "pl": "pl",
    "pt": "pt",
    "ro": "ro",
    "ru": "ru",
    "sv": "sv",
    "tr": "tr",
    "uk": "uk",
    "zh": "zh",
}
MODELS = {
    "nllb": {"folder": "nllb-200", "kind": "nllb", "tags": NLLB_TAGS},
    "m2m100": {"folder": "m2m100-418m", "kind": "m2m100", "tags": ISO_TAGS},
    "opus-mul-en": {"folder": "opus-mul-en", "kind": "marian", "tags": ISO_TAGS},
}
REQUIRED = ("config.json",)


def models_root():
    configured = os.environ.get("PARLO_MODELS_DIR")
    if configured:
        return Path(configured)
    from . import packs

    return packs.packs_dir().parent


def folder_for(name):
    spec = MODELS.get(name)
    if spec is None:
        return None
    folder = models_root() / spec["folder"]
    if not all((folder / required).is_file() for required in REQUIRED):
        return None
    return folder


def speaks(name, source, target):
    spec = MODELS.get(name)
    if spec is None or source not in spec["tags"] or target not in spec["tags"]:
        return False
    return spec["kind"] != "marian" or target == "en"


def from_environment(name, source, target):
    if not speaks(name, source, target):
        return None
    folder = folder_for(name)
    if folder is None:
        return None
    return TransformersTranslator(
        name,
        folder,
        source,
        target,
        threads=int(os.environ.get("PARLO_CASCADE_THREADS") or 0),
    )


class TransformersTranslator:
    _loaded = {}

    def __init__(self, name, folder, source, target, threads=0, beam=4, limit=256):
        self.name = name
        self.folder = Path(folder)
        self.kind = MODELS[name]["kind"]
        for required in REQUIRED:
            if not (self.folder / required).is_file():
                raise MissingModel(f"{self.folder} is missing {required}")
        import torch
        from transformers import AutoModelForSeq2SeqLM, AutoTokenizer

        if threads:
            torch.set_num_threads(threads)
        key = (str(self.folder), source)
        if key not in TransformersTranslator._loaded:
            TransformersTranslator._loaded.clear()
            if self.kind == "nllb":
                tokenizer = AutoTokenizer.from_pretrained(
                    str(self.folder), src_lang=NLLB_TAGS[source]
                )
            elif self.kind == "m2m100":
                tokenizer = AutoTokenizer.from_pretrained(str(self.folder), src_lang=source)
            else:
                tokenizer = AutoTokenizer.from_pretrained(str(self.folder))
            model = AutoModelForSeq2SeqLM.from_pretrained(str(self.folder))
            model.eval()
            TransformersTranslator._loaded[key] = (tokenizer, model)
        self.tokenizer, self.model = TransformersTranslator._loaded[key]
        self.target_id = None
        if self.kind == "nllb":
            self.target_id = self.tokenizer.convert_tokens_to_ids(NLLB_TAGS[target])
        elif self.kind == "m2m100":
            self.target_id = self.tokenizer.get_lang_id(target)
        self.beam = beam
        self.limit = limit

    def __call__(self, text):
        if not text.strip():
            return ""
        import torch

        pieces = self.tokenizer([text.strip()], return_tensors="pt")
        options = {"max_new_tokens": self.limit, "num_beams": self.beam}
        if self.target_id is not None:
            options["forced_bos_token_id"] = self.target_id
        with torch.no_grad():
            output = self.model.generate(**pieces, **options)
        return self.tokenizer.batch_decode(output, skip_special_tokens=True)[0].strip()
