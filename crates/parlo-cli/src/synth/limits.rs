use std::time::Duration;

pub const PROTOCOL: u8 = 1;
pub(crate) const MAX_TEXT: usize = 4_000;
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
