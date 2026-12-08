// SPDX-License-Identifier: AGPL-3.0-only

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Coverage {
    Locale,
    Neutral,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Normalised {
    pub text: String,
    pub coverage: Coverage,
}

#[derive(Clone, Copy)]
enum DateOrder {
    DayMonth,
    MonthDay,
}

#[derive(Clone, Copy)]
struct Currency {
    symbol: &'static str,
    one: &'static str,
    many: &'static str,
}

struct Table {
    language: &'static str,
    region: &'static str,
    decimal: char,
    group: char,
    date: DateOrder,
    date_separator: char,
    range: &'static str,
    digits: &'static [&'static str],
    decimal_word: &'static str,
    words: fn(u64) -> Option<String>,
    currency: &'static [Currency],
    cents: &'static str,
    and: &'static str,
    units: &'static [(&'static str, &'static str)],
    abbreviations: &'static [(&'static str, &'static str)],
    months: &'static [&'static str],
}

const LANGUAGES: &[&str] = &[
    "ar", "bg", "ca", "cs", "da", "de", "el", "en", "es", "et", "fa", "fi", "fr", "he", "hi", "hr",
    "hu", "id", "is", "it", "ja", "ko", "lt", "lv", "ms", "nl", "no", "pl", "pt", "ro", "ru", "sk",
    "sl", "sr", "sv", "th", "tr", "uk", "vi", "zh",
];

const PT_CURRENCY: &[Currency] = &[
    Currency {
        symbol: "€",
        one: "euro",
        many: "euros",
    },
    Currency {
        symbol: "R$",
        one: "real",
        many: "reais",
    },
    Currency {
        symbol: "$",
        one: "dólar",
        many: "dólares",
    },
    Currency {
        symbol: "£",
        one: "libra",
        many: "libras",
    },
];

const EN_CURRENCY: &[Currency] = &[
    Currency {
        symbol: "$",
        one: "dollar",
        many: "dollars",
    },
    Currency {
        symbol: "€",
        one: "euro",
        many: "euros",
    },
    Currency {
        symbol: "£",
        one: "pound",
        many: "pounds",
    },
];

const PT_UNITS: &[(&str, &str)] = &[
    ("km/h", "quilómetros por hora"),
    ("km", "quilómetros"),
    ("kg", "quilogramas"),
    ("%", "por cento"),
    ("°C", "graus Celsius"),
];

const PT_BR_UNITS: &[(&str, &str)] = &[
    ("km/h", "quilômetros por hora"),
    ("km", "quilômetros"),
    ("kg", "quilogramas"),
    ("%", "por cento"),
    ("°C", "graus Celsius"),
];

const EN_UNITS: &[(&str, &str)] = &[
    ("km/h", "kilometers per hour"),
    ("km", "kilometers"),
    ("kg", "kilograms"),
    ("%", "percent"),
    ("°C", "degrees Celsius"),
];

const PT_ABBREVIATIONS: &[(&str, &str)] = &[
    ("p.ex.", "por exemplo"),
    ("e.g.", "por exemplo"),
    ("i.e.", "isto é"),
    ("etc.", "et cetera"),
];

const EN_ABBREVIATIONS: &[(&str, &str)] = &[
    ("e.g.", "for example"),
    ("i.e.", "that is"),
    ("etc.", "et cetera"),
    ("vs.", "versus"),
];

const PT_MONTHS: &[&str] = &[
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

const EN_MONTHS: &[&str] = &[
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const PT_DIGITS: &[&str] = &[
    "zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove",
];

const EN_DIGITS: &[&str] = &[
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];

const ES_DIGITS: &[&str] = &[
    "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve",
];

const FR_DIGITS: &[&str] = &[
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf",
];

const DE_DIGITS: &[&str] = &[
    "null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun",
];

const ES_ONES: &[&str] = &[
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

const ES_TENS: &[&str] = &[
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

const ES_HUNDREDS: &[&str] = &[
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

fn words_es(number: u64) -> Option<String> {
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

const FR_ONES: &[&str] = &[
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze",
    "douze", "treize", "quatorze", "quinze", "seize",
];

const FR_TENS: &[&str] = &[
    "",
    "",
    "vingt",
    "trente",
    "quarante",
    "cinquante",
    "soixante",
];

fn words_fr(number: u64) -> Option<String> {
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

const DE_ONES: &[&str] = &[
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

const DE_TENS: &[&str] = &[
    "", "", "zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig",
];

fn words_de(number: u64) -> Option<String> {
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

const ES_CURRENCY: &[Currency] = &[
    Currency {
        symbol: "€",
        one: "euro",
        many: "euros",
    },
    Currency {
        symbol: "$",
        one: "dólar",
        many: "dólares",
    },
    Currency {
        symbol: "£",
        one: "libra",
        many: "libras",
    },
];

const FR_CURRENCY: &[Currency] = &[
    Currency {
        symbol: "€",
        one: "euro",
        many: "euros",
    },
    Currency {
        symbol: "$",
        one: "dollar",
        many: "dollars",
    },
    Currency {
        symbol: "£",
        one: "livre",
        many: "livres",
    },
];

const DE_CURRENCY: &[Currency] = &[
    Currency {
        symbol: "€",
        one: "Euro",
        many: "Euro",
    },
    Currency {
        symbol: "$",
        one: "Dollar",
        many: "Dollar",
    },
    Currency {
        symbol: "£",
        one: "Pfund",
        many: "Pfund",
    },
];

const ES_UNITS: &[(&str, &str)] = &[
    ("km/h", "kilómetros por hora"),
    ("km", "kilómetros"),
    ("kg", "kilogramos"),
    ("%", "por ciento"),
    ("°C", "grados Celsius"),
];

const FR_UNITS: &[(&str, &str)] = &[
    ("km/h", "kilomètres par heure"),
    ("km", "kilomètres"),
    ("kg", "kilogrammes"),
    ("%", "pour cent"),
    ("°C", "degrés Celsius"),
];

const DE_UNITS: &[(&str, &str)] = &[
    ("km/h", "Kilometer pro Stunde"),
    ("km", "Kilometer"),
    ("kg", "Kilogramm"),
    ("%", "Prozent"),
    ("°C", "Grad Celsius"),
];

const ES_ABBREVIATIONS: &[(&str, &str)] = &[
    ("p. ej.", "por ejemplo"),
    ("e.g.", "por ejemplo"),
    ("etc.", "etcétera"),
];

const FR_ABBREVIATIONS: &[(&str, &str)] = &[
    ("p. ex.", "par exemple"),
    ("e.g.", "par exemple"),
    ("etc.", "et cetera"),
];

const DE_ABBREVIATIONS: &[(&str, &str)] = &[
    ("z. B.", "zum Beispiel"),
    ("z.B.", "zum Beispiel"),
    ("usw.", "und so weiter"),
    ("etc.", "et cetera"),
];

const ES_MONTHS: &[&str] = &[
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

const FR_MONTHS: &[&str] = &[
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

const DE_MONTHS: &[&str] = &[
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

const TABLES: &[Table] = &[
    Table {
        language: "pt",
        region: "PT",
        decimal: ',',
        group: '.',
        date: DateOrder::DayMonth,
        date_separator: '/',
        range: " a ",
        digits: PT_DIGITS,
        decimal_word: "vírgula",
        words: words_pt,
        currency: PT_CURRENCY,
        cents: "cêntimos",
        and: "e",
        units: PT_UNITS,
        abbreviations: PT_ABBREVIATIONS,
        months: PT_MONTHS,
    },
    Table {
        language: "pt",
        region: "BR",
        decimal: ',',
        group: '.',
        date: DateOrder::DayMonth,
        date_separator: '/',
        range: " a ",
        digits: PT_DIGITS,
        decimal_word: "vírgula",
        words: words_pt_br,
        currency: PT_CURRENCY,
        cents: "centavos",
        and: "e",
        units: PT_BR_UNITS,
        abbreviations: PT_ABBREVIATIONS,
        months: PT_MONTHS,
    },
    Table {
        language: "en",
        region: "US",
        decimal: '.',
        group: ',',
        date: DateOrder::MonthDay,
        date_separator: '/',
        range: " to ",
        digits: EN_DIGITS,
        decimal_word: "point",
        words: words_en,
        currency: EN_CURRENCY,
        cents: "cents",
        and: "and",
        units: EN_UNITS,
        abbreviations: EN_ABBREVIATIONS,
        months: EN_MONTHS,
    },
    Table {
        language: "en",
        region: "GB",
        decimal: '.',
        group: ',',
        date: DateOrder::DayMonth,
        date_separator: '/',
        range: " to ",
        digits: EN_DIGITS,
        decimal_word: "point",
        words: words_en,
        currency: EN_CURRENCY,
        cents: "pence",
        and: "and",
        units: EN_UNITS,
        abbreviations: EN_ABBREVIATIONS,
        months: EN_MONTHS,
    },
    Table {
        language: "es",
        region: "ES",
        decimal: ',',
        group: '.',
        date: DateOrder::DayMonth,
        date_separator: '/',
        range: " a ",
        digits: ES_DIGITS,
        decimal_word: "coma",
        words: words_es,
        currency: ES_CURRENCY,
        cents: "céntimos",
        and: "y",
        units: ES_UNITS,
        abbreviations: ES_ABBREVIATIONS,
        months: ES_MONTHS,
    },
    Table {
        language: "fr",
        region: "FR",
        decimal: ',',
        group: ' ',
        date: DateOrder::DayMonth,
        date_separator: '/',
        range: " à ",
        digits: FR_DIGITS,
        decimal_word: "virgule",
        words: words_fr,
        currency: FR_CURRENCY,
        cents: "centimes",
        and: "et",
        units: FR_UNITS,
        abbreviations: FR_ABBREVIATIONS,
        months: FR_MONTHS,
    },
    Table {
        language: "de",
        region: "DE",
        decimal: ',',
        group: '.',
        date: DateOrder::DayMonth,
        date_separator: '.',
        range: " bis ",
        digits: DE_DIGITS,
        decimal_word: "Komma",
        words: words_de,
        currency: DE_CURRENCY,
        cents: "Cent",
        and: "und",
        units: DE_UNITS,
        abbreviations: DE_ABBREVIATIONS,
        months: DE_MONTHS,
    },
];

pub fn normalise(text: &str, locale: &str) -> Result<Normalised, String> {
    match table(locale)? {
        Some(found) => Ok(Normalised {
            text: expand(text, found),
            coverage: Coverage::Locale,
        }),
        None => Ok(Normalised {
            text: neutral(text),
            coverage: Coverage::Neutral,
        }),
    }
}

fn table(locale: &str) -> Result<Option<&'static Table>, String> {
    let cleaned = locale.trim().replace('_', "-");
    let mut parts = cleaned.split('-');
    let language = parts.next().unwrap_or_default().to_ascii_lowercase();
    let region = parts.next().unwrap_or_default().to_ascii_lowercase();
    if language.len() < 2
        || language.len() > 3
        || !language
            .chars()
            .all(|character| character.is_ascii_alphabetic())
        || !region
            .chars()
            .all(|character| character.is_ascii_alphabetic())
    {
        return Err(format!(
            "{locale} is not a language tag; write it as ll or ll-RR, for example pt-PT"
        ));
    }
    if !LANGUAGES.contains(&language.as_str()) {
        return Err(format!(
            "this build has no table for {locale}; it knows {}",
            LANGUAGES.join(", ")
        ));
    }
    let covered: Vec<&Table> = TABLES
        .iter()
        .filter(|candidate| candidate.language == language)
        .collect();
    if covered.is_empty() {
        return Ok(None);
    }
    if region.is_empty() {
        return Ok(Some(covered[0]));
    }
    match covered
        .iter()
        .find(|candidate| candidate.region.eq_ignore_ascii_case(&region))
    {
        Some(found) => Ok(Some(found)),
        None => {
            let regions: Vec<&str> = covered.iter().map(|candidate| candidate.region).collect();
            Err(format!(
                "this build covers {} but not {locale}; it has {}-{}",
                language,
                language,
                regions.join(", -")
            ))
        }
    }
}

fn neutral(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn expand(text: &str, table: &Table) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut at = 0usize;
    while at < chars.len() {
        if let Some(end) = url_end(&chars, at) {
            out.extend(&chars[at..end]);
            at = end;
            continue;
        }
        if let Some((length, words)) = abbreviation_at(&chars, at, table) {
            let length = length
                + if chars.get(at + length) == Some(&' ') {
                    1
                } else {
                    0
                };
            out.push_str(words);
            out.push(' ');
            at += length;
            continue;
        }
        if let Some((symbol, currency)) = currency_at(&chars, at, table) {
            let mut next = at + symbol.chars().count();
            while chars.get(next) == Some(&' ') {
                next += 1;
            }
            if let Some((end, integer, fraction)) = read_number(&chars, next, table) {
                out.push_str(&money(&integer, &fraction, currency, table));
                out.push(' ');
                at = end;
                continue;
            }
        }
        if chars[at].is_ascii_digit() {
            if let Some((end, words)) = date_at(&chars, at, table) {
                out.push_str(&words);
                at = end;
                continue;
            }
            if let Some((end, words)) = range_at(&chars, at, table) {
                out.push_str(&words);
                at = end;
                continue;
            }
            let raw_end = number_end(&chars, at);
            if let Some((end, integer, fraction)) = read_number(&chars, at, table) {
                let mut next = end;
                while chars.get(next) == Some(&' ') {
                    next += 1;
                }
                if let Some((unit, words)) = unit_at(&chars, next, table) {
                    out.push_str(&spoken_number(&integer, &fraction, table));
                    out.push(' ');
                    out.push_str(words);
                    at = next + unit.chars().count();
                    continue;
                }
                if let Some((symbol, currency)) = currency_at(&chars, next, table) {
                    out.push_str(&money(&integer, &fraction, currency, table));
                    at = next + symbol.chars().count();
                    continue;
                }
                out.push_str(&spoken_number(&integer, &fraction, table));
                at = end;
                continue;
            }
            out.extend(&chars[at..raw_end]);
            at = raw_end;
            continue;
        }
        out.push(chars[at]);
        at += 1;
    }
    neutral(&out)
}

fn url_end(chars: &[char], at: usize) -> Option<usize> {
    let starts = ["https://", "http://", "www."]
        .iter()
        .any(|prefix| starts_with(chars, at, prefix));
    if !starts {
        return None;
    }
    let mut end = at;
    while let Some(character) = chars.get(end) {
        if character.is_whitespace() {
            break;
        }
        end += 1;
    }
    Some(end)
}

fn range_at(chars: &[char], at: usize, table: &Table) -> Option<(usize, String)> {
    if let Some(previous) = at.checked_sub(1).and_then(|before| chars.get(before)) {
        if previous.is_alphanumeric() {
            return None;
        }
    }
    let first = read_digits(chars, at, 4)?;
    if chars.get(first.0) != Some(&'-') {
        return None;
    }
    let second = read_digits(chars, first.0 + 1, 4)?;
    if matches!(chars.get(second.0), Some(character) if character.is_alphanumeric()) {
        return None;
    }
    let left = (table.words)(first.1)?;
    let right = (table.words)(second.1)?;
    Some((second.0, format!("{left}{}{right}", table.range)))
}

fn starts_with(chars: &[char], at: usize, needle: &str) -> bool {
    needle
        .chars()
        .enumerate()
        .all(|(offset, character)| chars.get(at + offset) == Some(&character))
}

fn abbreviation_at<'a>(chars: &[char], at: usize, table: &'a Table) -> Option<(usize, &'a str)> {
    table
        .abbreviations
        .iter()
        .find(|(short, _)| starts_with(chars, at, short))
        .map(|(short, words)| (short.chars().count(), *words))
}

fn currency_at<'a>(chars: &[char], at: usize, table: &'a Table) -> Option<(&'a str, &'a Currency)> {
    table
        .currency
        .iter()
        .find(|currency| starts_with(chars, at, currency.symbol))
        .map(|currency| (currency.symbol, currency))
}

fn unit_at<'a>(chars: &[char], at: usize, table: &'a Table) -> Option<(&'a str, &'a str)> {
    table
        .units
        .iter()
        .find(|(unit, _)| starts_with(chars, at, unit))
        .copied()
}

fn number_end(chars: &[char], at: usize) -> usize {
    let mut end = at;
    while let Some(character) = chars.get(end) {
        if character.is_ascii_digit() || *character == '.' || *character == ',' {
            end += 1;
        } else {
            break;
        }
    }
    end
}

fn read_number(chars: &[char], at: usize, table: &Table) -> Option<(usize, u64, String)> {
    let end = number_end(chars, at);
    if end == at {
        return None;
    }
    let token: String = chars[at..end].iter().collect();
    let (whole, fraction) = match token.split_once(table.decimal) {
        Some((left, right)) => {
            if right.contains(table.decimal)
                || right.is_empty()
                || !right.chars().all(|c| c.is_ascii_digit())
            {
                return None;
            }
            (left, right)
        }
        None => (token.as_str(), ""),
    };
    let integer = if whole.is_empty() {
        0
    } else {
        parse_grouped(whole, table.group)?
    };
    if integer > 999_999_999 {
        return None;
    }
    Some((end, integer, fraction.to_string()))
}

fn parse_grouped(whole: &str, group: char) -> Option<u64> {
    let parts: Vec<&str> = whole.split(group).collect();
    if parts.len() > 1 {
        let head = parts.first()?;
        if head.is_empty() || head.len() > 3 || !head.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        if parts
            .iter()
            .skip(1)
            .any(|part| part.len() != 3 || !part.chars().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
    }
    let joined: String = parts.concat();
    if joined.is_empty() || !joined.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    joined.parse().ok()
}

fn spoken_number(integer: &u64, fraction: &str, table: &Table) -> String {
    let mut words = match (table.words)(*integer) {
        Some(words) => words,
        None => return digits_apart(integer, table),
    };
    if !fraction.is_empty() {
        words.push(' ');
        words.push_str(table.decimal_word);
        words.push(' ');
        for digit in fraction.chars() {
            let index = digit.to_digit(10).unwrap_or(0) as usize;
            words.push_str(table.digits[index]);
            words.push(' ');
        }
        words.pop();
    }
    words
}

fn digits_apart(integer: &u64, table: &Table) -> String {
    integer
        .to_string()
        .chars()
        .map(|digit| table.digits[digit.to_digit(10).unwrap_or(0) as usize])
        .collect::<Vec<_>>()
        .join(" ")
}

fn money(integer: &u64, fraction: &str, currency: &Currency, table: &Table) -> String {
    let unit = if *integer == 1 {
        currency.one
    } else {
        currency.many
    };
    let whole = format!("{} {unit}", (table.words)(*integer).unwrap_or_default());
    if fraction.len() != 2 || fraction == "00" {
        return whole;
    }
    let cents = fraction.parse::<u64>().unwrap_or(0);
    if cents == 0 {
        return whole;
    }
    let cents_words = (table.words)(cents).unwrap_or_else(|| cents.to_string());
    format!("{whole} {} {cents_words} {}", table.and, table.cents)
}

fn date_at(chars: &[char], at: usize, table: &Table) -> Option<(usize, String)> {
    if let Some(found) = iso_date_at(chars, at, table) {
        return Some(found);
    }
    let first = read_digits(chars, at, 2)?;
    if chars.get(first.0) != Some(&table.date_separator) {
        return None;
    }
    let second = read_digits(chars, first.0 + 1, 2)?;
    if chars.get(second.0) != Some(&table.date_separator) {
        return None;
    }
    let year = read_digits(chars, second.0 + 1, 4)?;
    if year.0 - (second.0 + 1) != 4 {
        return None;
    }
    if matches!(chars.get(year.0), Some(character) if character.is_ascii_digit()) {
        return None;
    }
    let (day, month) = match table.date {
        DateOrder::DayMonth => (first.1, second.1),
        DateOrder::MonthDay => (second.1, first.1),
    };
    Some((year.0, date_phrase(table, day, month, year.1)?))
}

fn iso_date_at(chars: &[char], at: usize, table: &Table) -> Option<(usize, String)> {
    let year = read_digits(chars, at, 4)?;
    if year.0 - at != 4 || chars.get(year.0) != Some(&'-') {
        return None;
    }
    let month = read_digits(chars, year.0 + 1, 2)?;
    if month.0 - (year.0 + 1) != 2 || chars.get(month.0) != Some(&'-') {
        return None;
    }
    let day = read_digits(chars, month.0 + 1, 2)?;
    if day.0 - (month.0 + 1) != 2 {
        return None;
    }
    if !(1900..=2099).contains(&year.1) {
        return None;
    }
    Some((day.0, date_phrase(table, day.1, month.1, year.1)?))
}

fn date_phrase(table: &Table, day: u64, month: u64, year: u64) -> Option<String> {
    if !(1..=31).contains(&day) || !(1..=12).contains(&month) {
        return None;
    }
    let (day_words, month_words, year_words) = (
        (table.words)(day)?,
        table.months[(month - 1) as usize],
        (table.words)(year)?,
    );
    Some(match table.language {
        "pt" => format!("{day_words} de {month_words} de {year_words}"),
        "es" => format!("{day_words} de {month_words} de {year_words}"),
        "fr" if day == 1 => format!("premier {month_words} {year_words}"),
        "fr" => format!("{day_words} {month_words} {year_words}"),
        "de" => format!("{day_words} {month_words} {year_words}"),
        _ if table.region == "GB" => format!("{} {month_words}, {year_words}", ordinal(day)),
        _ => format!("{month_words} {}, {year_words}", ordinal(day)),
    })
}

fn read_digits(chars: &[char], at: usize, most: u32) -> Option<(usize, u64)> {
    let mut end = at;
    while end < chars.len() && chars[end].is_ascii_digit() && (end - at) < most as usize {
        end += 1;
    }
    if end == at {
        return None;
    }
    let text: String = chars[at..end].iter().collect();
    Some((end, text.parse().ok()?))
}

const EN_ORDINALS: &[&str] = &[
    "",
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
    "thirteenth",
    "fourteenth",
    "fifteenth",
    "sixteenth",
    "seventeenth",
    "eighteenth",
    "nineteenth",
    "twentieth",
];

fn ordinal(day: u64) -> String {
    if day <= 20 {
        return EN_ORDINALS[day as usize].to_string();
    }
    if day < 30 {
        return format!("twenty-{}", EN_ORDINALS[(day - 20) as usize]);
    }
    if day == 30 {
        return "thirtieth".to_string();
    }
    format!("thirty-{}", EN_ORDINALS[(day - 30) as usize])
}

const EN_ONES: &[&str] = &[
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];

const EN_TENS: &[&str] = &[
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

fn words_en(number: u64) -> Option<String> {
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

const PT_ONES: &[&str] = &[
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

const PT_TENS: &[&str] = &[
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

const PT_HUNDREDS: &[&str] = &[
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

fn words_pt(number: u64) -> Option<String> {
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

fn words_pt_br(number: u64) -> Option<String> {
    match number {
        14 => Some("quatorze".to_string()),
        16 => Some("dezesseis".to_string()),
        17 => Some("dezessete".to_string()),
        19 => Some("dezenove".to_string()),
        _ => words_pt(number),
    }
}

fn join_pt(head: String, rest: u64, words: fn(u64) -> Option<String>) -> String {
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

#[cfg(test)]
mod tests {
    use super::{normalise, Coverage};

    fn text(value: &str, locale: &str) -> String {
        normalise(value, locale).expect("a known locale").text
    }

    #[test]
    fn numbers_follow_the_locale_separators() {
        assert_eq!(
            text("1.234,56", "pt-PT"),
            "mil duzentos e trinta e quatro vírgula cinco seis"
        );
        assert_eq!(
            text("1,234.56", "en-US"),
            "one thousand two hundred and thirty-four point five six"
        );
        assert_eq!(text("2026", "pt-PT"), "dois mil e vinte e seis");
        assert_eq!(text("2026", "en-GB"), "two thousand and twenty-six");
    }

    #[test]
    fn dates_are_read_in_the_order_the_locale_writes_them() {
        assert_eq!(
            text("12/03/2026", "pt-PT"),
            "doze de março de dois mil e vinte e seis"
        );
        assert_eq!(
            text("12/03/2026", "en-US"),
            "December third, two thousand and twenty-six"
        );
        assert_eq!(
            text("12/03/2026", "en-GB"),
            "twelfth March, two thousand and twenty-six"
        );
    }

    #[test]
    fn currencies_units_and_abbreviations_are_words() {
        assert_eq!(text("12 €", "pt-PT"), "doze euros");
        assert_eq!(text("€1", "pt-PT"), "um euro");
        assert_eq!(text("R$ 25", "pt-BR"), "vinte e cinco reais");
        assert_eq!(text("80 km/h", "en-US"), "eighty kilometers per hour");
        assert_eq!(text("80 km/h", "pt-BR"), "oitenta quilômetros por hora");
        assert_eq!(text("Use e.g. this", "en-US"), "Use for example this");
        assert_eq!(text("usar e.g. isto", "pt-PT"), "usar por exemplo isto");
    }

    #[test]
    fn a_language_without_a_table_is_neutral_and_says_so() {
        let answer = normalise("1.234,56 km/h", "it-IT").unwrap();
        assert_eq!(answer.text, "1.234,56 km/h");
        assert_eq!(answer.coverage, Coverage::Neutral);
    }

    #[test]
    fn spanish_french_and_german_read_their_own_numbers() {
        assert_eq!(
            text("1.234 €", "es-ES"),
            "mil doscientos treinta y cuatro euros"
        );
        assert_eq!(
            text("1.234,56", "es-ES"),
            "mil doscientos treinta y cuatro coma cinco seis"
        );
        assert_eq!(text("21", "fr-FR"), "vingt et un");
        assert_eq!(text("71", "fr-FR"), "soixante et onze");
        assert_eq!(text("80", "fr-FR"), "quatre-vingts");
        assert_eq!(text("91", "fr-FR"), "quatre-vingt-onze");
        assert_eq!(text("1234", "de-DE"), "eintausendzweihundertvierunddreißig");
        assert_eq!(text("3 kg", "de-DE"), "drei Kilogramm");
    }

    #[test]
    fn each_locale_writes_its_own_date() {
        assert_eq!(
            text("12/03/2026", "es-ES"),
            "doce de marzo de dos mil veintiséis"
        );
        assert_eq!(
            text("12/03/2026", "fr-FR"),
            "douze mars deux mille vingt-six"
        );
        assert_eq!(
            text("12.03.2026", "de-DE"),
            "zwölf März zweitausendsechsundzwanzig"
        );
        assert_eq!(
            text("2026-03-12", "pt-PT"),
            "doze de março de dois mil e vinte e seis"
        );
    }

    #[test]
    fn a_range_keeps_its_word_and_a_url_is_left_alone() {
        assert_eq!(text("10-20", "pt-PT"), "dez a vinte");
        assert_eq!(text("10-20", "en-US"), "ten to twenty");
        assert_eq!(
            text("https://parlo.example/1.234,56 €", "pt-PT"),
            "https://parlo.example/1.234,56 €"
        );
    }

    #[test]
    fn a_locale_that_does_not_exist_is_refused_not_guessed() {
        let wrong = normalise("1", "xx-YY").unwrap_err();
        assert!(wrong.contains("xx-YY"), "{wrong}");
        let region = normalise("1", "pt-AO").unwrap_err();
        assert!(
            region.contains("pt-AO") && region.contains("pt-PT"),
            "{region}"
        );
        let malformed = normalise("1", "12").unwrap_err();
        assert!(malformed.contains("language tag"), "{malformed}");
    }

    #[test]
    fn a_foreign_separator_is_left_alone() {
        assert_eq!(text("1.234,56", "en-US"), "1.234,56");
    }

    #[test]
    fn space_inside_a_number_is_not_a_group() {
        assert_eq!(text("12 34", "pt-PT"), "doze trinta e quatro");
    }
}
