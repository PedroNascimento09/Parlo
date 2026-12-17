// SPDX-License-Identifier: AGPL-3.0-only
use parlo_core::settings;
#[cfg(windows)]
use parlo_core::shortcut::Shortcut;
use tauri::{AppHandle, Manager, Url};

#[cfg(windows)]
mod listen;
#[cfg(windows)]
pub use listen::listen;

pub const ISLAND: &str = "island";

pub fn show(handle: &AppHandle) {
    let Some(window) = handle.get_webview_window(ISLAND) else {
        return;
    };
    let loaded = window
        .url()
        .map(|url| url.path() == "/island")
        .unwrap_or(false);
    if !loaded {
        let address = handle
            .try_state::<crate::Address>()
            .and_then(|address| address.0.lock().ok().and_then(|slot| slot.clone()));
        let Some((port, token)) = address else {
            crate::note("the dictation island is waiting for the engine, so it stayed hidden");
            return;
        };
        match Url::parse(&format!("http://127.0.0.1:{port}/island?t={token}")) {
            Ok(url) => {
                if let Err(error) = window.navigate(url) {
                    crate::note(&format!("cannot open the dictation island: {error}"));
                    return;
                }
            }
            Err(error) => {
                crate::note(&format!("cannot build the island address: {error}"));
                return;
            }
        }
    }
    if !window.is_visible().unwrap_or(false) {
        crate::place(&window);
        crate::fit_island(handle, crate::ISLAND_OPTIONS);
        let _ = window.eval("window.parloResizeRecovery && window.parloResizeRecovery()");
    }
    #[cfg(windows)]
    let raw = window.hwnd().ok().map(|handle| handle.0 as usize);
    #[cfg(windows)]
    if let Some(raw) = raw {
        parlo_core::focus::no_activate(raw, true);
    }
    if window.show().is_err() {
        crate::note("the dictation island did not appear");
    }
    #[cfg(windows)]
    if let Some(raw) = raw {
        parlo_core::focus::reveal(raw);
    }
}

#[tauri::command]
pub fn island_focus(handle: AppHandle, on: bool) {
    let Some(window) = handle.get_webview_window(ISLAND) else {
        return;
    };
    #[cfg(windows)]
    if let Ok(raw) = window.hwnd() {
        parlo_core::focus::no_activate(raw.0 as usize, !on);
    }
    if on {
        let _ = window.set_focus();
    }
}

pub fn hide(handle: &AppHandle) {
    let Some(window) = handle.get_webview_window(ISLAND) else {
        return;
    };
    let _ = window.hide();
}

pub fn review_recovery(handle: &AppHandle) {
    show(handle);
    if let Some(window) = handle.get_webview_window(ISLAND) {
        #[cfg(windows)]
        if let Ok(raw) = window.hwnd() {
            parlo_core::focus::no_activate(raw.0 as usize, false);
        }
        if let Err(error) = window.set_focus() {
            crate::note(&format!(
                "the dictation window could not receive focus: {error}"
            ));
        }
        tell(
            handle,
            "window.parloReviewRecovery && window.parloReviewRecovery()",
        );
    }
}

pub fn copy_recovery(handle: &AppHandle) {
    show(handle);
    tell(
        handle,
        "window.parloCopyRecovery && window.parloCopyRecovery()",
    );
}

pub fn toggle(handle: &AppHandle) {
    let Some(window) = handle.get_webview_window(ISLAND) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        hide(handle);
    } else {
        show(handle);
    }
}

fn tell(handle: &AppHandle, script: &str) {
    if let Some(window) = handle.get_webview_window(ISLAND) {
        let _ = window.eval(script);
    }
}

#[cfg(not(windows))]
pub fn listen(_handle: AppHandle) {
    let stored = settings::load();
    crate::note(&format!(
        "the global shortcuts ({} to dictate, {} for hands free, {} for captions, {} to undo the last dictation) are windows only for now",
        stored.shortcut, stored.hands_free, stored.captions, stored.undo
    ));
}

#[cfg(test)]
mod bridge_tests {
    #[test]
    fn shortcut_modifiers_match_exactly_and_releases_reset_latches() {
        let hook = include_str!("island.rs");
        assert!(hook.contains("parlo_core::hotkey::matches(entry.vk, held, key, modifiers)"));
        assert!(hook.contains("if entry.vk == FREE_KEY.load(Ordering::Relaxed)"));
        assert!(hook.contains("FREE_LATCH.store(false, Ordering::Relaxed)"));
    }

    #[test]
    fn the_island_is_revealed_without_activating() {
        let island = include_str!("island.rs");
        assert!(
            island.contains("parlo_core::focus::reveal(raw)"),
            "the island is shown through an activating call"
        );
        assert!(
            island.contains("parlo_core::focus::no_activate(raw, true)"),
            "the island is not marked as non activating before it appears"
        );
        let hook = include_str!("island/listen.rs");
        let start = hook.find("fn open(").expect("there is no open hook");
        let end = hook
            .find("fn hands_free()")
            .expect("there is no hands free hook");
        let body = &hook[start..end];
        let shown = body
            .find("show(&handle);")
            .expect("the open hook never shows the island");
        let remembered = body
            .find("remember_target(&handle);")
            .expect("the open hook never remembers the target");
        assert!(
            remembered < shown,
            "the island is revealed before the target is captured, so it writes into itself"
        );
    }

    #[test]
    fn a_hold_begins_without_showing_the_options() {
        let hook = include_str!("island/listen.rs");
        let start = hook.find("fn hold(").expect("there is no hold thread");
        let end = hook.find("fn tap_start()").expect("there is no tap start");
        let body = &hook[start..end];
        assert!(
            !body.contains("parloArm && window.parloArm"),
            "a hold shows the options menu before it listens"
        );
        assert!(
            body.contains("parloBegin && window.parloBegin"),
            "a hold never begins a dictation"
        );
        assert!(
            body.contains("parloReady && window.parloReady"),
            "a tap never reaches the options menu"
        );
    }

    #[test]
    fn the_recording_key_starts_without_a_visible_wait() {
        let hook = include_str!("island/listen.rs");
        let line = hook
            .lines()
            .find(|line| line.contains("const HOLD_DEFAULT"))
            .expect("the hold threshold moved");
        assert!(
            line.contains("250"),
            "a tap and a hold are told apart after too long: {line}"
        );
        assert!(
            hook.contains("HOLD.store("),
            "the threshold from the settings never reaches the hook"
        );
    }

    #[test]
    fn a_tap_can_keep_recording_until_the_next_press() {
        let hook = include_str!("island.rs");
        assert!(
            hook.contains("parlo_core::hotkey::tap_keeps("),
            "a short press can never keep recording"
        );
        assert!(
            hook.contains("fn tap_start()"),
            "a tap has no way to start a dictation"
        );
    }

    #[test]
    fn the_island_is_placed_before_it_is_shown() {
        let hook = include_str!("island.rs");
        let start = hook.find("pub fn show(").expect("there is no show");
        let end = hook.find("pub fn hide(").expect("there is no hide");
        let body = &hook[start..end];
        let placed = body
            .find("crate::place(&window);")
            .expect("show never places the island");
        let shown = body
            .find("window.show()")
            .expect("show never shows the island");
        assert!(placed < shown, "the island is shown before it is placed");
    }

    #[test]
    fn a_visible_island_is_not_repositioned() {
        let hook = include_str!("island.rs");
        let start = hook.find("pub fn show(").expect("there is no show");
        let end = hook.find("pub fn hide(").expect("there is no hide");
        let body = &hook[start..end];
        assert!(body.contains("if !window.is_visible().unwrap_or(false)"));
    }

    #[test]
    fn escape_dismisses_the_overlay_from_the_keyboard_hook() {
        let hook = include_str!("island.rs");
        let start = hook.find("VK_ESCAPE").expect("escape has no key code");
        let call = hook
            .find("window.parloEscape && window.parloEscape()")
            .expect("the hook never dismisses the overlay");
        assert!(
            start < call,
            "escape is read after the hook has already returned"
        );
    }
}
