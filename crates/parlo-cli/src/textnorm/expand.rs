// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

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

pub(crate) fn table(locale: &str) -> Result<Option<&'static Table>, String> {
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

pub(crate) fn neutral(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn expand(text: &str, table: &Table) -> String {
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

pub(crate) fn url_end(chars: &[char], at: usize) -> Option<usize> {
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

pub(crate) fn range_at(chars: &[char], at: usize, table: &Table) -> Option<(usize, String)> {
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

pub(crate) fn starts_with(chars: &[char], at: usize, needle: &str) -> bool {
    needle
        .chars()
        .enumerate()
        .all(|(offset, character)| chars.get(at + offset) == Some(&character))
}

pub(crate) fn abbreviation_at<'a>(
    chars: &[char],
    at: usize,
    table: &'a Table,
) -> Option<(usize, &'a str)> {
    table
        .abbreviations
        .iter()
        .find(|(short, _)| starts_with(chars, at, short))
        .map(|(short, words)| (short.chars().count(), *words))
}

pub(crate) fn currency_at<'a>(
    chars: &[char],
    at: usize,
    table: &'a Table,
) -> Option<(&'a str, &'a Currency)> {
    table
        .currency
        .iter()
        .find(|currency| starts_with(chars, at, currency.symbol))
        .map(|currency| (currency.symbol, currency))
}

pub(crate) fn unit_at<'a>(
    chars: &[char],
    at: usize,
    table: &'a Table,
) -> Option<(&'a str, &'a str)> {
    table
        .units
        .iter()
        .find(|(unit, _)| starts_with(chars, at, unit))
        .copied()
}

pub(crate) fn number_end(chars: &[char], at: usize) -> usize {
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

pub(crate) fn read_number(
    chars: &[char],
    at: usize,
    table: &Table,
) -> Option<(usize, u64, String)> {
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

pub(crate) fn parse_grouped(whole: &str, group: char) -> Option<u64> {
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

pub(crate) fn spoken_number(integer: &u64, fraction: &str, table: &Table) -> String {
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

pub(crate) fn digits_apart(integer: &u64, table: &Table) -> String {
    integer
        .to_string()
        .chars()
        .map(|digit| table.digits[digit.to_digit(10).unwrap_or(0) as usize])
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn money(integer: &u64, fraction: &str, currency: &Currency, table: &Table) -> String {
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
