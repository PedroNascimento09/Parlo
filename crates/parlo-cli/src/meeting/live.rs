// SPDX-License-Identifier: AGPL-3.0-only
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const SAMPLE_RATE: u64 = 16_000;
const SAMPLES_PER_MS: u64 = 16;
const MAX_CHUNK_BYTES: usize = 8 * 1024 * 1024;
const MAX_OFFSET_MS: u64 = 6 * 60 * 60 * 1_000;
const MAX_DATA_BYTES: u64 = MAX_OFFSET_MS * SAMPLES_PER_MS * 2;

static NEXT: AtomicU64 = AtomicU64::new(0);

pub fn save_track(id: &str, track: &str, at_ms: u64, wav: &[u8]) -> Result<(), String> {
    save_track_in(&super::folder(), id, track, at_ms, wav)
}

pub fn save_pcm(id: &str, track: &str, at_ms: u64, samples: &[f32]) -> Result<(), String> {
    save_pcm_in(&super::folder(), id, track, at_ms, samples)
}

pub fn mix(id: &str) -> Result<bool, String> {
    mix_in(&super::folder(), id)
}

fn live_dir(folder: &Path, id: &str) -> PathBuf {
    folder.join("audio").join(id).join("live")
}

fn save_track_in(
    folder: &Path,
    id: &str,
    track: &str,
    at_ms: u64,
    wav: &[u8],
) -> Result<(), String> {
    if wav.is_empty() || wav.len() > MAX_CHUNK_BYTES {
        return Err("a live audio chunk is at most 8 MB".to_string());
    }
    let parsed = parlo_core::wav::read_pcm16(wav).map_err(|error| format!("bad wav: {error}"))?;
    if parsed.format.channels() != 1 || parsed.format.sample_rate() != SAMPLE_RATE as u32 {
        return Err("live audio must be 16 kHz mono pcm16".to_string());
    }
    save_pcm_in(folder, id, track, at_ms, &parsed.samples)
}

fn save_pcm_in(
    folder: &Path,
    id: &str,
    track: &str,
    at_ms: u64,
    samples: &[f32],
) -> Result<(), String> {
    if !matches!(track, "mic" | "system") {
        return Err("a live track is mic or system".to_string());
    }
    if at_ms > MAX_OFFSET_MS {
        return Err("the live track moment is past six hours".to_string());
    }
    if samples.is_empty() {
        return Err("a live audio chunk is empty".to_string());
    }
    if samples.len() * 2 > MAX_CHUNK_BYTES {
        return Err("a live audio chunk is at most 8 MB".to_string());
    }
    super::load_in(folder, id)?;
    let mut raw = Vec::with_capacity(samples.len() * 2);
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        raw.extend_from_slice(&value.to_le_bytes());
    }
    let dir = live_dir(folder, id);
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let counter = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = dir.join(format!(
        "{track}-{at_ms:012}-{}-{counter}.pcm",
        std::process::id()
    ));
    fs::write(&path, &raw).map_err(|error| format!("{}: {error}", path.display()))
}

fn mix_in(folder: &Path, id: &str) -> Result<bool, String> {
    super::path_for(folder, id)?;
    let dir = live_dir(folder, id);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(_) => return Ok(false),
    };
    let mut chunks: Vec<(u64, PathBuf, u64)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("pcm") {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let mut parts = name.split('-');
        let track = parts.next().unwrap_or("");
        if !matches!(track, "mic" | "system") {
            continue;
        }
        let Some(at_ms) = parts.next().and_then(|part| part.parse::<u64>().ok()) else {
            continue;
        };
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let samples = meta.len() / 2;
        if samples == 0 {
            continue;
        }
        chunks.push((at_ms.saturating_mul(SAMPLES_PER_MS), path, samples));
    }
    if chunks.is_empty() {
        let _ = fs::remove_dir_all(&dir);
        return Ok(false);
    }
    let total = chunks
        .iter()
        .map(|(start, _, samples)| start.saturating_add(*samples))
        .max()
        .unwrap_or(0);
    let data_bytes = total.saturating_mul(2);
    if total == 0 || data_bytes > MAX_DATA_BYTES {
        let _ = fs::remove_dir_all(&dir);
        return Err("the live recording is past six hours".to_string());
    }
    chunks.sort_by_key(|(start, _, _)| *start);
    let raw_path = dir.join("mix.raw");
    let mut mixed = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(true)
        .open(&raw_path)
        .map_err(|error| format!("{}: {error}", raw_path.display()))?;
    mixed
        .set_len(data_bytes)
        .map_err(|error| format!("{}: {error}", raw_path.display()))?;
    let mut sound = false;
    let mut chunk_bytes = Vec::new();
    let mut existing = Vec::new();
    for (start, path, samples) in chunks {
        let len = samples as usize * 2;
        chunk_bytes.clear();
        chunk_bytes.resize(len, 0);
        File::open(&path)
            .and_then(|mut file| file.read_exact(&mut chunk_bytes))
            .map_err(|error| format!("{}: {error}", path.display()))?;
        existing.clear();
        existing.resize(len, 0);
        let offset = start.saturating_mul(2);
        mixed
            .seek(SeekFrom::Start(offset))
            .and_then(|_| mixed.read_exact(&mut existing))
            .map_err(|error| format!("{}: {error}", raw_path.display()))?;
        for index in 0..samples as usize {
            let left = i16::from_le_bytes([existing[index * 2], existing[index * 2 + 1]]) as i32;
            let right =
                i16::from_le_bytes([chunk_bytes[index * 2], chunk_bytes[index * 2 + 1]]) as i32;
            if right != 0 {
                sound = true;
            }
            let sum = (left + right).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            let bytes = sum.to_le_bytes();
            existing[index * 2] = bytes[0];
            existing[index * 2 + 1] = bytes[1];
        }
        mixed
            .seek(SeekFrom::Start(offset))
            .and_then(|_| mixed.write_all(&existing))
            .map_err(|error| format!("{}: {error}", raw_path.display()))?;
    }
    drop(mixed);
    if !sound {
        let _ = fs::remove_dir_all(&dir);
        return Ok(false);
    }
    let recordings = folder.join("recordings");
    fs::create_dir_all(&recordings)
        .map_err(|error| format!("{}: {error}", recordings.display()))?;
    let target = recordings.join(format!("{id}.wav"));
    let data_len =
        u32::try_from(data_bytes).map_err(|_| "the live recording is too long".to_string())?;
    let mut out =
        File::create(&target).map_err(|error| format!("{}: {error}", target.display()))?;
    out.write_all(&wav_header(data_len))
        .map_err(|error| format!("{}: {error}", target.display()))?;
    let mut source =
        File::open(&raw_path).map_err(|error| format!("{}: {error}", raw_path.display()))?;
    std::io::copy(&mut source, &mut out)
        .map_err(|error| format!("{}: {error}", target.display()))?;
    drop(source);
    drop(out);
    let _ = fs::remove_dir_all(&dir);
    Ok(true)
}

fn wav_header(data_bytes: u32) -> [u8; 44] {
    let mut header = [0u8; 44];
    header[0..4].copy_from_slice(b"RIFF");
    header[4..8].copy_from_slice(&(36u32.saturating_add(data_bytes)).to_le_bytes());
    header[8..12].copy_from_slice(b"WAVE");
    header[12..16].copy_from_slice(b"fmt ");
    header[16..20].copy_from_slice(&16u32.to_le_bytes());
    header[20..22].copy_from_slice(&1u16.to_le_bytes());
    header[22..24].copy_from_slice(&1u16.to_le_bytes());
    header[24..28].copy_from_slice(&(SAMPLE_RATE as u32).to_le_bytes());
    header[28..32].copy_from_slice(&((SAMPLE_RATE * 2) as u32).to_le_bytes());
    header[32..34].copy_from_slice(&2u16.to_le_bytes());
    header[34..36].copy_from_slice(&16u16.to_le_bytes());
    header[36..40].copy_from_slice(b"data");
    header[40..44].copy_from_slice(&data_bytes.to_le_bytes());
    header
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meeting::Meeting;

    fn temp_folder(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "parlo-live-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temp folder");
        path
    }

    fn a_meeting(folder: &Path, id: &str) {
        let meeting = Meeting {
            id: id.to_string(),
            title: "Call".to_string(),
            started_at: 0,
            segments: Vec::new(),
            speaker_hint: None,
            done: Vec::new(),
            manual: Vec::new(),
        };
        super::super::save_in(folder, &meeting).expect("meeting saved");
    }

    fn wav(samples: &[f32]) -> Vec<u8> {
        parlo_core::wav::write_pcm16(&parlo_core::Wav {
            format: parlo_core::AudioFormat::mono(16_000).expect("format"),
            samples: samples.to_vec(),
        })
    }

    #[test]
    fn two_tracks_mix_at_their_moments() {
        let folder = temp_folder("mix");
        a_meeting(&folder, "m1");
        save_track_in(&folder, "m1", "mic", 0, &wav(&vec![0.5; 16_000])).expect("mic");
        save_track_in(&folder, "m1", "system", 500, &wav(&vec![0.25; 8_000])).expect("system");
        assert!(mix_in(&folder, "m1").expect("mix"));
        let raw = fs::read(folder.join("recordings").join("m1.wav")).expect("recording");
        let parsed = parlo_core::wav::read_pcm16(&raw).expect("wav");
        assert_eq!(parsed.format.channels(), 1);
        assert_eq!(parsed.format.sample_rate(), 16_000);
        assert_eq!(parsed.samples.len(), 16_000);
        assert!((parsed.samples[0] - 0.5).abs() < 0.01);
        assert!((parsed.samples[8_000] - 0.75).abs() < 0.01);
        assert!(!live_dir(&folder, "m1").exists());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_silent_track_leaves_no_recording() {
        let folder = temp_folder("silent");
        a_meeting(&folder, "m1");
        save_track_in(&folder, "m1", "mic", 0, &wav(&vec![0.0; 4_000])).expect("mic");
        assert!(!mix_in(&folder, "m1").expect("mix"));
        assert!(!folder.join("recordings").join("m1.wav").exists());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn bad_tracks_are_refused() {
        let folder = temp_folder("bad");
        a_meeting(&folder, "m1");
        let mono = wav(&[0.5; 100]);
        assert!(save_track_in(&folder, "m1", "other", 0, &mono).is_err());
        assert!(save_track_in(&folder, "m1", "mic", MAX_OFFSET_MS + 1, &mono).is_err());
        let eight_khz = parlo_core::wav::write_pcm16(&parlo_core::Wav {
            format: parlo_core::AudioFormat::mono(8_000).expect("format"),
            samples: vec![0.5; 100],
        });
        assert!(save_track_in(&folder, "m1", "mic", 0, &eight_khz).is_err());
        assert!(save_track_in(&folder, "missing", "mic", 0, &mono).is_err());
        let _ = fs::remove_dir_all(&folder);
    }
}
