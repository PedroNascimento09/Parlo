// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::serve::auth::new_token;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Token {
    pub id: String,
    pub label: String,
    pub hash: String,
    pub masked: String,
    pub created_at: u64,
    #[serde(default)]
    pub last_used: Option<u64>,
    #[serde(default)]
    pub uses: u64,
}

impl Token {
    pub fn value(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "label": self.label,
            "masked": self.masked,
            "created_at": self.created_at,
            "last_used": self.last_used,
            "uses": self.uses,
        })
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

#[cfg(test)]
fn path() -> PathBuf {
    std::env::temp_dir()
        .join(format!("parlo-api-tokens-{}", std::process::id()))
        .join("tokens.json")
}

#[cfg(not(test))]
fn path() -> PathBuf {
    crate::config::data_root().join("api-tokens.json")
}

fn store() -> &'static Mutex<Vec<Token>> {
    static STORE: OnceLock<Mutex<Vec<Token>>> = OnceLock::new();
    STORE.get_or_init(|| {
        #[cfg(test)]
        if let Some(parent) = path().parent() {
            let _ = fs::remove_dir_all(parent);
        }
        let text = fs::read_to_string(path()).unwrap_or_default();
        Mutex::new(serde_json::from_str(&text).unwrap_or_default())
    })
}

fn locked() -> MutexGuard<'static, Vec<Token>> {
    store().lock().unwrap_or_else(|error| error.into_inner())
}

fn persist(tokens: &[Token]) {
    let file = path();
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).ok();
    }
    if let Ok(text) = serde_json::to_string(tokens) {
        fs::write(&file, text).ok();
    }
}

fn digest(secret: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn list() -> Vec<Token> {
    let mut tokens = locked().clone();
    tokens.sort_by_key(|token| token.created_at);
    tokens
}

pub fn count() -> usize {
    locked().len()
}

pub fn create(label: &str) -> Result<(Token, String), String> {
    let cleaned = label.trim();
    if cleaned.is_empty() {
        return Err("a token needs a name".to_string());
    }
    let secret = new_token()?;
    let masked = format!("{}…{}", &secret[..4], &secret[secret.len() - 4..]);
    let token = Token {
        id: format!("tk_{:x}", now_millis()),
        label: cleaned.chars().take(48).collect(),
        hash: digest(&secret),
        masked,
        created_at: now(),
        last_used: None,
        uses: 0,
    };
    let mut tokens = locked();
    if tokens.iter().any(|other| other.label == token.label) {
        return Err(format!("a token named {} already exists", token.label));
    }
    tokens.push(token.clone());
    persist(&tokens);
    Ok((token, secret))
}

pub fn revoke(id: &str) -> Result<Token, String> {
    let mut tokens = locked();
    let index = tokens
        .iter()
        .position(|token| token.id == id)
        .ok_or_else(|| format!("no token {id}"))?;
    let removed = tokens.remove(index);
    persist(&tokens);
    Ok(removed)
}

pub fn label(secret: &str) -> Option<String> {
    let candidate = digest(secret);
    locked()
        .iter()
        .find(|token| crate::serve::auth::constant_time_eq(&token.hash, &candidate))
        .map(|token| token.label.clone())
}

pub fn accepts(secret: &str) -> Option<Token> {
    let candidate = digest(secret);
    let mut tokens = locked();
    let index = tokens
        .iter()
        .position(|token| crate::serve::auth::constant_time_eq(&token.hash, &candidate))?;
    tokens[index].last_used = Some(now());
    tokens[index].uses += 1;
    let token = tokens[index].clone();
    persist(&tokens);
    Some(token)
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_created_token_is_listed_masked_and_accepted_once() {
        let (token, secret) = create("Laptop").expect("a token is created");
        assert_eq!(token.masked.chars().count(), 9);
        assert!(!token.masked.contains(&secret[4..8]));
        let listed = list()
            .into_iter()
            .find(|other| other.id == token.id)
            .unwrap();
        assert_eq!(listed.hash, digest(&secret));
        assert_eq!(listed.uses, 0);
        let accepted = accepts(&secret).expect("the token is accepted");
        assert_eq!(accepted.id, token.id);
        assert!(accepted.last_used.is_some());
        assert!(accepts("not-the-secret").is_none());
        let revoked = revoke(&token.id).expect("the token is revoked");
        assert_eq!(revoked.id, token.id);
        assert!(accepts(&secret).is_none());
    }

    #[test]
    fn two_tokens_with_the_same_name_are_refused() {
        let (_token, _secret) = create("Phone").expect("a token is created");
        let error = create("Phone").expect_err("the second is refused");
        assert!(error.contains("already exists"), "{error}");
    }

    #[test]
    fn revoking_an_unknown_token_says_which_one() {
        let error = revoke("tk_none").expect_err("nothing is revoked");
        assert_eq!(error, "no token tk_none");
    }
}
