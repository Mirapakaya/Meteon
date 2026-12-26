use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;

pub const CIPHER: &str = "aes-256-gcm";
pub const ITERATIONS: u32 = 600_000;
const MARKER: &str = "meteon-encrypted";

#[derive(Debug, Clone)]
pub struct EncryptedPayload {
    pub salt_b64: String,
    pub iv_b64: String,
    pub iterations: u32,
    pub ciphertext_b64: String,
}

fn derive_key(password: &str, salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, iterations.max(100_000), &mut key);
    key
}

pub fn encrypt_page(plaintext: &str, password: &str, iterations: u32) -> Result<String, String> {
    let mut salt = [0u8; 16];
    let mut iv = [0u8; 12];
    getrandom::getrandom(&mut salt).map_err(|e| format!("Random salt failed: {e}"))?;
    getrandom::getrandom(&mut iv).map_err(|e| format!("Random IV failed: {e}"))?;
    let key = derive_key(password, &salt, iterations);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("Cipher init failed: {e}"))?;
    let ct = cipher
        .encrypt(Nonce::from_slice(&iv), plaintext.as_bytes())
        .map_err(|_| "Encryption failed".to_string())?;
    Ok(format!(
        "---\n{MARKER}: {CIPHER}\nsalt: {}\niv: {}\niterations: {iterations}\n---\n{}\n",
        B64.encode(salt),
        B64.encode(iv),
        B64.encode(ct),
    ))
}

pub fn is_encrypted_file(text: &str) -> bool {
    text.contains(MARKER) && text.contains(CIPHER)
}

pub fn decrypt_page(encrypted_file: &str, password: &str) -> Result<String, String> {
    let split = crate::markdown::split_frontmatter(encrypted_file);
    let marker = split.frontmatter.get(MARKER).and_then(|v| v.as_str());
    if marker != Some(CIPHER) {
        return Err("Page is not encrypted with a supported cipher.".to_string());
    }
    let salt_b64 = split
        .frontmatter
        .get("salt")
        .and_then(|v| v.as_str())
        .ok_or("Missing salt")?;
    let iv_b64 = split
        .frontmatter
        .get("iv")
        .and_then(|v| v.as_str())
        .ok_or("Missing IV")?;
    let iterations = split
        .frontmatter
        .get("iterations")
        .and_then(|v| v.as_u64())
        .map(|n| n as u32)
        .filter(|&n| n >= 100_000)
        .unwrap_or(ITERATIONS);
    let salt = B64.decode(salt_b64).map_err(|_| "Invalid salt encoding")?;
    let iv = B64.decode(iv_b64).map_err(|_| "Invalid IV encoding")?;
    if iv.len() != 12 {
        return Err("Invalid IV length".to_string());
    }
    let ct = B64
        .decode(split.body.trim())
        .map_err(|_| "Invalid ciphertext encoding")?;
    let key = derive_key(password, &salt, iterations);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("Cipher init failed: {e}"))?;
    let pt = cipher
        .decrypt(Nonce::from_slice(&iv), ct.as_slice())
        .map_err(|_| "Incorrect password or corrupted encrypted page.".to_string())?;
    String::from_utf8(pt).map_err(|_| "Decrypted content is not valid UTF-8.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_decrypt_roundtrip_and_wrong_password_fails() {
        let secret = "# Secret\n\nPrivate local note.";
        let enc = encrypt_page(secret, "correct-horse", 100_000).unwrap();
        assert!(is_encrypted_file(&enc));
        assert!(!enc.contains("Private local note"));
        assert_eq!(decrypt_page(&enc, "correct-horse").unwrap(), secret);
        assert!(decrypt_page(&enc, "wrong-password").is_err());
    }
}
