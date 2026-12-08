// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
/// One XHTML page as text: block tags become line breaks, a heading becomes a
/// `#` line that `story::parse` reads as a chapter, scripts and styles are
/// dropped, and the entities a manuscript uses are decoded.
pub(crate) fn page_text(html: &str) -> String {
    let mut out = String::new();
    let mut ahead = 0usize;
    while let Some(open) = html[ahead..].find('<') {
        let start = ahead + open;
        out.push_str(&decode(&html[ahead..start]));
        let Some(close) = html[start..].find('>') else {
            ahead = start + 1;
            continue;
        };
        let tag = &html[start + 1..start + close];
        ahead = start + close + 1;
        let closing = tag.starts_with('/');
        let name = tag_name(tag);
        if matches!(name.as_str(), "script" | "style") && !closing {
            let end = html[ahead..]
                .to_ascii_lowercase()
                .find(&format!("</{name}"))
                .map(|found| ahead + found)
                .unwrap_or(html.len());
            ahead = end;
            continue;
        }
        if name == "br" {
            out.push('\n');
        } else if is_block(&name) {
            out.push('\n');
            if is_heading(&name) && !closing {
                out.push_str("# ");
            }
        }
    }
    out.push_str(&decode(&html[ahead..]));
    out
}
pub(crate) fn named(entity: &str) -> Option<String> {
    let lower = entity.to_ascii_lowercase();
    let letter = match lower.as_str() {
        "aacute" => '\u{e1}',
        "agrave" => '\u{e0}',
        "acirc" => '\u{e2}',
        "atilde" => '\u{e3}',
        "auml" => '\u{e4}',
        "aring" => '\u{e5}',
        "eacute" => '\u{e9}',
        "egrave" => '\u{e8}',
        "ecirc" => '\u{ea}',
        "euml" => '\u{eb}',
        "iacute" => '\u{ed}',
        "igrave" => '\u{ec}',
        "icirc" => '\u{ee}',
        "oacute" => '\u{f3}',
        "ograve" => '\u{f2}',
        "ocirc" => '\u{f4}',
        "otilde" => '\u{f5}',
        "ouml" => '\u{f6}',
        "oslash" => '\u{f8}',
        "uacute" => '\u{fa}',
        "ugrave" => '\u{f9}',
        "ucirc" => '\u{fb}',
        "uuml" => '\u{fc}',
        "ccedil" => '\u{e7}',
        "ntilde" => '\u{f1}',
        "szlig" => '\u{df}',
        "amp" => return Some("&".to_string()),
        "lt" => return Some("<".to_string()),
        "gt" => return Some(">".to_string()),
        "quot" => return Some("\"".to_string()),
        "apos" => return Some("'".to_string()),
        "nbsp" => return Some(" ".to_string()),
        "mdash" => return Some("\u{2014}".to_string()),
        "ndash" => return Some("\u{2013}".to_string()),
        "hellip" => return Some("\u{2026}".to_string()),
        "lsquo" => return Some("\u{2018}".to_string()),
        "rsquo" => return Some("\u{2019}".to_string()),
        "ldquo" => return Some("\u{201c}".to_string()),
        "rdquo" => return Some("\u{201d}".to_string()),
        "shy" | "zwsp" => return Some(String::new()),
        _ => return None,
    };
    let upper = entity
        .chars()
        .next()
        .map(|first| first.is_ascii_uppercase())
        .unwrap_or(false);
    let letter = if upper {
        letter.to_uppercase().next().unwrap_or(letter)
    } else {
        letter
    };
    Some(letter.to_string())
}
pub(crate) fn numeric(entity: &str) -> Option<u32> {
    let digits = entity.strip_prefix('#')?;
    match digits.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => digits.parse().ok(),
    }
}
pub(crate) fn decode(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut ahead = 0usize;
    while let Some(found) = text[ahead..].find('&') {
        let start = ahead + found;
        out.push_str(&text[ahead..start]);
        let end = text[start..].find(';').filter(|end| *end <= 12);
        let Some(end) = end else {
            out.push('&');
            ahead = start + 1;
            continue;
        };
        let entity = &text[start + 1..start + end];
        let decoded = named(entity).or_else(|| {
            numeric(entity).and_then(|code| char::from_u32(code).map(|letter| letter.to_string()))
        });
        match decoded {
            Some(value) => out.push_str(&value),
            None => out.push_str(&text[start..start + end + 1]),
        }
        ahead = start + end + 1;
    }
    out.push_str(&text[ahead..]);
    out
}
/// Lines trimmed, one blank line between blocks, nothing blank at either end.
pub(crate) fn tidy(text: &str) -> String {
    let mut out = String::new();
    let mut blank = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            blank = true;
            continue;
        }
        if blank && !out.is_empty() {
            out.push('\n');
        }
        out.push_str(line);
        out.push('\n');
        blank = false;
    }
    out
}
