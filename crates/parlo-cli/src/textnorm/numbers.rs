// SPDX-License-Identifier: AGPL-3.0-only

pub(crate) const ES_DIGITS: &[&str] = &[
    "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve",
];

pub(crate) const FR_DIGITS: &[&str] = &[
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf",
];

pub(crate) const DE_DIGITS: &[&str] = &[
    "null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun",
];

pub(crate) const ES_ONES: &[&str] = &[
    "cero",
    "uno",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "once",
    "doce",
    "trece",
    "catorce",
    "quince",
    "dieciséis",
    "diecisiete",
    "dieciocho",
    "diecinueve",
    "veinte",
    "veintiuno",
    "veintidós",
    "veintitrés",
    "veinticuatro",
    "veinticinco",
    "veintiséis",
    "veintisiete",
    "veintiocho",
    "veintinueve",
];

pub(crate) const ES_TENS: &[&str] = &[
    "",
    "",
    "",
    "treinta",
    "cuarenta",
    "cincuenta",
    "sesenta",
    "setenta",
    "ochenta",
    "noventa",
];

pub(crate) const ES_HUNDREDS: &[&str] = &[
    "",
    "ciento",
    "doscientos",
    "trescientos",
    "cuatrocientos",
    "quinientos",
    "seiscientos",
    "setecientos",
    "ochocientos",
    "novecientos",
];

pub(crate) fn words_es(number: u64) -> Option<String> {
    if number < 30 {
        return Some(ES_ONES[number as usize].to_string());
    }
    if number < 100 {
        let tens = number / 10;
        let rest = number % 10;
        return Some(if rest == 0 {
            ES_TENS[tens as usize].to_string()
        } else {
            format!("{} y {}", ES_TENS[tens as usize], ES_ONES[rest as usize])
        });
    }
    if number == 100 {
        return Some("cien".to_string());
    }
    if number < 1_000 {
        let hundreds = number / 100;
        let rest = number % 100;
        let head = ES_HUNDREDS[hundreds as usize].to_string();
        return Some(if rest == 0 {
            head
        } else {
            format!("{head} {}", words_es(rest)?)
        });
    }
    if number < 1_000_000 {
        let thousands = number / 1_000;
        let rest = number % 1_000;
        let head = if thousands == 1 {
            "mil".to_string()
        } else {
            format!("{} mil", words_es(thousands)?)
        };
        return Some(if rest == 0 {
            head
        } else {
            format!("{head} {}", words_es(rest)?)
        });
    }
    if number < 1_000_000_000 {
        let millions = number / 1_000_000;
        let rest = number % 1_000_000;
        let head = if millions == 1 {
            "un millón".to_string()
        } else {
            format!("{} millones", words_es(millions)?)
        };
        return Some(if rest == 0 {
            head
        } else {
            format!("{head} {}", words_es(rest)?)
        });
    }
    None
}

pub(crate) const FR_ONES: &[&str] = &[
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze",
    "douze", "treize", "quatorze", "quinze", "seize",
];

pub(crate) const FR_TENS: &[&str] = &[
    "",
    "",
    "vingt",
    "trente",
    "quarante",
    "cinquante",
    "soixante",
];

pub(crate) fn words_fr(number: u64) -> Option<String> {
    if number <= 16 {
        return Some(FR_ONES[number as usize].to_string());
    }
    if number < 20 {
        return Some(format!("dix-{}", FR_ONES[(number - 10) as usize]));
    }
    if number < 70 {
        let tens = number / 10;
        let rest = number % 10;
        let head = FR_TENS[tens as usize];
        return Some(if rest == 0 {
            head.to_string()
        } else if rest == 1 {
            format!("{head} et un")
        } else {
            format!("{head}-{}", FR_ONES[rest as usize])
        });
    }
    if number < 80 {
        let rest = number - 60;
        return Some(if rest == 11 {
            "soixante et onze".to_string()
        } else {
            format!("soixante-{}", words_fr(rest)?)
        });
    }
    if number == 80 {
        return Some("quatre-vingts".to_string());
    }
    if number < 100 {
        return Some(format!("quatre-vingt-{}", words_fr(number - 80)?));
    }
    if number < 1_000 {
        let hundreds = number / 100;
        let rest = number % 100;
        let head = if hundreds == 1 {
            "cent".to_string()
        } else if rest == 0 {
            format!("{} cents", FR_ONES[hundreds as usize])
        } else {
            format!("{} cent", FR_ONES[hundreds as usize])
        };
        return Some(if rest == 0 {
            head
        } else {
            format!("{head} {}", words_fr(rest)?)
        });
    }
    if number < 1_000_000 {
        let thousands = number / 1_000;
        let rest = number % 1_000;
        let head = if thousands == 1 {
            "mille".to_string()
        } else {
            format!("{} mille", words_fr(thousands)?)
        };
        return Some(if rest == 0 {
            head
        } else {
            format!("{head} {}", words_fr(rest)?)
        });
    }
    if number < 1_000_000_000 {
        let millions = number / 1_000_000;
        let rest = number % 1_000_000;
        let head = if millions == 1 {
            "un million".to_string()
        } else {
            format!("{} millions", words_fr(millions)?)
        };
        return Some(if rest == 0 {
            head
        } else {
            format!("{head} {}", words_fr(rest)?)
        });
    }
    None
}

pub(crate) const DE_ONES: &[&str] = &[
    "null",
    "eins",
    "zwei",
    "drei",
    "vier",
    "fünf",
    "sechs",
    "sieben",
    "acht",
    "neun",
    "zehn",
    "elf",
    "zwölf",
    "dreizehn",
    "vierzehn",
    "fünfzehn",
    "sechzehn",
    "siebzehn",
    "achtzehn",
    "neunzehn",
];

pub(crate) const DE_TENS: &[&str] = &[
    "", "", "zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig",
];

pub(crate) fn words_de(number: u64) -> Option<String> {
    if number < 20 {
        return Some(DE_ONES[number as usize].to_string());
    }
    if number < 100 {
        let tens = number / 10;
        let rest = number % 10;
        return Some(if rest == 0 {
            DE_TENS[tens as usize].to_string()
        } else {
            let unit = if rest == 1 {
                "ein"
            } else {
                DE_ONES[rest as usize]
            };
            format!("{unit}und{}", DE_TENS[tens as usize])
        });
    }
    if number < 1_000 {
        let hundreds = number / 100;
        let rest = number % 100;
        let head = format!(
            "{}hundert",
            if hundreds == 1 {
                "ein"
            } else {
                DE_ONES[hundreds as usize]
            }
        );
        return Some(if rest == 0 {
            head
        } else {
            format!("{head}{}", words_de(rest)?)
        });
    }
    if number < 1_000_000 {
        let thousands = number / 1_000;
        let rest = number % 1_000;
        let head = format!(
            "{}tausend",
            if thousands == 1 {
                "ein".to_string()
            } else {
                words_de(thousands)?
            }
        );
        return Some(if rest == 0 {
            head
        } else {
            format!("{head}{}", words_de(rest)?)
        });
    }
    if number < 1_000_000_000 {
        let millions = number / 1_000_000;
        let rest = number % 1_000_000;
        let head = if millions == 1 {
            "eine Million".to_string()
        } else {
            format!("{} Millionen", words_de(millions)?)
        };
        return Some(if rest == 0 {
            head
        } else {
            format!("{head} {}", words_de(rest)?)
        });
    }
    None
}
