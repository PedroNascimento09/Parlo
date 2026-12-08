use super::*;

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    crate::media::run(args)
}

pub(crate) fn present(tool: &str) -> bool {
    Command::new(tool)
        .arg("-version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// The retiming stage needs the same two tools dubbing already needs; a machine
/// without them is told so by name.
pub fn check_tools() -> Result<(), String> {
    for tool in ["ffmpeg", "ffprobe"] {
        if !present(tool) {
            return Err(format!(
                "the retiming stage needs {tool}, which is not installed"
            ));
        }
    }
    Ok(())
}

pub(crate) fn chunk<'a>(bytes: &'a [u8], name: &[u8; 4]) -> Option<&'a [u8]> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]])
            as usize;
        let body = at + 8;
        let end = body.checked_add(size)?.min(bytes.len());
        if id == name {
            return Some(&bytes[body..end]);
        }
        at = body + size + (size & 1);
    }
    None
}
