use std::ffi::c_void;

pub type Window = *mut c_void;

const INPUT_KEYBOARD: u32 = 1;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const KEYEVENTF_UNICODE: u32 = 0x0004;
const VK_RETURN: u16 = 0x0D;
const VK_BACK: u16 = 0x08;
const VK_CONTROL: u16 = 0x11;
const VK_SHIFT: u16 = 0x10;
const VK_C: u16 = 0x43;
pub(crate) const VK_V: u16 = 0x56;
pub const SW_RESTORE: i32 = 9;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MouseInput {
    pub dx: i32,
    pub dy: i32,
    pub mouse_data: u32,
    pub flags: u32,
    pub time: u32,
    pub extra: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyboardInput {
    pub vk: u16,
    pub scan: u16,
    pub flags: u32,
    pub time: u32,
    pub extra: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HardwareInput {
    pub message: u32,
    pub low: u16,
    pub high: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union Union {
    pub mouse: MouseInput,
    pub keyboard: KeyboardInput,
    pub hardware: HardwareInput,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Input {
    pub kind: u32,
    pub union: Union,
}

impl Input {
    pub fn unicode(unit: u16, released: bool) -> Self {
        Self {
            kind: INPUT_KEYBOARD,
            union: Union {
                keyboard: KeyboardInput {
                    vk: 0,
                    scan: unit,
                    flags: if released {
                        KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
                    } else {
                        KEYEVENTF_UNICODE
                    },
                    time: 0,
                    extra: 0,
                },
            },
        }
    }

    pub fn backspace(released: bool) -> Self {
        Self::key(VK_BACK, released)
    }

    pub fn enter(released: bool) -> Self {
        Self {
            kind: INPUT_KEYBOARD,
            union: Union {
                keyboard: KeyboardInput {
                    vk: VK_RETURN,
                    scan: 0,
                    flags: if released { KEYEVENTF_KEYUP } else { 0 },
                    time: 0,
                    extra: 0,
                },
            },
        }
    }

    pub fn key(vk: u16, released: bool) -> Self {
        Self {
            kind: INPUT_KEYBOARD,
            union: Union {
                keyboard: KeyboardInput {
                    vk,
                    scan: 0,
                    flags: if released { KEYEVENTF_KEYUP } else { 0 },
                    time: 0,
                    extra: 0,
                },
            },
        }
    }

    pub fn copy() -> Self {
        Self::key(VK_C, false)
    }

    pub fn copy_release() -> Self {
        Self::key(VK_C, true)
    }

    pub fn control(released: bool) -> Self {
        Self::key(VK_CONTROL, released)
    }

    pub fn shift(released: bool) -> Self {
        Self::key(VK_SHIFT, released)
    }
}

#[link(name = "user32")]
extern "system" {
    pub fn GetForegroundWindow() -> Window;
    pub fn GetWindowThreadProcessId(window: Window, process: *mut u32) -> u32;
    pub fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
    pub fn SetForegroundWindow(window: Window) -> i32;
    pub fn ShowWindow(window: Window, command: i32) -> i32;
    pub fn IsIconic(window: Window) -> i32;
    pub fn BringWindowToTop(window: Window) -> i32;
    pub fn AttachThreadInput(mine: u32, theirs: u32, attach: i32) -> i32;
    pub fn IsWindow(window: Window) -> i32;
    pub fn GetAsyncKeyState(key: i32) -> i16;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetCurrentThreadId() -> u32;
    pub fn GetCurrentProcessId() -> u32;
    pub fn OpenProcess(access: u32, inherit: i32, process: u32) -> *mut c_void;
    pub fn QueryFullProcessImageNameW(
        handle: *mut c_void,
        flags: u32,
        buffer: *mut u16,
        size: *mut u32,
    ) -> i32;
    pub fn CloseHandle(handle: *mut c_void) -> i32;
}

const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

pub fn modifiers_released() -> bool {
    [0x11, 0x12, 0x10, 0x5B, 0x5C]
        .iter()
        .all(|key| unsafe { GetAsyncKeyState(*key) } >= 0)
}

pub fn process_name(process: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return None;
        }
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        let answered = QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut size);
        CloseHandle(handle);
        if answered == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buffer[..size as usize]);
        std::path::Path::new(&path)
            .file_stem()
            .and_then(|name| name.to_str())
            .map(str::to_string)
            .filter(|name| !name.is_empty())
    }
}
