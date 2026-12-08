// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub const LIMIT: usize = 200;

pub struct Entry {
    pub id: u64,
    pub method: String,
    pub path: String,
    pub status: u16,
    pub ms: u64,
    pub at: u64,
    pub auth: String,
}

impl Entry {
    pub fn value(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "method": self.method,
            "path": self.path,
            "status": self.status,
            "ms": self.ms,
            "at": self.at,
            "auth": self.auth,
        })
    }
}

struct Pending {
    method: String,
    path: String,
    auth: String,
    started: Instant,
}

thread_local! {
    static PENDING: RefCell<Option<Pending>> = const { RefCell::new(None) };
}

static LOG: OnceLock<Mutex<VecDeque<Entry>>> = OnceLock::new();
static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn log() -> &'static Mutex<VecDeque<Entry>> {
    LOG.get_or_init(|| Mutex::new(VecDeque::new()))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub fn begin(method: &str, path: &str, auth: &str) {
    PENDING.with(|pending| {
        *pending.borrow_mut() = Some(Pending {
            method: method.to_string(),
            path: path.to_string(),
            auth: auth.to_string(),
            started: Instant::now(),
        });
    });
}

pub fn finish(status: &str) {
    let pending = PENDING.with(|pending| pending.borrow_mut().take());
    let Some(pending) = pending else {
        return;
    };
    let code = status
        .split_whitespace()
        .find_map(|part| part.parse::<u16>().ok())
        .unwrap_or(0);
    let entry = Entry {
        id: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        method: pending.method,
        path: pending.path,
        status: code,
        ms: pending.started.elapsed().as_millis() as u64,
        at: now(),
        auth: pending.auth,
    };
    let mut entries = log().lock().unwrap_or_else(|error| error.into_inner());
    if entries.len() >= LIMIT {
        entries.pop_front();
    }
    entries.push_back(entry);
}

pub fn entries() -> Vec<Entry> {
    log()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .iter()
        .rev()
        .map(|entry| Entry {
            id: entry.id,
            method: entry.method.clone(),
            path: entry.path.clone(),
            status: entry.status,
            ms: entry.ms,
            at: entry.at,
            auth: entry.auth.clone(),
        })
        .collect()
}

pub fn count() -> usize {
    log()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .len()
}

pub fn clear() {
    log()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_recorded_with_its_status_and_duration() {
        clear();
        begin("GET", "/api/ping", "local");
        finish("200 OK");
        let entries = entries();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].method, "GET");
        assert_eq!(entries[0].path, "/api/ping");
        assert_eq!(entries[0].status, 200);
        assert_eq!(entries[0].auth, "local");
        assert!(entries[0].at > 0);
    }

    #[test]
    fn a_finished_request_is_recorded_once_and_clear_empties_the_log() {
        clear();
        begin("POST", "/api/tokens", "master");
        finish("401 Unauthorized");
        finish("500 Internal Server Error");
        assert_eq!(count(), 1);
        assert_eq!(entries()[0].status, 401);
        clear();
        assert_eq!(count(), 0);
        assert!(entries().is_empty());
    }
}
