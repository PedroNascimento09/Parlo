// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const HOST: &str = "127.0.0.1";
const PORT: u16 = 8177;
const RELEASE_FEED: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=10";
const MODEL_URL: &str =
    "https://huggingface.co/unsloth/Qwen3-4B-GGUF/resolve/main/Qwen3-4B-Q4_K_M.gguf";
const MODEL_NAME: &str = "Qwen3 4B";
const SYSTEM: &str = "You are a writing assistant inside a dictation app. Do exactly what the user asks, in the same language as their request. Output only the result: no explanations, no preamble, no closing remarks.";

const MODEL_BYTES: u64 = 2_497_281_312;

pub fn writer_dir() -> PathBuf {
    crate::models::models_root().join("writer")
}

fn bin_dir() -> PathBuf {
    writer_dir().join("bin")
}

fn model_path() -> PathBuf {
    writer_dir().join("model.gguf")
}

fn server_binary() -> Option<PathBuf> {
    find_binary(&bin_dir()).or_else(|| which("llama-server"))
}

fn server_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "llama-server.exe"
    } else {
        "llama-server"
    }
}

fn which(program: &str) -> Option<PathBuf> {
    let paths = std::env::var("PATH").ok()?;
    for folder in std::env::split_paths(&paths) {
        let candidate = folder.join(program);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn find_binary(folder: &Path) -> Option<PathBuf> {
    let name = server_name();
    let direct = folder.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .map(|read| read.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    entries.sort();
    entries
        .iter()
        .find(|path| path.is_dir() && path.join(name).is_file())
        .map(|path| path.join(name))
}

fn fetch_text(url: &str) -> Result<String, String> {
    let output = if cfg!(target_os = "windows") {
        crate::quiet::command("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Invoke-WebRequest -UseBasicParsing -Uri $env:PARLO_FEED_URL).Content",
            ])
            .env("PARLO_FEED_URL", url)
            .output()
    } else {
        crate::quiet::command("curl")
            .args(["-fsSL", "-H", "Accept: application/vnd.github+json", url])
            .output()
    }
    .map_err(|error| format!("cannot reach the download feed: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cannot read the download feed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn part_path(target: &Path) -> PathBuf {
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    target.with_file_name(format!("{name}.part"))
}

/// The download in the air right now. A stopped download leaves its partial
/// file, so the page can show what arrived and the next attempt resumes.
fn download_slot() -> &'static Mutex<Option<Child>> {
    static SLOT: OnceLock<Mutex<Option<Child>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

pub fn download_active() -> bool {
    let Ok(mut slot) = download_slot().lock() else {
        return false;
    };
    let Some(child) = slot.as_mut() else {
        return false;
    };
    match child.try_wait() {
        Ok(Some(_)) => {
            *slot = None;
            false
        }
        Ok(None) => true,
        Err(_) => {
            *slot = None;
            false
        }
    }
}

pub fn cancel_download() -> bool {
    let Ok(mut slot) = download_slot().lock() else {
        return false;
    };
    let Some(mut child) = slot.take() else {
        return false;
    };
    let _ = child.kill();
    let _ = child.wait();
    true
}

fn download_file(url: &str, target: &Path) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("{} could not be created: {error}", parent.display()))?;
    }
    let part = part_path(target);
    let child = crate::quiet::command("curl")
        .args(["-fsSL", "-C", "-", "-o"])
        .arg(&part)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("cannot start the download: {error}"))?;
    {
        let mut slot = download_slot()
            .lock()
            .map_err(|_| "the download state is locked".to_string())?;
        *slot = Some(child);
    }
    let status = {
        let mut slot = download_slot()
            .lock()
            .map_err(|_| "the download state is locked".to_string())?;
        let child = slot.as_mut().expect("the download state was lost");
        let status = child
            .wait()
            .map_err(|error| format!("the download could not be watched: {error}"))?;
        *slot = None;
        status
    };
    if !status.success() {
        return Err(
            "the download did not finish; the part that arrived stays for the next attempt"
                .to_string(),
        );
    }
    fs::rename(&part, target)
        .map_err(|error| format!("{} could not be finished: {error}", target.display()))?;
    Ok(())
}

fn wanted_asset() -> &'static str {
    match std::env::consts::OS {
        "windows" => "llama-bin-win-vulkan-x64.zip",
        "macos" => "llama-bin-macos-arm64.tar.gz",
        _ => "llama-bin-linux-x64.tar.gz",
    }
}

fn release_url() -> Result<String, String> {
    let text = fetch_text(RELEASE_FEED)?;
    let json: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| format!("the release feed is unreadable: {error}"))?;
    let want = wanted_asset();
    let strip = want.trim_start_matches("llama-");
    json.as_array()
        .into_iter()
        .flatten()
        .filter_map(|release| release.get("assets")?.as_array())
        .flatten()
        .find(|asset| {
            asset
                .get("name")
                .and_then(|name| name.as_str())
                .is_some_and(|name| name.starts_with("llama-") && name.ends_with(strip))
        })
        .and_then(|asset| asset.get("browser_download_url"))
        .and_then(|url| url.as_str())
        .map(str::to_string)
        .ok_or_else(|| format!("no llama.cpp release offers {want} yet; try again later"))
}

fn extract(zip: &Path, into: &Path) -> Result<(), String> {
    fs::create_dir_all(into)
        .map_err(|error| format!("{} could not be created: {error}", into.display()))?;
    let output = if cfg!(target_os = "windows") {
        crate::quiet::command("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Expand-Archive -Force -Path $env:PARLO_ZIP -DestinationPath $env:PARLO_OUT",
            ])
            .env("PARLO_ZIP", zip)
            .env("PARLO_OUT", into)
            .output()
    } else if archive_is_tar(zip) {
        crate::quiet::command("tar")
            .args(["-xzf"])
            .arg(zip)
            .arg("-C")
            .arg(into)
            .output()
    } else {
        crate::quiet::command("unzip")
            .args(["-q", "-o"])
            .arg(zip)
            .arg("-d")
            .arg(into)
            .output()
    }
    .map_err(|error| format!("cannot unpack the runtime: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "the runtime could not be unpacked: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(())
}

fn archive_is_tar(zip: &Path) -> bool {
    zip.to_string_lossy().ends_with(".tar.gz")
}

fn download_runtime() -> Result<(), String> {
    let url = release_url()?;
    let zip = bin_dir().join(if wanted_asset().ends_with(".zip") {
        "runtime.zip"
    } else {
        "runtime.tar.gz"
    });
    download_file(&url, &zip)?;
    let staged = bin_dir().join("runtime");
    extract(&zip, &staged)?;
    let _ = fs::remove_file(&zip);
    match server_binary() {
        Some(_) => Ok(()),
        None => Err(
            "the runtime unpacked without llama-server; the layout changed upstream".to_string(),
        ),
    }
}

fn download_model() -> Result<(), String> {
    download_file(MODEL_URL, &model_path())
}

fn server_slot() -> &'static Mutex<Option<Child>> {
    static SLOT: OnceLock<Mutex<Option<Child>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn healthy() -> bool {
    probe(
        &format!("GET /health HTTP/1.1\r\nHost: {HOST}\r\nConnection: close\r\n\r\n"),
        Duration::from_secs(2),
    )
    .map(|head| head.contains("200") || head.contains("no slot available"))
    .unwrap_or(false)
}

fn probe(request: &str, timeout: Duration) -> Result<String, String> {
    let mut stream = TcpStream::connect((HOST, PORT))
        .map_err(|error| format!("the writer is not answering: {error}"))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    stream
        .write_all(request.as_bytes())
        .map_err(|error| error.to_string())?;
    let mut answer = String::new();
    use std::io::Read;
    stream
        .read_to_string(&mut answer)
        .map_err(|error| error.to_string())?;
    Ok(answer)
}

/// How many layers go to the graphics card. The processor is the default
/// because a card too small for the model reads slower than the processor:
/// measured here on a 4 GB Radeon RX 6500 XT, 7.7 tokens a second on the
/// processor against 2.6 with the layers that fitted.
fn layers() -> String {
    match std::env::var("PARLO_WRITER_GPU") {
        Ok(value) if value.trim().eq_ignore_ascii_case("auto") => "auto".to_string(),
        Ok(value) => value
            .trim()
            .parse::<u32>()
            .map(|n| n.min(999))
            .map_or_else(|_| "0".to_string(), |n| n.to_string()),
        Err(_) => "0".to_string(),
    }
}

fn start() -> Result<(), String> {
    let binary = server_binary().ok_or(
        "the writer runtime is not installed; turn the AI writer off and on again to install it",
    )?;
    let model = model_path();
    if !model.is_file() {
        return Err(
            "the writer model is missing; turn the AI writer off and on again to install it"
                .to_string(),
        );
    }
    let mut command = crate::quiet::command(&binary);
    command
        .args(["-m"])
        .arg(&model)
        .args([
            "-c",
            "2048",
            "-ngl",
            &layers(),
            "--host",
            HOST,
            "--port",
            &PORT.to_string(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(parent) = binary.parent() {
        command.current_dir(parent);
    }
    let child = command
        .spawn()
        .map_err(|error| format!("the writer could not start: {error}"))?;
    let mut slot = server_slot()
        .lock()
        .map_err(|_| "the writer state is locked".to_string())?;
    *slot = Some(child);
    drop(slot);
    let deadline = Instant::now() + Duration::from_secs(90);
    while Instant::now() < deadline {
        if healthy() {
            return Ok(());
        }
        let mut slot = server_slot()
            .lock()
            .map_err(|_| "the writer state is locked".to_string())?;
        match slot.as_mut() {
            Some(child) => match child.try_wait() {
                Ok(Some(_)) => {
                    *slot = None;
                    return Err("the writer stopped while loading; this machine may not have a usable graphics card for it".to_string());
                }
                Ok(None) => {}
                Err(error) => return Err(format!("the writer could not be watched: {error}")),
            },
            None => return Err("the writer state was lost".to_string()),
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    Err("the writer took too long to start".to_string())
}

pub fn ensure() -> Result<(), String> {
    if healthy() {
        return Ok(());
    }
    let deadline = Instant::now() + Duration::from_secs(1800);
    while download_active() {
        if healthy() {
            return Ok(());
        }
        if Instant::now() > deadline {
            return Err("the writer download is taking too long".to_string());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    if let Ok(mut slot) = server_slot().lock() {
        if let Some(child) = slot.as_mut() {
            match child.try_wait() {
                Ok(Some(_)) => *slot = None,
                Ok(None) => {
                    let _ = child.kill();
                    *slot = None;
                }
                Err(_) => {}
            }
        }
    }
    if server_binary().is_none() {
        download_runtime()?;
    }
    if !model_path().is_file() {
        download_model()?;
    }
    start()
}

fn build_request(text: &str) -> String {
    let body = serde_json::json!({
        "messages": [
            { "role": "system", "content": SYSTEM },
            { "role": "user", "content": text }
        ],
        "stream": true,
        "temperature": 0.7,
        "max_tokens": 2048,
        "chat_template_kwargs": { "enable_thinking": false }
    });
    body.to_string()
}

fn sse_token(line: &str) -> Option<String> {
    let data = line.strip_prefix("data:")?.trim();
    if data.is_empty() || data == "[DONE]" {
        return None;
    }
    let json: serde_json::Value = serde_json::from_str(data).ok()?;
    let token = json
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|first| first.get("delta"))
        .and_then(|delta| delta.get("content"))?
        .as_str()?;
    (!token.is_empty()).then(|| token.to_string())
}

/// Whether the model is fully on disk, and how many of its bytes arrived, the
/// partial download included, so every surface reads the same size.
pub fn installed() -> (bool, u64) {
    let full = model_path().metadata().map(|meta| meta.len()).unwrap_or(0);
    let partial = part_path(&model_path())
        .metadata()
        .map(|meta| meta.len())
        .unwrap_or(0);
    (full >= MODEL_BYTES, full + partial)
}

pub fn progress() -> f32 {
    let (_, bytes) = installed();
    (bytes as f32 / MODEL_BYTES as f32).min(1.0)
}

pub fn stop() {
    if let Ok(mut slot) = server_slot().lock() {
        if let Some(mut child) = slot.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn state() -> serde_json::Value {
    serde_json::json!({
        "ready": healthy(),
        "model": MODEL_NAME,
        "runtime": server_binary().is_some(),
        "download": download_active(),
        "progress": progress(),
        "bytes": installed().1,
    })
}

pub fn generate(
    request: &str,
    keep_going: impl Fn() -> bool,
    mut on_token: impl FnMut(&str),
) -> Result<String, String> {
    ensure()?;
    let body = build_request(request);
    let head = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: {HOST}:{PORT}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let mut stream = TcpStream::connect((HOST, PORT))
        .map_err(|error| format!("the writer is not answering: {error}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(300)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    stream
        .write_all(head.as_bytes())
        .map_err(|error| error.to_string())?;
    stream
        .write_all(body.as_bytes())
        .map_err(|error| error.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut head = String::new();
    reader
        .read_line(&mut head)
        .map_err(|error| error.to_string())?;
    if !head.contains("200") {
        let mut rest = String::new();
        let _ = reader.read_line(&mut rest);
        return Err(format!("the writer refused the request: {head}{rest}"));
    }
    let mut full = String::new();
    loop {
        if !keep_going() {
            break;
        }
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => return Err(format!("the writer stopped early: {error}")),
        }
        if let Some(token) = sse_token(&line) {
            full.push_str(&token);
            on_token(&token);
        }
    }
    Ok(full)
}

#[cfg(test)]
mod tests {
    use super::{build_request, sse_token, SYSTEM};

    #[test]
    fn a_token_is_read_from_a_streamed_line() {
        let line = "data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}";
        assert_eq!(sse_token(line), Some("hello".to_string()));
    }

    #[test]
    fn done_and_garbage_lines_carry_no_token() {
        assert_eq!(sse_token("data: [DONE]"), None);
        assert_eq!(sse_token(": keep-alive"), None);
        assert_eq!(sse_token("data: not json"), None);
        assert_eq!(sse_token("data: {\"choices\":[{\"delta\":{}}]}"), None);
        assert_eq!(
            sse_token("data: {\"choices\":[{\"delta\":{\"content\":\"\"}}]}"),
            None
        );
    }

    #[test]
    fn the_model_is_told_not_to_think_first() {
        let body: serde_json::Value = serde_json::from_str(&build_request("hello")).unwrap();
        assert_eq!(body["chat_template_kwargs"]["enable_thinking"], false);
    }

    #[test]
    fn the_card_takes_no_layers_unless_asked() {
        std::env::remove_var("PARLO_WRITER_GPU");
        assert_eq!(super::layers(), "0");
        std::env::set_var("PARLO_WRITER_GPU", "Auto");
        assert_eq!(super::layers(), "auto");
        std::env::set_var("PARLO_WRITER_GPU", "12");
        assert_eq!(super::layers(), "12");
        std::env::set_var("PARLO_WRITER_GPU", "nonsense");
        assert_eq!(super::layers(), "0");
        std::env::remove_var("PARLO_WRITER_GPU");
    }

    #[test]
    fn the_request_carries_the_words_and_the_system_prompt() {
        let body: serde_json::Value =
            serde_json::from_str(&build_request("write a poem about the sea")).unwrap();
        assert_eq!(body["stream"], true);
        assert_eq!(body["messages"][1]["content"], "write a poem about the sea");
        assert_eq!(body["messages"][0]["content"], SYSTEM);
        assert!(!SYSTEM.is_empty());
    }
}
