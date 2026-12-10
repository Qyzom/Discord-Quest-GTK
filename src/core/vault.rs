//! Encrypted on-disk token vault (AES-256-GCM).
//!
//! Opt-in only (`Settings::remember_accounts`). Stores discovered tokens encrypted
//! with a key derived from `/etc/machine-id`, the current user's home/uid, and
//! a domain separator, using a fresh 96-bit random nonce per write.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, Zeroizing};

use super::config::settings_path;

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

    let tmp_path = path.with_extension("enc.tmp");
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp_path)?;
        file.write_all(&blob)?;
        file.sync_all()?;
    }
    fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600))?;
    fs::rename(&tmp_path, &path)?;
    Ok(())
}

pub fn load_tokens() -> Vec<StoredToken> {
    let path = vault_path();
    let Ok(blob) = fs::read(&path) else {
        return Vec::new();
    };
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
