pub mod backup;
pub mod stats_store;
pub mod vault;

use crate::models::{PersistedData, VaultStatus};
use std::fs;
use std::path::{Path, PathBuf};
use vault::{decrypt_vault, encrypt_vault, VaultEnvelope};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub vault_file: PathBuf,
    pub stats_file: PathBuf,
    pub recovery_file: PathBuf,
    pub rulesets_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub runtime_dir: PathBuf,
    pub portable_mode: bool,
}

impl AppPaths {
    pub fn resolve() -> Self {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));

        let portable_flag = exe_dir.join("portable.flag");
        let (data_dir, portable_mode) = if portable_flag.exists() {
            (exe_dir.join("data"), true)
        } else {
            let base = dirs::config_dir()
                .or_else(dirs::data_dir)
                .unwrap_or_else(|| exe_dir.clone());
            (base.join("Hunnter_VPN"), false)
        };

        let rulesets_dir = data_dir.join("rulesets");
        let backups_dir = data_dir.join("backups");
        let runtime_dir = data_dir.join("runtime");

        let _ = fs::create_dir_all(&data_dir);
        let _ = fs::create_dir_all(&rulesets_dir);
        let _ = fs::create_dir_all(&backups_dir);
        let _ = fs::create_dir_all(&runtime_dir);

        Self {
            vault_file: data_dir.join("vault.dat"),
            stats_file: data_dir.join("stats.json"),
            recovery_file: data_dir.join("recovery_state.json"),
            data_dir,
            rulesets_dir,
            backups_dir,
            runtime_dir,
            portable_mode,
        }
    }

    pub fn from_dir(dir: PathBuf) -> Self {
        let rulesets_dir = dir.join("rulesets");
        let backups_dir = dir.join("backups");
        let runtime_dir = dir.join("runtime");
        let _ = fs::create_dir_all(&dir);
        let _ = fs::create_dir_all(&rulesets_dir);
        let _ = fs::create_dir_all(&backups_dir);
        let _ = fs::create_dir_all(&runtime_dir);
        Self {
            vault_file: dir.join("vault.dat"),
            stats_file: dir.join("stats.json"),
            recovery_file: dir.join("recovery_state.json"),
            data_dir: dir,
            rulesets_dir,
            backups_dir,
            runtime_dir,
            portable_mode: false,
        }
    }
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed creating directory: {e}"))?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(|e| format!("Failed writing temp file: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Failed replacing target file: {e}"))?;
    Ok(())
}

pub fn inspect_vault(paths: &AppPaths) -> VaultStatus {
    if !paths.vault_file.exists() {
        return VaultStatus {
            password_enabled: false,
            is_locked: false,
            dpapi_active: cfg!(windows),
        };
    }
    if let Ok(text) = fs::read_to_string(&paths.vault_file) {
        if let Ok(env) = serde_json::from_str::<VaultEnvelope>(&text) {
            let pw = env.mode == "password";
            return VaultStatus {
                password_enabled: pw,
                is_locked: pw,
                dpapi_active: !pw && cfg!(windows),
            };
        }
    }
    VaultStatus {
        password_enabled: false,
        is_locked: false,
        dpapi_active: cfg!(windows),
    }
}

pub fn load_persisted_data(
    paths: &AppPaths,
    password: Option<&str>,
) -> Result<PersistedData, String> {
    if !paths.vault_file.exists() {
        return Ok(PersistedData::default());
    }
    let text = fs::read_to_string(&paths.vault_file)
        .map_err(|e| format!("Failed reading vault file: {e}"))?;
    let env: VaultEnvelope = serde_json::from_str(&text)
        .map_err(|e| format!("Corrupted vault envelope: {e}"))?;
    let plain = decrypt_vault(&env, password)?;
    let mut data: PersistedData = serde_json::from_slice(&plain)
        .map_err(|e| format!("Corrupted vault data JSON: {e}"))?;
    if data.routing_profiles.is_empty() {
        data.routing_profiles = crate::models::default_routing_profiles();
    }
    Ok(data)
}

pub fn save_persisted_data(
    paths: &AppPaths,
    data: &PersistedData,
    password: Option<&str>,
) -> Result<(), String> {
    let json = serde_json::to_vec(data)
        .map_err(|e| format!("Failed serializing vault data: {e}"))?;
    let env = encrypt_vault(&json, password)?;
    let serialized = serde_json::to_vec_pretty(&env)
        .map_err(|e| format!("Failed serializing vault envelope: {e}"))?;
    atomic_write(&paths.vault_file, &serialized)
}
