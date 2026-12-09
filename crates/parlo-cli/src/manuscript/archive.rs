// SPDX-License-Identifier: AGPL-3.0-only

use std::io::Read;

use flate2::read::DeflateDecoder;
use std::fs;
use std::path::Path;

use super::*;
pub(crate) const STORED: u16 = 0;
pub(crate) const DEFLATED: u16 = 8;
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
/// The title and the author the file itself names, when it names them.
pub fn names(path: &Path) -> (Option<String>, Option<String>) {
    let epub = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("epub"));
    if !epub {
        return (None, None);
    }
    match fs::read(path) {
        Ok(data) => package_names(&data),
        Err(_) => (None, None),
    }
}
pub(crate) fn bytes(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}
pub(crate) fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let bytes = data.get(at..at + 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}
pub(crate) fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at + 4)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}
pub(crate) struct Entry {
    pub(crate) name: String,
    pub(crate) method: u16,
    pub(crate) compressed: usize,
    pub(crate) offset: usize,
}
/// The entries of a zip, read from its central directory: that is where the
/// sizes of a streamed entry are written, so a local header with zeros is not a
/// trap here.
pub(crate) fn entries(data: &[u8]) -> Result<Vec<Entry>, String> {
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
pub(crate) fn unpack(data: &[u8], entry: &Entry) -> Result<Vec<u8>, String> {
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
pub(crate) fn tags<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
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
pub(crate) fn attribute(tag: &str, name: &str) -> Option<String> {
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
pub(crate) fn resolved(base: &str, href: &str) -> String {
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
pub(crate) fn spine(xml: &str, base: &str) -> Vec<String> {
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
pub(crate) fn is_page(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let page = lower.ends_with(".xhtml") || lower.ends_with(".html") || lower.ends_with(".htm");
    page && !lower.contains("nav") && !lower.contains("toc")
}
