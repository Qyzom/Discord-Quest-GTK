//! Encrypted on-disk token vault (AES-256-GCM).
//!
//! Opt-in only (`Settings::remember_accounts`). Stores discovered tokens encrypted
//! with a key derived from `/etc/machine-id`, the current user's name and home
//! directory, and a domain separator, using a fresh 96-bit random nonce per write.

use std::fs;
use std::io;
use std::path::PathBuf;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, Zeroizing};

use super::config::{settings_path, write_private_atomic};

const VAULT_FILE: &str = "tokens.enc";
const MAGIC: &[u8; 4] = b"DQV1";

#[derive(Clone, Serialize, Deserialize)]
pub struct StoredToken {
    pub user_id: Option<u64>,
    pub token: String,
    pub client_name: String,
}

impl std::fmt::Debug for StoredToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoredToken")
            .field("user_id", &self.user_id)
            .field("token", &"[token redacted]")
            .field("client_name", &self.client_name)
            .finish()
    }
}

impl Drop for StoredToken {
    fn drop(&mut self) {
        self.token.zeroize();
    }
}

fn vault_path() -> PathBuf {
    settings_path()
        .parent()
        .map(|p| p.join(VAULT_FILE))
        .unwrap_or_else(|| PathBuf::from(VAULT_FILE))
}

fn derive_key() -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"discord-quest-gtk:vault:v1:");
    if let Ok(mid) = fs::read_to_string("/etc/machine-id") {
        hasher.update(mid.trim().as_bytes());
    }
    if let Ok(user) = std::env::var("USER") {
        hasher.update(b":");
        hasher.update(user.as_bytes());
    }
    if let Ok(home) = std::env::var("HOME") {
        hasher.update(b":");
        hasher.update(home.as_bytes());
    }
    hasher.finalize().into()
}

pub fn save_tokens(entries: &[StoredToken]) -> io::Result<()> {
    let path = vault_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let blob = seal_tokens(entries)?;
    write_private_atomic(&path, &blob)
}

fn seal_tokens(entries: &[StoredToken]) -> io::Result<Vec<u8>> {
    let plaintext = Zeroizing::new(serde_json::to_vec(entries).map_err(io::Error::other)?);
    let mut key = derive_key();
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(io::Error::other)?;
    key.zeroize();

    let mut nonce_bytes = [0u8; 12];
    getrandom::getrandom(&mut nonce_bytes).map_err(|e| io::Error::other(e.to_string()))?;
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .map_err(|_| io::Error::other("encryption failed"))?;

    let mut blob = Vec::with_capacity(MAGIC.len() + nonce_bytes.len() + ciphertext.len());
    blob.extend_from_slice(MAGIC);
    blob.extend_from_slice(&nonce_bytes);
    blob.extend_from_slice(&ciphertext);
    Ok(blob)
}

pub fn load_tokens() -> Vec<StoredToken> {
    let path = vault_path();
    let Ok(blob) = fs::read(&path) else {
        return Vec::new();
    };
    open_tokens(&blob)
}

fn open_tokens(blob: &[u8]) -> Vec<StoredToken> {
    if blob.len() < MAGIC.len() + 12 || &blob[..MAGIC.len()] != MAGIC {
        return Vec::new();
    }
    let nonce = Nonce::from_slice(&blob[MAGIC.len()..MAGIC.len() + 12]);
    let ciphertext = &blob[MAGIC.len() + 12..];

    let mut key = derive_key();
    let Ok(cipher) = Aes256Gcm::new_from_slice(&key) else {
        key.zeroize();
        return Vec::new();
    };
    key.zeroize();
    let Ok(plaintext) = cipher.decrypt(nonce, ciphertext).map(Zeroizing::new) else {
        return Vec::new();
    };
    serde_json::from_slice(&plaintext).unwrap_or_default()
}

pub fn clear_tokens() {
    let _ = fs::remove_file(vault_path());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_and_open_roundtrip() {
        let entries = vec![StoredToken {
            user_id: Some(123456789012345678),
            token: "secret-test-token".to_string(),
            client_name: "Discord".to_string(),
        }];
        let blob = seal_tokens(&entries).expect("seal");
        assert_eq!(&blob[..4], MAGIC);
        let decoded = open_tokens(&blob);
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].user_id, Some(123456789012345678));
        assert_eq!(decoded[0].token, "secret-test-token");
        assert_eq!(decoded[0].client_name, "Discord");
    }

    #[test]
    fn open_rejects_corrupted_or_wrong_magic_blobs() {
        assert!(open_tokens(b"").is_empty());
        assert!(open_tokens(b"NOPE1234567890123456").is_empty());
        let mut blob = seal_tokens(&[StoredToken {
            user_id: None,
            token: "mfa.abc".to_string(),
            client_name: "Vesktop".to_string(),
        }])
        .expect("seal");
        let last = blob.len() - 1;
        blob[last] ^= 0xff;
        assert!(open_tokens(&blob).is_empty());
    }
}
