// SPDX-License-Identifier: AGPL-3.0-only
#![windows_subsystem = "windows"]

use std::collections::hash_map::RandomState;
use std::fs::OpenOptions;
use std::hash::{BuildHasher, Hasher};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::webview::{PermissionKind, PermissionResponse};
use tauri::{Manager, PhysicalPosition, PhysicalSize, RunEvent, Url, WebviewWindow};

mod island;
mod presence;

const READY_TIMEOUT: Duration = Duration::from_secs(240);
const INSTANCE_PORT: u16 = 47_911;
const SERVER_PORT: u16 = 47_912;
const WAKE: &[u8] = b"parlo-show\n";

static INSTANCE: OnceLock<TcpListener> = OnceLock::new();
const ISLAND_WIDTH: f64 = 420.0;
const ISLAND_HEIGHT: f64 = 120.0;
const ISLAND_MARGIN: f64 = 24.0;
const MEETING_WIDTH: f64 = 420.0;
const MEETING_HEIGHT: f64 = 300.0;
const MEETING_MARGIN: f64 = 24.0;

struct Engine(Mutex<Option<Child>>);

struct Address(Mutex<Option<(u16, String)>>);

fn main() {
    let listener = match claim_instance() {
        Some(listener) => listener,
        None => {
            wake_running();
            return;
        }
    };
    let _ = INSTANCE.set(listener);
    let app = tauri::Builder::default()
        .on_permission_request(|_webview, kind| match kind {
            PermissionKind::Microphone => PermissionResponse::Allow,
            _ => PermissionResponse::Default,
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            let window = app
                .get_webview_window("main")
                .ok_or("the main window is missing")?;
            if std::env::args().any(|arg| arg == "--hidden") {
                let _ = window.hide();
            }
            app.manage(Engine(Mutex::new(None)));
            app.manage(Address(Mutex::new(None)));
            if let Err(error) = presence::install(app.handle()) {
                note(&format!("the tray presence is not available: {error}"));
            }
            island::listen(app.handle().clone());
            lift_on_wake(app.handle().clone());
            let handle = app.handle().clone();
            std::thread::spawn(move || serve(handle, window));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            retry_engine,
            open_meeting_pad,
            read_meeting,
            open_settings
        ])
        .build(tauri::generate_context!())
        .expect("cannot build the window");

    app.run(|handle, event| {
        if let RunEvent::Exit = event {
            stop(handle);
        }
    });
}

fn claim_instance() -> Option<TcpListener> {
    TcpListener::bind(("127.0.0.1", INSTANCE_PORT)).ok()
}

fn wake_running() -> bool {
    TcpStream::connect(("127.0.0.1", INSTANCE_PORT))
        .and_then(|mut stream| stream.write_all(WAKE))
        .is_ok()
}

fn lift_on_wake(handle: tauri::AppHandle) {
    let Some(listener) = INSTANCE.get() else {
        return;
    };
    let Ok(listener) = listener.try_clone() else {
        note(
            "the instance listener cannot be shared, so a second launch will not lift this window",
        );
        return;
    };
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else {
                continue;
            };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut line = String::new();
            let _ = stream.read_to_string(&mut line);
            if !line.starts_with("parlo-show") {
                continue;
            }
            let _ = stream.write_all(b"ok\n");
            match handle.get_webview_window("main") {
                Some(window) => {
                    let _ = window.show();
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
                None => note("a second launch found no main window to show"),
            }
        }
    });
}

fn serve(handle: tauri::AppHandle, window: WebviewWindow) {
    let (child, port, token) = match launch() {
        Ok(started) => started,
        Err(error) => {
            note(&error);
            return fail(&window);
        }
    };

    if let Some(engine) = handle.try_state::<Engine>() {
        if let Ok(mut slot) = engine.0.lock() {
            *slot = Some(child);
        }
    }

    if !ready(port) {
        note(&format!("the engine did not answer on port {port}"));
        stop(&handle);
        return fail(&window);
    }

    if let Some(address) = handle.try_state::<Address>() {
        if let Ok(mut slot) = address.0.lock() {
            *slot = Some((port, token.clone()));
        }
    }

    if let Ok(path) = std::env::var("PARLO_APP_PROBE") {
        if let Ok(mut file) = std::fs::File::create(path) {
            let _ = writeln!(file, "{{\"port\":{port},\"token\":\"{token}\"}}");
        }
    }

    match Url::parse(&format!("http://127.0.0.1:{port}/?t={token}")) {
        Ok(url) => {
            if let Err(error) = window.navigate(url) {
                note(&format!("cannot open the app: {error}"));
                fail(&window);
            }
        }
        Err(error) => {
            note(&format!("cannot build the app address: {error}"));
            fail(&window);
        }
    }

    show_island(&handle, port, &token);

    let watcher = handle.clone();
    let watch_token = token.clone();
    std::thread::spawn(move || watch_island(watcher, port, watch_token));
}

fn show_island(handle: &tauri::AppHandle, port: u16, token: &str) {
    let Some(window) = handle.get_webview_window("island") else {
        note("the dictation island is missing from the window list");
        return;
    };
    place(&window);
    let selftest = if std::env::var("PARLO_SELFTEST_TRANSCRIPT").is_ok() {
        "&selftest=1"
    } else {
        ""
    };
    match Url::parse(&format!(
        "http://127.0.0.1:{port}/island?t={token}{selftest}"
    )) {
        Ok(url) => {
            if let Err(error) = window.navigate(url) {
                note(&format!("cannot open the dictation island: {error}"));
            }
        }
        Err(error) => note(&format!("cannot build the island address: {error}")),
    }
}

pub fn captions_toggle(handle: &tauri::AppHandle) {
    surface_toggle(handle, "captions", "/captions");
}

pub fn undo_last(handle: &tauri::AppHandle) {
    let address = handle
        .try_state::<Address>()
        .and_then(|address| address.0.lock().ok().and_then(|slot| slot.clone()));
    let Some((port, token)) = address else {
        note("undo needs the engine address, which is not ready yet");
        return;
    };
    match post(port, &token, "/undo") {
        Ok(answer) => note(&format!("undo: {answer}")),
        Err(error) => note(&format!("undo: {error}")),
    }
}

#[tauri::command]
fn open_settings(handle: tauri::AppHandle, page: String) -> Result<(), String> {
    let Some(window) = handle.get_webview_window("main") else {
        return Err("the main window is missing".to_string());
    };
    let hash = page.replace(['"', '\\'], "");
    window
        .eval(format!("location.hash = \"#/{hash}\";"))
        .map_err(|error| error.to_string())?;
    let _ = window.show();
    let _ = window.set_focus();
    Ok(())
}

fn post(port: u16, token: &str, path: &str) -> Result<String, String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).map_err(|error| error.to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let request = format!(
        "POST {path} HTTP/1.1\nHost: 127.0.0.1\nAuthorization: Bearer {token}\nContent-Length: 0\nConnection: close\n\n"
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|error| error.to_string())?;
    let mut answer = String::new();
    stream
        .read_to_string(&mut answer)
        .map_err(|error| error.to_string())?;
    Ok(answer.lines().last().unwrap_or("").trim().to_string())
}

pub fn meeting_toggle(handle: &tauri::AppHandle) {
    let window = match handle.get_webview_window("meeting") {
        Some(window) => window,
        None => match create_surface_window(handle, "meeting") {
            Some(window) => window,
            None => {
                note("the meeting pad could not be created");
                return;
            }
        },
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.eval("window.__parloPadEnd && window.__parloPadEnd()");
        let _ = window.hide();
        return;
    }
    let address = handle
        .try_state::<Address>()
        .and_then(|address| address.0.lock().ok().and_then(|slot| slot.clone()));
    let Some((port, token)) = address else {
        note("the meeting pad needs the engine address, which is not ready yet");
        return;
    };
    let loaded = window
        .url()
        .map(|url| url.path().starts_with("/meeting-pad"))
        .unwrap_or(false);
    if !loaded {
        match Url::parse(&format!("http://127.0.0.1:{port}/meeting-pad?t={token}")) {
            Ok(url) => {
                if let Err(error) = window.navigate(url) {
                    note(&format!("cannot open the meeting pad: {error}"));
                    return;
                }
                place_meeting(&window);
            }
            Err(error) => {
                note(&format!("cannot build the meeting pad address: {error}"));
                return;
            }
        }
    }
    if let Err(error) = window.show() {
        note(&format!("the meeting pad did not appear: {error}"));
    }
    let _ = window.set_focus();
}

fn place_meeting(window: &WebviewWindow) {
    let monitor = window
        .cursor_position()
        .ok()
        .and_then(|cursor| window.monitor_from_point(cursor.x, cursor.y).ok().flatten())
        .or_else(|| window.current_monitor().ok().flatten())
        .or_else(|| window.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else {
        note("no monitor was reported, the meeting pad keeps its default place");
        return;
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let origin = area.position;
    let screen = area.size;
    let margin = (MEETING_MARGIN * scale) as i32;
    let width = ((MEETING_WIDTH * scale) as u32).min(screen.width);
    let height = ((MEETING_HEIGHT * scale) as u32).min(screen.height);
    let _ = window.set_size(PhysicalSize::new(width, height));
    let x = origin.x + (screen.width as i32 - width as i32) / 2;
    let y = origin.y + screen.height as i32 - height as i32 - margin;
    let _ = window.set_position(PhysicalPosition::new(x.max(origin.x), y.max(origin.y)));
}

pub fn live_toggle(handle: &tauri::AppHandle) {
    surface_toggle(handle, "live", "/live");
}

fn create_surface_window(handle: &tauri::AppHandle, label: &str) -> Option<WebviewWindow> {
    let (title, width, height, min_w, min_h, transparent) = match label {
        "captions" => ("Parlo Captions", 720.0, 240.0, 320.0, 140.0, true),
        "live" => ("Parlo Live", 860.0, 460.0, 480.0, 260.0, true),
        "meeting" => ("Parlo Meeting", 420.0, 300.0, 320.0, 200.0, true),
        _ => {
            note(&format!("unknown surface window: {label}"));
            return None;
        }
    };
    let url = Url::parse("about:blank").ok()?;
    let mut builder =
        tauri::WebviewWindowBuilder::new(handle, label, tauri::WebviewUrl::External(url))
            .title(title)
            .inner_size(width, height)
            .min_inner_size(min_w, min_h)
            .resizable(true)
            .decorations(false)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            .focused(false);
    if transparent {
        builder = builder
            .transparent(true)
            .background_color(tauri::window::Color(0, 0, 0, 0));
    }
    if label == "meeting" {
        builder = builder.maximizable(false);
    }
    match builder.build() {
        Ok(window) => Some(window),
        Err(error) => {
            note(&format!("cannot create the {label} window: {error}"));
            None
        }
    }
}

fn surface_toggle(handle: &tauri::AppHandle, label: &str, page: &str) {
    let window = match handle.get_webview_window(label) {
        Some(window) => window,
        None => match create_surface_window(handle, label) {
            Some(window) => window,
            None => {
                note(&format!("the {label} window could not be created"));
                return;
            }
        },
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        return;
    }
    let address = handle
        .try_state::<Address>()
        .and_then(|address| address.0.lock().ok().and_then(|slot| slot.clone()));
    let Some((port, token)) = address else {
        note(&format!(
            "{label} needs the engine address, which is not ready yet"
        ));
        return;
    };
    match Url::parse(&format!("http://127.0.0.1:{port}{page}?t={token}")) {
        Ok(url) => {
            if let Err(error) = window.navigate(url) {
                note(&format!("cannot open {label}: {error}"));
                return;
            }
            let _ = window.show();
        }
        Err(error) => note(&format!("cannot build the {label} address: {error}")),
    }
}

fn watch_island(handle: tauri::AppHandle, port: u16, token: String) {
    let mut quiet = 0;
    let mut last_state: Option<String> = None;
    loop {
        std::thread::sleep(Duration::from_millis(2000));
        let state = island_state(port, &token);
        if state != last_state {
            if let Some(name) = state.as_deref() {
                presence::set_status(&handle, &format!("Parlo · {name}"));
            }
            last_state = state.clone();
        }
        let calm = matches!(state.as_deref(), Some("idle" | "success" | "cancelled"));
        let Some(window) = handle.get_webview_window(island::ISLAND) else {
            quiet = 0;
            continue;
        };
        if !window.is_visible().unwrap_or(false) || !calm {
            quiet = 0;
            continue;
        }
        quiet += 1;
        if quiet >= 3 {
            let _ = window.hide();
            quiet = 0;
        }
    }
}

fn island_state(port: u16, token: &str) -> Option<String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let request = format!(
        "GET /state HTTP/1.1
Host: 127.0.0.1
Authorization: Bearer {token}
Connection: close

"
    );
    stream.write_all(request.as_bytes()).ok()?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer).ok()?;
    for state in [
        "idle",
        "armed",
        "listening",
        "paused",
        "processing",
        "inserting",
        "ready-to-copy",
        "success",
        "error",
        "cancelled",
    ] {
        if answer.contains(&format!("\"state\":\"{state}\"")) {
            return Some(state.to_string());
        }
    }
    None
}

fn island_monitor(window: &WebviewWindow) -> Option<tauri::Monitor> {
    window
        .cursor_position()
        .ok()
        .and_then(|cursor| window.monitor_from_point(cursor.x, cursor.y).ok().flatten())
        .or_else(|| window.current_monitor().ok().flatten())
        .or_else(|| window.primary_monitor().ok().flatten())
}

fn settle(window: &WebviewWindow) {
    let Some(monitor) = island_monitor(window) else {
        note("no monitor was reported, the dictation island keeps its default place");
        return;
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let size = window.outer_size().unwrap_or(PhysicalSize::new(0, 0));
    let margin = (ISLAND_MARGIN * scale) as i32;
    let x = area.position.x + (area.size.width as i32 - size.width as i32) / 2;
    let y = area.position.y + area.size.height as i32 - size.height as i32 - margin;
    let _ = window.set_position(PhysicalPosition::new(
        x.max(area.position.x),
        y.max(area.position.y),
    ));
}

fn place(window: &WebviewWindow) {
    let Some(monitor) = island_monitor(window) else {
        note("no monitor was reported, the dictation island keeps its default place");
        return;
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let size = PhysicalSize::new(
        ((ISLAND_WIDTH * scale) as u32).min(area.size.width),
        ((ISLAND_HEIGHT * scale) as u32).min(area.size.height),
    );
    let _ = window.set_size(size);
    settle(window);
}

pub const ISLAND_OPTIONS: (f64, f64) = (320.0, 76.0);
pub const ISLAND_LIVE: (f64, f64) = (150.0, 66.0);

pub fn fit_island(handle: &tauri::AppHandle, size: (f64, f64)) {
    let Some(window) = handle.get_webview_window("island") else {
        return;
    };
    if window
        .set_size(tauri::LogicalSize::new(size.0, size.1))
        .is_ok()
    {
        settle(&window);
    }
}

fn launch() -> Result<(Child, u16, String), String> {
    let token = fresh_token();
    match start(SERVER_PORT, &token) {
        Ok(child) => Ok((child, SERVER_PORT, token)),
        Err(_) => {
            let port = free_port()?;
            start(port, &token).map(|child| (child, port, token))
        }
    }
}

fn start(port: u16, token: &str) -> Result<Child, String> {
    let mut child = spawn(port, token)?;
    if owned(port, token) {
        return Ok(child);
    }
    let _ = child.kill();
    let _ = child.wait();
    Err(format!("the engine did not answer on port {port}"))
}

fn spawn(port: u16, token: &str) -> Result<Child, String> {
    let log = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(std::env::temp_dir().join("parlo-engine.log"))
        .map_err(|error| format!("cannot write the engine log: {error}"))?;
    let mut command = Command::new(parlo_binary());
    command
        .arg("serve")
        .args(["--port", &port.to_string()])
        .args(["--token", token])
        .env("PARLO_APP_GUARD", "1")
        .env("PARLO_TTS_OMNIVOICE", "1")
        .stdin(Stdio::piped())
        .stdout(log.try_clone().map_err(|error| error.to_string())?)
        .stderr(log);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000 | 0x0000_0008);
    }

    command
        .spawn()
        .map_err(|error| format!("cannot start the engine: {error}"))
}

fn owned(port: u16, token: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if settings_ready(port, token) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    false
}

fn settings_ready(port: u16, token: &str) -> bool {
    let mut stream = match TcpStream::connect(("127.0.0.1", port)) {
        Ok(stream) => stream,
        Err(_) => return false,
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let request = format!(
        "GET /settings HTTP/1.1\r\nHost: 127.0.0.1\r\nx-parlo-token: {token}\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut response = String::new();
    if stream.read_to_string(&mut response).is_err() {
        return false;
    }
    response.starts_with("HTTP/1.1 200")
}

fn parlo_binary() -> PathBuf {
    let folder = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(PathBuf::from));
    let name = if cfg!(windows) { "parlo.exe" } else { "parlo" };
    match folder {
        Some(folder) => {
            let beside = folder.join(name);
            if beside.is_file() {
                beside
            } else {
                PathBuf::from(name)
            }
        }
        None => PathBuf::from(name),
    }
}

fn free_port() -> Result<u16, String> {
    let listener =
        TcpListener::bind(("127.0.0.1", 0)).map_err(|error| format!("no free port: {error}"))?;
    listener
        .local_addr()
        .map(|address| address.port())
        .map_err(|error| error.to_string())
}

fn fresh_token() -> String {
    (0..4)
        .map(|_| {
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_u64(now());
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

fn ready(port: u16) -> bool {
    let deadline = Instant::now() + READY_TIMEOUT;
    while Instant::now() < deadline {
        if health_ready(port) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    false
}

fn health_ready(port: u16) -> bool {
    let mut stream = match TcpStream::connect(("127.0.0.1", port)) {
        Ok(stream) => stream,
        Err(_) => return false,
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let request = "GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n";
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut response = String::new();
    if stream.read_to_string(&mut response).is_err() {
        return false;
    }
    response.starts_with("HTTP/1.1 200") && response.contains("\"ready\":true")
}

#[tauri::command]
fn open_meeting_pad(app: tauri::AppHandle) {
    meeting_toggle(&app);
}

#[tauri::command]
fn read_meeting(app: tauri::AppHandle, id: String) {
    let safe: String = id
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || *character == '-' || *character == '_'
        })
        .collect();
    if safe.is_empty() {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.eval(format!("location.hash = '#/meetings/{safe}'"));
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    if let Some(pad) = app.get_webview_window("meeting") {
        let _ = pad.hide();
    }
}

#[tauri::command]
fn retry_engine(app: tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.set_min_size(Some(tauri::Size::Logical(tauri::LogicalSize::new(
        900.0, 620.0,
    ))));
    let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize::new(1180.0, 820.0)));
    let _ = window.center();
    let handle = app.clone();
    std::thread::spawn(move || serve(handle, window));
}

fn fail(window: &WebviewWindow) {
    let _ = window.set_min_size(Some(tauri::Size::Logical(tauri::LogicalSize::new(
        420.0, 260.0,
    ))));
    let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize::new(420.0, 260.0)));
    let _ = window.center();
    let local = if cfg!(windows) {
        "http://tauri.localhost/failed.html"
    } else {
        "tauri://localhost/failed.html"
    };
    if let Ok(url) = Url::parse(local) {
        if window.navigate(url).is_ok() {
            return;
        }
    }
    let Ok(mut url) = window.url() else {
        return;
    };
    url.set_path("/failed.html");
    let _ = window.navigate(url);
}

fn stop(handle: &tauri::AppHandle) {
    if let Some(engine) = handle.try_state::<Engine>() {
        if let Ok(mut slot) = engine.0.lock() {
            if let Some(mut child) = slot.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

fn note(line: &str) {
    let path = std::env::temp_dir().join("parlo-app.log");
    let stamp = now();
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{stamp} {line}");
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_window_config_carries_a_content_security_policy() {
        let config =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tauri.conf.json"))
                .expect("the window config reads");
        assert!(
            !config.contains("\"csp\": null"),
            "the window allows any script"
        );
        assert!(
            config.contains("default-src 'self'"),
            "the policy names its default"
        );
        assert!(
            config.contains("object-src 'none'"),
            "the policy blocks plugins"
        );
        assert!(
            config.contains("frame-ancestors 'none'"),
            "the policy blocks framing"
        );
    }
}
