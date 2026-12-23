use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::Argon2;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rand::RngCore;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultEnvelope {
    pub version: u32,
    pub mode: String, // "dpapi" | "password"
    pub salt: Option<String>,
    pub nonce: Option<String>,
    pub ciphertext: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VaultMeta {
    pub password_enabled: bool,
}

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| format!("Key derivation failed: {e}"))?;
    Ok(key)
}

pub fn encrypt_with_password(plaintext: &[u8], password: &str) -> Result<VaultEnvelope, String> {
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce_bytes);

    let key = derive_key(password, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("Cipher init error: {e}"))?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plaintext)
        .map_err(|e| format!("Encryption error: {e}"))?;

    Ok(VaultEnvelope {
        version: 1,
        mode: "password".to_string(),
        salt: Some(B64.encode(salt)),
        nonce: Some(B64.encode(nonce_bytes)),
        ciphertext: B64.encode(ciphertext),
    })
}

pub fn decrypt_with_password(env: &VaultEnvelope, password: &str) -> Result<Vec<u8>, String> {
    let salt_b64 = env
        .salt
        .as_deref()
        .ok_or_else(|| "Missing salt in encrypted vault".to_string())?;
    let nonce_b64 = env
        .nonce
        .as_deref()
        .ok_or_else(|| "Missing nonce in encrypted vault".to_string())?;
    let salt = B64
        .decode(salt_b64)
        .map_err(|_| "Invalid base64 salt".to_string())?;
    let nonce_bytes = B64
        .decode(nonce_b64)
        .map_err(|_| "Invalid base64 nonce".to_string())?;
    let ciphertext = B64
        .decode(&env.ciphertext)
        .map_err(|_| "Invalid base64 ciphertext".to_string())?;

    if nonce_bytes.len() != 12 {
        return Err("Invalid AES-GCM nonce length".to_string());
    }

    let key = derive_key(password, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("Cipher init error: {e}"))?;
    cipher
        .decrypt(Nonce::from_slice(&nonce_bytes), ciphertext.as_ref())
        .map_err(|_| "Incorrect password or corrupted vault".to_string())
}

#[cfg(windows)]
pub fn dpapi_protect(plaintext: &[u8]) -> Result<Vec<u8>, String> {
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    let mut in_blob = CRYPT_INTEGER_BLOB {
        cbData: plaintext.len() as u32,
        pbData: plaintext.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    let ok = unsafe {
        CryptProtectData(
            &mut in_blob,
            ptr::null(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 || out_blob.pbData.is_null() {
        return Err("Windows DPAPI CryptProtectData failed".to_string());
    }
    let slice = unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) };
    let result = slice.to_vec();
    unsafe {
        LocalFree(out_blob.pbData as *mut core::ffi::c_void);
    }
    Ok(result)
}

#[cfg(windows)]
pub fn dpapi_unprotect(ciphertext: &[u8]) -> Result<Vec<u8>, String> {
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    let mut in_blob = CRYPT_INTEGER_BLOB {
        cbData: ciphertext.len() as u32,
        pbData: ciphertext.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    let ok = unsafe {
        CryptUnprotectData(
            &mut in_blob,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 || out_blob.pbData.is_null() {
        return Err("Windows DPAPI CryptUnprotectData failed".to_string());
    }
    let slice = unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) };
    let result = slice.to_vec();
    unsafe {
        LocalFree(out_blob.pbData as *mut core::ffi::c_void);
    }
    Ok(result)
}

#[cfg(not(windows))]
pub fn dpapi_protect(plaintext: &[u8]) -> Result<Vec<u8>, String> {
    Ok(plaintext.to_vec())
}

#[cfg(not(windows))]
pub fn dpapi_unprotect(ciphertext: &[u8]) -> Result<Vec<u8>, String> {
    Ok(ciphertext.to_vec())
}

pub fn encrypt_vault(plaintext: &[u8], password: Option<&str>) -> Result<VaultEnvelope, String> {
    if let Some(pw) = password {
        encrypt_with_password(plaintext, pw)
    } else {
        let protected = dpapi_protect(plaintext)?;
        Ok(VaultEnvelope {
            version: 1,
            mode: "dpapi".to_string(),
            salt: None,
            nonce: None,
            ciphertext: B64.encode(protected),
        })
    }
}

pub fn decrypt_vault(env: &VaultEnvelope, password: Option<&str>) -> Result<Vec<u8>, String> {
    match env.mode.as_str() {
        "password" => {
            let pw = password.ok_or_else(|| "Application password required".to_string())?;
            decrypt_with_password(env, pw)
        }
        "dpapi" => {
            let raw = B64
                .decode(&env.ciphertext)
                .map_err(|_| "Invalid base64 DPAPI vault payload".to_string())?;
            dpapi_unprotect(&raw)
        }
        other => Err(format!("Unsupported vault encryption mode: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_encryption_roundtrip() {
        let secret = b"hunnter_vpn_sensitive_payload_12345";
        let env = encrypt_with_password(secret, "S3cure!Pass").unwrap();
        assert_eq!(env.mode, "password");
        let dec = decrypt_with_password(&env, "S3cure!Pass").unwrap();
        assert_eq!(dec, secret);
        assert!(decrypt_with_password(&env, "WrongPass").is_err());
    }

    #[test]
    fn test_dpapi_roundtrip() {
        let secret = b"windows_dpapi_credentials";
        let env = encrypt_vault(secret, None).unwrap();
        assert_eq!(env.mode, "dpapi");
        let dec = decrypt_vault(&env, None).unwrap();
        assert_eq!(dec, secret);
    }
}
