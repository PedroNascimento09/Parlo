// SPDX-License-Identifier: AGPL-3.0-only

use std::io::Read;

use flate2::read::ZlibDecoder;

use super::*;
pub(crate) fn inflated(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    ZlibDecoder::new(bytes).read_to_end(&mut out).ok()?;
    if out.is_empty() {
        return None;
    }
    Some(out)
}
pub(crate) fn readable(bytes: &[u8]) -> bool {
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
pub(crate) fn push_byte(out: &mut String, byte: u8) {
    if byte >= 0x20 || byte == 0x0a || byte == 0x0d || byte == 0x09 {
        out.push(char::from(byte));
    }
}
/// One literal string of a content stream, decoded. `at` is the byte after the
/// opening parenthesis, so the parenthesis a reader sees is not in the text.
pub(crate) fn literal(bytes: &[u8], at: usize) -> (String, usize) {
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
pub(crate) fn hexadecimal(bytes: &[u8], at: usize) -> (String, usize) {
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
pub(crate) fn drawn_text(bytes: &[u8]) -> String {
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
