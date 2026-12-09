# SPDX-License-Identifier: AGPL-3.0-only
import os
from pathlib import Path

from .mt import MissingModel

TAGS = {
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
REQUIRED = ("config.json", "sentencepiece.bpe.model")


def folder_from_environment():
    configured = os.environ.get("PARLO_MODELS_DIR")
    if configured:
        root = Path(configured)
    else:
        from . import packs

        root = packs.packs_dir().parent
    folder = root / "nllb-200"
    return folder if all((folder / name).is_file() for name in REQUIRED) else None


class NllbTranslator:
    _loaded = {}

    def __init__(self, folder, source, target, threads=0, beam=4, limit=256):
        self.folder = Path(folder)
        for name in REQUIRED:
            if not (self.folder / name).is_file():
                raise MissingModel(f"{self.folder} is missing {name}")
        for language in (source, target):
            if language not in TAGS:
                raise MissingModel(f"NLLB-200 has no code here for {language}")
        import torch
        from transformers import AutoModelForSeq2SeqLM, AutoTokenizer

        if threads:
            torch.set_num_threads(threads)
        key = (str(self.folder), source)
        if key not in NllbTranslator._loaded:
            NllbTranslator._loaded.clear()
            tokenizer = AutoTokenizer.from_pretrained(str(self.folder), src_lang=TAGS[source])
            model = AutoModelForSeq2SeqLM.from_pretrained(str(self.folder))
            model.eval()
            NllbTranslator._loaded[key] = (tokenizer, model)
        self.tokenizer, self.model = NllbTranslator._loaded[key]
        self.target_id = self.tokenizer.convert_tokens_to_ids(TAGS[target])
        self.beam = beam
        self.limit = limit

    def __call__(self, text):
        if not text.strip():
            return ""
        import torch

        pieces = self.tokenizer([text.strip()], return_tensors="pt")
        with torch.no_grad():
            output = self.model.generate(
                **pieces,
                forced_bos_token_id=self.target_id,
                max_new_tokens=self.limit,
                num_beams=self.beam,
            )
        return self.tokenizer.batch_decode(output, skip_special_tokens=True)[0].strip()
