// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

pub(crate) fn date_at(chars: &[char], at: usize, table: &Table) -> Option<(usize, String)> {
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

pub(crate) fn iso_date_at(chars: &[char], at: usize, table: &Table) -> Option<(usize, String)> {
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

pub(crate) fn date_phrase(table: &Table, day: u64, month: u64, year: u64) -> Option<String> {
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

pub(crate) fn read_digits(chars: &[char], at: usize, most: u32) -> Option<(usize, u64)> {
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

pub(crate) const EN_ORDINALS: &[&str] = &[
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

pub(crate) fn ordinal(day: u64) -> String {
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

pub(crate) const EN_ONES: &[&str] = &[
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

pub(crate) const EN_TENS: &[&str] = &[
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];
