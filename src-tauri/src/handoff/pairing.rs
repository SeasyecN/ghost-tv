//! 256-bit OS-CSPRNG pairing token generation, private persistence, and key rotation.

use ghost_core::session::{hex_encode_lower, is_valid_handoff_token};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PairingFile {
    version: u32,
    token: String,
}

#[derive(Clone)]
pub struct HandoffAuth {
    token: Arc<Mutex<String>>,
}

impl HandoffAuth {
    pub fn new(initial_token: String) -> Self {
        Self {
            token: Arc::new(Mutex::new(initial_token)),
        }
    }

    pub fn token(&self) -> String {
        self.token
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn set_token(&self, next: String) {
        if let Ok(mut guard) = self.token.lock() {
            *guard = next;
        }
    }
}

/// Loads a persisted 256-bit pairing token, or generates and saves a fresh one if absent/invalid.
pub fn load_or_create_pairing_token(token_path: &Path) -> std::io::Result<String> {
    if let Ok(raw) = fs::read_to_string(token_path) {
        if let Ok(parsed) = serde_json::from_str::<PairingFile>(&raw) {
            if is_valid_handoff_token(&parsed.token) {
                return Ok(parsed.token.trim().to_string());
            }
        }
    }
    regenerate_pairing_token(token_path)
}

/// Generates a fresh 256-bit OS-CSPRNG pairing token and persists it to `token_path`.
pub fn regenerate_pairing_token(token_path: &Path) -> std::io::Result<String> {
    let token = generate_pairing_token()?;
    write_pairing_json(token_path, &token)?;
    Ok(token)
}

/// Writes the local extension pairing config (`pairing.json`) into the extracted extension folder.
pub fn write_extension_pairing_file(ext_dir: &Path, token: &str) -> std::io::Result<()> {
    if !is_valid_handoff_token(token) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid pairing token",
        ));
    }
    write_pairing_json(&ext_dir.join("pairing.json"), token.trim())
}

fn write_pairing_json(path: &Path, token: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let body = serde_json::to_string_pretty(&PairingFile {
        version: 1,
        token: token.to_string(),
    })
    .map_err(|_| std::io::Error::other("serialize pairing file failed"))?;

    let tmp_path = path.with_extension("json.tmp");
    write_private_file(&tmp_path, body.as_bytes())?;
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    Ok(())
}

#[cfg(unix)]
fn write_private_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(not(unix))]
fn write_private_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(windows)]
fn generate_pairing_token() -> std::io::Result<String> {
    use windows::Win32::Security::Cryptography::{
        BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    };

    let mut bytes = [0u8; 32];
    let status = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if status.is_err() {
        return Err(std::io::Error::other("os csprng failed"));
    }
    Ok(hex_encode_lower(&bytes))
}

#[cfg(not(windows))]
fn generate_pairing_token() -> std::io::Result<String> {
    use std::io::Read;

    let mut bytes = [0u8; 32];
    let mut file = fs::File::open("/dev/urandom")?;
    file.read_exact(&mut bytes)?;
    Ok(hex_encode_lower(&bytes))
}
