// SPDX-License-Identifier: AGPL-3.0-only
mod mode;
#[cfg(windows)]
mod win;
pub use mode::check_mode;

#[cfg(windows)]
static LAST_TARGET: std::sync::Mutex<Option<usize>> = std::sync::Mutex::new(None);

#[derive(Clone, PartialEq)]
struct Record {
    target: usize,
    text: String,
    previous: Option<String>,
}

static LAST_INSERT: std::sync::Mutex<Option<Record>> = std::sync::Mutex::new(None);

static STACK: std::sync::Mutex<Vec<Record>> = std::sync::Mutex::new(Vec::new());
const KEPT: usize = 8;

fn remember_last(target: usize, text: &str) {
    if let Ok(mut slot) = LAST_INSERT.lock() {
        *slot = Some(Record {
            target,
            text: text.to_string(),
            previous: None,
        });
    }
    if let Ok(mut stack) = STACK.lock() {
        stack.push(Record {
            target,
            text: text.to_string(),
            previous: None,
        });
        if stack.len() > KEPT {
            stack.remove(0);
        }
    }
}

fn undo_step(record: &Record) -> (String, Option<String>, Option<Record>) {
    match &record.previous {
        Some(raw) => (
            record.text.clone(),
            Some(raw.clone()),
            Some(Record {
                target: record.target,
                text: raw.clone(),
                previous: Some(record.text.clone()),
            }),
        ),
        None => (record.text.clone(), None, None),
    }
}

pub fn replace_recorded(window: usize, raw: &str, cleaned: &str) -> Result<(), String> {
    let recorded = LAST_INSERT.lock().ok().and_then(|slot| slot.clone());
    let matches = recorded
        .as_ref()
        .is_some_and(|record| record.target == window && record.text == raw);
    if !matches {
        return Err("Parlo cannot verify the previous text or cursor position, so it did not change the field.".to_string());
    }
    delete_back(window, raw)?;
    if cleaned.is_empty() {
        if let Ok(mut slot) = LAST_INSERT.lock() {
            *slot = None;
        }
    } else {
        type_text(window, cleaned)?;
        if let Ok(mut slot) = LAST_INSERT.lock() {
            *slot = Some(Record {
                target: window,
                text: cleaned.to_string(),
                previous: Some(raw.to_string()),
            });
        }
    }
    Ok(())
}

fn pop_stack() -> Option<Record> {
    STACK.lock().ok().and_then(|mut stack| stack.pop())
}

fn drop_from_stack(text: &str) {
    if let Ok(mut stack) = STACK.lock() {
        if stack.last().is_some_and(|record| record.text == text) {
            stack.pop();
        }
    }
}

pub fn undo_last() -> Result<bool, String> {
    let record = match LAST_INSERT.lock().ok().and_then(|slot| slot.clone()) {
        Some(record) => record,
        None => {
            let older = pop_stack().ok_or_else(|| {
                "there is no dictation to undo; the last text Parlo typed is already gone"
                    .to_string()
            })?;
            delete_back(older.target, &older.text)?;
            return Ok(false);
        }
    };
    let (gone, back, next) = undo_step(&record);
    drop_from_stack(&gone);
    delete_back(record.target, &gone)?;
    if let Some(raw) = back {
        type_text(record.target, &raw)?;
        if let Ok(mut slot) = LAST_INSERT.lock() {
            *slot = next;
        }
        return Ok(true);
    }
    if let Ok(mut slot) = LAST_INSERT.lock() {
        if slot.as_ref() == Some(&record) {
            *slot = None;
        }
    }
    Ok(false)
}

#[cfg(windows)]
fn wait_modifiers_released() -> Result<(), String> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(800);
    while !win::modifiers_released() {
        if std::time::Instant::now() >= deadline {
            return Err(
                "let go of the shortcut keys first, so Parlo can remove the text".to_string(),
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    Ok(())
}

#[cfg(windows)]
fn delete_back(target: usize, text: &str) -> Result<(), String> {
    use win::*;
    wait_modifiers_released()?;
    if !is_front(target as Window) {
        return Err("the window you were writing in is not in front any more".to_string());
    }
    let mut batch: Vec<Input> = Vec::new();
    for _ in 0..text.encode_utf16().count() {
        batch.push(Input::backspace(false));
        batch.push(Input::backspace(true));
        if batch.len() >= 256 {
            send(&batch)?;
            batch.clear();
        }
    }
    if !batch.is_empty() {
        send(&batch)?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn delete_back(target: usize, text: &str) -> Result<(), String> {
    if x11::active_window()? != target {
        return Err("the window you were writing in is not in front any more".to_string());
    }
    for _ in 0..text.chars().count() {
        x11::key("BackSpace")?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn delete_back(_target: usize, text: &str) -> Result<(), String> {
    let app = mac::frontmost()?;
    let held = CAPTURED_APP
        .lock()
        .map_err(|_| "the program in front could not be read".to_string())?
        .clone();
    if held.as_deref() != Some(app.as_str()) {
        return Err("the program you were writing in is not in front any more".to_string());
    }
    for _ in 0..text.chars().count() {
        mac::run("tell application \"System Events\" to key code 51")?;
    }
    Ok(())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn delete_back(_target: usize, _text: &str) -> Result<(), String> {
    Err(NO_FIELD.to_string())
}

#[cfg(windows)]
fn live_foreground() -> Result<usize, String> {
    use win::*;
    let window = unsafe { GetForegroundWindow() };
    if window.is_null() {
        return Err("no window has the focus right now".to_string());
    }
    let mut process = 0u32;
    unsafe {
        GetWindowThreadProcessId(window, &mut process);
    }
    if process == unsafe { GetCurrentProcessId() } {
        return Err("Parlo itself has the focus, so the text would land in Parlo".to_string());
    }
    Ok(window as usize)
}

#[cfg(windows)]
pub fn capture_target() -> Result<usize, String> {
    use win::*;
    match live_foreground() {
        Ok(window) => {
            if let Ok(mut slot) = LAST_TARGET.lock() {
                *slot = Some(window);
            }
            Ok(window)
        }
        Err(error) => {
            let remembered = LAST_TARGET.lock().ok().and_then(|slot| *slot);
            match remembered {
                Some(window) if unsafe { IsWindow(window as Window) } != 0 => Ok(window),
                _ => Err(error),
            }
        }
    }
}

#[cfg(windows)]
pub fn foreground() -> Result<(usize, String), String> {
    use win::*;
    let window = capture_target()?;
    let mut process = 0u32;
    unsafe {
        GetWindowThreadProcessId(window as Window, &mut process);
    }
    let app = process_name(process).unwrap_or_else(|| "another program".to_string());
    Ok((window, app))
}

#[cfg(target_os = "linux")]
pub fn foreground() -> Result<(usize, String), String> {
    let window = x11::active_window()?;
    Ok((window, x11::window_name(window)))
}

#[cfg(target_os = "macos")]
pub fn foreground() -> Result<(usize, String), String> {
    let app = mac::frontmost()?;
    if let Ok(mut slot) = CAPTURED_APP.lock() {
        *slot = Some(app.clone());
    }
    Ok((0, app))
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn foreground() -> Result<(usize, String), String> {
    Err(NO_FIELD.to_string())
}

#[cfg(windows)]
fn is_front(window: win::Window) -> bool {
    use win::*;
    unsafe { GetForegroundWindow() == window }
}

#[cfg(windows)]
fn focus(window: win::Window) -> Result<(), ()> {
    use win::*;
    if unsafe { IsIconic(window) } != 0 {
        unsafe {
            ShowWindow(window, SW_RESTORE);
        }
    }
    for _ in 0..3 {
        if unsafe { GetForegroundWindow() } == window {
            return Ok(());
        }
        unsafe {
            let in_front = GetForegroundWindow();
            let mine = GetCurrentThreadId();
            let theirs = GetWindowThreadProcessId(in_front, std::ptr::null_mut());
            let attached = theirs != 0 && mine != theirs && AttachThreadInput(mine, theirs, 1) != 0;
            BringWindowToTop(window);
            SetForegroundWindow(window);
            if attached {
                AttachThreadInput(mine, theirs, 0);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        if unsafe { GetForegroundWindow() } == window {
            return Ok(());
        }
    }
    Err(())
}

#[cfg(windows)]
pub fn type_text(target: usize, text: &str) -> Result<(), String> {
    use win::*;
    let window = target as Window;
    if !is_front(window) {
        return Err("the window you were writing in is not in front any more".to_string());
    }
    let mut batch: Vec<Input> = Vec::new();
    for character in text.chars() {
        if character == '\n' {
            batch.push(Input::enter(false));
            batch.push(Input::enter(true));
        } else {
            let mut units = [0u16; 2];
            for unit in character.encode_utf16(&mut units) {
                batch.push(Input::unicode(*unit, false));
                batch.push(Input::unicode(*unit, true));
            }
        }
        if batch.len() >= 256 {
            send(&batch)?;
            batch.clear();
        }
    }
    if !batch.is_empty() {
        send(&batch)?;
    }
    remember_last(target, text);
    Ok(())
}

#[cfg(windows)]
pub fn press_enter(target: usize) -> Result<(), String> {
    use win::*;
    let window = target as Window;
    if !is_front(window) {
        return Err("the window you were writing in is not in front any more".to_string());
    }
    send(&[Input::enter(false), Input::enter(true)])
}

#[cfg(windows)]
pub fn press_key(target: usize, vk: u16, shift: bool) -> Result<(), String> {
    use win::*;
    let window = target as Window;
    if !is_front(window) {
        return Err("the window you were writing in is not in front any more".to_string());
    }
    let mut batch: Vec<Input> = Vec::new();
    if shift {
        batch.push(Input::shift(false));
    }
    batch.push(Input::key(vk, false));
    batch.push(Input::key(vk, true));
    if shift {
        batch.push(Input::shift(true));
    }
    send(&batch)
}

#[cfg(not(windows))]
pub fn press_key(_target: usize, _vk: u16, _shift: bool) -> Result<(), String> {
    Err("Pressing a key is Windows only for now.".to_string())
}

#[cfg(windows)]
pub fn paste(target: usize, text: &str) -> Result<(), String> {
    use win::*;
    let window = target as Window;
    if !is_front(window) {
        return Err("the window you were writing in is not in front any more".to_string());
    }
    crate::clipboard::set(text)?;
    send(&[
        Input::control(false),
        Input::key(VK_V, false),
        Input::key(VK_V, true),
        Input::control(true),
    ])?;
    remember_last(target, text);
    Ok(())
}

#[cfg(windows)]
fn send(batch: &[win::Input]) -> Result<(), String> {
    let sent = unsafe {
        win::SendInput(
            batch.len() as u32,
            batch.as_ptr(),
            std::mem::size_of::<win::Input>() as i32,
        )
    };
    if sent as usize == batch.len() {
        Ok(())
    } else {
        Err("the system refused part of the text".to_string())
    }
}

#[cfg(target_os = "linux")]
mod x11;

#[cfg(target_os = "macos")]
mod mac;

#[cfg(any(target_os = "macos", test))]
fn applescript_for(text: &str) -> String {
    let mut body = String::new();
    for (index, line) in text.split('\n').enumerate() {
        if index > 0 {
            body.push_str("key code 36\n");
        }
        body.push_str("keystroke \"");
        for character in line.chars() {
            if character == '\\' || character == '"' {
                body.push('\\');
            }
            body.push(character);
        }
        body.push_str("\"\n");
    }
    format!(
        "tell application \"System Events\"\n{}\nend tell",
        body.trim_end()
    )
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
const NO_FIELD: &str =
    "this platform has no way to type into another window yet; the text goes to the clipboard";

#[cfg(target_os = "macos")]
static CAPTURED_APP: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

#[cfg(target_os = "linux")]
pub fn type_text(target: usize, text: &str) -> Result<(), String> {
    if x11::active_window()? != target {
        return Err("the window you were writing in is not in front any more".to_string());
    }
    x11::write(text)?;
    remember_last(target, text);
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn paste(target: usize, text: &str) -> Result<(), String> {
    if x11::active_window()? != target {
        return Err("the window you were writing in is not in front any more".to_string());
    }
    crate::clipboard::set(text)?;
    x11::key("ctrl+v")?;
    remember_last(target, text);
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn press_enter(target: usize) -> Result<(), String> {
    if x11::active_window()? != target {
        return Err("the window you were writing in is not in front any more".to_string());
    }
    x11::key("Return")
}

#[cfg(target_os = "macos")]
pub fn type_text(target: usize, text: &str) -> Result<(), String> {
    let app = mac::frontmost()?;
    let held = CAPTURED_APP
        .lock()
        .map_err(|_| "the program in front could not be read".to_string())?
        .clone();
    if held.as_deref() != Some(app.as_str()) {
        return Err("the program you were writing in is not in front any more".to_string());
    }
    mac::run(&applescript_for(text))?;
    remember_last(target, text);
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn paste(target: usize, text: &str) -> Result<(), String> {
    let app = mac::frontmost()?;
    let held = CAPTURED_APP
        .lock()
        .map_err(|_| "the program in front could not be read".to_string())?
        .clone();
    if held.as_deref() != Some(app.as_str()) {
        return Err("the program you were writing in is not in front any more".to_string());
    }
    crate::clipboard::set(text)?;
    mac::run("tell application \"System Events\" to keystroke \"v\" using command down")?;
    remember_last(target, text);
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn press_enter(_target: usize) -> Result<(), String> {
    mac::run("tell application \"System Events\" to key code 36").map(|_| ())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn type_text(_target: usize, _text: &str) -> Result<(), String> {
    Err(NO_FIELD.to_string())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn press_enter(_target: usize) -> Result<(), String> {
    Err(NO_FIELD.to_string())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn paste(_target: usize, _text: &str) -> Result<(), String> {
    Err(NO_FIELD.to_string())
}

#[cfg(windows)]
fn press_copy() -> Result<(), String> {
    use win::*;
    send(&[
        Input::control(false),
        Input::copy(),
        Input::copy_release(),
        Input::control(true),
    ])
}

#[cfg(target_os = "linux")]
fn press_copy() -> Result<(), String> {
    x11::key("ctrl+c")
}

#[cfg(target_os = "macos")]
fn press_copy() -> Result<(), String> {
    mac::run("tell application \"System Events\" to keystroke \"c\" using command down").map(|_| ())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn press_copy() -> Result<(), String> {
    Err(NO_FIELD.to_string())
}

pub fn copy_selection(window: usize) -> Result<String, String> {
    #[cfg(target_os = "macos")]
    let _ = window;
    #[cfg(windows)]
    if focus(window as win::Window).is_err() {
        return Err("the window you selected in is not in front any more".to_string());
    }
    #[cfg(target_os = "linux")]
    if x11::active_window()? != window {
        return Err("the window you selected in is not in front any more".to_string());
    }
    #[cfg(target_os = "macos")]
    {
        let app = mac::frontmost()?;
        let held = CAPTURED_APP
            .lock()
            .map_err(|_| "the program in front could not be read".to_string())?
            .clone();
        if held.as_deref() != Some(app.as_str()) {
            return Err("the program you selected in is not in front any more".to_string());
        }
    }
    let previous = crate::clipboard::current()?;
    press_copy()?;
    std::thread::sleep(std::time::Duration::from_millis(150));
    let selected = crate::clipboard::current()?.unwrap_or_default();
    if let Some(previous) = previous {
        let _ = crate::clipboard::keep(&previous);
    }
    if selected.trim().is_empty() {
        return Err(
            "no text is selected; select the words first, then ask to change them".to_string(),
        );
    }
    Ok(selected)
}

#[cfg(test)]
mod tests;

pub trait Field: Send + Sync {
    fn write(&self, window: usize, text: &str) -> Result<(), String>;
}

struct Native;

impl Field for Native {
    fn write(&self, window: usize, text: &str) -> Result<(), String> {
        type_text(window, text)
            .map_err(|error| format!("{error}. Copy the text and paste it yourself."))
    }
}

#[cfg(debug_assertions)]
struct Logged {
    path: std::path::PathBuf,
}

#[cfg(debug_assertions)]
impl Field for Logged {
    fn write(&self, window: usize, text: &str) -> Result<(), String> {
        event(&self.path, "write", window, text)
    }
}

#[cfg(debug_assertions)]
fn event(path: &std::path::Path, op: &str, window: usize, text: &str) -> Result<(), String> {
    use std::io::Write as _;
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let started = START.get_or_init(std::time::Instant::now);
    let line = serde_json::json!({
        "at_ms": started.elapsed().as_millis() as u64,
        "op": op,
        "window": window,
        "text": text,
    });
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    writeln!(file, "{line}").map_err(|error| error.to_string())
}

#[cfg(debug_assertions)]
fn logged() -> Option<Box<dyn Field>> {
    let path = std::env::var("PARLO_FIELD_LOG").ok()?;
    if path.trim().is_empty() {
        return None;
    }
    Some(Box::new(Logged {
        path: std::path::PathBuf::from(path),
    }))
}

#[cfg(not(debug_assertions))]
fn logged() -> Option<Box<dyn Field>> {
    None
}

pub fn field() -> Box<dyn Field> {
    match logged() {
        Some(field) => field,
        None => Box::new(Native),
    }
}

pub fn replace_span(
    field: &dyn Field,
    window: usize,
    raw: &str,
    cleaned: &str,
) -> Result<(), String> {
    if !raw.is_empty() {
        return Err("Parlo cannot verify the previous text or cursor position, so it did not change the field.".to_string());
    }
    if !cleaned.is_empty() {
        field.write(window, cleaned)?;
    }
    Ok(())
}

#[cfg(test)]
mod sink_tests;
