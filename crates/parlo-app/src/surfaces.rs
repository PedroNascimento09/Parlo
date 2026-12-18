use super::*;

pub(super) fn place_meeting(window: &WebviewWindow) {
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

pub(super) fn create_surface_window(
    handle: &tauri::AppHandle,
    label: &str,
) -> Option<WebviewWindow> {
    let (title, width, height, min_w, min_h, transparent) = match label {
        "captions" => ("Parlo Captions", 720.0, 240.0, 320.0, 140.0, true),
        "live" => ("Parlo Live", 860.0, 460.0, 480.0, 260.0, true),
        "meeting" => ("Parlo Meeting", 420.0, 300.0, 320.0, 200.0, true),
        "spotlight" => ("Parlo Spotlight", 240.0, 80.0, 8.0, 8.0, true),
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
    if label == "meeting" || label == "spotlight" {
        builder = builder.maximizable(false).resizable(false);
    }
    match builder.build() {
        Ok(window) => Some(window),
        Err(error) => {
            note(&format!("cannot create the {label} window: {error}"));
            None
        }
    }
}

pub(super) fn spotlight(handle: &tauri::AppHandle, rect: (i32, i32, i32, i32)) {
    let (x, y, width, height) = rect;
    let window = match handle.get_webview_window("spotlight") {
        Some(window) => window,
        None => match create_surface_window(handle, "spotlight") {
            Some(window) => window,
            None => return,
        },
    };
    let loaded = window
        .url()
        .map(|url| url.path() == "/spotlight")
        .unwrap_or(false);
    if !loaded {
        let address = handle
            .try_state::<Address>()
            .and_then(|address| address.0.lock().ok().and_then(|slot| slot.clone()));
        let Some((port, token)) = address else {
            return;
        };
        match Url::parse(&format!("http://127.0.0.1:{port}/spotlight?t={token}")) {
            Ok(url) => {
                if let Err(error) = window.navigate(url) {
                    note(&format!("cannot open the spotlight: {error}"));
                    return;
                }
            }
            Err(error) => {
                note(&format!("cannot build the spotlight address: {error}"));
                return;
            }
        }
    }
    let _ = window.set_size(PhysicalSize::new(width.max(1) as u32, height.max(1) as u32));
    let _ = window.set_position(PhysicalPosition::new(x, y));
    let _ = window.set_ignore_cursor_events(true);
    #[cfg(windows)]
    let raw = window.hwnd().ok().map(|handle| handle.0 as usize);
    #[cfg(windows)]
    if let Some(raw) = raw {
        parlo_core::focus::no_activate(raw, true);
    }
    let _ = window.show();
    #[cfg(windows)]
    if let Some(raw) = raw {
        parlo_core::focus::reveal(raw);
    }
}

pub(super) fn spotlight_hide(handle: &tauri::AppHandle) {
    if let Some(window) = handle.get_webview_window("spotlight") {
        let _ = window.hide();
    }
}

pub(super) fn surface_toggle(handle: &tauri::AppHandle, label: &str, page: &str) {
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
