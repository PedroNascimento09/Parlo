use super::*;

pub fn provenance(
    engine: &str,
    request: &Request,
    rendered: &Rendered,
    licence: &Option<String>,
) -> Vec<(&'static str, String)> {
    let mut comment = format!(
        "synthetic narration; engine={engine}; voice={}; language={}",
        rendered.voice, request.language
    );
    if let Some(profile) = &request.profile {
        let cloning = request.cloning.as_deref().unwrap_or("skipped");
        comment.push_str(&format!("; profile={profile}; cloning={cloning}"));
    }
    if let Some(licence) = licence {
        comment.push_str(&format!("; licence={licence}"));
    }
    let written = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    comment.push_str(&format!("; written={written}"));
    vec![
        ("INAM", "Parlo synthetic narration".to_string()),
        ("ICMT", comment),
        ("ISFT", format!("Parlo {}", env!("CARGO_PKG_VERSION"))),
    ]
}

pub(crate) fn with_info(wave: &Wav, fields: &[(&str, String)]) -> Vec<u8> {
    let mut list = Vec::new();
    list.extend_from_slice(b"INFO");
    for (id, value) in fields {
        let mut payload = value.as_bytes().to_vec();
        payload.push(0);
        list.extend_from_slice(id.as_bytes());
        list.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        list.extend_from_slice(&payload);
        if payload.len() % 2 == 1 {
            list.push(0);
        }
    }
    let channels = wave.format.channels();
    let rate = wave.format.sample_rate();
    let data_len = (wave.samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + list.len() + 8 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * channels as u32 * 2).to_le_bytes());
    out.extend_from_slice(&(channels * 2).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"LIST");
    out.extend_from_slice(&(list.len() as u32).to_le_bytes());
    out.extend_from_slice(&list);
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in &wave.samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    let size = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&size.to_le_bytes());
    out
}
