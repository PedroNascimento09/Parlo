// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub(crate) fn words_en(number: u64) -> Option<String> {
    if number < 20 {
        return Some(EN_ONES[number as usize].to_string());
    }
    if number < 100 {
        let tens = EN_TENS[(number / 10) as usize];
        let rest = number % 10;
        return Some(if rest == 0 {
            tens.to_string()
        } else {
            format!("{tens}-{}", EN_ONES[rest as usize])
        });
    }
    if number < 1_000 {
        let hundreds = number / 100;
        let rest = number % 100;
        let head = format!("{} hundred", EN_ONES[hundreds as usize]);
        return Some(if rest == 0 {
            head
        } else {
            format!("{head} and {}", words_en(rest)?)
        });
    }
    for (base, name) in [
        (1_000_000_000u64, "billion"),
        (1_000_000, "million"),
        (1_000, "thousand"),
    ] {
        if number >= base {
            let high = number / base;
            let rest = number % base;
            let head = format!("{} {name}", words_en(high)?);
            return Some(if rest == 0 {
                head
            } else if rest < 100 {
                format!("{head} and {}", words_en(rest)?)
            } else {
                format!("{head} {}", words_en(rest)?)
            });
        }
    }
    None
}

pub(crate) const PT_ONES: &[&str] = &[
    "zero",
    "um",
    "dois",
    "três",
    "quatro",
    "cinco",
    "seis",
    "sete",
    "oito",
    "nove",
    "dez",
    "onze",
    "doze",
    "treze",
    "catorze",
    "quinze",
    "dezasseis",
    "dezassete",
    "dezoito",
    "dezanove",
];

pub(crate) const PT_TENS: &[&str] = &[
    "",
    "",
    "vinte",
    "trinta",
    "quarenta",
    "cinquenta",
    "sessenta",
    "setenta",
    "oitenta",
    "noventa",
];

pub(crate) const PT_HUNDREDS: &[&str] = &[
    "",
    "cento",
    "duzentos",
    "trezentos",
    "quatrocentos",
    "quinhentos",
    "seiscentos",
    "setecentos",
    "oitocentos",
    "novecentos",
];

pub(crate) fn words_pt(number: u64) -> Option<String> {
    if number < 20 {
        return Some(PT_ONES[number as usize].to_string());
    }
    if number < 100 {
        let tens = PT_TENS[(number / 10) as usize];
        let rest = number % 10;
        return Some(if rest == 0 {
            tens.to_string()
        } else {
            format!("{tens} e {}", PT_ONES[rest as usize])
        });
    }
    if number == 100 {
        return Some("cem".to_string());
    }
    if number < 1_000 {
        let hundreds = number / 100;
        let rest = number % 100;
        let head = PT_HUNDREDS[hundreds as usize].to_string();
        return Some(if rest == 0 {
            head
        } else {
            format!("{head} e {}", words_pt(rest)?)
        });
    }
    if number < 1_000_000 {
        let high = number / 1_000;
        let rest = number % 1_000;
        let head = if high == 1 {
            "mil".to_string()
        } else {
            format!("{} mil", words_pt(high)?)
        };
        return Some(join_pt(head, rest, words_pt));
    }
    if number < 1_000_000_000 {
        let high = number / 1_000_000;
        let rest = number % 1_000_000;
        let head = if high == 1 {
            "um milhão".to_string()
        } else {
            format!("{} milhões", words_pt(high)?)
        };
        return Some(join_pt(head, rest, words_pt));
    }
    None
}

pub(crate) fn words_pt_br(number: u64) -> Option<String> {
    match number {
        14 => Some("quatorze".to_string()),
        16 => Some("dezesseis".to_string()),
        17 => Some("dezessete".to_string()),
        19 => Some("dezenove".to_string()),
        _ => words_pt(number),
    }
}

pub(crate) fn join_pt(head: String, rest: u64, words: fn(u64) -> Option<String>) -> String {
    if rest == 0 {
        return head;
    }
    let Some(tail) = words(rest) else {
        return head;
    };
    if rest % 100 == 0 || rest < 100 {
        format!("{head} e {tail}")
    } else {
        format!("{head} {tail}")
    }
}
