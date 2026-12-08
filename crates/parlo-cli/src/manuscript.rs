// SPDX-License-Identifier: AGPL-3.0-only
//! A manuscript a person already has: text and Markdown as they are, and the two
//! containers a book arrives in, an EPUB and a text PDF. The EPUB is a zip whose
//! pages are XHTML, read in the order its package lists them, so a spine that
//! differs from the archive order still reads in the book's order. The PDF is the
//! text its pages draw. A scan carries no text to read, and that is refused by
//! name instead of being guessed at.

use std::fs;
use std::io::Read;
use std::path::Path;

use flate2::read::{DeflateDecoder, ZlibDecoder};

const STORED: u16 = 0;
const DEFLATED: u16 = 8;

/// The text of the manuscript at `path`, ready for `story::parse`.
pub fn read(path: &Path) -> Result<String, String> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match extension.as_str() {
        "txt" | "text" | "md" | "markdown" => fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display())),
        "epub" => from_epub(&bytes(path)?),
        "pdf" => from_pdf(&bytes(path)?),
        other => Err(format!(
            "a manuscript here is txt, markdown, EPUB or a text PDF; {other} needs a reader this build does not have"
        )),
    }
}

fn bytes(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let bytes = data.get(at..at + 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at + 4)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

struct Entry {
    name: String,
    method: u16,
    compressed: usize,
    offset: usize,
}

/// The entries of a zip, read from its central directory: that is where the
/// sizes of a streamed entry are written, so a local header with zeros is not a
/// trap here.
fn entries(data: &[u8]) -> Result<Vec<Entry>, String> {
    let end = (0..data.len().saturating_sub(3))
        .rev()
        .find(|at| data.get(*at..*at + 4) == Some(&b"PK\x05\x06"[..]))
        .ok_or_else(|| "that file is not an EPUB: it has no archive directory".to_string())?;
    let count = u16_at(data, end + 10).unwrap_or(0) as usize;
    let mut cursor = u32_at(data, end + 16).unwrap_or(0) as usize;
    let mut found: Vec<Entry> = Vec::new();
    for _ in 0..count {
        if data.get(cursor..cursor + 4) != Some(&b"PK\x01\x02"[..]) {
            break;
        }
        let method = u16_at(data, cursor + 10).unwrap_or(STORED);
        let compressed = u32_at(data, cursor + 20).unwrap_or(0) as usize;
        let name_length = u16_at(data, cursor + 28).unwrap_or(0) as usize;
        let extra_length = u16_at(data, cursor + 30).unwrap_or(0) as usize;
        let comment_length = u16_at(data, cursor + 32).unwrap_or(0) as usize;
        let offset = u32_at(data, cursor + 42).unwrap_or(0) as usize;
        let name_at = cursor + 46;
        let name = String::from_utf8_lossy(data.get(name_at..name_at + name_length).unwrap_or(&[]))
            .to_string();
        found.push(Entry {
            name,
            method,
            compressed,
            offset,
        });
        cursor = name_at + name_length + extra_length + comment_length;
    }
    if found.is_empty() {
        return Err("that file is not an EPUB: its archive is empty".to_string());
    }
    Ok(found)
}

fn unpack(data: &[u8], entry: &Entry) -> Result<Vec<u8>, String> {
    if data.get(entry.offset..entry.offset + 4) != Some(&b"PK\x03\x04"[..]) {
        return Err(format!(
            "that EPUB's {} is not where its archive says it is",
            entry.name
        ));
    }
    let name_length = u16_at(data, entry.offset + 26).unwrap_or(0) as usize;
    let extra_length = u16_at(data, entry.offset + 28).unwrap_or(0) as usize;
    let start = entry.offset + 30 + name_length + extra_length;
    let bytes = data
        .get(start..start + entry.compressed)
        .ok_or_else(|| format!("that EPUB's {} is cut short", entry.name))?;
    match entry.method {
        STORED => Ok(bytes.to_vec()),
        DEFLATED => {
            let mut out = Vec::new();
            DeflateDecoder::new(bytes)
                .read_to_end(&mut out)
                .map_err(|error| {
                    format!("that EPUB's {} cannot be unpacked: {error}", entry.name)
                })?;
            Ok(out)
        }
        other => Err(format!(
            "that EPUB's {} is packed in a way this build does not read ({other})",
            entry.name
        )),
    }
}

/// Every tag called `name`, without its angle brackets. `<itemref>` is not an
/// `<item>`, because the character after the name has to end the name.
fn tags<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    let mut ahead = 0usize;
    while let Some(open) = xml[ahead..].find('<') {
        let start = ahead + open;
        let body = &xml[start + 1..];
        if body.len() >= name.len() && body[..name.len()].eq_ignore_ascii_case(name) {
            let next = body[name.len()..].chars().next();
            if matches!(next, Some(' ' | '\t' | '\n' | '\r' | '>' | '/')) {
                if let Some(close) = body.find('>') {
                    found.push(&body[..close]);
                    ahead = start + 1 + close + 1;
                    continue;
                }
            }
        }
        ahead = start + 1;
    }
    found
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let pattern = format!("{name}=");
    let mut ahead = 0usize;
    while let Some(found) = lower[ahead..].find(&pattern) {
        let start = ahead + found + pattern.len();
        let rest = tag.get(start..)?;
        let quote = rest.chars().next()?;
        if quote == '"' || quote == '\'' {
            let value = &rest[1..];
            let end = value.find(quote)?;
            return Some(value[..end].to_string());
        }
        ahead = start;
    }
    None
}

fn resolved(base: &str, href: &str) -> String {
    if href.contains(':') {
        return href.to_string();
    }
    let mut parts: Vec<&str> = base
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    for part in href.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// The pages of an EPUB in the order its package lists them.
fn spine(xml: &str, base: &str) -> Vec<String> {
    let mut manifest: Vec<(String, String)> = Vec::new();
    for tag in tags(xml, "item") {
        if let (Some(id), Some(href)) = (attribute(tag, "id"), attribute(tag, "href")) {
            manifest.push((id, resolved(base, &href)));
        }
    }
    let mut order: Vec<String> = Vec::new();
    for tag in tags(xml, "itemref") {
        if let Some(id) = attribute(tag, "idref") {
            if let Some((_, href)) = manifest.iter().find(|(known, _)| *known == id) {
                if !order.contains(href) {
                    order.push(href.clone());
                }
            }
        }
    }
    order
}

fn is_page(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let page = lower.ends_with(".xhtml") || lower.ends_with(".html") || lower.ends_with(".htm");
    page && !lower.contains("nav") && !lower.contains("toc")
}

pub fn from_epub(data: &[u8]) -> Result<String, String> {
    let entries = entries(data)?;
    let package = entries
        .iter()
        .find(|entry| entry.name.to_ascii_lowercase().ends_with(".opf"));
    let mut order: Vec<String> = Vec::new();
    if let Some(package) = package {
        let xml = String::from_utf8_lossy(&unpack(data, package)?).to_string();
        let base = package
            .name
            .rsplit_once('/')
            .map(|(directory, _)| directory.to_string())
            .unwrap_or_default();
        order = spine(&xml, &base);
    }
    if order.is_empty() {
        order = entries
            .iter()
            .filter(|entry| is_page(&entry.name))
            .map(|entry| entry.name.clone())
            .collect();
    }
    let mut body = String::new();
    for name in &order {
        let direct = entries.iter().find(|entry| entry.name == *name);
        let entry = direct.or_else(|| {
            entries
                .iter()
                .find(|entry| entry.name.eq_ignore_ascii_case(name))
        });
        let Some(entry) = entry else { continue };
        let page = String::from_utf8_lossy(&unpack(data, entry)?).to_string();
        body.push_str(&page_text(&page));
        body.push('\n');
    }
    let body = tidy(&body);
    if body.trim().is_empty() {
        return Err("that EPUB carries no text a reader can read".to_string());
    }
    Ok(body)
}

fn tag_name(tag: &str) -> String {
    tag.trim_start_matches('/')
        .chars()
        .take_while(|letter| letter.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn is_heading(name: &str) -> bool {
    matches!(name, "h1" | "h2" | "h3" | "h4" | "h5" | "h6")
}

fn is_block(name: &str) -> bool {
    is_heading(name)
        || matches!(
            name,
            "p" | "div"
                | "br"
                | "li"
                | "ul"
                | "ol"
                | "tr"
                | "table"
                | "section"
                | "article"
                | "header"
                | "footer"
                | "blockquote"
                | "figcaption"
                | "title"
        )
}

/// One XHTML page as text: block tags become line breaks, a heading becomes a
/// `#` line that `story::parse` reads as a chapter, scripts and styles are
/// dropped, and the entities a manuscript uses are decoded.
fn page_text(html: &str) -> String {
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

fn named(entity: &str) -> Option<String> {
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

fn numeric(entity: &str) -> Option<u32> {
    let digits = entity.strip_prefix('#')?;
    match digits.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => digits.parse().ok(),
    }
}

fn decode(text: &str) -> String {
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
fn tidy(text: &str) -> String {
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

fn inflated(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    ZlibDecoder::new(bytes).read_to_end(&mut out).ok()?;
    if out.is_empty() {
        return None;
    }
    Some(out)
}

fn readable(bytes: &[u8]) -> bool {
    if bytes.len() < 8 {
        return false;
    }
    let printable = bytes
        .iter()
        .filter(|byte| matches!(**byte, 0x20..=0x7e | 0x0a | 0x0d))
        .count();
    let draws = bytes
        .windows(2)
        .any(|pair| pair == b"Tj" || pair == b"TJ" || pair == b"BT");
    draws && printable * 10 >= bytes.len() * 6
}

pub fn from_pdf(data: &[u8]) -> Result<String, String> {
    if !data.starts_with(b"%PDF") {
        return Err("that file is not a PDF".to_string());
    }
    let mut body = String::new();
    let mut ahead = 0usize;
    while let Some(found) = data[ahead..]
        .windows(6)
        .position(|window| window == b"stream")
    {
        let after = ahead + found + 6;
        let rest = &data[after..];
        let skip = if rest.starts_with(b"\r\n") {
            2
        } else if rest.starts_with(b"\n") {
            1
        } else {
            0
        };
        let content = after + skip;
        let Some(end) = data[content..]
            .windows(9)
            .position(|window| window == b"endstream")
        else {
            break;
        };
        let stream = &data[content..content + end];
        let drawn = match inflated(stream) {
            Some(plain) if readable(&plain) => plain,
            _ if readable(stream) => stream.to_vec(),
            _ => Vec::new(),
        };
        if !drawn.is_empty() {
            body.push_str(&drawn_text(&drawn));
        }
        ahead = content + end + 9;
    }
    let body = tidy(&body);
    if body.trim().is_empty() {
        return Err(
            "that PDF draws no text; a scan needs OCR, which this build does not do".to_string(),
        );
    }
    Ok(body)
}

fn push_byte(out: &mut String, byte: u8) {
    if byte >= 0x20 || byte == 0x0a || byte == 0x0d || byte == 0x09 {
        out.push(char::from(byte));
    }
}

/// One literal string of a content stream, decoded. `at` is the byte after the
/// opening parenthesis, so the parenthesis a reader sees is not in the text.
fn literal(bytes: &[u8], at: usize) -> (String, usize) {
    let mut out = String::new();
    let mut depth = 0usize;
    let mut index = at;
    while index < bytes.len() {
        let byte = bytes[index];
        match byte {
            b'\\' => {
                index += 1;
                let Some(&next) = bytes.get(index) else { break };
                match next {
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'(' | b')' | b'\\' => out.push(char::from(next)),
                    b'0'..=b'7' => {
                        let mut code = 0u32;
                        let mut taken = 0;
                        while taken < 3 {
                            match bytes.get(index) {
                                Some(digit @ b'0'..=b'7') => {
                                    code = code * 8 + u32::from(digit - b'0');
                                    index += 1;
                                    taken += 1;
                                }
                                _ => break,
                            }
                        }
                        if let Some(letter) = char::from_u32(code) {
                            out.push(letter);
                        }
                        continue;
                    }
                    _ => push_byte(&mut out, next),
                }
                index += 1;
            }
            b'(' => {
                depth += 1;
                out.push('(');
                index += 1;
            }
            b')' => {
                if depth == 0 {
                    return (out, index + 1);
                }
                depth -= 1;
                out.push(')');
                index += 1;
            }
            _ => {
                push_byte(&mut out, byte);
                index += 1;
            }
        }
    }
    (out, index)
}

fn hexadecimal(bytes: &[u8], at: usize) -> (String, usize) {
    let mut digits = String::new();
    let mut index = at + 1;
    while index < bytes.len() && bytes[index] != b'>' {
        let byte = bytes[index];
        if byte.is_ascii_hexdigit() {
            digits.push(char::from(byte));
        }
        index += 1;
    }
    let mut out = String::new();
    for pair in digits.as_bytes().chunks(2) {
        let text = std::str::from_utf8(pair).unwrap_or("");
        if let Ok(value) = u8::from_str_radix(text, 16) {
            push_byte(&mut out, value);
        }
    }
    (out, index + 1)
}

/// The text the operators of one content stream draw, with a line per text
/// position. A negative kerning inside a `TJ` array is a word gap.
fn drawn_text(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut pending: Vec<String> = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        let byte = bytes[index];
        match byte {
            b'(' => {
                let (text, next) = literal(bytes, index + 1);
                pending.push(text);
                index = next;
            }
            b'<' if bytes.get(index + 1) != Some(&b'<') => {
                let (text, next) = hexadecimal(bytes, index);
                pending.push(text);
                index = next;
            }
            b'\'' | b'"' => {
                pending.clear();
                out.push('\n');
                index += 1;
            }
            b'0'..=b'9' | b'-' | b'+' | b'.' => {
                let start = index;
                while index < bytes.len()
                    && matches!(bytes[index], b'0'..=b'9' | b'-' | b'+' | b'.')
                {
                    index += 1;
                }
                let number = std::str::from_utf8(&bytes[start..index])
                    .unwrap_or("")
                    .parse::<f64>()
                    .unwrap_or(0.0);
                if number <= -120.0 && !pending.is_empty() {
                    pending.push(" ".to_string());
                }
            }
            b'A'..=b'Z' | b'a'..=b'z' | b'*' => {
                let start = index;
                while index < bytes.len()
                    && matches!(bytes[index], b'A'..=b'Z' | b'a'..=b'z' | b'*')
                {
                    index += 1;
                }
                match &bytes[start..index] {
                    b"Tj" | b"TJ" => {
                        for part in pending.drain(..) {
                            out.push_str(&part);
                        }
                    }
                    b"Td" | b"TD" | b"T*" | b"Tm" | b"ET" | b"BT" => {
                        pending.clear();
                        out.push('\n');
                    }
                    _ => pending.clear(),
                }
            }
            _ => index += 1,
        }
    }
    for part in pending.drain(..) {
        out.push_str(&part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn deflate(data: &[u8]) -> Vec<u8> {
        let mut encoder =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    }

    fn pack(data: &[u8]) -> Vec<u8> {
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    }

    fn zipped(entries: &[(&str, &str, bool)]) -> Vec<u8> {
        let mut archive: Vec<u8> = Vec::new();
        let mut central: Vec<u8> = Vec::new();
        for (name, body, packed) in entries {
            let data = if *packed {
                deflate(body.as_bytes())
            } else {
                body.as_bytes().to_vec()
            };
            let method: u16 = if *packed { DEFLATED } else { STORED };
            let offset = archive.len() as u32;
            let name = name.as_bytes();
            archive.extend_from_slice(b"PK\x03\x04");
            archive.extend_from_slice(&20u16.to_le_bytes());
            archive.extend_from_slice(&0u16.to_le_bytes());
            archive.extend_from_slice(&method.to_le_bytes());
            archive.extend_from_slice(&0u16.to_le_bytes());
            archive.extend_from_slice(&0u16.to_le_bytes());
            archive.extend_from_slice(&0u32.to_le_bytes());
            archive.extend_from_slice(&(data.len() as u32).to_le_bytes());
            archive.extend_from_slice(&(body.len() as u32).to_le_bytes());
            archive.extend_from_slice(&(name.len() as u16).to_le_bytes());
            archive.extend_from_slice(&0u16.to_le_bytes());
            archive.extend_from_slice(name);
            archive.extend_from_slice(&data);

            central.extend_from_slice(b"PK\x01\x02");
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&method.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u32.to_le_bytes());
            central.extend_from_slice(&(data.len() as u32).to_le_bytes());
            central.extend_from_slice(&(body.len() as u32).to_le_bytes());
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u32.to_le_bytes());
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name);
        }
        let directory = archive.len() as u32;
        archive.extend_from_slice(&central);
        archive.extend_from_slice(b"PK\x05\x06");
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        archive.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        archive.extend_from_slice(&(central.len() as u32).to_le_bytes());
        archive.extend_from_slice(&directory.to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive
    }

    fn book(spine: &[&str]) -> Vec<u8> {
        let package = format!(
            "<?xml version=\"1.0\"?><package><manifest>\
<item id=\"one\" href=\"text/one.xhtml\" media-type=\"application/xhtml+xml\"/>\
<item id=\"two\" href=\"text/two.xhtml\" media-type=\"application/xhtml+xml\"/>\
<item id=\"css\" href=\"style.css\" media-type=\"text/css\"/>\
</manifest><spine>{}</spine></package>",
            spine
                .iter()
                .map(|id| format!("<itemref idref=\"{id}\"/>"))
                .collect::<String>()
        );
        zipped(&[
            ("mimetype", "application/epub+zip", false),
            ("OEBPS/content.opf", package.as_str(), true),
            (
                "OEBPS/text/one.xhtml",
                "<?xml version=\"1.0\"?><html><body><h1>Cap&iacute;tulo Um</h1>\n<p>Era uma vez &amp; outra vez.</p><script>var noise = 1;</script><p>Fim.</p></body></html>",
                true,
            ),
            (
                "OEBPS/text/two.xhtml",
                "<html><body><h1>Dois</h1>\n<p>Segunda p&aacute;gina.</p></body></html>",
                false,
            ),
        ])
    }

    #[test]
    fn a_book_reads_in_the_order_its_package_lists() {
        let text = from_epub(&book(&["two", "one"])).unwrap();
        let two = text.find("Segunda").expect("the second page");
        let one = text.find("outra vez").expect("the first page");
        assert!(two < one, "the spine decides the order:\n{text}");
        assert!(text.contains("Era uma vez & outra vez."), "{text}");
        assert!(!text.contains("noise"), "a script is not text:\n{text}");
    }

    #[test]
    fn a_heading_becomes_the_line_the_parser_reads_as_a_chapter() {
        let text = from_epub(&book(&["one", "two"])).unwrap();
        let chapters = crate::story::parse(&text);
        let titles: Vec<&str> = chapters
            .iter()
            .map(|chapter| chapter.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Capítulo Um", "Dois"], "{text}");
        assert_eq!(chapters[0].lines.len(), 2, "{text}");
        assert_eq!(chapters[0].lines[1].text, "Fim.");
    }

    fn pdf(content: &[u8]) -> Vec<u8> {
        let packed = pack(content);
        let mut file = Vec::new();
        file.extend_from_slice(b"%PDF-1.4\n1 0 obj\n<< /Length ");
        file.extend_from_slice(packed.len().to_string().as_bytes());
        file.extend_from_slice(b" >>\nstream\n");
        file.extend_from_slice(&packed);
        file.extend_from_slice(b"\nendstream\nendobj\n%%EOF\n");
        file
    }

    #[test]
    fn a_text_pdf_answers_the_lines_its_pages_draw() {
        let data = pdf(
            b"BT /F1 12 Tf 72 720 Td (Primeira linha) Tj 0 -14 Td [(Segunda) -300 (linha)] TJ ET",
        );
        let text = from_pdf(&data).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "Primeira linha", "{text}");
        assert_eq!(lines[1], "Segunda linha", "{text}");
    }

    #[test]
    fn a_pdf_that_draws_nothing_names_ocr_instead_of_inventing_text() {
        let data = pdf(b"0 0 100 100 re f");
        let error = from_pdf(&data).unwrap_err();
        assert!(error.contains("OCR"), "{error}");
    }

    #[test]
    fn an_epub_without_pages_is_refused_and_nothing_is_guessed() {
        let empty = zipped(&[("mimetype", "application/epub+zip", false)]);
        let error = from_epub(&empty).unwrap_err();
        assert!(error.contains("no text"), "{error}");
    }

    #[test]
    fn a_container_this_build_cannot_read_is_refused_by_its_name() {
        let error = read(Path::new("book.docx")).unwrap_err();
        assert!(error.contains("docx"), "{error}");
    }
}
