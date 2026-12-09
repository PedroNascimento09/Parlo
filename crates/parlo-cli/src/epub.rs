// SPDX-License-Identifier: AGPL-3.0-only
//! A story becomes an EPUB: the chapters as XHTML, a navigation page, and the
//! metadata a reader shows. Everything is written without compression, which is
//! what the EPUB format asks of the mimetype entry and what every reader reads,
//! so no archive library is needed.

use std::fs;
use std::path::Path;

use crate::story::{Story, StoryLine};

const STORED: u16 = 0;
const DATED: u16 = 0x21;

struct Entry {
    name: String,
    data: Vec<u8>,
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

/// A zip archive of stored entries, in the order given. The first entry must be
/// the mimetype for a reader to recognise the file.
fn archive(entries: &[Entry]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    for entry in entries {
        let crc = crc32(&entry.data);
        let offset = out.len() as u32;
        let size = entry.data.len() as u32;
        let name = entry.name.as_bytes();
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&STORED.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&DATED.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name);
        out.extend_from_slice(&entry.data);

        central.extend_from_slice(b"PK\x01\x02");
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&STORED.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&DATED.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name);
    }
    let directory = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&directory.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn page(title: &str, language: &str, body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<!DOCTYPE html>\n\
<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"{}\">\n\
<head><meta charset=\"utf-8\"/><title>{}</title>\
<link rel=\"stylesheet\" type=\"text/css\" href=\"../style.css\"/></head>\n\
<body>\n{body}</body>\n</html>\n",
        escape(language),
        escape(title)
    )
}

fn sentences(story: &Story, lines: &[StoryLine]) -> String {
    let mut body = String::new();
    for line in lines {
        let name = story
            .characters
            .iter()
            .find(|character| character.id == line.speaker)
            .map(|character| character.name.as_str());
        let text = escape(&line.text);
        match name {
            Some(name) if !name.eq_ignore_ascii_case("narrator") => {
                body.push_str(&format!(
                    "<p><strong>{}</strong> {text}</p>\n",
                    escape(name)
                ));
            }
            _ => body.push_str(&format!("<p>{text}</p>\n")),
        }
    }
    body
}

fn build(story: &Story) -> Vec<Entry> {
    let mut entries = vec![Entry {
        name: "mimetype".to_string(),
        data: b"application/epub+zip".to_vec(),
    }];
    entries.push(Entry {
        name: "META-INF/container.xml".to_string(),
        data: b"<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n\
<rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles>\n\
</container>\n"
            .to_vec(),
    });
    let mut manifest = String::new();
    let mut spine = String::new();
    let mut nav = String::new();
    for (index, chapter) in story.chapters.iter().enumerate() {
        let number = index + 1;
        entries.push(Entry {
            name: format!("OEBPS/text/ch{number}.xhtml"),
            data: page(
                &chapter.title,
                &story.language,
                &sentences(story, &chapter.lines),
            )
            .into_bytes(),
        });
        manifest.push_str(&format!(
            "<item id=\"ch{number}\" href=\"text/ch{number}.xhtml\" media-type=\"application/xhtml+xml\"/>\n"
        ));
        spine.push_str(&format!("<itemref idref=\"ch{number}\"/>\n"));
        nav.push_str(&format!(
            "<li><a href=\"text/ch{number}.xhtml\">{}</a></li>\n",
            escape(&chapter.title)
        ));
    }
    entries.push(Entry {
        name: "OEBPS/style.css".to_string(),
        data: b"body { font-family: serif; line-height: 1.5; }\np { margin: 0 0 0.6em 0; }\n"
            .to_vec(),
    });
    entries.push(Entry {
        name: "OEBPS/nav.xhtml".to_string(),
        data: page(
            &story.title,
            &story.language,
            &format!(
                "<nav epub:type=\"toc\" id=\"toc\"><h1>{}</h1><ol>\n{nav}</ol></nav>\n",
                escape(&story.title)
            ),
        )
        .into_bytes(),
    });
    let creator = story
        .author
        .as_ref()
        .map(|author| format!("<dc:creator>{}</dc:creator>\n", escape(author)))
        .unwrap_or_default();
    let title = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"book\">\n\
<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
<dc:identifier id=\"book\">parlo-{}</dc:identifier>\n\
<dc:title>{}</dc:title>\n\
<dc:language>{}</dc:language>\n\
{creator}</metadata>\n\
<manifest>\n\
<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n\
<item id=\"css\" href=\"style.css\" media-type=\"text/css\"/>\n\
{manifest}</manifest>\n\
<spine>\n\
<itemref idref=\"nav\"/>\n\
{spine}</spine>\n\
</package>\n",
        escape(&story.id),
        escape(&story.title),
        escape(&story.language),
    );
    entries.push(Entry {
        name: "OEBPS/content.opf".to_string(),
        data: title.into_bytes(),
    });
    entries
}

/// Writes the story as an EPUB beside its other files and answers the path.
pub fn write(story: &Story, target: &Path) -> Result<(), String> {
    if story.chapters.is_empty() {
        return Err("a story with no chapters has nothing to export".to_string());
    }
    let bytes = archive(&build(story));
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(target, bytes).map_err(|error| format!("cannot write {}: {error}", target.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{Chapter, Character};

    fn line(id: &str, speaker: &str, text: &str) -> StoryLine {
        StoryLine {
            id: id.to_string(),
            speaker: speaker.to_string(),
            voice: None,
            text: text.to_string(),
            pace: 1.0,
            state: crate::story::PENDING.to_string(),
            out: None,
            seconds: 0.0,
            start: 0.0,
            end: 0.0,
            error: None,
            takes: Vec::new(),
        }
    }

    fn story() -> Story {
        Story {
            id: "s1".to_string(),
            title: "A história & o resto".to_string(),
            author: Some("Ana <escritora>".to_string()),
            year: Some(1930),
            series: None,
            comment: None,
            language: "pt".to_string(),
            state: crate::story::DRAFT.to_string(),
            batch: None,
            error: None,
            rendered: 0,
            cached: 0,
            failed: 0,
            created_at: 1,
            updated_at: 1,
            rules: Vec::new(),
            characters: vec![
                Character {
                    id: "narrator".to_string(),
                    name: "Narrator".to_string(),
                    engine: "piper".to_string(),
                    voice: "pt_PT-tugão-medium".to_string(),
                },
                Character {
                    id: "c1".to_string(),
                    name: "Ana".to_string(),
                    engine: "piper".to_string(),
                    voice: "pt_BR-faber-medium".to_string(),
                },
            ],
            chapters: vec![
                Chapter {
                    id: "ch1".to_string(),
                    title: "Primeiro".to_string(),
                    lines: vec![
                        line("l1", "narrator", "Era uma vez <um> livro."),
                        line("l2", "c1", "Bom dia!"),
                    ],
                },
                Chapter {
                    id: "ch2".to_string(),
                    title: "Segundo".to_string(),
                    lines: vec![line("l3", "narrator", "Fim.")],
                },
            ],
        }
    }

    /// Reads the stored entries back, checking the size and checksum of each one
    /// the way a reader would before using it.
    fn read_stored(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
        let mut at = 0usize;
        let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
        while bytes.len() >= at + 4 && &bytes[at..at + 4] == b"PK\x03\x04" {
            let crc = u32::from_le_bytes(bytes[at + 14..at + 18].try_into().unwrap());
            let size = u32::from_le_bytes(bytes[at + 18..at + 22].try_into().unwrap()) as usize;
            let name_len = u16::from_le_bytes(bytes[at + 26..at + 28].try_into().unwrap()) as usize;
            let extra = u16::from_le_bytes(bytes[at + 28..at + 30].try_into().unwrap()) as usize;
            let name = String::from_utf8(bytes[at + 30..at + 30 + name_len].to_vec()).unwrap();
            let start = at + 30 + name_len + extra;
            let data = bytes[start..start + size].to_vec();
            assert_eq!(
                crc32(&data),
                crc,
                "the checksum of {name} matches its bytes"
            );
            entries.push((name, data));
            at = start + size;
        }
        entries
    }

    #[test]
    fn the_checksum_is_the_one_every_zip_reader_agrees_on() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn an_epub_opens_with_the_mimetype_and_carries_every_chapter() {
        let directory = std::env::temp_dir().join(format!("parlo-epub-{}", std::process::id()));
        let target = directory.join("story.epub");
        write(&story(), &target).expect("an epub");
        let bytes = fs::read(&target).unwrap();
        assert_eq!(&bytes[..4], b"PK\x03\x04");
        let entries = read_stored(&bytes);
        assert_eq!(entries[0].0, "mimetype");
        assert_eq!(entries[0].1, b"application/epub+zip");
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "mimetype",
                "META-INF/container.xml",
                "OEBPS/text/ch1.xhtml",
                "OEBPS/text/ch2.xhtml",
                "OEBPS/style.css",
                "OEBPS/nav.xhtml",
                "OEBPS/content.opf",
            ]
        );
        let opf = &entries[6].1;
        let opf = String::from_utf8_lossy(opf);
        assert!(opf.contains("parlo-s1"), "{opf}");
        assert!(opf.contains("A história &amp; o resto"), "{opf}");
        assert!(opf.contains("<dc:language>pt</dc:language>"), "{opf}");
        assert!(
            opf.contains("<dc:creator>Ana &lt;escritora&gt;</dc:creator>"),
            "{opf}"
        );
        assert!(opf.contains("idref=\"ch2\""), "{opf}");
        let chapter = String::from_utf8_lossy(&entries[2].1);
        assert!(
            chapter.contains("Era uma vez &lt;um&gt; livro."),
            "{chapter}"
        );
        assert!(
            chapter.contains("<strong>Ana</strong> Bom dia!"),
            "{chapter}"
        );
        let nav = String::from_utf8_lossy(&entries[5].1);
        assert!(nav.contains("Segundo"), "{nav}");
        fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn a_story_with_no_chapters_is_not_an_epub() {
        let mut empty = story();
        empty.chapters.clear();
        let target = std::env::temp_dir().join("parlo-empty.epub");
        assert!(write(&empty, &target).is_err());
        assert!(!target.exists());
    }
}
