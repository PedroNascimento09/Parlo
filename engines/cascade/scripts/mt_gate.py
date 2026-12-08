# SPDX-License-Identifier: AGPL-3.0-only
import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent.parent
CORPUS = ROOT / "benchmarks" / "corpus" / "translation.jsonl"
DIRECTIONS = {
    "pt-en": ("pt-PT", "en"),
    "en-pt": ("en", "pt-PT"),
    "pt-de": ("pt-PT", "de"),
    "en-es": ("en", "es"),
    "es-en": ("es", "en"),
    "pt-es": ("pt-PT", "es"),
    "es-pt": ("es", "pt-PT"),
    "en-fr": ("en", "fr"),
    "fr-en": ("fr", "en"),
}
QUESTION_BY_SEMICOLON = {"el"}
THRESHOLDS = {
    "numbers": 0.95,
    "clock": 0.95,
    "negation": 0.90,
    "names": 0.80,
    "complete": 1.0,
}
NUMBER = re.compile(r"\d+(?:[.,\s]\d{3})*(?:[.,]\d+)?")
TIME = re.compile(
    r"\b(?:[01]?\d|2[0-3])\.([0-5]\d)(?!\d)"
    r"|\b(?:[01]?\d|2[0-3])\s?[h:]\s?([0-5]\d)?\b"
    r"|\b(?:[01]?\d|2[0-3])\s?(am|pm)\b",
    re.IGNORECASE,
)
WORD_NUMBERS = {
    "zero": 0, "one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6,
    "seven": 7, "eight": 8, "nine": 9, "ten": 10, "eleven": 11, "twelve": 12,
    "thirteen": 13, "fourteen": 14, "fifteen": 15, "sixteen": 16, "seventeen": 17,
    "eighteen": 18, "nineteen": 19, "twenty": 20, "thirty": 30, "forty": 40,
    "fifty": 50, "sixty": 60, "seventy": 70, "eighty": 80, "ninety": 90,
    "um": 1, "uma": 1, "dois": 2, "duas": 2, "três": 3, "tres": 3, "quatro": 4,
    "cinco": 5, "seis": 6, "sete": 7, "oito": 8, "nove": 9, "dez": 10, "onze": 11,
    "doze": 12, "treze": 13, "catorze": 14, "quatorze": 14, "quinze": 15,
    "dezasseis": 16, "dezassete": 17, "dezessete": 17, "dezoito": 18,
    "dezanove": 19, "dezenove": 19,    "vinte": 20,
    "un": 1, "une": 1, "deux": 2, "trois": 3, "quatre": 4, "cinq": 5, "six": 6,
    "sept": 7, "huit": 8, "neuf": 9, "dix": 10, "onze": 11, "douze": 12,
    "treize": 13, "quatorze": 14, "quinze": 15, "seize": 16, "dix-sept": 17,
    "dix-huit": 18, "dix-neuf": 19, "vingt": 20, "trente": 30, "quarante": 40,
    "cinquante": 50,
    "uno": 1, "dos": 2, "tres": 3, "cuatro": 4, "cinco": 5, "seis": 6, "siete": 7,
    "ocho": 8, "nueve": 9, "diez": 10, "once": 11, "doce": 12, "trece": 13,
    "catorce": 14, "quince": 15, "dieciséis": 16, "diecisiete": 17, "dieciocho": 18,
    "diecinueve": 19, "veinte": 20, "treinta": 30, "cuarenta": 40, "cincuenta": 50,
    "zwei": 2, "drei": 3, "vier": 4, "fünf": 5, "sechs": 6, "sieben": 7, "acht": 8,
    "neun": 9, "zehn": 10, "elf": 11, "zwölf": 12, "zwanzig": 20, "dreißig": 30,
}
NEGATION = {
    "en": re.compile(r"\b(not|no|never|none|nobody|nothing|without|neither|nor)\b|n't", re.I),
    "pt": re.compile(
        r"\b(não|nunca|nenhum|nenhuma|nenhuns|nenhumas|ninguém|ninguem|nada|nem|sem)\b", re.I
    ),
    "de": re.compile(
        r"\b(nicht|kein|keine|keinen|keinem|keiner|keines|nie|niemals|nichts|niemand"
        r"|ohne|weder|noch)\b",
        re.I,
    ),
    "es": re.compile(
        r"\b(no|ni|nunca|ningún|ninguna|ningunos|ningunas|nada|nadie|sin|tampoco)\b",
        re.I,
    ),
    "fr": re.compile(
        r"\b(non|pas|plus|jamais|aucun|aucune|rien|personne|ni|sans|guère)\b",
        re.I,
    ),
    "it": re.compile(
        r"\b(non|mai|niente|nessun|nessuna|nessuno|senza|né|neanche|nemmeno)\b",
        re.I,
    ),
    "sv": re.compile(
        r"\b(inte|ej|aldrig|ingen|inget|inga|utan|varken)\b",
        re.I,
    ),
    "fi": re.compile(
        r"\b(ei|en|et|emme|ette|eivät|koskaan|mitään|mita|ilman|kukaan)\b",
        re.I,
    ),
    "el": re.compile(
        r"\b(δεν|μη|μην|όχι|οχι|ποτέ|ποτε|τίποτα|τιποτα|κανένας|κανεις|χωρίς|χωρις)\b",
        re.I,
    ),
    "ro": re.compile(
        r"\b(nu|nici|niciodată|niciodata|nimic|nimeni|fără|fara)\b",
        re.I,
    ),
    "tr": re.compile(
        r"\b(değil|degil|yok|hiç|hic|asla|hiçbir|hicbir|olmadan)\b"
        r"|\w+(?:me|ma|maz|mez|madı|medi|mıyor|miyor)\b",
        re.I,
    ),
    "uk": re.compile(
        r"\b(не|ні|ніколи|нічого|ніхто|без)\b",
        re.I,
    ),
    "ca": re.compile(
        r"\b(no|ni|mai|res|ningú|ningu|sense|tampoc)\b",
        re.I,
    ),
    "pl": re.compile(
        r"\b(nie|nigdy|nic|nikt|bez|żaden|zaden|wcale)\b",
        re.I,
    ),
    "cs": re.compile(
        r"\bne\w*|\b(nikdy|nic|nikdo|bez|žádný|zadny|vůbec|vubec)\b",
        re.I,
    ),
    "da": re.compile(
        r"\b(ikke|aldrig|ingen|intet|uden|hverken)\b",
        re.I,
    ),
    "hu": re.compile(
        r"\b(nem|soha|semmi|senki|nélkül|nelkul|egyetlen)\b",
        re.I,
    ),
    "nl": re.compile(
        r"\b(niet|nooit|niets|niemand|geen|zonder|evenmin)\b",
        re.I,
    ),
    "ru": re.compile(
        r"\b(не|нет|никогда|ничего|никто|без)\b",
        re.I,
    ),
}
NOT_NAMES = {
    "segunda", "terça", "terca", "quarta", "quinta", "sexta", "sábado", "sabado", "domingo",
    "segunda-feira", "terça-feira", "terca-feira", "quarta-feira", "quinta-feira",
    "sexta-feira", "sábado-feira", "sabado-feira", "domingo-feira",
    "janeiro", "fevereiro", "março", "marco", "abril", "maio", "junho", "julho", "agosto",
    "setembro", "outubro", "novembro", "dezembro", "monday", "tuesday", "wednesday",
    "thursday", "friday", "saturday", "sunday", "january", "february", "march", "april",
    "may", "june", "july", "august", "september", "october", "november", "december",
    "enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto",
    "septiembre", "octubre", "noviembre", "diciembre", "lunes", "martes",
    "miércoles", "jueves", "viernes", "sábado", "domingo",
    "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août",
    "septembre", "octobre", "novembre", "décembre", "lundi", "mardi",
    "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    "i", "eu", "the", "o", "a", "os", "as", "um", "uma",
}


def canonical_number(raw: str) -> str:
    digits = raw.replace(" ", "").replace("\u00a0", "")
    last = max(digits.rfind(","), digits.rfind("."))
    if last == -1:
        return digits
    tail = digits[last + 1 :]
    if 1 <= len(tail) <= 2:
        return f"{re.sub(r'[.,]', '', digits[:last])}.{tail}"
    return re.sub(r"[.,]", "", digits)


def values(text: str) -> set[str]:
    found = set()
    for raw in NUMBER.findall(text):
        digits = canonical_number(raw)
        try:
            found.add(f"{float(digits):.4f}")
        except ValueError:
            continue
    for word in re.findall(r"[^\W\d_]+", text, re.UNICODE):
        value = WORD_NUMBERS.get(word.lower())
        if value is not None:
            found.add(f"{float(value):.4f}")
    return found


def minutes(text: str) -> set[int]:
    clocks = set()
    for raw in TIME.finditer(text):
        span = raw.group(0).lower().replace(" ", "")
        marker = raw.group(3)
        if marker is None:
            trailing = text[raw.end() : raw.end() + 3].strip().lower()
            marker = "pm" if trailing.startswith("pm") else "am" if trailing.startswith("am") else ""
        cleaned = span.replace("am", "").replace("pm", "")
        separator = next((char for char in "h:." if char in cleaned), None)
        if separator is None:
            hour_text, minute_text = cleaned, "00"
        else:
            hour_text, _, minute_text = cleaned.partition(separator)
            minute_text = minute_text or "00"
        if not hour_text.isdigit() or not minute_text.isdigit():
            continue
        hour = int(hour_text)
        minute = int(minute_text)
        if marker and marker.lower() == "pm" and hour < 12:
            hour += 12
        if marker and marker.lower() == "am" and hour == 12:
            hour = 0
        if hour < 24 and minute < 60:
            clocks.add(hour * 60 + minute)
    return clocks


def clock_ok(source: str, output: str) -> bool:
    source_times = minutes(source)
    output_times = minutes(output)
    if source_times <= output_times:
        return True
    printed = {float(value) for value in values(TIME.sub(" ", output))}
    for missing in source_times - output_times:
        hour, minute = divmod(missing, 60)
        if minute:
            return False
        if hour not in printed and (hour % 12 or 12) not in printed:
            return False
    return True


def names(text: str, known=()) -> set[str]:
    found = set()
    accepted = {name.lower() for name in known}
    for index, word in enumerate(text.split()):
        bare = re.sub(r"^[^\wÀ-ÿ]+|[^\wÀ-ÿ]+$", "", word)
        if len(bare) < 3 or not bare[:1].isupper() or bare.lower() in NOT_NAMES:
            continue
        if index == 0 and bare.lower() not in accepted:
            continue
        if bare.isupper():
            continue
        found.add(bare.lower())
    return found


def check(row: dict, output: str) -> dict:
    source = row["text"]
    reference = row["reference"]
    source_language = "pt" if row["source"].startswith("pt") else row["source"]
    target_language = row["target"]
    source_numbers = values(TIME.sub(" ", source))
    source_names = names(source)
    if source_language not in NEGATION or target_language not in NEGATION:
        raise SystemExit(
            f"no negation words for {source_language}->{target_language}; add them before measuring"
        )
    return {
        "numbers": source_numbers <= values(TIME.sub(" ", output)),
        "negation": not NEGATION[source_language].search(source)
        or bool(NEGATION[target_language].search(output)),
        "names": source_names <= names(output, source_names),
        "complete": bool(output.strip())
        and output.strip()[-1] in (".!?;" if target_language in QUESTION_BY_SEMICOLON else ".!?"),
        "clock": clock_ok(source, output),
        "reference_numbers": source_numbers <= values(TIME.sub(" ", reference)),
        "reference_names": source_names <= names(reference, source_names),
    }


ONNX_TAGS = {
    "de": ">>deu<<",
    "en": ">>eng<<",
    "fr": ">>fra<<",
    "pt": ">>por<<",
    "nl": ">>nld<<",
    "es": ">>spa<<",
    "it": ">>ita<<",
}


def onnx_tag(language: str):
    return ONNX_TAGS.get(language)


def onnx_translator(args, folder: Path, target_language: str):
    if not folder.is_dir():
        raise SystemExit(f"{folder} is not a folder")
    for name in ("encoder_model.onnx", "decoder_model.onnx", "source.spm", "target.spm"):
        if not (folder / name).is_file():
            raise SystemExit(f"{folder} is missing {name}")
    tag = args.tag or onnx_tag(target_language)
    if not tag:
        raise SystemExit(f"no language tag is known for {target_language}; pass --tag")
    try:
        import torch
        from optimum.onnxruntime import ORTModelForSeq2SeqLM
        from transformers import MarianTokenizer
    except ImportError:
        raise SystemExit(
            "measuring an ONNX pair needs torch, optimum and transformers; install them in a separate environment"
        )
    tokenizer = MarianTokenizer.from_pretrained(str(folder))
    model = ORTModelForSeq2SeqLM.from_pretrained(str(folder), use_cache=True)
    token = tokenizer.convert_tokens_to_ids(tag)
    if token == tokenizer.unk_token_id:
        raise SystemExit(f"{tag} is not in the vocabulary of {folder}")

    def translate(text: str) -> str:
        ids = tokenizer(text, return_tensors="pt").input_ids
        ids = torch.cat([torch.tensor([[token]]), ids], dim=1)
        out = model.generate(ids, num_beams=4, max_new_tokens=64)
        return tokenizer.decode(out[0], skip_special_tokens=True)

    return translate, [folder.name]


def score(rows, translate, used, args) -> int:
    results = []
    for row in rows:
        output = translate(row["text"])
        results.append({**row, **check(row, output), "output": output})

    totals = {
        key: round(sum(1 for result in results if result[key]) / len(results), 3)
        for key in ("numbers", "clock", "negation", "names", "complete")
    }
    if args.show:
        for result in results:
            flags = "".join(
                key[0].upper() if result[key] else key[0]
                for key in ("numbers", "negation", "names", "complete")
            )
            print(f"{result['id']}  {flags}  {result['text']}")
            print(f"           out  {result['output']}")

    reference = {
        key: round(sum(1 for result in results if result[f"reference_{key}"]) / len(results), 3)
        for key in ("numbers", "names")
    }
    route = " then ".join(used)
    pivot = " (pivot through English)" if len(used) > 1 else ""
    print(f"\n{args.direction} | {len(results)} rows | {args.threads} threads | pack {route}{pivot}")
    for key, threshold in THRESHOLDS.items():
        mark = "ok" if totals[key] >= threshold else "FAIL"
        print(f"  {key:<9} {totals[key]:.3f}  threshold {threshold:.2f}  {mark}")
    print(f"  reference numbers {reference['numbers']:.3f}, names {reference['names']:.3f}")

    for field, label in (("numbers", "number"), ("negation", "negation"), ("names", "name")):
        failures = [result["id"] for result in results if not result[field]]
        if failures:
            print(f"  rows that lost a {label}: {', '.join(failures)}")

    if args.out:
        summary = {
            "direction": args.direction,
            "rows": len(results),
            "pivot": len(used) > 1,
            "packs": used,
            "totals": totals,
            "reference": reference,
        }
        Path(args.out).write_text(
            json.dumps({"summary": summary, "rows": results}, indent=2, ensure_ascii=False),
            encoding="utf-8",
        )
        print(f"written {args.out}")
    return 0 if all(totals[key] >= value for key, value in THRESHOLDS.items()) else 1


def main(argv=None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--direction", required=True, choices=sorted(DIRECTIONS))
    parser.add_argument(
        "--pivot",
        action="store_true",
        help="go through English when the pair has no package of its own",
    )
    parser.add_argument("--dir", default="", help="translate with a converted model in this folder")
    parser.add_argument("--source-token", default="", help="token that names the source language")
    parser.add_argument("--target-token", default="", help="token that names the target language")
    parser.add_argument("--pack", action="store_true")
    parser.add_argument("--onnx", default="", help="measure an ONNX pair in this folder")
    parser.add_argument("--tag", default="", help="language tag such as >>deu<< for an ONNX pair")
    parser.add_argument("--threads", type=int, default=4)
    parser.add_argument("--show", action="store_true")
    parser.add_argument("--out", default="")
    args = parser.parse_args(argv)
    if not args.pack and not args.onnx:
        raise SystemExit(
            "only --pack or --onnx is wired; a converted checkpoint is not a release gate"
        )

    source, target = DIRECTIONS[args.direction]
    rows = [
        json.loads(line)
        for line in CORPUS.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]
    rows = [row for row in rows if row["source"] == source and row["target"] == target]
    if not rows:
        raise SystemExit(f"no rows for {args.direction} in {CORPUS}")

    sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
    from parlo_cascade import mt

    source_language = source.split("-")[0]
    target_language = target.split("-")[0]
    if args.onnx:
        translate, used = onnx_translator(args, Path(args.onnx), target_language)
        return score(rows, translate, used, args)

    stages = [(source_language, target_language)]
    if args.pivot and mt.find_pack(source_language, target_language) is None:
        stages = [(source_language, "en"), ("en", target_language)]
    translators = []
    used = []
    if args.dir:
        folder = Path(args.dir)
        if not folder.is_dir():
            raise SystemExit(f"{folder} is not a folder")
        translators.append(
            mt.MarianTranslator(
                folder,
                threads=args.threads,
                language=target_language,
                source_token=args.source_token or None,
                target_token=args.target_token or None,
            )
        )
        used.append(folder.name)
    for first, second in stages:
        if args.dir:
            break
        found = mt.find_pack(first, second)
        if found is None:
            raise SystemExit(f"no package installed for {first}-{second}")
        translators.append(mt.MarianTranslator(found, threads=args.threads, language=second))
        used.append(found.name)

    def translate(text):
        for translator in translators:
            text = translator(text)
        return text

    return score(rows, translate, used, args)


if __name__ == "__main__":
    raise SystemExit(main())
