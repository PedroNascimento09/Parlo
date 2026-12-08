// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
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
    port: u16,
    started: Instant,
}

thread_local! {
    static PENDING: RefCell<Option<Pending>> = const { RefCell::new(None) };
}

static LOG: OnceLock<Mutex<HashMap<u16, VecDeque<Entry>>>> = OnceLock::new();
static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn log() -> &'static Mutex<HashMap<u16, VecDeque<Entry>>> {
    LOG.get_or_init(|| Mutex::new(HashMap::new()))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub fn begin(method: &str, path: &str, auth: &str, port: u16) {
    PENDING.with(|pending| {
        *pending.borrow_mut() = Some(Pending {
            method: method.to_string(),
            path: path.to_string(),
            auth: auth.to_string(),
            port,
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
    let mut logs = log().lock().unwrap_or_else(|error| error.into_inner());
    let entries = logs.entry(pending.port).or_default();
    if entries.len() >= LIMIT {
        entries.pop_front();
    }
    entries.push_back(entry);
}

pub fn entries(port: u16) -> Vec<Entry> {
    log()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get(&port)
        .into_iter()
        .flatten()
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

pub fn count(port: u16) -> usize {
    log()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get(&port)
        .map_or(0, VecDeque::len)
}

pub fn clear(port: u16) {
    log()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .remove(&port);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_recorded_with_its_status_and_duration() {
        clear(1);
        begin("GET", "/api/ping", "local", 1);
        finish("200 OK");
        let entries = entries(1);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].method, "GET");
        assert_eq!(entries[0].path, "/api/ping");
        assert_eq!(entries[0].status, 200);
        assert_eq!(entries[0].auth, "local");
        assert!(entries[0].at > 0);
    }

    #[test]
    fn a_finished_request_is_recorded_once_and_clear_empties_the_log() {
        clear(2);
        begin("POST", "/api/tokens", "master", 2);
        finish("401 Unauthorized");
        finish("500 Internal Server Error");
        assert_eq!(count(2), 1);
        assert_eq!(entries(2)[0].status, 401);
        clear(2);
        assert_eq!(count(2), 0);
        assert!(entries(2).is_empty());
    }

    #[test]
    fn two_servers_keep_their_requests_apart() {
        clear(3);
        clear(4);
        begin("GET", "/api/ping", "local", 3);
        finish("200 OK");
        begin("GET", "/api/diagnostics", "none", 4);
        finish("401 Unauthorized");
        assert_eq!(entries(3).len(), 1);
        assert_eq!(entries(3)[0].path, "/api/ping");
        assert_eq!(entries(4).len(), 1);
        assert_eq!(entries(4)[0].status, 401);
        clear(3);
        assert!(entries(3).is_empty());
        assert_eq!(entries(4).len(), 1);
    }
}
