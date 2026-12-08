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
pub(crate) enum DateOrder {
    DayMonth,
    MonthDay,
}

#[derive(Clone, Copy)]
pub(crate) struct Currency {
    pub(crate) symbol: &'static str,
    pub(crate) one: &'static str,
    pub(crate) many: &'static str,
}

pub(crate) struct Table {
    pub(crate) language: &'static str,
    pub(crate) region: &'static str,
    pub(crate) decimal: char,
    pub(crate) group: char,
    pub(crate) date: DateOrder,
    pub(crate) date_separator: char,
    pub(crate) range: &'static str,
    pub(crate) digits: &'static [&'static str],
    pub(crate) decimal_word: &'static str,
    pub(crate) words: fn(u64) -> Option<String>,
    pub(crate) currency: &'static [Currency],
    pub(crate) cents: &'static str,
    pub(crate) and: &'static str,
    pub(crate) units: &'static [(&'static str, &'static str)],
    pub(crate) abbreviations: &'static [(&'static str, &'static str)],
    pub(crate) months: &'static [&'static str],
}
