import re

UNITS = {
    "pt": [
        "zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove",
        "dez", "onze", "doze", "treze", "catorze", "quinze", "dezasseis", "dezassete",
        "dezoito", "dezanove",
    ],
    "en": [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
        "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen",
        "seventeen", "eighteen", "nineteen",
    ],
    "fr": [
        "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf",
        "dix", "onze", "douze", "treize", "quatorze", "quinze", "seize", "dix-sept",
        "dix-huit", "dix-neuf",
    ],
    "es": [
        "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve",
        "diez", "once", "doce", "trece", "catorce", "quince", "dieciséis", "diecisiete",
        "dieciocho", "diecinueve",
    ],
    "it": [
        "zero", "uno", "due", "tre", "quattro", "cinque", "sei", "sette", "otto", "nove",
        "dieci", "undici", "dodici", "tredici", "quattordici", "quindici", "sedici",
        "diciassette", "diciotto", "diciannove",
    ],
    "de": [
        "null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun",
        "zehn", "elf", "zwölf", "dreizehn", "vierzehn", "fünfzehn", "sechzehn", "siebzehn",
        "achtzehn", "neunzehn",
    ],
    "nl": [
        "nul", "één", "twee", "drie", "vier", "vijf", "zes", "zeven", "acht", "negen",
        "tien", "elf", "twaalf", "dertien", "veertien", "vijftien", "zestien", "zeventien",
        "achttien", "negentien",
    ],
}

TWENTIES = {
    "es": [
        "veintiuno", "veintidós", "veintitrés", "veinticuatro", "veinticinco",
        "veintiséis", "veintisiete", "veintiocho", "veintinueve",
    ],
    "it": [
        "ventuno", "ventidue", "ventitré", "ventiquattro", "venticinque",
        "ventisei", "ventisette", "ventiotto", "ventinove",
    ],
}

TENS = {
    "pt": {
        2: "vinte", 3: "trinta", 4: "quarenta", 5: "cinquenta", 6: "sessenta",
        7: "setenta", 8: "oitenta", 9: "noventa",
    },
    "en": {
        2: "twenty", 3: "thirty", 4: "forty", 5: "fifty", 6: "sixty", 7: "seventy",
        8: "eighty", 9: "ninety",
    },
    "fr": {
        2: "vingt", 3: "trente", 4: "quarante", 5: "cinquante", 6: "soixante",
    },
    "es": {
        2: "veinte", 3: "treinta", 4: "cuarenta", 5: "cincuenta", 6: "sesenta",
        7: "setenta", 8: "ochenta", 9: "noventa",
    },
    "it": {
        2: "venti", 3: "trenta", 4: "quaranta", 5: "cinquanta", 6: "sessanta",
        7: "settanta", 8: "ottanta", 9: "novanta",
    },
    "de": {
        2: "zwanzig", 3: "dreißig", 4: "vierzig", 5: "fünfzig", 6: "sechzig",
        7: "siebzig", 8: "achtzig", 9: "neunzig",
    },
    "nl": {
        2: "twintig", 3: "dertig", 4: "veertig", 5: "vijftig", 6: "zestig",
        7: "zeventig", 8: "tachtig", 9: "negentig",
    },
}

COMPOUND = {
    "de": {1: "ein", 2: "zwei", 3: "drei", 4: "vier", 5: "fünf", 6: "sech", 7: "sieben", 8: "acht", 9: "neun"},
    "nl": {1: "een", 2: "tweeën", 3: "drieën", 4: "vier", 5: "vijf", 6: "zes", 7: "zeven", 8: "acht", 9: "negen"},
}

HUNDREDS = {
    "pt": {
        1: "cento", 2: "duzentos", 3: "trezentos", 4: "quatrocentos", 5: "quinhentos",
        6: "seiscentos", 7: "setecentos", 8: "oitocentos", 9: "novecentos",
    },
    "en": {
        1: "one hundred", 2: "two hundred", 3: "three hundred", 4: "four hundred",
        5: "five hundred", 6: "six hundred", 7: "seven hundred", 8: "eight hundred",
        9: "nine hundred",
    },
    "fr": {
        1: "cent", 2: "deux cents", 3: "trois cents", 4: "quatre cents",
        5: "cinq cents", 6: "six cents", 7: "sept cents", 8: "huit cents",
        9: "neuf cents",
    },
    "es": {
        1: "ciento", 2: "doscientos", 3: "trescientos", 4: "cuatrocientos",
        5: "quinientos", 6: "seiscientos", 7: "setecientos", 8: "ochocientos",
        9: "novecientos",
    },
    "it": {
        1: "cento", 2: "duecento", 3: "trecento", 4: "quattrocento",
        5: "cinquecento", 6: "seicento", 7: "settecento", 8: "ottocento",
        9: "novecento",
    },
    "de": {
        1: "einhundert", 2: "zweihundert", 3: "dreihundert", 4: "vierhundert",
        5: "fünfhundert", 6: "sechshundert", 7: "siebenhundert", 8: "achthundert",
        9: "neunhundert",
    },
    "nl": {
        1: "honderd", 2: "tweehonderd", 3: "driehonderd", 4: "vierhonderd",
        5: "vijfhonderd", 6: "zeshonderd", 7: "zevenhonderd", 8: "achthonderd",
        9: "negenhonderd",
    },
}

CENT = {"pt": "cem", "en": "one hundred", "fr": "cent", "es": "cien", "it": "cento", "de": "einhundert", "nl": "honderd"}

JOIN = {"pt": " e ", "en": " ", "fr": " ", "es": " y ", "it": " ", "de": "und", "nl": "en"}

DIGITS = {
    "pt": ["zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove"],
    "en": ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"],
    "fr": ["zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf"],
    "es": ["cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve"],
    "it": ["zero", "uno", "due", "tre", "quattro", "cinque", "sei", "sette", "otto", "nove"],
    "de": ["null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun"],
    "nl": ["nul", "één", "twee", "drie", "vier", "vijf", "zes", "zeven", "acht", "negen"],
}

LANGUAGES = ("pt", "en", "fr", "es", "it", "de", "nl")

NUMBER = re.compile(r"\d{1,3}(?:[., \u202f ]\d{3})+(?:[.,]\d+)?|\d+(?:[.,]\d+)?")
CLOCK = re.compile(r"\b(?:(?:la|las|le|l')\s+)?(\d{1,2}):(\d{2})\b")
PERCENT = re.compile(r"\s*%(?=\s|$|[.,;:!?])")
AMOUNT = re.compile(r"(\d[\d., \u202f ]*?)\s*(€|\$|£)")
PREFIX_AMOUNT = re.compile(r"(€|\$|£)\s*(\d[\d., \u202f ]*?)(?=\s|$|[.,;:!?])")
ORDINAL_PT = re.compile(r"(\d{1,3})\s*\.?\s*([ºª])")
ORDINAL_EN = re.compile(r"(\d{1,3})(?:st|nd|rd|th)\b")
ORDINAL_FR = re.compile(r"(\d{1,3})\s*(er|re|ère|e)\b")
ORDINAL_DE = re.compile(r"(\d{1,3})\.(?=\s+[A-ZÄÖÜ])")
ORDINAL_NL = re.compile(r"(\d{1,3})e\b")

CURRENCY = {
    "€": {
        "pt": ("euro", "euros"), "en": ("euro", "euros"), "fr": ("euro", "euros"),
        "es": ("euro", "euros"), "it": ("euro", "euro"), "de": ("Euro", "Euro"),
        "nl": ("euro", "euros"),
    },
    "$": {
        "pt": ("dólar", "dólares"), "en": ("dollar", "dollars"), "fr": ("dollar", "dollars"),
        "es": ("dólar", "dólares"), "it": ("dollaro", "dollari"), "de": ("Dollar", "Dollar"),
        "nl": ("dollar", "dollars"),
    },
    "£": {
        "pt": ("libra", "libras"), "en": ("pound", "pounds"), "fr": ("livre", "livres"),
        "es": ("libra", "libras"), "it": ("sterlina", "sterline"), "de": ("Pfund", "Pfund"),
        "nl": ("pond", "pond"),
    },
}

DECIMAL = {"pt": "vírgula", "en": "point", "fr": "virgule", "es": "coma", "it": "virgola", "de": "Komma", "nl": "komma"}

PERCENT_WORD = {"pt": "por cento", "en": "percent", "fr": "pour cent", "es": "por ciento", "it": "per cento", "de": "Prozent", "nl": "procent"}

MASCULINE_PT = [
    "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo",
    "oitavo", "nono", "décimo", "décimo primeiro", "décimo segundo",
]

FEMININE_PT = [
    "primeira", "segunda", "terceira", "quarta", "quinta", "sexta", "sétima",
    "oitava", "nona", "décima", "décima primeira", "décima segunda",
]

TENS_ORDINAL_PT = {
    20: "vigésimo", 30: "trigésimo", 40: "quadragésimo", 50: "quinquagésimo",
    60: "sexagésimo", 70: "septuagésimo", 80: "octogésimo", 90: "nonagésimo",
}

MASCULINE_ES = [
    "primero", "segundo", "tercero", "cuarto", "quinto", "sexto", "séptimo",
    "octavo", "noveno", "décimo", "undécimo", "duodécimo",
]

FEMININE_ES = [
    "primera", "segunda", "tercera", "cuarta", "quinta", "sexta", "séptima",
    "octava", "novena", "décima", "undécima", "duodécima",
]

TENS_ORDINAL_ES = {
    20: "vigésimo", 30: "trigésimo", 40: "cuadragésimo", 50: "quincuagésimo",
    60: "sexagésimo", 70: "septuagésimo", 80: "octogésimo", 90: "nonagésimo",
}

MASCULINE_IT = [
    "primo", "secondo", "terzo", "quarto", "quinto", "sesto", "settimo",
    "ottavo", "nono", "decimo", "undicesimo", "dodicesimo",
]

FEMININE_IT = [
    "prima", "seconda", "terza", "quarta", "quinta", "sesta", "settima",
    "ottava", "nona", "decima", "undicesima", "dodicesima",
]

TENS_ORDINAL_IT = {
    20: "ventesimo", 30: "trentesimo", 40: "quarantesimo", 50: "cinquantesimo",
    60: "sessantesimo", 70: "settantesimo", 80: "ottantesimo", 90: "novantesimo",
}

ORDINALS_EN = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth",
    "ninth", "tenth", "eleventh", "twelfth", "thirteenth", "fourteenth",
    "fifteenth", "sixteenth", "seventeenth", "eighteenth", "nineteenth",
]

TENS_ORDINAL_EN = {
    20: "twentieth", 30: "thirtieth", 40: "fortieth", 50: "fiftieth",
    60: "sixtieth", 70: "seventieth", 80: "eightieth", 90: "ninetieth",
}

ORDINALS_FR = [
    "premier", "deuxième", "troisième", "quatrième", "cinquième", "sixième",
    "septième", "huitième", "neuvième", "dixième", "onzième", "douzième",
    "treizième", "quatorzième", "quinzième", "seizième", "dix-septième",
    "dix-huitième", "dix-neuvième",
]

ORDINALS_DE = [
    "erste", "zweite", "dritte", "vierte", "fünfte", "sechste", "siebte",
    "achte", "neunte", "zehnte", "elfte", "zwölfte", "dreizehnte",
    "vierzehnte", "fünfzehnte", "sechzehnte", "siebzehnte", "achtzehnte",
    "neunzehnte",
]

TENS_ORDINAL_DE = {
    20: "zwanzigste", 30: "dreißigste", 40: "vierzigste", 50: "fünfzigste",
    60: "sechzigste", 70: "siebzigste", 80: "achtzigste", 90: "neunzigste",
}

ORDINALS_NL = [
    "eerste", "tweede", "derde", "vierde", "vijfde", "zesde", "zevende",
    "achtste", "negende", "tiende", "elfde", "twaalfde", "dertiende",
    "veertiende", "vijftiende", "zestiende", "zeventiende", "achttiende",
    "negentiende",
]

TENS_ORDINAL_NL = {
    20: "twintigste", 30: "dertigste", 40: "veertigste", 50: "vijftigste",
    60: "zestigste", 70: "zeventigste", 80: "tachtigste", 90: "negentigste",
}


def _unit(value: int, language: str, compound: bool = False) -> str:
    word = UNITS[language][value]
    if compound and language in COMPOUND:
        return COMPOUND[language].get(value, word)
    return word


def _below_hundred(value: int, language: str) -> str:
    if value < 20:
        return UNITS[language][value]
    tens, units = divmod(value, 10)
    if language == "fr":
        return _below_hundred_fr(value)
    if language in TWENTIES and 20 <= value <= 29:
        return TWENTIES[language][value - 21]
    if units == 0:
        return TENS[language][tens]
    if language in COMPOUND:
        return _unit(units, language, True) + JOIN[language] + TENS[language][tens]
    return TENS[language][tens] + JOIN[language] + _unit(units, language, True)


def _below_hundred_fr(value: int) -> str:
    if value < 70:
        tens, units = divmod(value, 10)
        if units == 0:
            return TENS["fr"][tens]
        if units == 1:
            return f"{TENS['fr'][tens]} et un"
        return f"{TENS['fr'][tens]} {UNITS['fr'][units]}"
    if value == 80:
        return "quatre-vingts"
    if value < 80:
        return f"soixante-{UNITS['fr'][value - 60]}" if value != 71 else "soixante et onze"
    if value < 90:
        if value == 81:
            return "quatre-vingt-un"
        return f"quatre-vingt-{UNITS['fr'][value - 80]}"
    return f"quatre-vingt-{_below_hundred_fr(value - 80)}" if value != 91 else "quatre-vingt-onze"


def _below_thousand(value: int, language: str) -> str:
    if value == 0:
        return UNITS[language][0]
    if value == 100:
        return CENT[language]
    hundreds, rest = divmod(value, 100)
    if language == "fr" and hundreds == 2:
        word = "deux cents" if rest == 0 else "deux cent"
        return word if rest == 0 else f"{word} {_below_hundred(rest, language)}"
    parts = []
    if hundreds:
        parts.append(HUNDREDS[language][hundreds])
    if rest:
        parts.append(_below_hundred(rest, language))
    return JOIN[language].join(parts)


GROUPS = {
    "pt": (("mil milhões", "mil milhões"), ("milhão", "milhões"), ("mil", "mil")),
    "en": (("billion", "billion"), ("million", "million"), ("thousand", "thousand")),
    "fr": (("milliard", "milliards"), ("million", "millions"), ("mille", "mille")),
    "es": (("mil millones", "mil millones"), ("millón", "millones"), ("mil", "mil")),
    "it": (("miliardo", "miliardi"), ("milione", "milioni"), ("mille", "mila")),
    "de": (("Milliarde", "Milliarden"), ("eine Million", "Millionen"), ("tausend", "tausend")),
    "nl": (("miljard", "miljard"), ("miljoen", "miljoen"), ("duizend", "duizend")),
}

THOUSAND_ONE = {"pt": "mil", "en": "one thousand", "fr": "mille", "es": "mil", "it": "mille", "de": "tausend", "nl": "duizend"}


GROUP_JOIN = {"pt": " e ", "en": " ", "fr": " ", "es": " ", "it": " ", "de": " ", "nl": " "}


def _cardinal(value: int, language: str) -> str:
    if value >= 1_000_000_000_000:
        return _digits(str(value), language)
    if value < 1_000:
        return _below_thousand(value, language)
    parts = []
    rest = value
    for (singular, plural), scale in zip(GROUPS[language], (1_000_000_000, 1_000_000, 1_000)):
        amount, rest = divmod(rest, scale)
        if not amount:
            continue
        if scale == 1_000 and amount == 1:
            parts.append(THOUSAND_ONE[language])
        elif language == "it" and scale == 1_000:
            parts.append(_below_thousand(amount, language) + plural)
        elif amount == 1 and " " in singular:
            parts.append(singular)
        else:
            head = _below_thousand(amount, language)
            if language == "fr":
                if head.endswith("deux cents"):
                    head = head[:-1]
                if head.endswith("quatre-vingts"):
                    head = head[:-1]
            parts.append(head + " " + (singular if amount == 1 else plural))
    if rest:
        parts.append(_below_thousand(rest, language))
    return GROUP_JOIN[language].join(parts)


def _digits(value: str, language: str) -> str:
    return JOIN[language].join(DIGITS[language][int(digit)] for digit in value)


def _number(token: str, language: str) -> str:
    cleaned = token.replace(" ", "").replace(" ", "").replace(" ", "")
    cut = max(cleaned.rfind(","), cleaned.rfind("."))
    if cut == -1:
        whole, fraction = cleaned, ""
    else:
        tail = cleaned[cut + 1 :]
        if len(tail) == 3:
            whole, fraction = cleaned.replace(",", "").replace(".", ""), ""
        else:
            whole = cleaned[:cut].replace(",", "").replace(".", "")
            fraction = tail
    spoken = _cardinal(int(whole), language)
    if not fraction:
        return spoken
    tail = (
        _cardinal(int(fraction), language)
        if len(fraction) == 2 and not fraction.startswith("0")
        else _digits(fraction, language)
    )
    return f"{spoken} {DECIMAL[language]} {tail}"


def _clock(token: str, language: str) -> str:
    hours, minutes = token.rsplit(":", 1)[0].split()[-1], token.rsplit(":", 1)[1]
    hour = int(hours)
    minute = int(minutes)
    spoken = _cardinal(hour, language)
    if language == "pt":
        if minute == 0:
            return f"{spoken} horas" if hour != 1 else "uma hora"
        if minute == 30:
            return f"{spoken} e meia"
        return f"{spoken} e {_cardinal(minute, language)}"
    if language == "en":
        if minute == 0:
            return f"{spoken} o'clock"
        return f"{spoken} {_cardinal(minute, language)}"
    if language == "fr":
        if minute == 0:
            return f"{spoken} heures"
        return f"{spoken} heures {_cardinal(minute, language)}"
    if language == "es":
        article = "la una" if hour == 1 else f"las {spoken}"
        if minute == 0:
            return f"{article} en punto"
        if minute == 30:
            return f"{article} y media"
        return f"{article} y {_cardinal(minute, language)}"
    if language == "it":
        if hour == 1:
            head = "l'una"
        else:
            head = f"le {spoken}"
        if minute == 0:
            return head
        if minute == 30:
            return f"{head} e mezza"
        return f"{head} e {_cardinal(minute, language)}"
    if language == "de":
        if hour == 1:
            head = "ein Uhr"
        else:
            head = f"{spoken} Uhr"
        if minute == 0:
            return head
        return f"{head} {_cardinal(minute, language)}"
    if minute == 0:
        return f"{spoken} uur"
    if minute == 30 and hour < 23:
        return f"half {_cardinal(hour + 1, language)}"
    if minute == 0:
        return f"{spoken} uur"
    if minute == 30:
        return f"{spoken} uur dertig"
    return f"{spoken} uur {_cardinal(minute, language)}"


def _amount(match, language: str) -> str:
    token, symbol = match.groups()
    value = token.replace(" ", "").replace(" ", "").replace(" ", "")
    cut = max(value.rfind(","), value.rfind("."))
    whole = value
    if cut != -1 and len(value[cut + 1:]) != 3:
        if set(value[cut + 1:]) == {"0"}:
            whole = value[:cut].replace(",", "").replace(".", "")
        else:
            whole = ""
    if whole.isdigit():
        if int(whole) == 1 and language == "it":
            return "un euro"
        spoken = _cardinal(int(whole), language)
        singular = int(whole) == 1
    else:
        spoken = _number(token, language)
        singular = False
    one, many = CURRENCY[symbol][language]
    return f"{spoken} {one if singular else many}"


def _prefix_amount(match, language: str) -> str:
    symbol, token = match.groups()
    token = token.strip()
    value = token.replace(" ", "").replace(" ", "").replace(" ", "")
    one, many = CURRENCY[symbol][language]
    if value.isdigit() and int(value) == 1:
        return f"{_cardinal(1, language)} {one}"
    return f"{_number(token, language)} {many}"


def _ordinal_pt(match, language: str) -> str:
    value = int(match.group(1))
    if language == "es":
        table = FEMININE_ES if match.group(2) == "ª" else MASCULINE_ES
        head0 = "décimo"
        tens_ord = TENS_ORDINAL_ES
    elif language == "it":
        table = FEMININE_IT if match.group(2) == "ª" else MASCULINE_IT
        head0 = "decimo"
        tens_ord = TENS_ORDINAL_IT
    else:
        table = FEMININE_PT if match.group(2) == "ª" else MASCULINE_PT
        head0 = "décimo"
        tens_ord = TENS_ORDINAL_PT
    if value <= 12:
        return table[value - 1]
    tens = (value // 10) * 10
    unit = value % 10
    head = head0 if value < 20 else tens_ord.get(tens)
    if head is None:
        return match.group(0)
    if unit == 0:
        return head
    return f"{head} {table[unit - 1]}"


def _ordinal_en(match) -> str:
    value = int(match.group(1))
    if value <= 19:
        return ORDINALS_EN[value - 1]
    tens = (value // 10) * 10
    unit = value % 10
    head = TENS_ORDINAL_EN.get(tens)
    if head is None:
        return match.group(0)
    if unit == 0:
        return head
    tens_word = TENS["en"][tens // 10]
    return f"{tens_word}-{ORDINALS_EN[unit - 1]}"


def _ordinal_fr(match) -> str:
    value = int(match.group(1))
    if value <= 19:
        return ORDINALS_FR[value - 1]
    tens = (value // 10) * 10
    unit = value % 10
    if tens < 70:
        head = TENS["fr"].get(tens)
        if head is None:
            return match.group(0)
        if unit == 0:
            return f"{head}ième"
        if unit == 1:
            return f"{head} et uniéme"
        return f"{head}-{ORDINALS_FR[unit - 1]}"
    if tens == 70:
        if unit == 0:
            return "soixante-dixième"
        if unit == 1:
            return "soixante et onzième"
        return f"soixante-{ORDINALS_FR[unit + 9]}"
    if tens == 80:
        if unit == 0:
            return "quatre-vingtième"
        if unit == 1:
            return "quatre-vingt-unième"
        return f"quatre-vingt-{ORDINALS_FR[unit - 1]}"
    if tens == 90:
        if unit == 0:
            return "quatre-vingt-dixième"
        return f"quatre-vingt-{ORDINALS_FR[unit + 9]}"
    return match.group(0)


def _ordinal_de(match) -> str:
    value = int(match.group(1))
    if value <= 19:
        return ORDINALS_DE[value - 1]
    tens = (value // 10) * 10
    unit = value % 10
    head = TENS_ORDINAL_DE.get(tens)
    if head is None:
        return match.group(0)
    if unit == 0:
        return head
    return f"{COMPOUND['de'][unit]}und{head}"


def _ordinal_nl(match) -> str:
    value = int(match.group(1))
    if value <= 19:
        return ORDINALS_NL[value - 1]
    tens = (value // 10) * 10
    unit = value % 10
    head = TENS_ORDINAL_NL.get(tens)
    if head is None:
        return match.group(0)
    if unit == 0:
        return head
    return f"{COMPOUND['nl'][unit]}{head}"


def _clock_de(match) -> str:
    return _clock(f"{match.group(1)}:{match.group(2)}", "de")


def expand(text: str, language: str = "pt") -> str:
    code = language.strip().split("-")[0].lower()
    if code not in LANGUAGES:
        return text
    if code == "de":
        text = re.sub(
            r"\b(\d{1,2}):(\d{2})(\s+Uhr\b)?",
            _clock_de,
            text,
        )
        text = CLOCK.sub(lambda match: _clock(match.group(0), code), text)
    else:
        text = CLOCK.sub(lambda match: _clock(match.group(0), code), text)
    if code == "fr":
        text = ORDINAL_FR.sub(_ordinal_fr, text)
    elif code == "en":
        text = ORDINAL_EN.sub(_ordinal_en, text)
    elif code == "de":
        text = ORDINAL_DE.sub(_ordinal_de, text)
    elif code == "nl":
        text = ORDINAL_NL.sub(_ordinal_nl, text)
    else:
        text = ORDINAL_PT.sub(lambda match: _ordinal_pt(match, code), text)
    text = PREFIX_AMOUNT.sub(lambda match: _prefix_amount(match, code), text)
    text = AMOUNT.sub(lambda match: _amount(match, code), text)
    text = NUMBER.sub(lambda match: _number(match.group(0), code), text)
    for symbol, words in CURRENCY.items():
        text = text.replace(symbol, words[code][1])
    return PERCENT.sub(f" {PERCENT_WORD[code]}", text)
