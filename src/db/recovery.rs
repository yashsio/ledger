//! Recovery-key support for encrypted databases.
//!
//! A random 256-bit recovery key is shown to the user once. Only an
//! AES-256-GCM wrap of the database passphrase is stored on disk, so the
//! recovery file alone is useless without the printed key.

use std::fs;
use std::path::Path;

use aes_gcm::aead::{Aead, AeadCore, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use rand::RngCore;
use serde::{Deserialize, Serialize};

use super::{DbError, Result};

pub const RECOVERY_FILE: &str = "recovery.key";
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Wrapped {
    version: u32,
    nonce: String,
    ciphertext: String,
}

/// Generate a new recovery key in display form: eight groups of eight hex
/// characters, for example `1A2B3C4D-...`.
pub fn generate() -> String {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    format_key(&bytes)
}

/// Parse a user-entered recovery key, ignoring case, spaces, and dashes.
pub fn normalize(input: &str) -> Option<[u8; 32]> {
    let mut hex = String::with_capacity(64);
    for c in input.chars() {
        if c.is_ascii_hexdigit() {
            hex.push(c.to_ascii_lowercase());
        } else if c == '-' || c.is_whitespace() {
            continue;
        } else {
            return None;
        }
    }
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (index, chunk) in hex.as_bytes().chunks(2).enumerate() {
        let pair = std::str::from_utf8(chunk).ok()?;
        out[index] = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(out)
}

/// Canonical grouped form of a recovery key, if it parses.
pub fn canonical(input: &str) -> Option<String> {
    normalize(input).map(|bytes| format_key(&bytes))
}

/// Encrypt `passphrase` under `recovery_key` and write it to `path`.
pub fn wrap(path: &Path, passphrase: &str, recovery_key: &str) -> Result<()> {
    let key = normalize(recovery_key)
        .ok_or_else(|| DbError::Crypto("invalid recovery key".to_string()))?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(crypto)?;
    let nonce = Aes256Gcm::generate_nonce(&mut rand::rngs::OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, passphrase.as_bytes())
        .map_err(|_| DbError::Crypto("could not wrap passphrase".to_string()))?;
    let file = Wrapped {
        version: VERSION,
        nonce: STANDARD.encode(nonce.as_slice()),
        ciphertext: STANDARD.encode(ciphertext),
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        crate::utils::restrict_dir(parent);
    }
    // Write to a sibling temp file and rename so a crash can never leave a
    // truncated recovery file that would lock the user out permanently.
    let temp = path.with_extension("tmp");
    let bytes = serde_json::to_vec(&file)?;
    crate::utils::write_private_file(&temp, &bytes)?;
    fs::rename(&temp, path).or_else(|_| {
        fs::copy(&temp, path)?;
        fs::remove_file(&temp)
    })?;
    crate::utils::restrict_file(path);
    Ok(())
}

/// Decrypt the stored passphrase with `recovery_key`.
pub fn unwrap(path: &Path, recovery_key: &str) -> Result<String> {
    let key = normalize(recovery_key)
        .ok_or_else(|| DbError::Crypto("invalid recovery key".to_string()))?;
    let bytes = fs::read(path)?;
    let file: Wrapped = serde_json::from_slice(&bytes)?;
    if file.version != VERSION {
        return Err(DbError::Crypto(format!(
            "unsupported recovery file version {}",
            file.version
        )));
    }
    let nonce_bytes = STANDARD
        .decode(&file.nonce)
        .map_err(|_| DbError::Crypto("invalid recovery nonce".to_string()))?;
    if nonce_bytes.len() != 12 {
        return Err(DbError::Crypto("invalid recovery nonce".to_string()));
    }
    let ciphertext = STANDARD
        .decode(&file.ciphertext)
        .map_err(|_| DbError::Crypto("invalid recovery payload".to_string()))?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(crypto)?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let plaintext = cipher
        .decrypt(nonce, ciphertext.as_ref())
        .map_err(|_| DbError::Crypto("recovery key does not match this database".to_string()))?;
    String::from_utf8(plaintext)
        .map_err(|_| DbError::Crypto("invalid recovery payload".to_string()))
}

fn crypto(error: impl std::fmt::Display) -> DbError {
    DbError::Crypto(error.to_string())
}

fn format_key(bytes: &[u8]) -> String {
    let hex: String = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
    hex.as_bytes()
        .chunks(8)
        .map(|chunk| std::str::from_utf8(chunk).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ledger-recovery-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn generates_grouped_256_bit_keys() {
        let key = generate();
        assert_eq!(key.len(), 64 + 7);
        assert_eq!(key.matches('-').count(), 7);
        assert!(normalize(&key).is_some());
    }

    #[test]
    fn normalizes_case_separators_and_spaces() {
        let key = "1a2b3c4d-5e6f7081-92a3b4c5-d6e7f809-1a2b3c4d-5e6f7081-92a3b4c5-d6e7f809";
        let expected = "1A2B3C4D-5E6F7081-92A3B4C5-D6E7F809-1A2B3C4D-5E6F7081-92A3B4C5-D6E7F809";
        assert_eq!(canonical(key).unwrap(), expected);
        assert_eq!(canonical(&key.replace('-', " ")).unwrap(), expected);
        assert!(normalize("not a key").is_none());
    }

    #[test]
    fn wraps_and_unwraps_the_passphrase() {
        let dir = temp_dir("roundtrip");
        let path = dir.join(RECOVERY_FILE);
        let key = generate();
        wrap(&path, "correct horse battery staple", &key).unwrap();
        assert!(path.exists());

        let recovered = unwrap(&path, &key.to_lowercase()).unwrap();
        assert_eq!(recovered, "correct horse battery staple");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_the_wrong_key_and_tampering() {
        let dir = temp_dir("tamper");
        let path = dir.join(RECOVERY_FILE);
        let key = generate();
        wrap(&path, "passphrase", &key).unwrap();

        assert!(unwrap(&path, &generate()).is_err());

        let mut file: Wrapped = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        file.ciphertext = STANDARD.encode(b"tampered");
        fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
        assert!(unwrap(&path, &key).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
