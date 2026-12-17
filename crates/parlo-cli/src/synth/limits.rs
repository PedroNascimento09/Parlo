use std::time::Duration;

pub const PROTOCOL: u8 = 1;
pub(crate) const MAX_TEXT: usize = 4_000;

pub(crate) fn text_bound(engine: &str) -> usize {
    match engine {
        "omnivoice" | "fish" | "chatterbox" | "qwen" | "xtts" => 400,
        "confucius" | "cosyvoice" | "csm" | "dia" | "dots" | "gpt-sovits" | "indextts"
        | "kitten" | "melotts" | "ming" | "moss" | "moss-v15" | "outetts" | "phonon"
        | "supertonic" | "voxcpm" | "zonos3" => 1_500,
        _ => MAX_TEXT,
    }
}

pub(crate) fn reply_timeout(engine: &str) -> Duration {
    if text_bound(engine) < MAX_TEXT {
        Duration::from_secs(1_800)
    } else {
        REQUEST_TIMEOUT
    }
}
pub(crate) const STREAM_TEXT: usize = 220;
pub(crate) const MAX_PARTS: usize = 512;
pub(crate) const PART_PAUSE_MS: u32 = 180;
pub(crate) const MAX_REPLY: usize = 64 * 1024 * 1024;
pub(crate) const START_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const REQUEST_TIMEOUT: Duration = Duration::from_secs(180);
pub(crate) const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);
pub(crate) const MAX_ATTEMPTS: u32 = 5;
pub(crate) const FIRST_WAIT: Duration = Duration::from_millis(250);
pub(crate) const LAST_WAIT: Duration = Duration::from_secs(8);
pub const IDLE: Duration = Duration::from_secs(30 * 60);
