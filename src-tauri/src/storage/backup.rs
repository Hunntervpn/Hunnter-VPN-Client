use crate::models::{BackupBundle, BackupFileInfo, PersistedData};
use crate::storage::vault::{decrypt_with_password, encrypt_with_password, VaultEnvelope};
use crate::storage::{atomic_write, AppPaths};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const BACKUP_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFileEnvelope {
    pub magic: String, // "HUNNTER_VPN_BACKUP"
    pub format_version: u32,
    pub created_at: i64,
    pub encrypted: bool,
    pub encrypted_payload: Option<VaultEnvelope>,
    pub bundle: Option<BackupBundle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupValidationPreview {
    pub valid: bool,
    pub encrypted: bool,
    pub format_version: u32,
    pub created_at: i64,
    pub app_version: Option<String>,
    pub server_count: Option<usize>,
    pub subscription_count: Option<usize>,
    pub profile_count: Option<usize>,
    pub error: Option<String>,
}

pub fn resolve_backup_dir(paths: &AppPaths, custom_folder: Option<&str>) -> PathBuf {
    if let Some(folder) = custom_folder {
        let trimmed = folder.trim();
        if !trimmed.is_empty() {
            let pb = PathBuf::from(trimmed);
            if fs::create_dir_all(&pb).is_ok() {
                return pb;
            }
        }
    }
    let _ = fs::create_dir_all(&paths.backups_dir);
    paths.backups_dir.clone()
}

pub fn create_backup_file(
    target_path: &Path,
    data: &PersistedData,
    password: Option<&str>,
) -> Result<BackupFileInfo, String> {
    let now = chrono::Utc::now().timestamp();
    let bundle = BackupBundle {
        format_version: BACKUP_FORMAT_VERSION,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        created_at: now,
        servers: data.servers.clone(),
        subscriptions: data.subscriptions.clone(),
        routing_profiles: data.routing_profiles.clone(),
        settings: data.settings.clone(),
    };

    let envelope = if let Some(pw) = password.filter(|s| !s.is_empty()) {
        let raw = serde_json::to_vec(&bundle)
            .map_err(|e| format!("Failed serializing backup bundle: {e}"))?;
        let enc = encrypt_with_password(&raw, pw)?;
        BackupFileEnvelope {
            magic: "HUNNTER_VPN_BACKUP".to_string(),
            format_version: BACKUP_FORMAT_VERSION,
            created_at: now,
            encrypted: true,
            encrypted_payload: Some(enc),
            bundle: None,
        }
    } else {
        BackupFileEnvelope {
            magic: "HUNNTER_VPN_BACKUP".to_string(),
            format_version: BACKUP_FORMAT_VERSION,
            created_at: now,
            encrypted: false,
            encrypted_payload: None,
            bundle: Some(bundle),
        }
    };

    let bytes = serde_json::to_vec_pretty(&envelope)
        .map_err(|e| format!("Failed encoding backup envelope: {e}"))?;
    atomic_write(target_path, &bytes)?;

    Ok(BackupFileInfo {
        path: target_path.to_string_lossy().to_string(),
        file_name: target_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string(),
        created_at: now,
        size_bytes: bytes.len() as u64,
        encrypted: envelope.encrypted,
    })
}

pub fn create_auto_backup(
    paths: &AppPaths,
    data: &PersistedData,
    password: Option<&str>,
) -> Result<BackupFileInfo, String> {
    let dir = resolve_backup_dir(paths, data.settings.backup.backup_folder.as_deref());
    let stamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    let filename = format!("hunnter_vpn_backup_{stamp}.hvpn");
    let full = dir.join(filename);
    let info = create_backup_file(&full, data, password)?;

    // Enforce retention limit
    let max_keep = data.settings.backup.max_backups.max(1);
    let mut existing = list_backups(paths, data.settings.backup.backup_folder.as_deref());
    existing.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    for old in existing.into_iter().skip(max_keep) {
        let _ = fs::remove_file(old.path);
    }

    Ok(info)
}

pub fn list_backups(paths: &AppPaths, custom_folder: Option<&str>) -> Vec<BackupFileInfo> {
    let dir = resolve_backup_dir(paths, custom_folder);
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(&dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "hvpn" && ext != "json" {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let Ok(text) = fs::read_to_string(&p) else { continue };
        if let Ok(env) = serde_json::from_str::<BackupFileEnvelope>(&text) {
            if env.magic == "HUNNTER_VPN_BACKUP" {
                out.push(BackupFileInfo {
                    path: p.to_string_lossy().to_string(),
                    file_name: p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    created_at: env.created_at,
                    size_bytes: meta.len(),
                    encrypted: env.encrypted,
                });
            }
        }
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    out
}

pub fn validate_backup_file(path: &Path, password: Option<&str>) -> BackupValidationPreview {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            return BackupValidationPreview {
                valid: false,
                encrypted: false,
                format_version: 0,
                created_at: 0,
                app_version: None,
                server_count: None,
                subscription_count: None,
                profile_count: None,
                error: Some(format!("Unable to read backup file: {e}")),
            };
        }
    };
    let env: BackupFileEnvelope = match serde_json::from_str(&text) {
        Ok(e) => e,
        Err(e) => {
            return BackupValidationPreview {
                valid: false,
                encrypted: false,
                format_version: 0,
                created_at: 0,
                app_version: None,
                server_count: None,
                subscription_count: None,
                profile_count: None,
                error: Some(format!("Invalid backup format: {e}")),
            };
        }
    };
    if env.magic != "HUNNTER_VPN_BACKUP" {
        return BackupValidationPreview {
            valid: false,
            encrypted: false,
            format_version: env.format_version,
            created_at: env.created_at,
            app_version: None,
            server_count: None,
            subscription_count: None,
            profile_count: None,
            error: Some("Not a valid Hunnter_VPN backup file".to_string()),
        };
    }

    if env.encrypted {
        if let Some(pw) = password.filter(|s| !s.is_empty()) {
            match extract_bundle(&env, Some(pw)) {
                Ok(b) => BackupValidationPreview {
                    valid: true,
                    encrypted: true,
                    format_version: env.format_version,
                    created_at: b.created_at,
                    app_version: Some(b.app_version),
                    server_count: Some(b.servers.len()),
                    subscription_count: Some(b.subscriptions.len()),
                    profile_count: Some(b.routing_profiles.len()),
                    error: None,
                },
                Err(e) => BackupValidationPreview {
                    valid: false,
                    encrypted: true,
                    format_version: env.format_version,
                    created_at: env.created_at,
                    app_version: None,
                    server_count: None,
                    subscription_count: None,
                    profile_count: None,
                    error: Some(e),
                },
            }
        } else {
            BackupValidationPreview {
                valid: true,
                encrypted: true,
                format_version: env.format_version,
                created_at: env.created_at,
                app_version: None,
                server_count: None,
                subscription_count: None,
                profile_count: None,
                error: Some("Password required to decrypt backup".to_string()),
            }
        }
    } else {
        match extract_bundle(&env, None) {
            Ok(b) => BackupValidationPreview {
                valid: true,
                encrypted: false,
                format_version: env.format_version,
                created_at: b.created_at,
                app_version: Some(b.app_version),
                server_count: Some(b.servers.len()),
                subscription_count: Some(b.subscriptions.len()),
                profile_count: Some(b.routing_profiles.len()),
                error: None,
            },
            Err(e) => BackupValidationPreview {
                valid: false,
                encrypted: false,
                format_version: env.format_version,
                created_at: env.created_at,
                app_version: None,
                server_count: None,
                subscription_count: None,
                profile_count: None,
                error: Some(e),
            },
        }
    }
}

fn extract_bundle(env: &BackupFileEnvelope, password: Option<&str>) -> Result<BackupBundle, String> {
    if env.magic != "HUNNTER_VPN_BACKUP" {
        return Err("Invalid backup file header".to_string());
    }
    if env.format_version > BACKUP_FORMAT_VERSION {
        return Err(format!(
            "Unsupported newer backup format version {}",
            env.format_version
        ));
    }
    if env.encrypted {
        let pw = password
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Backup password is required".to_string())?;
        let payload = env
            .encrypted_payload
            .as_ref()
            .ok_or_else(|| "Encrypted backup is missing payload".to_string())?;
        let bytes = decrypt_with_password(payload, pw)?;
        serde_json::from_slice::<BackupBundle>(&bytes)
            .map_err(|e| format!("Corrupted backup bundle: {e}"))
    } else {
        env.bundle
            .clone()
            .ok_or_else(|| "Unencrypted backup is missing bundle data".to_string())
    }
}

pub fn restore_backup_file(path: &Path, password: Option<&str>) -> Result<PersistedData, String> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("Unable to read backup file: {e}"))?;
    let env: BackupFileEnvelope =
        serde_json::from_str(&text).map_err(|e| format!("Invalid backup JSON: {e}"))?;
    let bundle = extract_bundle(&env, password)?;
    let routing_profiles = if bundle.routing_profiles.is_empty() {
        crate::models::default_routing_profiles()
    } else {
        bundle.routing_profiles
    };
    Ok(PersistedData {
        servers: bundle.servers,
        subscriptions: bundle.subscriptions,
        routing_profiles,
        settings: bundle.settings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Protocol, ServerConfig};

    #[test]
    fn test_backup_and_restore_plain_and_encrypted() {
        let tmp = std::env::temp_dir().join(format!("hunnter_bkp_test_{}", uuid::Uuid::new_v4()));
        let _ = fs::create_dir_all(&tmp);
        let mut data = PersistedData::default();
        let mut srv = ServerConfig::default();
        srv.name = "Frankfurt VLESS".to_string();
        srv.protocol = Protocol::Vless;
        srv.address = "de.example.com".to_string();
        srv.uuid = Some("11111111-2222-3333-4444-555555555555".to_string());
        data.servers.push(srv);

        // Plain
        let plain_path = tmp.join("plain.hvpn");
        create_backup_file(&plain_path, &data, None).unwrap();
        let prev = validate_backup_file(&plain_path, None);
        assert!(prev.valid && !prev.encrypted && prev.server_count == Some(1));
        let restored = restore_backup_file(&plain_path, None).unwrap();
        assert_eq!(restored.servers.len(), 1);
        assert_eq!(restored.servers[0].name, "Frankfurt VLESS");

        // Encrypted
        let enc_path = tmp.join("enc.hvpn");
        create_backup_file(&enc_path, &data, Some("BackupPass#99")).unwrap();
        let prev_locked = validate_backup_file(&enc_path, None);
        assert!(prev_locked.valid && prev_locked.encrypted);
        assert!(restore_backup_file(&enc_path, Some("wrong")).is_err());
        let restored_enc = restore_backup_file(&enc_path, Some("BackupPass#99")).unwrap();
        assert_eq!(restored_enc.servers[0].address, "de.example.com");

        let _ = fs::remove_dir_all(&tmp);
    }
}
