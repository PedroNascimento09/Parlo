import re

from spoken import (
    AMOUNT,
    CLOCK,
    CURRENCY,
    LANGUAGES,
    NUMBER,
    ORDINAL_DE,
    ORDINAL_EN,
    ORDINAL_FR,
    ORDINAL_NL,
    ORDINAL_PT,
    PERCENT,
    PERCENT_WORD,
    PREFIX_AMOUNT,
    _amount,
    _clock,
    _clock_de,
    _number,
    _ordinal_de,
    _ordinal_en,
    _ordinal_fr,
    _ordinal_nl,
    _ordinal_pt,
    _prefix_amount,
)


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
