// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub(crate) const LANGUAGES: &[&str] = &[
    "ar", "bg", "ca", "cs", "da", "de", "el", "en", "es", "et", "fa", "fi", "fr", "he", "hi", "hr",
    "hu", "id", "is", "it", "ja", "ko", "lt", "lv", "ms", "nl", "no", "pl", "pt", "ro", "ru", "sk",
    "sl", "sr", "sv", "th", "tr", "uk", "vi", "zh",
];

pub(crate) const PT_CURRENCY: &[Currency] = &[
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

pub(crate) const EN_CURRENCY: &[Currency] = &[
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

pub(crate) const PT_UNITS: &[(&str, &str)] = &[
    ("km/h", "quilómetros por hora"),
    ("km", "quilómetros"),
    ("kg", "quilogramas"),
    ("%", "por cento"),
    ("°C", "graus Celsius"),
];

pub(crate) const PT_BR_UNITS: &[(&str, &str)] = &[
    ("km/h", "quilômetros por hora"),
    ("km", "quilômetros"),
    ("kg", "quilogramas"),
    ("%", "por cento"),
    ("°C", "graus Celsius"),
];

pub(crate) const EN_UNITS: &[(&str, &str)] = &[
    ("km/h", "kilometers per hour"),
    ("km", "kilometers"),
    ("kg", "kilograms"),
    ("%", "percent"),
    ("°C", "degrees Celsius"),
];

pub(crate) const PT_ABBREVIATIONS: &[(&str, &str)] = &[
    ("p.ex.", "por exemplo"),
    ("e.g.", "por exemplo"),
    ("i.e.", "isto é"),
    ("etc.", "et cetera"),
];

pub(crate) const EN_ABBREVIATIONS: &[(&str, &str)] = &[
    ("e.g.", "for example"),
    ("i.e.", "that is"),
    ("etc.", "et cetera"),
    ("vs.", "versus"),
];

pub(crate) const PT_MONTHS: &[&str] = &[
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

pub(crate) const EN_MONTHS: &[&str] = &[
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

pub(crate) const PT_DIGITS: &[&str] = &[
    "zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove",
];

pub(crate) const EN_DIGITS: &[&str] = &[
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];

pub(crate) const ES_CURRENCY: &[Currency] = &[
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

pub(crate) const FR_CURRENCY: &[Currency] = &[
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

pub(crate) const DE_CURRENCY: &[Currency] = &[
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

pub(crate) const ES_UNITS: &[(&str, &str)] = &[
    ("km/h", "kilómetros por hora"),
    ("km", "kilómetros"),
    ("kg", "kilogramos"),
    ("%", "por ciento"),
    ("°C", "grados Celsius"),
];

pub(crate) const FR_UNITS: &[(&str, &str)] = &[
    ("km/h", "kilomètres par heure"),
    ("km", "kilomètres"),
    ("kg", "kilogrammes"),
    ("%", "pour cent"),
    ("°C", "degrés Celsius"),
];

pub(crate) const DE_UNITS: &[(&str, &str)] = &[
    ("km/h", "Kilometer pro Stunde"),
    ("km", "Kilometer"),
    ("kg", "Kilogramm"),
    ("%", "Prozent"),
    ("°C", "Grad Celsius"),
];

pub(crate) const ES_ABBREVIATIONS: &[(&str, &str)] = &[
    ("p. ej.", "por ejemplo"),
    ("e.g.", "por ejemplo"),
    ("etc.", "etcétera"),
];

pub(crate) const FR_ABBREVIATIONS: &[(&str, &str)] = &[
    ("p. ex.", "par exemple"),
    ("e.g.", "par exemple"),
    ("etc.", "et cetera"),
];

pub(crate) const DE_ABBREVIATIONS: &[(&str, &str)] = &[
    ("z. B.", "zum Beispiel"),
    ("z.B.", "zum Beispiel"),
    ("usw.", "und so weiter"),
    ("etc.", "et cetera"),
];

pub(crate) const ES_MONTHS: &[&str] = &[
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

pub(crate) const FR_MONTHS: &[&str] = &[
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

pub(crate) const DE_MONTHS: &[&str] = &[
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
