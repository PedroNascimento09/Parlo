// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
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
/// The title and the author an EPUB declares in its package, so a book brought
/// in from a file keeps the name the publisher gave it.
pub fn package_names(data: &[u8]) -> (Option<String>, Option<String>) {
    (
        package_field(data, "dc:title"),
        package_field(data, "dc:creator"),
    )
}
fn package_field(data: &[u8], field: &str) -> Option<String> {
    let entries = entries(data).ok()?;
    let package = entries
        .iter()
        .find(|entry| entry.name.to_ascii_lowercase().ends_with(".opf"))?;
    let xml = String::from_utf8_lossy(&unpack(data, package).ok()?).to_string();
    let start = xml.find(&format!("<{field}"))?;
    let rest = &xml[start..];
    let body = &rest[rest.find('>')? + 1..];
    let text = body[..body.find('<')?].trim();
    (!text.is_empty()).then(|| text.to_string())
}
pub(crate) fn tag_name(tag: &str) -> String {
    tag.trim_start_matches('/')
        .chars()
        .take_while(|letter| letter.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}
pub(crate) fn is_heading(name: &str) -> bool {
    matches!(name, "h1" | "h2" | "h3" | "h4" | "h5" | "h6")
}
pub(crate) fn is_block(name: &str) -> bool {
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
