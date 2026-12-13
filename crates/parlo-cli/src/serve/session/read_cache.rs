// SPDX-License-Identifier: AGPL-3.0-only
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const MEMORY_BYTES: usize = 24 * 1024 * 1024;
const DISK_BYTES: u64 = 256 * 1024 * 1024;
const SEPARATOR: char = '\u{1f}';

#[derive(Clone)]
pub(crate) struct Entry {
    pub(crate) pcm: Vec<u8>,
    pub(crate) rate: u32,
}

pub(crate) struct Cache {
    root: PathBuf,
    memory: Mutex<Vec<(String, Entry)>>,
}

pub(crate) fn shared() -> &'static Cache {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    CACHE.get_or_init(|| Cache::new(crate::config::data_root().join("cache").join("read")))
}

impl Cache {
    pub(crate) fn new(root: PathBuf) -> Self {
        Cache {
            root,
            memory: Mutex::new(Vec::new()),
        }
    }

    /// Every field that changes one sample of the audio is in the key, so a
    /// read never answers with the sound of another text, voice, tone or model.
    pub(crate) fn key(
        engine: &str,
        version: &str,
        voice: &str,
        language: &str,
        tone: &str,
        text: &str,
    ) -> String {
        [engine, version, voice, language, tone, text.trim()].join(&SEPARATOR.to_string())
    }

    pub(crate) fn get(&self, key: &str) -> Option<Entry> {
        if let Ok(memory) = self.memory.lock() {
            if let Some((_, held)) = memory.iter().find(|(candidate, _)| candidate == key) {
                return Some(held.clone());
            }
        }
        let stem = self.stem(key);
        let stamp = std::fs::read_to_string(stem.with_extension("key")).ok()?;
        if stamp != key {
            return None;
        }
        let bytes = std::fs::read(stem.with_extension("wav")).ok()?;
        let entry = decode(&bytes)?;
        self.remember(key, &entry);
        Some(entry)
    }

    pub(crate) fn put(&self, key: &str, entry: &Entry) {
        let stem = self.stem(key);
        if std::fs::create_dir_all(&self.root).is_err() {
            return;
        }
        if std::fs::write(stem.with_extension("key"), key).is_err() {
            return;
        }
        if std::fs::write(stem.with_extension("wav"), encode(entry)).is_err() {
            return;
        }
        self.remember(key, entry);
        self.sweep();
    }

    fn remember(&self, key: &str, entry: &Entry) {
        let Ok(mut memory) = self.memory.lock() else {
            return;
        };
        memory.retain(|(candidate, _)| candidate != key);
        memory.push((key.to_string(), entry.clone()));
        let mut total: usize = memory.iter().map(|(_, held)| held.pcm.len()).sum();
        while total > MEMORY_BYTES && memory.len() > 1 {
            if let Some((_, dropped)) = memory.first() {
                total = total.saturating_sub(dropped.pcm.len());
            }
            memory.remove(0);
        }
    }

    fn sweep(&self) {
        let Ok(folder) = std::fs::read_dir(&self.root) else {
            return;
        };
        let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = Vec::new();
        let mut total: u64 = 0;
        for entry in folder.flatten() {
            let path = entry.path();
            if path.extension().and_then(|kind| kind.to_str()) != Some("wav") {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            total += meta.len();
            let at = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            files.push((at, meta.len(), path));
        }
        if total <= DISK_BYTES {
            return;
        }
        files.sort();
        for (_, size, path) in files {
            if total <= DISK_BYTES {
                break;
            }
            if std::fs::remove_file(&path).is_ok() {
                let _ = std::fs::remove_file(path.with_extension("key"));
                total = total.saturating_sub(size);
            }
        }
    }

    fn stem(&self, key: &str) -> PathBuf {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in key.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
        self.root.join(format!("{hash:016x}"))
    }

    #[cfg(test)]
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }
}

fn encode(entry: &Entry) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(4 + entry.pcm.len());
    bytes.extend_from_slice(&entry.rate.to_le_bytes());
    bytes.extend_from_slice(&entry.pcm);
    bytes
}

fn decode(bytes: &[u8]) -> Option<Entry> {
    if bytes.len() < 5 {
        return None;
    }
    let rate = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if rate == 0 {
        return None;
    }
    Some(Entry {
        pcm: bytes[4..].to_vec(),
        rate,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "parlo-cache-{name}-{}",
            std::process::id() as u64
                + std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|elapsed| elapsed.subsec_nanos() as u64)
                    .unwrap_or_default()
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn sample() -> Entry {
        Entry {
            pcm: vec![1u8, 2, 3, 4, 5, 6],
            rate: 22_050,
        }
    }

    #[test]
    fn the_key_names_every_field_that_changes_the_sound() {
        let base = Cache::key(
            "indextts",
            "IndexTTS-2",
            "voice-a",
            "en",
            "excited",
            "Hello.",
        );
        for other in [
            Cache::key("fish", "IndexTTS-2", "voice-a", "en", "excited", "Hello."),
            Cache::key(
                "indextts",
                "IndexTTS-3",
                "voice-a",
                "en",
                "excited",
                "Hello.",
            ),
            Cache::key(
                "indextts",
                "IndexTTS-2",
                "voice-b",
                "en",
                "excited",
                "Hello.",
            ),
            Cache::key(
                "indextts",
                "IndexTTS-2",
                "voice-a",
                "pt",
                "excited",
                "Hello.",
            ),
            Cache::key("indextts", "IndexTTS-2", "voice-a", "en", "sad", "Hello."),
            Cache::key(
                "indextts",
                "IndexTTS-2",
                "voice-a",
                "en",
                "excited",
                "Hello!",
            ),
        ] {
            assert_ne!(base, other);
        }
        assert_eq!(
            base,
            Cache::key(
                "indextts",
                "IndexTTS-2",
                "voice-a",
                "en",
                "excited",
                " Hello. "
            )
        );
    }

    #[test]
    fn a_read_that_was_kept_comes_back_with_its_rate() {
        let cache = Cache::new(folder("hit"));
        let key = Cache::key("indextts", "IndexTTS-2", "voice-a", "en", "sad", "Hello.");
        assert!(cache.get(&key).is_none());
        cache.put(&key, &sample());
        let held = cache.get(&key).expect("the read is kept");
        assert_eq!(held.pcm, sample().pcm);
        assert_eq!(held.rate, 22_050);
        let _ = std::fs::remove_dir_all(cache.root());
    }

    #[test]
    fn a_different_key_never_answers_from_the_same_file() {
        let cache = Cache::new(folder("miss"));
        let key = Cache::key("indextts", "IndexTTS-2", "voice-a", "en", "sad", "Hello.");
        cache.put(&key, &sample());
        let other = Cache::key("indextts", "IndexTTS-2", "voice-a", "en", "sad", "Goodbye.");
        assert!(cache.get(&other).is_none());
        let stamp = cache.stem(&key).with_extension("key");
        std::fs::write(&stamp, other).unwrap();
        let disk_only = Cache::new(cache.root().to_path_buf());
        assert!(
            disk_only.get(&key).is_none(),
            "a rewritten stamp is not a match"
        );
        let _ = std::fs::remove_dir_all(cache.root());
    }

    #[test]
    fn the_memory_copy_stays_under_its_ceiling() {
        let cache = Cache::new(folder("memory"));
        let big = Entry {
            pcm: vec![0u8; MEMORY_BYTES / 2],
            rate: 22_050,
        };
        for index in 0..4 {
            cache.put(
                &Cache::key("indextts", "v", "voice", "en", "sad", &format!("{index}")),
                &big,
            );
        }
        let held = cache.memory.lock().unwrap();
        let total: usize = held.iter().map(|(_, entry)| entry.pcm.len()).sum();
        assert!(total <= MEMORY_BYTES, "{total} held");
        assert!(held.len() < 4, "old reads leave the memory copy");
        drop(held);
        let _ = std::fs::remove_dir_all(cache.root());
    }

    #[test]
    fn an_empty_file_is_not_an_answer() {
        let cache = Cache::new(folder("empty"));
        let key = Cache::key("indextts", "v", "voice", "en", "sad", "Hello.");
        std::fs::write(cache.stem(&key).with_extension("key"), &key).unwrap();
        std::fs::write(cache.stem(&key).with_extension("wav"), b"").unwrap();
        assert!(cache.get(&key).is_none());
        let _ = std::fs::remove_dir_all(cache.root());
    }
}
