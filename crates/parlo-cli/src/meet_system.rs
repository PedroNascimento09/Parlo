// SPDX-License-Identifier: AGPL-3.0-only
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

const CHUNK_SECONDS: f32 = 6.0;
const FRAME: usize = 1_600;
const QUIET: f32 = 0.01;
const LOUD_FRAMES: usize = 5;
const MARGIN: usize = 2;

struct Worker {
    stop: Arc<AtomicBool>,
    meeting: String,
}

fn slot() -> &'static Mutex<Option<Worker>> {
    static SLOT: OnceLock<Mutex<Option<Worker>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn lock() -> std::sync::MutexGuard<'static, Option<Worker>> {
    slot()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn running() -> Option<String> {
    lock().as_ref().map(|worker| worker.meeting.clone())
}

pub fn stop() -> bool {
    match lock().take() {
        Some(worker) => {
            worker.stop.store(true, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

pub fn stop_for(meeting: &str) {
    if running().as_deref() == Some(meeting) {
        stop();
    }
}

pub fn start(meeting: &str, host: &str, token: &str, started_at: u64) -> Result<(), String> {
    #[cfg(not(windows))]
    {
        let _ = (meeting, host, token, started_at);
        return Err("capturing what the computer plays is only available on Windows".to_string());
    }
    #[cfg(windows)]
    {
        stop();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let id = meeting.to_string();
        let target = host.to_string();
        let key = token.to_string();
        let started = started_at;
        std::thread::spawn(move || loop {
            if flag.load(Ordering::Relaxed) {
                break;
            }
            let recording = match crate::loopback::capture(CHUNK_SECONDS) {
                Ok(recording) => recording,
                Err(error) => {
                    println!("meeting audio: {error}");
                    break;
                }
            };
            let Some(samples) = speech(&recording.samples) else {
                continue;
            };
            let trimmed = crate::record::Recording {
                format: recording.format,
                samples,
            };
            if let Err(error) = send(&id, &target, &key, started, &trimmed) {
                println!("meeting audio: {error}");
                break;
            }
        });
        *lock() = Some(Worker {
            stop,
            meeting: meeting.to_string(),
        });
        Ok(())
    }
}

fn speech(samples: &[f32]) -> Option<Vec<f32>> {
    let level = |frame: &[f32]| {
        (frame.iter().map(|s| s * s).sum::<f32>() / frame.len().max(1) as f32).sqrt()
    };
    let frames: Vec<f32> = samples.chunks(FRAME).map(level).collect();
    let loud: Vec<usize> = frames
        .iter()
        .enumerate()
        .filter(|(_, level)| **level > QUIET)
        .map(|(index, _)| index)
        .collect();
    if loud.len() < LOUD_FRAMES {
        return None;
    }
    let first = loud.first()?.saturating_sub(MARGIN);
    let last = (*loud.last()? + MARGIN).min(frames.len());
    let from = first * FRAME;
    let to = (last * FRAME).min(samples.len());
    Some(samples[from..to].to_vec())
}

#[cfg(windows)]
fn send(
    meeting: &str,
    host: &str,
    token: &str,
    started_at: u64,
    recording: &crate::record::Recording,
) -> Result<(), String> {
    let wav = parlo_core::wav::write_pcm16(&parlo_core::Wav {
        format: recording.format,
        samples: recording.samples.clone(),
    });
    let now: u64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default();
    let at = now.saturating_sub(started_at);
    let head = format!(
        "POST /meeting/window HTTP/1.1\r\nHost: {host}\r\nx-parlo-token: {token}\r\nx-parlo-meeting: {meeting}\r\nx-parlo-at: {at}\r\nx-parlo-source: system\r\ncontent-type: audio/wav\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        wav.len()
    );
    let mut stream = TcpStream::connect(host)
        .map_err(|error| format!("the engine did not answer on {host}: {error}"))?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(30)))
        .ok();
    stream
        .write_all(head.as_bytes())
        .and_then(|()| stream.write_all(&wav))
        .map_err(|error| error.to_string())?;
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    let text = String::from_utf8_lossy(&answer);
    if !text.starts_with("HTTP/1.1 200") {
        return Err(format!(
            "the meeting refused the sound: {}",
            text.lines().next().unwrap_or("")
        ));
    }
    Ok(())
}
