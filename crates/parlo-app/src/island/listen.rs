use super::*;

#[cfg(windows)]
pub fn listen(handle: AppHandle) {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Mutex;
    use std::time::Duration;
    use std::time::Instant;

    const WH_KEYBOARD_LL: i32 = 13;
    const WM_KEYDOWN: usize = 0x0100;
    const WM_KEYUP: usize = 0x0101;
    const WM_SYSKEYDOWN: usize = 0x0104;
    const WM_SYSKEYUP: usize = 0x0105;
    const VK_SHIFT: i32 = 0x10;
    const VK_CONTROL: i32 = 0x11;
    const VK_MENU: i32 = 0x12;
    const VK_LWIN: i32 = 0x5B;
    const VK_ESCAPE: u32 = 0x1B;
    const MOD_ALT: u32 = 0x0001;
    const MOD_CONTROL: u32 = 0x0002;
    const MOD_SHIFT: u32 = 0x0004;
    const MOD_WIN: u32 = 0x0008;
    const HOLD_DEFAULT: u32 = 250;

    static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
    static KEY: AtomicU32 = AtomicU32::new(0);
    static MODS: AtomicU32 = AtomicU32::new(0);
    static FREE_KEY: AtomicU32 = AtomicU32::new(0);
    static FREE_MODS: AtomicU32 = AtomicU32::new(0);
    static CAPTIONS_KEY: AtomicU32 = AtomicU32::new(0);
    static CAPTIONS_MODS: AtomicU32 = AtomicU32::new(0);
    static COMMAND_KEY: AtomicU32 = AtomicU32::new(0);
    static COMMAND_MODS: AtomicU32 = AtomicU32::new(0);
    static MEETING_KEY: AtomicU32 = AtomicU32::new(0);
    static MEETING_MODS: AtomicU32 = AtomicU32::new(0);
    static TRANSLATE_KEY: AtomicU32 = AtomicU32::new(0);
    static TRANSLATE_MODS: AtomicU32 = AtomicU32::new(0);
    static UNDO_KEY: AtomicU32 = AtomicU32::new(0);
    static UNDO_MODS: AtomicU32 = AtomicU32::new(0);
    static COPY_SHORTCUT: AtomicU32 = AtomicU32::new(0);
    static HELD: AtomicBool = AtomicBool::new(false);
    static RECORDING: AtomicBool = AtomicBool::new(false);
    static ESCAPE_LATCH: AtomicBool = AtomicBool::new(false);
    static FREE_LATCH: AtomicBool = AtomicBool::new(false);
    static CAPTIONS_LATCH: AtomicBool = AtomicBool::new(false);
    static COMMAND_LATCH: AtomicBool = AtomicBool::new(false);
    static MEETING_LATCH: AtomicBool = AtomicBool::new(false);
    static TRANSLATE_LATCH: AtomicBool = AtomicBool::new(false);
    static UNDO_LATCH: AtomicBool = AtomicBool::new(false);
    static COPY_LATCH: AtomicBool = AtomicBool::new(false);
    static COPY_HELD_KEY: AtomicU32 = AtomicU32::new(0);
    static PRESSED_AT: Mutex<Option<Instant>> = Mutex::new(None);
    static PRESS: AtomicU32 = AtomicU32::new(0);
    static HOLD: AtomicU32 = AtomicU32::new(HOLD_DEFAULT);
    static TAP_RECORDS: AtomicBool = AtomicBool::new(false);

    #[repr(C)]
    struct Key {
        vk: u32,
        scan: u32,
        flags: u32,
        time: u32,
        extra: usize,
    }

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Message {
        window: *mut c_void,
        id: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        point: Point,
        private: u32,
    }

    extern "system" {
        fn SetWindowsHookExW(
            id: i32,
            procedure: unsafe extern "system" fn(i32, usize, isize) -> isize,
            instance: *mut c_void,
            thread: u32,
        ) -> *mut c_void;
        fn CallNextHookEx(hook: *mut c_void, code: i32, w_param: usize, l_param: isize) -> isize;
        fn GetAsyncKeyState(key: i32) -> i16;
        fn keybd_event(key: u8, scan: u8, flags: u32, extra: usize);
        fn GetMessageW(message: *mut Message, window: *mut c_void, first: u32, last: u32) -> i32;
        fn TranslateMessage(message: *const Message) -> i32;
        fn DispatchMessageW(message: *const Message) -> isize;
    }

    fn modifiers_held() -> u32 {
        let mut held = 0;
        unsafe {
            if GetAsyncKeyState(VK_CONTROL) < 0 {
                held |= MOD_CONTROL;
            }
            if GetAsyncKeyState(VK_MENU) < 0 {
                held |= MOD_ALT;
            }
            if GetAsyncKeyState(VK_SHIFT) < 0 {
                held |= MOD_SHIFT;
            }
            if GetAsyncKeyState(VK_LWIN) < 0 {
                held |= MOD_WIN;
            }
        }
        held
    }

    fn with_app(run: impl FnOnce(&AppHandle)) {
        if let Some(handle) = APP.lock().ok().and_then(|slot| slot.clone()) {
            run(&handle);
        }
    }

    fn island_visible(handle: &AppHandle) -> bool {
        handle
            .get_webview_window(ISLAND)
            .and_then(|window| window.is_visible().ok())
            .unwrap_or(false)
    }

    fn dismiss_overlay() -> bool {
        let Some(handle) = APP.lock().ok().and_then(|slot| slot.clone()) else {
            return false;
        };
        if !island_visible(&handle) {
            return false;
        }
        tell(&handle, "window.parloEscape && window.parloEscape()");
        true
    }

    #[cfg(windows)]
    fn remember_target(handle: &AppHandle) {
        let address = handle
            .try_state::<crate::Address>()
            .and_then(|address| address.0.lock().ok().and_then(|slot| slot.clone()));
        if let Some((port, token)) = address {
            let _ = crate::post(port, &token, "/dictate/begin");
        }
    }

    fn open(handle: &AppHandle, script: &'static str) {
        let handle = handle.clone();
        std::thread::spawn(move || {
            remember_target(&handle);
            show(&handle);
            crate::fit_island(&handle, crate::ISLAND_LIVE);
            tell(&handle, script);
        });
    }

    #[cfg(windows)]
    fn hold(handle: &AppHandle, press: u32) {
        let handle = handle.clone();
        std::thread::spawn(move || {
            let current = || PRESS.load(Ordering::Relaxed) == press;
            let still_down = || {
                current()
                    && PRESSED_AT
                        .lock()
                        .map(|slot| slot.is_some())
                        .unwrap_or(false)
            };
            if !current() {
                return;
            }
            let hold_ms = u128::from(HOLD.load(Ordering::Relaxed));
            loop {
                let elapsed = PRESSED_AT
                    .lock()
                    .ok()
                    .and_then(|slot| *slot)
                    .map(|start| start.elapsed().as_millis())
                    .unwrap_or(hold_ms);
                if elapsed >= hold_ms {
                    break;
                }
                if !still_down() {
                    if !RECORDING.load(Ordering::Relaxed) {
                        show(&handle);
                        crate::fit_island(&handle, crate::ISLAND_OPTIONS);
                        tell(&handle, "window.parloReady && window.parloReady()");
                    }
                    return;
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            if !current() || RECORDING.swap(true, Ordering::Relaxed) {
                return;
            }
            if !still_down() {
                RECORDING.store(false, Ordering::Relaxed);
                return;
            }
            show(&handle);
            crate::fit_island(&handle, crate::ISLAND_LIVE);
            tell(&handle, "window.parloBegin && window.parloBegin()");
        });
    }

    #[cfg(windows)]
    fn tap_start() {
        if RECORDING.swap(true, Ordering::Relaxed) {
            return;
        }
        if let Ok(mut slot) = PRESSED_AT.lock() {
            *slot = None;
        }
        with_app(|handle| {
            let handle = handle.clone();
            std::thread::spawn(move || {
                remember_target(&handle);
                show(&handle);
                crate::fit_island(&handle, crate::ISLAND_LIVE);
                tell(&handle, "window.parloBegin && window.parloBegin()");
            });
        });
    }

    #[cfg(windows)]
    fn armed() {
        if !settings::load().dictation_enabled {
            crate::note("the dictation shortcut is on hold because dictation is off");
            return;
        }
        let press = PRESS.fetch_add(1, Ordering::Relaxed) + 1;
        if let Ok(mut slot) = PRESSED_AT.lock() {
            *slot = Some(Instant::now());
        }
        with_app(|handle| {
            let handle = handle.clone();
            std::thread::spawn(move || {
                remember_target(&handle);
                show(&handle);
                crate::fit_island(&handle, crate::ISLAND_OPTIONS);
                tell(&handle, "window.parloReady && window.parloReady()");
                hold(&handle, press);
            });
        });
    }

    fn hands_free() {
        with_app(|handle| {
            if island_visible(handle) {
                tell(handle, "window.parloHandsFree && window.parloHandsFree()");
            } else {
                open(handle, "window.parloHandsFree && window.parloHandsFree()");
            }
        });
    }

    fn command() {
        with_app(|handle| {
            if island_visible(handle) {
                tell(handle, "window.parloCommand && window.parloCommand()");
            } else {
                open(handle, "window.parloCommand && window.parloCommand()");
            }
        });
    }

    fn undo() {
        with_app(|handle| {
            let handle = handle.clone();
            std::thread::spawn(move || crate::undo_last(&handle));
        });
    }

    fn translate_selection(handle: &AppHandle) {
        let handle = handle.clone();
        std::thread::spawn(move || {
            for _ in 0..50 {
                let held = unsafe {
                    GetAsyncKeyState(VK_CONTROL) < 0
                        || GetAsyncKeyState(VK_MENU) < 0
                        || GetAsyncKeyState(VK_SHIFT) < 0
                };
                if !held {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            unsafe {
                keybd_event(0x11, 0, 0, 0);
                keybd_event(0x43, 0, 0, 0);
                keybd_event(0x43, 0, 2, 0);
                keybd_event(0x11, 0, 2, 0);
            }
            std::thread::sleep(Duration::from_millis(90));
            crate::translate_selected(&handle);
        });
    }

    fn key_up() {
        if let Ok(mut slot) = PRESSED_AT.lock() {
            *slot = None;
        }
        with_app(|handle| {
            if RECORDING.swap(false, Ordering::Relaxed) {
                crate::fit_island(handle, crate::ISLAND_OPTIONS);
                tell(handle, "window.parloStop && window.parloStop()");
            } else {
                tell(handle, "window.parloReady && window.parloReady()");
            }
        });
    }

    unsafe extern "system" fn callback(code: i32, w_param: usize, l_param: isize) -> isize {
        if code >= 0 && l_param != 0 {
            let entry = &*(l_param as *const Key);
            let pressed = w_param == WM_KEYDOWN || w_param == WM_SYSKEYDOWN;
            let released = w_param == WM_KEYUP || w_param == WM_SYSKEYUP;
            if entry.vk == VK_ESCAPE {
                if pressed {
                    if ESCAPE_LATCH.load(Ordering::Relaxed) {
                        return 1;
                    }
                    if dismiss_overlay() {
                        ESCAPE_LATCH.store(true, Ordering::Relaxed);
                        return 1;
                    }
                } else if released && ESCAPE_LATCH.swap(false, Ordering::Relaxed) {
                    return 1;
                }
            }
            if released {
                if entry.vk == FREE_KEY.load(Ordering::Relaxed) {
                    FREE_LATCH.store(false, Ordering::Relaxed);
                }
                if entry.vk == CAPTIONS_KEY.load(Ordering::Relaxed) {
                    CAPTIONS_LATCH.store(false, Ordering::Relaxed);
                }
                if entry.vk == COMMAND_KEY.load(Ordering::Relaxed) {
                    COMMAND_LATCH.store(false, Ordering::Relaxed);
                }
                if entry.vk == MEETING_KEY.load(Ordering::Relaxed) {
                    MEETING_LATCH.store(false, Ordering::Relaxed);
                }
                if entry.vk == UNDO_KEY.load(Ordering::Relaxed) {
                    UNDO_LATCH.store(false, Ordering::Relaxed);
                }
                if entry.vk == COPY_HELD_KEY.load(Ordering::Relaxed)
                    && COPY_LATCH.swap(false, Ordering::Relaxed)
                {
                    COPY_HELD_KEY.store(0, Ordering::Relaxed);
                    return 1;
                }
            }
            if pressed
                && COPY_LATCH.load(Ordering::Relaxed)
                && entry.vk == COPY_HELD_KEY.load(Ordering::Relaxed)
            {
                return 1;
            }
            if pressed || released {
                let held = modifiers_held();
                let copy = COPY_SHORTCUT.load(Ordering::Relaxed);
                let matches = |key: u32, modifiers: u32| {
                    parlo_core::hotkey::matches(entry.vk, held, key, modifiers)
                };
                let translate_key = TRANSLATE_KEY.load(Ordering::Relaxed);
                if translate_key != 0 && entry.vk == translate_key {
                    if pressed {
                        if matches(translate_key, TRANSLATE_MODS.load(Ordering::Relaxed))
                            || TRANSLATE_LATCH.load(Ordering::Relaxed)
                        {
                            TRANSLATE_LATCH.store(true, Ordering::Relaxed);
                            return 1;
                        }
                    } else if released && TRANSLATE_LATCH.swap(false, Ordering::Relaxed) {
                        with_app(translate_selection);
                        return 1;
                    }
                }
                if released
                    && HELD.load(Ordering::Relaxed)
                    && parlo_core::hotkey::ends_hold(
                        entry.vk,
                        KEY.load(Ordering::Relaxed),
                        MODS.load(Ordering::Relaxed),
                    )
                {
                    HELD.store(false, Ordering::Relaxed);
                    let elapsed = PRESSED_AT
                        .lock()
                        .ok()
                        .and_then(|slot| *slot)
                        .map(|start| start.elapsed().as_millis() as u64)
                        .unwrap_or(u64::MAX);
                    if TAP_RECORDS.load(Ordering::Relaxed)
                        && !RECORDING.load(Ordering::Relaxed)
                        && parlo_core::hotkey::tap_keeps(elapsed, HOLD.load(Ordering::Relaxed))
                    {
                        tap_start();
                    } else {
                        key_up();
                    }
                } else if matches(KEY.load(Ordering::Relaxed), MODS.load(Ordering::Relaxed)) {
                    if pressed && !HELD.load(Ordering::Relaxed) {
                        if RECORDING.load(Ordering::Relaxed) {
                            RECORDING.store(false, Ordering::Relaxed);
                            key_up();
                        } else {
                            HELD.store(true, Ordering::Relaxed);
                            armed();
                        }
                    } else if released && HELD.swap(false, Ordering::Relaxed) {
                        key_up();
                    }
                } else if matches(
                    FREE_KEY.load(Ordering::Relaxed),
                    FREE_MODS.load(Ordering::Relaxed),
                ) {
                    if pressed && !FREE_LATCH.swap(true, Ordering::Relaxed) {
                        hands_free();
                    } else if released {
                        FREE_LATCH.store(false, Ordering::Relaxed);
                    }
                } else if matches(
                    CAPTIONS_KEY.load(Ordering::Relaxed),
                    CAPTIONS_MODS.load(Ordering::Relaxed),
                ) {
                    if pressed && !CAPTIONS_LATCH.swap(true, Ordering::Relaxed) {
                        with_app(crate::captions_toggle);
                    } else if released {
                        CAPTIONS_LATCH.store(false, Ordering::Relaxed);
                    }
                } else if matches(
                    COMMAND_KEY.load(Ordering::Relaxed),
                    COMMAND_MODS.load(Ordering::Relaxed),
                ) {
                    if pressed && !COMMAND_LATCH.swap(true, Ordering::Relaxed) {
                        command();
                    } else if released {
                        COMMAND_LATCH.store(false, Ordering::Relaxed);
                    }
                } else if matches(
                    MEETING_KEY.load(Ordering::Relaxed),
                    MEETING_MODS.load(Ordering::Relaxed),
                ) {
                    if pressed && !MEETING_LATCH.swap(true, Ordering::Relaxed) {
                        with_app(crate::meeting_toggle);
                    } else if released {
                        MEETING_LATCH.store(false, Ordering::Relaxed);
                    }
                } else if matches(
                    UNDO_KEY.load(Ordering::Relaxed),
                    UNDO_MODS.load(Ordering::Relaxed),
                ) {
                    if pressed && !UNDO_LATCH.swap(true, Ordering::Relaxed) {
                        undo();
                    } else if released {
                        UNDO_LATCH.store(false, Ordering::Relaxed);
                    }
                } else if matches(copy & 0xffff, copy >> 16)
                    && pressed
                    && !COPY_LATCH.swap(true, Ordering::Relaxed)
                {
                    COPY_HELD_KEY.store(entry.vk, Ordering::Relaxed);
                    with_app(|handle| {
                        let handle = handle.clone();
                        std::thread::spawn(move || copy_recovery(&handle));
                    });
                    return 1;
                }
            }
        }
        CallNextHookEx(std::ptr::null_mut(), code, w_param, l_param)
    }

    let optional = |label: &str, text: &str, fallback: &str| match Shortcut::parse(text) {
        Ok(shortcut) => shortcut,
        Err(error) => {
            crate::note(&format!(
                "the {label} shortcut {text} is unusable: {error}, so {fallback} is used"
            ));
            Shortcut::parse(fallback).unwrap_or(Shortcut {
                modifiers: parlo_core::shortcut::CONTROL | parlo_core::shortcut::ALT,
                key: 0x44,
            })
        }
    };

    let stored = settings::load();
    let shortcut = match Shortcut::parse(&stored.shortcut) {
        Ok(shortcut) => shortcut,
        Err(error) => {
            crate::note(&format!(
                "the dictation shortcut {} is unusable: {error}",
                stored.shortcut
            ));
            return;
        }
    };
    let free = optional(
        "hands free",
        &stored.hands_free,
        parlo_core::shortcut::HANDS_FREE,
    );
    let captions = optional("captions", &stored.captions, parlo_core::shortcut::CAPTIONS);
    let command = optional("command", &stored.command, parlo_core::shortcut::COMMAND);
    let undo = optional("undo", &stored.undo, parlo_core::shortcut::UNDO);
    let meeting = optional("meeting", &stored.meeting, parlo_core::shortcut::MEETING);
    let translate = optional(
        "translation",
        &stored.translate_shortcut,
        parlo_core::shortcut::TRANSLATE,
    );
    let set_copy = |text: &str| {
        let parsed = Shortcut::parse(text).ok();
        COPY_SHORTCUT.store(
            parsed.map_or(0, |key| key.key | (key.modifiers << 16)),
            Ordering::Relaxed,
        );
    };
    set_copy(&stored.copy_shortcut);
    KEY.store(shortcut.key, Ordering::Relaxed);
    MODS.store(shortcut.modifiers, Ordering::Relaxed);
    HOLD.store(
        if stored.hold_threshold_ms == 0 {
            HOLD_DEFAULT
        } else {
            stored.hold_threshold_ms
        },
        Ordering::Relaxed,
    );
    TAP_RECORDS.store(stored.tap_records, Ordering::Relaxed);
    FREE_KEY.store(free.key, Ordering::Relaxed);
    FREE_MODS.store(free.modifiers, Ordering::Relaxed);
    CAPTIONS_KEY.store(captions.key, Ordering::Relaxed);
    CAPTIONS_MODS.store(captions.modifiers, Ordering::Relaxed);
    COMMAND_KEY.store(command.key, Ordering::Relaxed);
    COMMAND_MODS.store(command.modifiers, Ordering::Relaxed);
    UNDO_KEY.store(undo.key, Ordering::Relaxed);
    UNDO_MODS.store(undo.modifiers, Ordering::Relaxed);
    MEETING_KEY.store(meeting.key, Ordering::Relaxed);
    MEETING_MODS.store(meeting.modifiers, Ordering::Relaxed);
    TRANSLATE_KEY.store(translate.key, Ordering::Relaxed);
    TRANSLATE_MODS.store(translate.modifiers, Ordering::Relaxed);
    std::thread::spawn(move || {
        let mut seen = (
            stored.shortcut.clone(),
            stored.hands_free.clone(),
            stored.captions.clone(),
            stored.undo.clone(),
            stored.copy_shortcut.clone(),
            stored.command.clone(),
            stored.meeting.clone(),
            stored.translate_shortcut.clone(),
        );
        let mut seen_hold = (stored.hold_threshold_ms, stored.tap_records);
        loop {
            std::thread::sleep(Duration::from_millis(2000));
            let latest = settings::load();
            let now = (
                latest.shortcut.clone(),
                latest.hands_free.clone(),
                latest.captions.clone(),
                latest.undo.clone(),
                latest.copy_shortcut.clone(),
                latest.command.clone(),
                latest.meeting.clone(),
                latest.translate_shortcut.clone(),
            );
            let now_hold = (latest.hold_threshold_ms, latest.tap_records);
            if now == seen && now_hold == seen_hold {
                continue;
            }
            seen = now;
            seen_hold = now_hold;
            HOLD.store(
                if latest.hold_threshold_ms == 0 {
                    HOLD_DEFAULT
                } else {
                    latest.hold_threshold_ms
                },
                Ordering::Relaxed,
            );
            TAP_RECORDS.store(latest.tap_records, Ordering::Relaxed);
            set_copy(&latest.copy_shortcut);
            if let Some((dictation, free, captions, undo, command, meeting)) =
                parlo_core::shortcut::resolve(
                    &latest.shortcut,
                    &latest.hands_free,
                    &latest.captions,
                    &latest.undo,
                    &latest.command,
                    &latest.meeting,
                )
            {
                KEY.store(dictation.key, Ordering::Relaxed);
                MODS.store(dictation.modifiers, Ordering::Relaxed);
                FREE_KEY.store(free.key, Ordering::Relaxed);
                FREE_MODS.store(free.modifiers, Ordering::Relaxed);
                CAPTIONS_KEY.store(captions.key, Ordering::Relaxed);
                CAPTIONS_MODS.store(captions.modifiers, Ordering::Relaxed);
                COMMAND_KEY.store(command.key, Ordering::Relaxed);
                COMMAND_MODS.store(command.modifiers, Ordering::Relaxed);
                UNDO_KEY.store(undo.key, Ordering::Relaxed);
                UNDO_MODS.store(undo.modifiers, Ordering::Relaxed);
                MEETING_KEY.store(meeting.key, Ordering::Relaxed);
                MEETING_MODS.store(meeting.modifiers, Ordering::Relaxed);
            }
            if let Ok(parsed) = Shortcut::parse(&latest.translate_shortcut)
                .or_else(|_| Shortcut::parse(parlo_core::shortcut::TRANSLATE))
            {
                TRANSLATE_KEY.store(parsed.key, Ordering::Relaxed);
                TRANSLATE_MODS.store(parsed.modifiers, Ordering::Relaxed);
            }
            crate::note(&format!(
                "the shortcuts changed: {} dictates, {} stays listening, {} toggles captions, {} runs a command, {} undoes the last dictation, {} opens the meeting pad, {} translates selected text",
                latest.shortcut,
                free.text(),
                captions.text(),
                latest.command,
                latest.undo,
                meeting.text(),
                latest.translate_shortcut
            ));
        }
    });
    if let Ok(mut slot) = APP.lock() {
        *slot = Some(handle);
    }

    std::thread::spawn(move || unsafe {
        if SetWindowsHookExW(WH_KEYBOARD_LL, callback, std::ptr::null_mut(), 0).is_null() {
            crate::note("the keyboard hook did not install, so push to talk is unavailable");
            return;
        }
        crate::note(&format!(
            "shortcuts listening: {} opens the panel on a tap and records while held, {} stays listening, {} toggles captions, {} runs a command, {} undoes the last dictation, {} opens the meeting pad, {} translates selected text",
            shortcut.text(),
            free.text(),
            captions.text(),
            command.text(),
            undo.text(),
            meeting.text(),
            translate.text()
        ));
        let mut message: Message = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    });
}
