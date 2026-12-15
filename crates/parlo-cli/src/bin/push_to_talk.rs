// SPDX-License-Identifier: AGPL-3.0-only
#[cfg(windows)]
#[path = "../quiet.rs"]
#[allow(dead_code)]
mod quiet;

#[cfg(not(windows))]
fn main() {
    println!("the push to talk probe needs windows");
}

#[cfg(windows)]
fn main() {
    if std::env::args().nth(1).as_deref() == Some("field") {
        win::field_host();
    }
    if let Err(error) = probe() {
        eprintln!("push to talk probe failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
fn step(text: &str) {
    use std::io::Write;
    println!("step: {text}");
    let _ = std::io::stdout().flush();
}

#[cfg(windows)]
struct Cleanup {
    app: std::process::Child,
    field: Option<std::process::Child>,
}

#[cfg(windows)]
impl Drop for Cleanup {
    fn drop(&mut self) {
        if let Some(field) = self.field.as_mut() {
            let _ = field.kill();
            let _ = field.wait();
        }
        let _ = self.app.kill();
        let _ = self.app.wait();
    }
}

#[cfg(windows)]
fn probe() -> Result<(), String> {
    use std::fs;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let root = std::env::temp_dir().join(format!("parlo-probe-{}", std::process::id()));
    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    let config = root.join("config.json");
    fs::write(&config, "{\"shortcut\":\"Ctrl+Alt+F9\"}").map_err(|error| error.to_string())?;
    let address = root.join("address.json");
    let _ = fs::remove_file(&address);

    let app = std::env::var("PARLO_APP_EXE")
        .map_err(|_| "PARLO_APP_EXE is unset, so there is no release app to drive".to_string())?;
    if !std::path::Path::new(&app).is_file() {
        return Err(format!("the release app is missing at {app}"));
    }

    let mut app_command = Command::new(&app);
    app_command
        .env("PARLO_CONFIG", &config)
        .env("PARLO_DATA_DIR", root.join("data"))
        .env("PARLO_MODELS_DIR", root.join("models"))
        .env("PARLO_APP_PROBE", &address)
        .env("PARLO_SELFTEST_TRANSCRIPT", "Bom dia.")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    crate::quiet::hide(&mut app_command);
    let running = app_command
        .spawn()
        .map_err(|error| format!("the release app did not start: {error}"))?;
    step("app started");
    let pid = running.id();
    let mut guard = Cleanup {
        app: running,
        field: None,
    };

    let port = win::wait_for_address(&address, Duration::from_secs(180))?;
    let token = win::read_token(&address)?;
    step("address written");
    win::wait_for_health(port, Duration::from_secs(30))?;
    step("engine answers");
    let island = win::find_window(pid, "Parlo Dictate", Duration::from_secs(30))?;
    step("island window exists");

    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut field_command = Command::new(exe);
    field_command
        .arg("field")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    crate::quiet::hide(&mut field_command);
    let mut field_host = field_command.spawn().map_err(|error| error.to_string())?;
    let stdout = field_host
        .stdout
        .take()
        .ok_or("the field host has no output")?;
    guard.field = Some(field_host);
    let field_host = guard.field.as_mut().ok_or("the field host vanished")?;
    let lines = win::watch_lines(stdout);
    let mut field = 0usize;
    loop {
        let line = win::next_line(&lines, Duration::from_secs(20))?;
        if let Some(rest) = line.strip_prefix("HWND ") {
            field = usize::from_str_radix(rest.trim(), 16)
                .map_err(|error| format!("the field window is unreadable: {error}"))?;
        }
        if line == "FOCUSED" {
            break;
        }
        if line == "NOFOCUS" {
            return Err("the field window never took the focus".to_string());
        }
    }
    if win::foreground() != field {
        return Err(format!(
            "the field is not in front before the hold: 0x{:x}",
            win::foreground()
        ));
    }

    step("field is in front");
    let before = win::capture_window(island);
    step("captured the hidden island");
    win::press(0x11);
    win::press(0x12);
    win::press(0x78);
    step("shortcut held");
    for _ in 0..15 {
        std::thread::sleep(Duration::from_millis(200));
        step(&format!("state {}", win::state(port, &token)));
    }
    let shown = Instant::now();
    while shown.elapsed() < Duration::from_secs(10) {
        if win::visible(island) && win::client_size(island) != (0, 0) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    if !win::visible(island) {
        return Err("the island never became visible while the shortcut was held".to_string());
    }
    std::thread::sleep(Duration::from_millis(400));
    let (width, height) = win::client_size(island);
    if width == 0 || height == 0 {
        return Err("the island is visible but has no client area".to_string());
    }
    step("island is visible");
    let after = win::capture_window(island);
    let painted = win::changed(&before, &after);
    if painted < 200 {
        return Err(format!(
            "the island window changed only {painted} pixels, so nothing was painted (captured {:?} and {:?} pixels)",
            before.0,
            after.0
        ));
    }
    let focused = win::foreground();
    if focused != field {
        return Err(format!(
            "the island took the focus: 0x{focused:x} instead of the field 0x{field:x} (island 0x{island:x})"
        ));
    }
    println!(
        "island visible and painted: window=0x{island:x} client={width}x{height} changed_pixels={painted} foreground=0x{focused:x}"
    );

    step("releasing the shortcut");
    win::lift(0x78);
    win::lift(0x12);
    win::lift(0x11);
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(250));
        step(&format!(
            "after release state {} raw {:?}",
            win::state(port, &token),
            win::get(port, "/state", Some(&token))
        ));
    }
    let typed = win::wait_for_text(field_host, &lines, "Bom dia.", Duration::from_secs(30))?;
    win::lift(0x78);
    win::lift(0x12);
    println!("recording ended on release: the modifier lifted, no stop click");
    println!("text inserted into the field: {typed}");

    step("undoing the dictation");
    win::press(0x11);
    win::press(0x12);
    win::press(0x5A);
    std::thread::sleep(Duration::from_millis(80));
    win::lift(0x5A);
    win::lift(0x12);
    win::lift(0x11);
    win::wait_for_text(field_host, &lines, "", Duration::from_secs(10))?;
    println!("the text is gone after the undo shortcut");

    step("waiting for the island to hide");
    let hidden = Instant::now();
    while hidden.elapsed() < Duration::from_secs(10) {
        if !win::visible(island) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if win::visible(island) {
        return Err("the island stayed visible after the dictation ended".to_string());
    }

    step("tapping the shortcut");
    win::press(0x11);
    win::press(0x12);
    win::press(0x78);
    std::thread::sleep(Duration::from_millis(60));
    win::lift(0x78);
    win::lift(0x12);
    win::lift(0x11);
    let opened = Instant::now();
    while opened.elapsed() < Duration::from_secs(5) {
        if win::visible(island) && win::client_size(island) != (0, 0) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    if !win::visible(island) {
        return Err("a quick tap did not open the island".to_string());
    }
    if win::foreground() != field {
        return Err(format!(
            "the options panel took the focus: 0x{:x} instead of the field 0x{field:x}",
            win::foreground()
        ));
    }
    let reply = win::ask(field_host, &lines, "text")?;
    if reply != "TEXT " {
        return Err(format!("a quick tap typed into the field: {reply}"));
    }
    println!("a quick tap opens the options panel without typing");

    win::press(0x1B);
    win::lift(0x1B);
    let closed = Instant::now();
    while closed.elapsed() < Duration::from_secs(4) {
        if !win::visible(island) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if win::visible(island) {
        return Err("Escape did not close the island".to_string());
    }
    println!("Escape closes the options panel");

    let _ = win::ask(field_host, &lines, "quit");
    Ok(())
}

#[cfg(windows)]
#[path = "push_to_talk/win.rs"]
mod win;
