//! Audited cryptography helpers (`v2.6.4+`) replacing hand-rolled SHA-256/HMAC/CTR/PBKDF2.
//!
//! Formats:
//! - Passphrase hash: standard PHC string prefixed with `argon2id:` (e.g. `argon2id:$argon2id$...`)
//! - Sealed secret:   `enc2:<nonce_hex_24B>:<ciphertext_plus_tag_hex>` using `XChaCha20Poly1305`
//!
//! Legacy formats (`pbkdf2:`, `v2:`, `enc1:`) remain read-only inside `db.rs` so existing
//! user vaults and `MWBAK2` backups can still be unlocked and upgraded one-way on save.

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};

pub const HASH_PREFIX_V2: &str = "argon2id:";
pub const SEAL_PREFIX_V2: &str = "enc2:";
const NONCE_LEN: usize = 24;

/// Hash a vault passphrase with Argon2id (random 128-bit salt via `OsRng`).
pub fn hash_passphrase_v2(passphrase: &str) -> Result<String, String> {
    let trimmed = passphrase.trim();
    if trimmed.is_empty() {
        return Err("Passphrase cannot be empty.".into());
    }
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(trimmed.as_bytes(), &salt)
        .map_err(|e| format!("Argon2id hashing failed: {e}"))?;
    Ok(format!("{HASH_PREFIX_V2}{hash}"))
}

/// Verify a vault passphrase against an `argon2id:` hash string.
/// Returns `Ok(true)` on match, `Ok(false)` on mismatch, `Err` if malformed.
pub fn verify_passphrase_v2(stored: &str, passphrase: &str) -> Result<bool, String> {
    let Some(phc) = stored.strip_prefix(HASH_PREFIX_V2) else {
        return Err("Not an argon2id hash.".into());
    };
    let parsed = PasswordHash::new(phc)
        .map_err(|e| format!("Invalid Argon2id PHC string: {e}"))?;
    Ok(Argon2::default()
        .verify_password(passphrase.trim().as_bytes(), &parsed)
        .is_ok())
}

/// Encrypt a secret value with XChaCha20-Poly1305 using a 32-byte key and random 24-byte nonce.
pub fn seal_secret_v2(key: &[u8; 32], plaintext: &str) -> Result<String, String> {
    let trimmed = plaintext.trim();
    if trimmed.is_empty() || trimmed.starts_with(SEAL_PREFIX_V2) {
        return Ok(trimmed.to_string());
    }
    let mut nonce_bytes = [0u8; NONCE_LEN];
    getrandom::getrandom(&mut nonce_bytes)
        .map_err(|e| format!("CSPRNG failed: {e}"))?;
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce = XNonce::from_slice(&nonce_bytes);
    let ct = cipher
        .encrypt(nonce, trimmed.as_bytes())
        .map_err(|e| format!("AEAD encryption failed: {e}"))?;
    Ok(format!(
        "{SEAL_PREFIX_V2}{}:{}",
        hex_encode(&nonce_bytes),
        hex_encode(&ct)
    ))
}

/// Decrypt an `enc2:` secret value. Returns `None` if malformed or authentication fails.
pub fn unseal_secret_v2(key: &[u8; 32], stored: &str) -> Option<String> {
    let rest = stored.strip_prefix(SEAL_PREFIX_V2)?;
    let (nonce_hex, ct_hex) = rest.split_once(':')?;
    let nonce_bytes = hex_decode(nonce_hex)?;
    if nonce_bytes.len() != NONCE_LEN {
        return None;
    }
    let ct = hex_decode(ct_hex)?;
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce = XNonce::from_slice(&nonce_bytes);
    let pt = cipher.decrypt(nonce, ct.as_ref()).ok()?;
    String::from_utf8(pt).ok()
}

/// Generate a cryptographically random 32-byte key (for initial vault key creation).
pub fn generate_random_key_32() -> Result<[u8; 32], String> {
    let mut key = [0u8; 32];
    getrandom::getrandom(&mut key).map_err(|e| format!("CSPRNG failed: {e}"))?;
    Ok(key)
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_decode(hex: &str) -> Option<Vec<u8>> {
    if hex.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        out.push(u8::from_str_radix(&hex[i..i + 2], 16).ok()?);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argon2id_roundtrip_and_long_passphrase() {
        let long_pw = "correct-horse-battery-staple-over-32-bytes-long!";
        let stored = hash_passphrase_v2(long_pw).unwrap();
        assert!(stored.starts_with(HASH_PREFIX_V2));
        assert!(verify_passphrase_v2(&stored, long_pw).unwrap());
        assert!(!verify_passphrase_v2(&stored, "wrong-passphrase").unwrap());
    }

    #[test]
    fn xchacha20poly1305_seal_unseal_and_tamper_check() {
        let key = generate_random_key_32().unwrap();
        let secret = "https://user:token@bridge.simplefin.org/simplefin";
        let sealed = seal_secret_v2(&key, secret).unwrap();
        assert!(sealed.starts_with(SEAL_PREFIX_V2));
        assert_eq!(unseal_secret_v2(&key, &sealed).as_deref(), Some(secret));

        // Wrong key must fail authentication
        let wrong_key = generate_random_key_32().unwrap();
        assert_eq!(unseal_secret_v2(&wrong_key, &sealed), None);

        // Flipped final byte must fail authentication
        let mut tampered = sealed.clone();
        let last = if tampered.ends_with('0') { '1' } else { '0' };
        tampered.pop();
        tampered.push(last);
        assert_eq!(unseal_secret_v2(&key, &tampered), None);
    }
}