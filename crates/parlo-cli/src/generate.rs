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
const IDLE_SECONDS: u64 = 600;
const RELEASE_FEED: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=10";
const MODEL_URL: &str =
    "https://huggingface.co/unsloth/Qwen3-4B-GGUF/resolve/main/Qwen3-4B-Q4_K_M.gguf";
const GEMMA_URL: &str =
    "https://huggingface.co/unsloth/gemma-4-E4B-it-GGUF/resolve/main/gemma-4-E4B-it-Q4_K_M.gguf";
pub struct WriterModel {
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    pub bytes: u64,
    pub file: &'static str,
}

pub static MODELS: [WriterModel; 2] = [
    WriterModel {
        id: "writer",
        name: "Qwen3 4B",
        url: MODEL_URL,
        bytes: 2_497_281_312,
        file: "model.gguf",
    },
    WriterModel {
        id: "gemma-writer",
        name: "Gemma 4 E4B",
        url: GEMMA_URL,
        bytes: 4_977_171_584,
        file: "gemma.gguf",
    },
];

pub fn model(id: &str) -> Option<&'static WriterModel> {
    MODELS.iter().find(|entry| entry.id == id)
}

fn active_path() -> PathBuf {
    writer_dir().join("active")
}

pub fn active() -> &'static WriterModel {
    let want = fs::read_to_string(active_path())
        .map(|text| text.trim().to_string())
        .unwrap_or_default();
    if let Some(entry) = model(&want) {
        if installed(entry.id).0 {
            return entry;
        }
    }
    MODELS
        .iter()
        .find(|entry| installed(entry.id).0)
        .unwrap_or(&MODELS[0])
}

pub fn is_active(id: &str) -> bool {
    active().id == id
}

pub fn set_active(id: &str) -> Result<(), String> {
    let entry = model(id).ok_or_else(|| format!("there is no writer model called {id}"))?;
    if !installed(entry.id).0 {
        return Err(format!("{} is not installed yet", entry.name));
    }
    fs::write(active_path(), entry.id)
        .map_err(|error| format!("the writer choice could not be saved: {error}"))?;
    stop();
    Ok(())
}

pub fn writer_dir() -> PathBuf {
    crate::models::models_root().join("writer")
}

fn bin_dir() -> PathBuf {
    writer_dir().join("bin")
}

pub fn model_file(id: &str) -> PathBuf {
    writer_dir().join(model(id).map(|entry| entry.file).unwrap_or("model.gguf"))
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

fn server_running() -> &'static Mutex<Option<&'static str>> {
    static SLOT: OnceLock<Mutex<Option<&'static str>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn running_id() -> Option<&'static str> {
    server_running().lock().ok().and_then(|slot| *slot)
}

fn last_use() -> &'static Mutex<Option<Instant>> {
    static SLOT: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn touched() {
    if let Ok(mut slot) = last_use().lock() {
        *slot = Some(Instant::now());
    }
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

/// How many layers go to the graphics card. `auto` is the default: the card
/// takes what fits and the processor takes the rest. `0` forces the
/// processor, a number forces that many layers.
fn layers() -> String {
    match std::env::var("PARLO_WRITER_GPU") {
        Ok(value) if value.trim().eq_ignore_ascii_case("auto") => "auto".to_string(),
        Ok(value) => value
            .trim()
            .parse::<u32>()
            .map(|n| n.min(999))
            .map_or_else(|_| "auto".to_string(), |n| n.to_string()),
        Err(_) => "auto".to_string(),
    }
}

fn start(entry: &WriterModel) -> Result<(), String> {
    let binary = server_binary()
        .ok_or("the writer runtime is not installed; install a writer model again")?;
    let model = model_file(entry.id);
    if !model.is_file() {
        return Err("the writer model is missing; install a writer model again".to_string());
    }
    let device = crate::config::load().writer_device.trim().to_string();
    let mut command = crate::quiet::command(&binary);
    if !device.is_empty() {
        command.args(["--device", &device]);
    }
    command
        .args(["-m"])
        .arg(&model)
        .args([
            "-c",
            "4096",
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
            if let Ok(mut slot) = server_running().lock() {
                *slot = Some(entry.id);
            }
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
    ensure_for(active().id)
}

/// Why the writer cannot start yet, or `None` when its model and runtime are
/// both on disk. Nothing downloads behind the user's back: models come only
/// from the model list that asks first.
pub fn missing() -> Option<String> {
    let entry = active();
    if !installed(entry.id).0 {
        return Some(
            "No writer model is installed. Install one in the island or in Models.".to_string(),
        );
    }
    if server_binary().is_none() {
        return Some(
            "The AI writer runtime is not installed. Install a writer model again.".to_string(),
        );
    }
    None
}

pub fn ensure_for(id: &str) -> Result<(), String> {
    let target = model(id).ok_or_else(|| format!("there is no writer model called {id}"))?;
    if healthy() && running_id() == Some(target.id) {
        return Ok(());
    }
    if let Some(reason) = missing() {
        return Err(reason);
    }
    unload_if_idle();
    stop();
    start(target)
}

pub fn download_model(id: &str) -> Result<(), String> {
    let target = model(id).ok_or_else(|| format!("there is no writer model called {id}"))?;
    let deadline = Instant::now() + Duration::from_secs(1800);
    while download_active() {
        if model_file(target.id).is_file() {
            return Ok(());
        }
        if Instant::now() > deadline {
            return Err("the writer download is taking too long".to_string());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    if server_binary().is_none() {
        download_runtime()?;
    }
    if !model_file(target.id).is_file() {
        download_file(target.url, &model_file(target.id))?;
    }
    Ok(())
}

fn request_body(system: &str, turns: &[(&str, &str)]) -> String {
    let mut messages = vec![serde_json::json!({ "role": "system", "content": system })];
    for (role, content) in turns {
        messages.push(serde_json::json!({ "role": role, "content": content }));
    }
    serde_json::json!({
        "messages": messages,
        "stream": true,
        "temperature": 0.7,
        "max_tokens": 1536,
        "chat_template_kwargs": { "enable_thinking": false }
    })
    .to_string()
}

pub fn chat(
    system: &str,
    turns: &[(&str, &str)],
    keep_going: impl Fn() -> bool,
    mut on_token: impl FnMut(&str),
) -> Result<String, String> {
    ensure()?;
    touched();
    stream(&request_body(system, turns), keep_going, &mut on_token)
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
pub fn installed(id: &str) -> (bool, u64) {
    let file = model_file(id);
    let full = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    let partial = part_path(&file)
        .metadata()
        .map(|meta| meta.len())
        .unwrap_or(0);
    let bytes = model(id).map(|entry| entry.bytes).unwrap_or(0);
    (full >= bytes, full + partial)
}

pub fn progress(id: &str) -> f32 {
    let (_, bytes) = installed(id);
    let size = model(id).map(|entry| entry.bytes).unwrap_or(0);
    if size == 0 {
        return 0.0;
    }
    (bytes as f32 / size as f32).min(1.0)
}

pub fn idle_seconds() -> Option<u64> {
    last_use()
        .lock()
        .ok()
        .and_then(|slot| *slot)
        .map(|at| at.elapsed().as_secs())
}

fn unload_if_idle() {
    if !healthy() || running_id().is_none() {
        return;
    }
    if idle_seconds().is_some_and(|seconds| seconds >= IDLE_SECONDS) {
        stop();
    }
}

pub fn stop() {
    if let Ok(mut slot) = server_slot().lock() {
        if let Some(mut child) = slot.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    if let Ok(mut slot) = server_running().lock() {
        *slot = None;
    }
}

pub fn state() -> serde_json::Value {
    let entry = active();
    let (done, bytes) = installed(entry.id);
    let rows: Vec<serde_json::Value> = MODELS
        .iter()
        .map(|item| {
            let (full, have) = installed(item.id);
            serde_json::json!({
                "id": item.id,
                "name": item.name,
                "installed": full,
                "download": download_active() && !full,
                "progress": progress(item.id),
                "bytes": have,
                "size": item.bytes,
            })
        })
        .collect();
    let devices: Vec<String> = crate::devices::detect()
        .accelerators
        .into_iter()
        .filter(|card| card.usable)
        .map(|card| card.name)
        .collect();
    serde_json::json!({
        "ready": healthy(),
        "device": crate::config::load().writer_device,
        "devices": devices,
        "idle_seconds": idle_seconds(),
        "active": entry.id,
        "model": entry.name,
        "runtime": server_binary().is_some(),
        "download": download_active() && !done,
        "progress": progress(entry.id),
        "bytes": bytes,
        "models": rows,
    })
}

fn stream(
    body: &str,
    keep_going: impl Fn() -> bool,
    on_token: &mut impl FnMut(&str),
) -> Result<String, String> {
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
    use super::{request_body, sse_token};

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
        let body: serde_json::Value =
            serde_json::from_str(&request_body("system", &[("user", "hello")])).unwrap();
        assert_eq!(body["chat_template_kwargs"]["enable_thinking"], false);
    }

    #[test]
    fn the_card_takes_what_fits_by_default() {
        std::env::remove_var("PARLO_WRITER_GPU");
        assert_eq!(super::layers(), "auto");
        std::env::set_var("PARLO_WRITER_GPU", "Auto");
        assert_eq!(super::layers(), "auto");
        std::env::set_var("PARLO_WRITER_GPU", "12");
        assert_eq!(super::layers(), "12");
        std::env::set_var("PARLO_WRITER_GPU", "nonsense");
        assert_eq!(super::layers(), "auto");
        std::env::remove_var("PARLO_WRITER_GPU");
    }

    #[test]
    fn the_writer_table_names_two_models() {
        assert_eq!(super::MODELS.len(), 2);
        assert_eq!(
            super::model("writer").map(|entry| entry.name),
            Some("Qwen3 4B")
        );
        assert_eq!(
            super::model("gemma-writer").map(|entry| entry.name),
            Some("Gemma 4 E4B")
        );
        assert!(super::model("writer").unwrap().bytes > 0);
        assert!(super::model("gemma-writer").unwrap().bytes > 0);
        assert!(super::model("nope").is_none());
    }

    #[test]
    fn the_request_carries_the_words_and_the_system_prompt() {
        let body: serde_json::Value = serde_json::from_str(&request_body(
            "You are a writing assistant.",
            &[("user", "write a poem about the sea")],
        ))
        .unwrap();
        assert_eq!(body["stream"], true);
        assert_eq!(body["messages"][1]["content"], "write a poem about the sea");
        assert_eq!(
            body["messages"][0]["content"],
            "You are a writing assistant."
        );
    }

    #[test]
    fn extra_turns_follow_the_user_message() {
        let body: serde_json::Value = serde_json::from_str(&request_body(
            "system",
            &[
                ("user", "save this"),
                ("assistant", "{\"tool\":\"save_note\"}"),
                ("user", "Tool result: Saved to notes."),
            ],
        ))
        .unwrap();
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[2]["role"], "assistant");
        assert_eq!(messages[3]["role"], "user");
    }
}
