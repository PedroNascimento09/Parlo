// SPDX-License-Identifier: AGPL-3.0-only

use std::io::Write;

use std::path::Path;

use super::*;
pub(crate) fn deflate(data: &[u8]) -> Vec<u8> {
    let mut encoder =
        flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}
pub(crate) fn pack(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}
pub(crate) fn zipped(entries: &[(&str, &str, bool)]) -> Vec<u8> {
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
pub(crate) fn book(spine: &[&str]) -> Vec<u8> {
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
pub(crate) fn a_book_reads_in_the_order_its_package_lists() {
    let text = from_epub(&book(&["two", "one"])).unwrap();
    let two = text.find("Segunda").expect("the second page");
    let one = text.find("outra vez").expect("the first page");
    assert!(two < one, "the spine decides the order:\n{text}");
    assert!(text.contains("Era uma vez & outra vez."), "{text}");
    assert!(!text.contains("noise"), "a script is not text:\n{text}");
}
#[test]
pub(crate) fn a_heading_becomes_the_line_the_parser_reads_as_a_chapter() {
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
#[test]
pub(crate) fn a_book_answers_the_title_and_author_its_package_names() {
    let package = "<?xml version=\"1.0\"?><package><metadata><dc:title>O Livro</dc:title>\
<dc:creator>Ana Silva</dc:creator></metadata><manifest>\
<item id=\"one\" href=\"one.xhtml\" media-type=\"application/xhtml+xml\"/></manifest>\
<spine><itemref idref=\"one\"/></spine></package>";
    let data = zipped(&[
        ("mimetype", "application/epub+zip", false),
        ("OEBPS/content.opf", package, true),
        (
            "OEBPS/one.xhtml",
            "<html><body><h1>Um</h1><p>Texto.</p></body></html>",
            true,
        ),
    ]);
    let (title, author) = package_names(&data);
    assert_eq!(title.as_deref(), Some("O Livro"));
    assert_eq!(author.as_deref(), Some("Ana Silva"));
    let (quiet, unknown) = package_names(&book(&["one", "two"]));
    assert_eq!(quiet, None, "a package that names nothing says nothing");
    assert_eq!(unknown, None);
}
pub(crate) fn pdf(content: &[u8]) -> Vec<u8> {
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
pub(crate) fn a_text_pdf_answers_the_lines_its_pages_draw() {
    let data =
        pdf(b"BT /F1 12 Tf 72 720 Td (Primeira linha) Tj 0 -14 Td [(Segunda) -300 (linha)] TJ ET");
    let text = from_pdf(&data).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "Primeira linha", "{text}");
    assert_eq!(lines[1], "Segunda linha", "{text}");
}
#[test]
pub(crate) fn a_pdf_that_draws_nothing_names_ocr_instead_of_inventing_text() {
    let data = pdf(b"0 0 100 100 re f");
    let error = from_pdf(&data).unwrap_err();
    assert!(error.contains("OCR"), "{error}");
}
#[test]
pub(crate) fn an_epub_without_pages_is_refused_and_nothing_is_guessed() {
    let empty = zipped(&[("mimetype", "application/epub+zip", false)]);
    let error = from_epub(&empty).unwrap_err();
    assert!(error.contains("no text"), "{error}");
}
#[test]
pub(crate) fn a_container_this_build_cannot_read_is_refused_by_its_name() {
    let error = read(Path::new("book.docx")).unwrap_err();
    assert!(error.contains("docx"), "{error}");
}
