// SPDX-License-Identifier: AGPL-3.0-only
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

const CAPTURE_SECONDS: f32 = 2.0;
const WINDOW_SAMPLES: usize = 16_000 * 6;
const FRAME: usize = 1_600;
const QUIET: f32 = 0.01;
const LOUD_FRAMES: usize = 5;
const MARGIN: usize = 2;
const PENDING_WAIT: Duration = Duration::from_millis(2_500);

struct Pending(Arc<(Mutex<usize>, Condvar)>);

impl Pending {
    #[cfg(windows)]
    fn new() -> Self {
        Self(Arc::new((Mutex::new(0), Condvar::new())))
    }

    fn wait(&self, limit: Duration) {
        let (lock, condvar) = &*self.0;
        let guard = lock.lock().unwrap_or_else(|error| error.into_inner());
        let (guard, _) = condvar
            .wait_timeout_while(guard, limit, |count| *count > 0)
            .unwrap_or_else(|error| error.into_inner());
        drop(guard);
    }

    #[cfg(windows)]
    fn begin(&self) -> PendingGuard {
        let (lock, _) = &*self.0;
        let mut count = lock.lock().unwrap_or_else(|error| error.into_inner());
        *count += 1;
        PendingGuard(self.clone())
    }

    #[cfg(windows)]
    fn finish(&self) {
        let (lock, condvar) = &*self.0;
        let mut count = lock.lock().unwrap_or_else(|error| error.into_inner());
        *count = count.saturating_sub(1);
        condvar.notify_all();
    }
}

#[cfg(windows)]
impl Clone for Pending {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

#[cfg(windows)]
struct PendingGuard(Pending);

#[cfg(windows)]
impl Drop for PendingGuard {
    fn drop(&mut self) {
        self.0.finish();
    }
}

struct Worker {
    stop: Arc<AtomicBool>,
    meeting: String,
    thread: Option<std::thread::JoinHandle<()>>,
    pending: Pending,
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
    let taken = lock().take();
    let Some(mut worker) = taken else {
        return false;
    };
    worker.stop.store(true, Ordering::Relaxed);
    if let Some(thread) = worker.thread.take() {
        let _ = thread.join();
    }
    worker.pending.wait(PENDING_WAIT);
    true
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
        let pending = Pending::new();
        let sender = pending.clone();
        let thread = std::thread::spawn(move || {
            let mut pending_samples: Vec<f32> = Vec::new();
            let mut pending_start = 0u64;
            loop {
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                let recording = match crate::loopback::capture(CAPTURE_SECONDS) {
                    Ok(recording) => recording,
                    Err(error) => {
                        println!("meeting audio: {error}");
                        break;
                    }
                };
                if !recording.samples.is_empty() {
                    let duration_ms = (recording.samples.len() as u64 * 1_000) / 16_000;
                    let at_ms = now_ms().saturating_sub(started).saturating_sub(duration_ms);
                    if let Err(error) =
                        crate::meeting::live::save_pcm(&id, "system", at_ms, &recording.samples)
                    {
                        println!("meeting track: {error}");
                    }
                    if pending_samples.is_empty() {
                        pending_start = at_ms;
                    }
                    pending_samples.extend_from_slice(&recording.samples);
                }
                if pending_samples.len() >= WINDOW_SAMPLES
                    || (flag.load(Ordering::Relaxed) && !pending_samples.is_empty())
                {
                    let samples = std::mem::take(&mut pending_samples);
                    if let Some((from, speech_samples)) = speech(&samples) {
                        let trimmed_at = pending_start + (from as u64 * 1_000) / 16_000;
                        let trimmed = crate::record::Recording {
                            format: recording.format,
                            samples: speech_samples,
                        };
                        let guard = sender.begin();
                        let meeting_id = id.clone();
                        let host_name = target.clone();
                        let token_key = key.clone();
                        std::thread::spawn(move || {
                            let _guard = guard;
                            if let Err(error) =
                                send(&meeting_id, &host_name, &token_key, trimmed_at, &trimmed)
                            {
                                println!("meeting audio: {error}");
                            }
                        });
                    }
                }
            }
        });
        *lock() = Some(Worker {
            stop,
            meeting: meeting.to_string(),
            thread: Some(thread),
            pending,
        });
        Ok(())
    }
}

fn speech(samples: &[f32]) -> Option<(usize, Vec<f32>)> {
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
    Some((from, samples[from..to].to_vec()))
}

#[cfg(windows)]
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default()
}

#[cfg(windows)]
fn send(
    meeting: &str,
    host: &str,
    token: &str,
    at: u64,
    recording: &crate::record::Recording,
) -> Result<(), String> {
    let wav = parlo_core::wav::write_pcm16(&parlo_core::Wav {
        format: recording.format,
        samples: recording.samples.clone(),
    });
    let extra =
        format!("x-parlo-meeting: {meeting}\r\nx-parlo-at: {at}\r\nx-parlo-source: system\r\n");
    post_wav(host, token, "/meeting/window", &extra, &wav)
}

#[cfg(windows)]
fn post_wav(host: &str, token: &str, path: &str, extra: &str, wav: &[u8]) -> Result<(), String> {
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: {host}\r\nx-parlo-token: {token}\r\n{extra}content-type: audio/wav\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        wav.len()
    );
    let mut stream = TcpStream::connect(host)
        .map_err(|error| format!("the engine did not answer on {host}: {error}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(30))).ok();
    stream
        .write_all(head.as_bytes())
        .and_then(|()| stream.write_all(wav))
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
