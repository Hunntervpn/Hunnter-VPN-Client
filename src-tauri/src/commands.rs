use crate::core::{detect_core_version, singbox_exe_path, wintun_dll_path, xray_exe_path};
use crate::models::*;
use crate::network::dns_test::test_dns_server;
use crate::network::geoip::{
    detect_ip_location, resolve_endpoint_geoip, resolve_endpoints_batch, EndpointGeoInfo,
};
use crate::network::killswitch::full_network_recovery;
use crate::network::latency::{test_server_url_latency, test_servers_concurrent, test_tcp_latency};
use crate::network::subscription::fetch_subscription;
use crate::protocols::parser::parse_import_text;
use crate::protocols::serializer::{server_to_labeled_uri, server_to_uri};
use crate::protocols::{protocol_capabilities, validate_server};
use crate::storage::backup::{
    create_auto_backup, create_backup_file, list_backups, restore_backup_file,
    validate_backup_file, BackupValidationPreview,
};
use crate::storage::{inspect_vault, load_persisted_data, save_persisted_data};
use crate::system::autostart::set_start_with_windows;
use crate::system::elevation::{is_elevated, restart_as_administrator};
use crate::system::processes::list_running_processes;
use crate::system::updater::check_for_updates;
use crate::AppState;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager, State};

fn apply_endpoint_geo(srv: &mut ServerConfig, info: &EndpointGeoInfo, now: i64) {
    srv.resolved_ip = info.resolved_ip.clone();
    srv.country_code = info.country_code.clone();
    srv.country_name = info.country_name.clone();
    srv.region = info.region.clone();
    srv.city = info.city.clone();
    srv.isp = info.isp.clone();
    srv.asn = info.asn.clone();
    srv.geo_detected_at = Some(now);
    srv.geo_address = Some(srv.address.clone());
}

fn spawn_background_geoip(app: AppHandle, targets: Vec<(String, u16)>) {
    if targets.is_empty() {
        return;
    }
    tauri::async_runtime::spawn(async move {
        let map = resolve_endpoints_batch(targets, false).await;
        if map.is_empty() {
            return;
        }
        let now = chrono::Utc::now().timestamp();
        let st = app.state::<AppState>();
        let mut changed = false;
        {
            let mut d = st.data.lock().unwrap();
            for srv in d.servers.iter_mut() {
                let key = srv.address.trim().to_lowercase();
                if let Some(info) = map.get(&key) {
                    apply_endpoint_geo(srv, info, now);
                    changed = true;
                }
            }
        }
        if changed {
            let _ = persist_locked(&st);
            let _ = app.emit("servers-updated", ());
        }
    });
}

fn persist_locked(state: &AppState) -> Result<(), String> {
    let data = state.data.lock().unwrap().clone();
    let pw = state.vault_password.lock().unwrap().clone();
    save_persisted_data(&state.paths, &data, pw.as_deref())
}

// ============================================================================
// Vault & App Password Lock
// ============================================================================

#[tauri::command]
pub fn get_vault_status(state: State<'_, AppState>) -> VaultStatus {
    let mut st = inspect_vault(&state.paths);
    let unlocked = *state.vault_unlocked.lock().unwrap();
    if unlocked {
        st.is_locked = false;
    }
    st
}

#[tauri::command]
pub fn unlock_vault(state: State<'_, AppState>, password: String) -> Result<PersistedData, String> {
    let loaded = load_persisted_data(&state.paths, Some(&password))?;
    {
        let mut d = state.data.lock().unwrap();
        *d = loaded.clone();
    }
    {
        let mut pw = state.vault_password.lock().unwrap();
        *pw = Some(password);
    }
    *state.vault_unlocked.lock().unwrap() = true;
    state.logs.push(
        LogLevel::Info,
        LogCategory::Connection,
        "Application vault unlocked successfully.",
    );
    Ok(loaded)
}

#[tauri::command]
pub fn lock_vault(state: State<'_, AppState>) -> Result<VaultStatus, String> {
    let st = inspect_vault(&state.paths);
    if !st.password_enabled {
        return Err("Set an application password first before locking.".to_string());
    }
    *state.vault_unlocked.lock().unwrap() = false;
    *state.vault_password.lock().unwrap() = None;
    Ok(VaultStatus {
        password_enabled: true,
        is_locked: true,
        dpapi_active: false,
    })
}

#[tauri::command]
pub fn set_app_password(
    state: State<'_, AppState>,
    current_password: Option<String>,
    new_password: Option<String>,
) -> Result<VaultStatus, String> {
    let current_status = inspect_vault(&state.paths);
    if current_status.password_enabled {
        let cur = current_password
            .as_deref()
            .ok_or_else(|| "Current password is required".to_string())?;
        let active_pw = state.vault_password.lock().unwrap().clone();
        if active_pw.as_deref() != Some(cur) {
            // Verify against disk vault
            let _ = load_persisted_data(&state.paths, Some(cur))?;
        }
    }

    let next_pw = new_password.filter(|s| !s.trim().is_empty());
    if let Some(ref p) = next_pw {
        if p.len() < 4 {
            return Err("Application password must be at least 4 characters.".to_string());
        }
    }
    {
        let mut pw = state.vault_password.lock().unwrap();
        *pw = next_pw.clone();
    }
    *state.vault_unlocked.lock().unwrap() = true;
    persist_locked(&state)?;
    state.logs.push(
        LogLevel::Info,
        LogCategory::Connection,
        if next_pw.is_some() {
            "Application password protection enabled (AES-256-GCM + Argon2id)."
        } else {
            "Application password removed (reverted to Windows DPAPI protection)."
        },
    );
    Ok(VaultStatus {
        password_enabled: next_pw.is_some(),
        is_locked: false,
        dpapi_active: next_pw.is_none() && cfg!(windows),
    })
}

// ============================================================================
// Bootstrap State, Settings & Capabilities
// ============================================================================

#[tauri::command]
pub fn get_app_data(state: State<'_, AppState>) -> Result<PersistedData, String> {
    if !*state.vault_unlocked.lock().unwrap() {
        return Err("Vault is locked".to_string());
    }
    Ok(state.data.lock().unwrap().clone())
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let prev = state.data.lock().unwrap().settings.clone();
    if prev.start_with_windows != settings.start_with_windows
        || prev.start_minimized != settings.start_minimized
    {
        if let Err(e) = set_start_with_windows(settings.start_with_windows, settings.start_minimized)
        {
            state.logs.push(
                LogLevel::Warn,
                LogCategory::Network,
                format!("Windows startup registration warning: {e}"),
            );
        }
    }

    let source_ip_hint = state
        .vpn
        .source_ip
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|s| s.ipv4.clone());
    state.logs.set_privacy(
        settings.privacy_redact_logs && settings.geoip.redact_source_ip_in_logs,
        source_ip_hint,
        settings.log_max_entries,
    );

    {
        let mut d = state.data.lock().unwrap();
        d.settings = settings.clone();
    }
    persist_locked(&state)?;
    let _ = app.emit("settings-updated", &settings);
    Ok(settings)
}

#[tauri::command]
pub fn get_protocol_capabilities() -> Vec<ProtocolCapability> {
    protocol_capabilities()
}

#[tauri::command]
pub fn get_core_info(state: State<'_, AppState>) -> CoreVersionInfo {
    let (sb_ok, sb_ver) = detect_core_version(&singbox_exe_path());
    let (xr_ok, xr_ver) = detect_core_version(&xray_exe_path());
    CoreVersionInfo {
        singbox_version: sb_ver,
        singbox_available: sb_ok,
        xray_version: xr_ver,
        xray_available: xr_ok,
        wintun_available: wintun_dll_path().exists(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        data_dir: state.paths.data_dir.to_string_lossy().to_string(),
        portable_mode: state.paths.portable_mode,
    }
}

// ============================================================================
// Server Management & Import / Export
// ============================================================================

#[tauri::command]
pub fn save_server(
    app: AppHandle,
    state: State<'_, AppState>,
    mut server: ServerConfig,
) -> Result<ServerConfig, String> {
    validate_server(&server)?;
    if server.id.trim().is_empty() {
        server.id = uuid::Uuid::new_v4().to_string();
    }
    if server.name.trim().is_empty() {
        server.name = format!("{} {}", server.protocol.display_name(), server.address);
    }
    let needs_geo = {
        let mut d = state.data.lock().unwrap();
        let prev = d.servers.iter().find(|s| s.id == server.id).cloned();
        let addr_changed = prev
            .as_ref()
            .map(|old| !old.address.eq_ignore_ascii_case(&server.address))
            .unwrap_or(true);
        // Preserve original raw_config ONLY if connection-critical fields were not edited
        if let Some(ref old) = prev {
            let critical_changed = old.protocol != server.protocol
                || !old.address.eq_ignore_ascii_case(&server.address)
                || old.port != server.port
                || old.uuid != server.uuid
                || old.password != server.password
                || old.username != server.username
                || old.method != server.method
                || old.flow != server.flow
                || old.security != server.security
                || old.transport != server.transport
                || old.sni != server.sni
                || old.path != server.path
                || old.host != server.host
                || old.reality_public_key != server.reality_public_key
                || old.reality_short_id != server.reality_short_id
                || old.wg_private_key != server.wg_private_key
                || old.wg_public_key != server.wg_public_key;
            if critical_changed {
                server.raw_config = None;
            } else if server.raw_config.is_none() {
                server.raw_config = old.raw_config.clone();
            }
        }
        if addr_changed || server.geo_address.as_deref() != Some(server.address.as_str()) {
            server.country_code = None;
            server.country_name = None;
            server.region = None;
            server.city = None;
            server.isp = None;
            server.asn = None;
            server.resolved_ip = None;
            server.geo_detected_at = None;
            server.geo_address = None;
        }
        let need = server.geo_detected_at.is_none();
        if let Some(pos) = d.servers.iter().position(|s| s.id == server.id) {
            d.servers[pos] = server.clone();
        } else {
            d.servers.push(server.clone());
        }
        if d.settings.selected_server_id.is_none() {
            d.settings.selected_server_id = Some(server.id.clone());
        }
        need
    };
    persist_locked(&state)?;
    if needs_geo {
        spawn_background_geoip(app, vec![(server.address.clone(), server.port)]);
    }
    Ok(server)
}

#[tauri::command]
pub fn delete_server(state: State<'_, AppState>, server_id: String) -> Result<(), String> {
    {
        let mut d = state.data.lock().unwrap();
        d.servers.retain(|s| s.id != server_id);
        if d.settings.selected_server_id.as_deref() == Some(&server_id) {
            d.settings.selected_server_id = d.servers.first().map(|s| s.id.clone());
        }
    }
    persist_locked(&state)?;
    Ok(())
}

#[tauri::command]
pub fn duplicate_server(state: State<'_, AppState>, server_id: String) -> Result<ServerConfig, String> {
    let dup = {
        let mut d = state.data.lock().unwrap();
        let orig = d
            .servers
            .iter()
            .find(|s| s.id == server_id)
            .cloned()
            .ok_or_else(|| "Server not found".to_string())?;
        let mut copy = orig;
        copy.id = uuid::Uuid::new_v4().to_string();
        copy.name = format!("{} (Copy)", copy.name);
        copy.subscription_id = None;
        copy.created_at = chrono::Utc::now().timestamp();
        d.servers.push(copy.clone());
        copy
    };
    persist_locked(&state)?;
    Ok(dup)
}

#[tauri::command]
pub fn toggle_favorite_server(state: State<'_, AppState>, server_id: String) -> Result<bool, String> {
    let fav = {
        let mut d = state.data.lock().unwrap();
        let srv = d
            .servers
            .iter_mut()
            .find(|s| s.id == server_id)
            .ok_or_else(|| "Server not found".to_string())?;
        srv.favorite = !srv.favorite;
        srv.favorite
    };
    persist_locked(&state)?;
    Ok(fav)
}

#[tauri::command]
pub fn import_servers_text(
    app: AppHandle,
    state: State<'_, AppState>,
    raw_text: String,
    group: Option<String>,
) -> Result<ImportResult, String> {
    let grp = group.unwrap_or_else(|| "Imported".to_string());
    let result = parse_import_text(&raw_text, &grp);
    let mut geo_targets = Vec::new();
    if !result.servers.is_empty() {
        let mut d = state.data.lock().unwrap();
        for s in &result.servers {
            geo_targets.push((s.address.clone(), s.port));
            d.servers.push(s.clone());
        }
        if d.settings.selected_server_id.is_none() {
            d.settings.selected_server_id = result.servers.first().map(|s| s.id.clone());
        }
    }
    persist_locked(&state)?;
    state.logs.push(
        LogLevel::Info,
        LogCategory::Connection,
        format!("Imported {} server(s) into group '{grp}'.", result.servers.len()),
    );
    if !geo_targets.is_empty() {
        spawn_background_geoip(app, geo_targets);
    }
    Ok(result)
}

#[tauri::command]
pub fn import_servers_file(
    app: AppHandle,
    state: State<'_, AppState>,
    file_path: String,
    group: Option<String>,
) -> Result<ImportResult, String> {
    let text = std::fs::read_to_string(&file_path)
        .map_err(|e| format!("Failed reading configuration file: {e}"))?;
    import_servers_text(app, state, text, group)
}

#[tauri::command]
pub fn export_server_uri(state: State<'_, AppState>, server_id: String) -> Result<String, String> {
    let d = state.data.lock().unwrap();
    let srv = d
        .servers
        .iter()
        .find(|s| s.id == server_id)
        .ok_or_else(|| "Server not found".to_string())?;
    Ok(server_to_uri(srv))
}

#[tauri::command]
pub fn export_server_labeled(
    state: State<'_, AppState>,
    server_id: String,
) -> Result<String, String> {
    let d = state.data.lock().unwrap();
    let srv = d
        .servers
        .iter()
        .find(|s| s.id == server_id)
        .ok_or_else(|| "Server not found".to_string())?;
    Ok(server_to_labeled_uri(srv))
}

#[tauri::command]
pub fn export_selected_servers(
    state: State<'_, AppState>,
    server_ids: Vec<String>,
    format: String,
    with_country_label: bool,
    file_path: Option<String>,
) -> Result<String, String> {
    let d = state.data.lock().unwrap();
    let id_set: std::collections::HashSet<&str> = server_ids.iter().map(|s| s.as_str()).collect();
    let subset: Vec<&ServerConfig> = if id_set.is_empty() {
        d.servers.iter().collect()
    } else {
        d.servers.iter().filter(|s| id_set.contains(s.id.as_str())).collect()
    };
    if subset.is_empty() {
        return Err("No matching servers to export.".to_string());
    }
    let content = match format.as_str() {
        "json" => serde_json::to_string_pretty(&subset).map_err(|e| e.to_string())?,
        _ => subset
            .iter()
            .map(|s| {
                if with_country_label {
                    server_to_labeled_uri(s)
                } else {
                    server_to_uri(s)
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
    };
    if let Some(fp) = file_path {
        std::fs::write(&fp, &content).map_err(|e| format!("Failed writing export file: {e}"))?;
    }
    Ok(content)
}

#[tauri::command]
pub async fn resolve_server_geoip(
    app: AppHandle,
    state: State<'_, AppState>,
    server_id: String,
    force_refresh: bool,
) -> Result<ServerConfig, String> {
    let (address, port) = {
        let d = state.data.lock().unwrap();
        let srv = d
            .servers
            .iter()
            .find(|s| s.id == server_id)
            .ok_or_else(|| "Server not found".to_string())?;
        (srv.address.clone(), srv.port)
    };
    let info = resolve_endpoint_geoip(&address, port, force_refresh).await;
    let now = chrono::Utc::now().timestamp();
    let updated = {
        let mut d = state.data.lock().unwrap();
        let srv = d
            .servers
            .iter_mut()
            .find(|s| s.id == server_id)
            .ok_or_else(|| "Server not found".to_string())?;
        apply_endpoint_geo(srv, &info, now);
        srv.clone()
    };
    let _ = persist_locked(&state);
    let _ = app.emit("servers-updated", ());
    Ok(updated)
}

#[tauri::command]
pub async fn resolve_all_servers_geoip(
    app: AppHandle,
    state: State<'_, AppState>,
    force_refresh: bool,
) -> Result<usize, String> {
    let targets: Vec<(String, u16)> = {
        let d = state.data.lock().unwrap();
        d.servers
            .iter()
            .filter(|s| {
                force_refresh
                    || s.geo_detected_at.is_none()
                    || s.geo_address.as_deref() != Some(s.address.as_str())
            })
            .map(|s| (s.address.clone(), s.port))
            .collect()
    };
    if targets.is_empty() {
        return Ok(0);
    }
    let map = resolve_endpoints_batch(targets, force_refresh).await;
    let now = chrono::Utc::now().timestamp();
    let mut updated_count = 0usize;
    {
        let mut d = state.data.lock().unwrap();
        for srv in d.servers.iter_mut() {
            let key = srv.address.trim().to_lowercase();
            if let Some(info) = map.get(&key) {
                apply_endpoint_geo(srv, info, now);
                updated_count += 1;
            }
        }
    }
    let _ = persist_locked(&state);
    let _ = app.emit("servers-updated", ());
    Ok(updated_count)
}

#[tauri::command]
pub fn export_servers_bundle(
    state: State<'_, AppState>,
    format: String,
    file_path: Option<String>,
) -> Result<String, String> {
    let d = state.data.lock().unwrap();
    let content = match format.as_str() {
        "json" => serde_json::to_string_pretty(&d.servers).map_err(|e| e.to_string())?,
        "singbox" => {
            let srv = d
                .settings
                .selected_server_id
                .as_deref()
                .and_then(|id| d.servers.iter().find(|s| s.id == id))
                .or_else(|| d.servers.first())
                .ok_or_else(|| "No server available to export".to_string())?;
            let profile = d
                .routing_profiles
                .iter()
                .find(|p| p.id == d.settings.active_routing_profile_id)
                .cloned()
                .unwrap_or_default();
            let cfg = crate::core::singbox::generate_singbox_config(
                &crate::core::singbox::SingBoxBuildParams {
                    server: srv,
                    settings: &d.settings,
                    profile: &profile,
                    rulesets_dir: &state.paths.rulesets_dir,
                    clash_api_port: 0,
                    clash_api_secret: "",
                    xray_chain_socks_port: None,
                    override_mixed_port: None,
                    disable_tun: false,
                },
            );
            serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?
        }
        _ => d
            .servers
            .iter()
            .map(server_to_uri)
            .collect::<Vec<_>>()
            .join("\n"),
    };
    if let Some(fp) = file_path {
        std::fs::write(&fp, &content).map_err(|e| format!("Failed writing export file: {e}"))?;
    }
    Ok(content)
}

// ============================================================================
// Real Latency Testing
// ============================================================================

#[tauri::command]
pub async fn test_server_latency(
    app: AppHandle,
    state: State<'_, AppState>,
    server_id: String,
    use_core_url_test: bool,
) -> Result<LatencyTestResult, String> {
    let (server, settings) = {
        let d = state.data.lock().unwrap();
        let srv = d
            .servers
            .iter()
            .find(|s| s.id == server_id)
            .cloned()
            .ok_or_else(|| "Server not found".to_string())?;
        (srv, d.settings.clone())
    };

    let res = if use_core_url_test {
        test_server_url_latency(
            &server,
            &settings,
            &state.paths.runtime_dir,
            &state.paths.rulesets_dir,
        )
        .await
    } else {
        test_tcp_latency(&server, settings.latency_test_timeout_ms).await
    };

    {
        let mut d = state.data.lock().unwrap();
        if let Some(s) = d.servers.iter_mut().find(|x| x.id == server_id) {
            let now = chrono::Utc::now().timestamp();
            s.latency_ms = res.latency_ms;
            s.available = Some(res.available);
            s.last_tested = Some(now);
            if res.exit_country_code.is_some() {
                s.country_code = res.exit_country_code.clone();
                s.country_name = res.exit_country_name.clone();
                s.region = res.exit_region.clone();
                s.city = res.exit_city.clone();
                s.isp = res.exit_isp.clone();
                s.asn = res.exit_asn.clone();
                if res.exit_ip.is_some() {
                    s.resolved_ip = res.exit_ip.clone();
                }
                s.geo_detected_at = Some(now);
                s.geo_address = Some(s.address.clone());
            }
        }
    }
    // If this server is currently connected, immediately sync live status latency for the 5-bar indicator
    let should_emit = {
        let mut rt = state.vpn.runtime.lock().unwrap();
        if rt.state == ConnectionState::Connected
            && rt.active_server_id.as_deref() == Some(server_id.as_str())
        {
            rt.latency_ms = res.latency_ms;
            true
        } else {
            false
        }
    };
    if should_emit {
        state.vpn.emit_status(&app);
    }
    let _ = persist_locked(&state);
    Ok(res)
}

#[tauri::command]
pub async fn test_selected_servers(
    state: State<'_, AppState>,
    server_ids: Vec<String>,
    use_core_url_test: bool,
) -> Result<Vec<LatencyTestResult>, String> {
    let id_set: std::collections::HashSet<&str> = server_ids.iter().map(|s| s.as_str()).collect();
    let (servers, settings) = {
        let d = state.data.lock().unwrap();
        let list = d
            .servers
            .iter()
            .filter(|s| id_set.contains(s.id.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        (list, d.settings.clone())
    };
    if servers.is_empty() {
        return Ok(Vec::new());
    }
    state.logs.push(
        LogLevel::Info,
        LogCategory::Network,
        format!("Starting latency test across {} selected server(s)...", servers.len()),
    );
    let results = test_servers_concurrent(
        servers,
        settings,
        state.paths.runtime_dir.clone(),
        state.paths.rulesets_dir.clone(),
        use_core_url_test,
    )
    .await;

    let now = chrono::Utc::now().timestamp();
    {
        let mut d = state.data.lock().unwrap();
        for r in &results {
            if let Some(s) = d.servers.iter_mut().find(|x| x.id == r.server_id) {
                s.latency_ms = r.latency_ms;
                s.available = Some(r.available);
                s.last_tested = Some(now);
                if r.exit_country_code.is_some() {
                    s.country_code = r.exit_country_code.clone();
                    s.country_name = r.exit_country_name.clone();
                    s.region = r.exit_region.clone();
                    s.city = r.exit_city.clone();
                    s.isp = r.exit_isp.clone();
                    s.asn = r.exit_asn.clone();
                    if r.exit_ip.is_some() {
                        s.resolved_ip = r.exit_ip.clone();
                    }
                    s.geo_detected_at = Some(now);
                    s.geo_address = Some(s.address.clone());
                }
            }
        }
    }
    let _ = persist_locked(&state);
    Ok(results)
}

#[tauri::command]
pub async fn test_all_servers(
    state: State<'_, AppState>,
    use_core_url_test: bool,
) -> Result<Vec<LatencyTestResult>, String> {
    let (servers, settings) = {
        let d = state.data.lock().unwrap();
        (d.servers.clone(), d.settings.clone())
    };
    state.logs.push(
        LogLevel::Info,
        LogCategory::Network,
        format!(
            "Starting concurrent real latency test across {} server(s)...",
            servers.len()
        ),
    );
    let results = test_servers_concurrent(
        servers,
        settings,
        state.paths.runtime_dir.clone(),
        state.paths.rulesets_dir.clone(),
        use_core_url_test,
    )
    .await;

    let now = chrono::Utc::now().timestamp();
    {
        let mut d = state.data.lock().unwrap();
        for r in &results {
            if let Some(s) = d.servers.iter_mut().find(|x| x.id == r.server_id) {
                s.latency_ms = r.latency_ms;
                s.available = Some(r.available);
                s.last_tested = Some(now);
                if r.exit_country_code.is_some() {
                    s.country_code = r.exit_country_code.clone();
                    s.country_name = r.exit_country_name.clone();
                    s.region = r.exit_region.clone();
                    s.city = r.exit_city.clone();
                    s.isp = r.exit_isp.clone();
                    s.asn = r.exit_asn.clone();
                    if r.exit_ip.is_some() {
                        s.resolved_ip = r.exit_ip.clone();
                    }
                    s.geo_detected_at = Some(now);
                    s.geo_address = Some(s.address.clone());
                }
            }
        }
    }
    let _ = persist_locked(&state);
    Ok(results)
}

// ============================================================================
// Subscriptions
// ============================================================================

#[tauri::command]
pub fn save_subscription(
    state: State<'_, AppState>,
    mut sub: Subscription,
) -> Result<Subscription, String> {
    if sub.url.trim().is_empty() {
        return Err("Subscription URL cannot be empty".to_string());
    }
    if sub.id.trim().is_empty() {
        sub.id = uuid::Uuid::new_v4().to_string();
    }
    if sub.name.trim().is_empty() {
        sub.name = "Subscription".to_string();
    }
    {
        let mut d = state.data.lock().unwrap();
        if let Some(pos) = d.subscriptions.iter().position(|s| s.id == sub.id) {
            d.subscriptions[pos] = sub.clone();
        } else {
            d.subscriptions.push(sub.clone());
        }
    }
    persist_locked(&state)?;
    Ok(sub)
}

#[tauri::command]
pub fn delete_subscription(
    state: State<'_, AppState>,
    subscription_id: String,
    remove_servers: bool,
) -> Result<(), String> {
    {
        let mut d = state.data.lock().unwrap();
        d.subscriptions.retain(|s| s.id != subscription_id);
        if remove_servers {
            d.servers
                .retain(|s| s.subscription_id.as_deref() != Some(&subscription_id));
        }
    }
    persist_locked(&state)?;
    Ok(())
}

#[tauri::command]
pub async fn refresh_subscription(
    app: AppHandle,
    state: State<'_, AppState>,
    subscription_id: String,
) -> Result<Subscription, String> {
    let sub = {
        let d = state.data.lock().unwrap();
        d.subscriptions
            .iter()
            .find(|s| s.id == subscription_id)
            .cloned()
            .ok_or_else(|| "Subscription not found".to_string())?
    };

    let active_proxy = state.vpn.runtime.lock().unwrap().local_proxy_url.clone();
    state.logs.push(
        LogLevel::Info,
        LogCategory::Network,
        format!("Refreshing subscription '{}'...", sub.name),
    );

    let outcome = fetch_subscription(&sub, active_proxy.as_deref()).await;
    let now = chrono::Utc::now().timestamp();

    match outcome {
        Ok(res) => {
            let updated = {
                let mut d = state.data.lock().unwrap();
                // Replace only servers belonging to this subscription (preserve favorites by address:port)
                let fav_keys: std::collections::HashSet<(String, u16)> = d
                    .servers
                    .iter()
                    .filter(|s| {
                        s.subscription_id.as_deref() == Some(&subscription_id) && s.favorite
                    })
                    .map(|s| (s.address.clone(), s.port))
                    .collect();

                d.servers
                    .retain(|s| s.subscription_id.as_deref() != Some(&subscription_id));

                let count = res.servers.len();
                let mut geo_targets = Vec::with_capacity(count);
                for mut srv in res.servers {
                    if fav_keys.contains(&(srv.address.clone(), srv.port)) {
                        srv.favorite = true;
                    }
                    geo_targets.push((srv.address.clone(), srv.port));
                    d.servers.push(srv);
                }

                if d.settings.selected_server_id.is_none() {
                    d.settings.selected_server_id = d.servers.first().map(|s| s.id.clone());
                }

                let target = d
                    .subscriptions
                    .iter_mut()
                    .find(|s| s.id == subscription_id)
                    .unwrap();
                target.last_updated = Some(now);
                target.last_error = None;
                target.server_count = count;
                target.upload_bytes = res.upload_bytes;
                target.download_bytes = res.download_bytes;
                target.total_bytes = res.total_bytes;
                target.expire_timestamp = res.expire_timestamp;
                (target.clone(), geo_targets)
            };
            let (updated, geo_targets) = updated;
            persist_locked(&state)?;
            if !geo_targets.is_empty() {
                spawn_background_geoip(app, geo_targets);
            }
            state.logs.push(
                LogLevel::Info,
                LogCategory::Network,
                format!(
                    "Subscription '{}' updated: {} server(s).",
                    updated.name, updated.server_count
                ),
            );
            Ok(updated)
        }
        Err(e) => {
            {
                let mut d = state.data.lock().unwrap();
                if let Some(target) = d.subscriptions.iter_mut().find(|s| s.id == subscription_id) {
                    target.last_error = Some(e.clone());
                }
            }
            let _ = persist_locked(&state);
            state.logs.push(
                LogLevel::Error,
                LogCategory::Error,
                format!("Subscription '{}' refresh failed: {e}", sub.name),
            );
            Err(e)
        }
    }
}

#[tauri::command]
pub async fn refresh_all_subscriptions(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<Subscription>, String> {
    let ids: Vec<String> = {
        let d = state.data.lock().unwrap();
        d.subscriptions
            .iter()
            .filter(|s| s.enabled)
            .map(|s| s.id.clone())
            .collect()
    };
    for id in ids {
        let _ = refresh_subscription(app.clone(), state.clone(), id).await;
    }
    Ok(state.data.lock().unwrap().subscriptions.clone())
}

// ============================================================================
// VPN Connection Control
// ============================================================================

#[tauri::command]
pub fn get_connection_status(state: State<'_, AppState>) -> ConnectionStatus {
    state.vpn.status()
}

#[tauri::command]
pub async fn connect_vpn(
    app: AppHandle,
    state: State<'_, AppState>,
    server_id: Option<String>,
) -> Result<ConnectionStatus, String> {
    let (server, settings, profile) = {
        let mut d = state.data.lock().unwrap();
        let target_id = server_id
            .or_else(|| d.settings.selected_server_id.clone())
            .or_else(|| d.servers.first().map(|s| s.id.clone()))
            .ok_or_else(|| "No VPN server configured. Add or import a server first.".to_string())?;
        let srv = d
            .servers
            .iter()
            .find(|s| s.id == target_id)
            .cloned()
            .ok_or_else(|| "Selected server no longer exists.".to_string())?;
        d.settings.selected_server_id = Some(srv.id.clone());
        let prof = d
            .routing_profiles
            .iter()
            .find(|p| p.id == d.settings.active_routing_profile_id)
            .cloned()
            .unwrap_or_default();
        (srv, d.settings.clone(), prof)
    };
    let _ = persist_locked(&state);
    state.vpn.connect(app, server, settings, profile).await
}

#[tauri::command]
pub async fn connect_fastest_server(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ConnectionStatus, String> {
    let results = test_all_servers(state.clone(), true).await?;
    let mut candidates: Vec<LatencyTestResult> = results
        .into_iter()
        .filter(|r| r.available && r.latency_ms.is_some())
        .collect();
    candidates.sort_by_key(|r| r.latency_ms.unwrap_or(u32::MAX));
    if candidates.is_empty() {
        return Err("No reachable server found during real latency testing.".to_string());
    }
    let mut last_err = String::new();
    for cand in candidates.into_iter().take(3) {
        match connect_vpn(app.clone(), state.clone(), Some(cand.server_id)).await {
            Ok(st) => return Ok(st),
            Err(e) => {
                state.logs.push(
                    LogLevel::Warn,
                    LogCategory::Connection,
                    format!("Fastest candidate failed ({e}); trying next eligible server..."),
                );
                last_err = e;
            }
        }
    }
    Err(format!("Failed connecting to eligible fastest servers: {last_err}"))
}

#[tauri::command]
pub async fn disconnect_vpn(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ConnectionStatus, String> {
    state.vpn.disconnect(Some(app)).await
}

// ============================================================================
// Automatic Source & Verified Destination IP Geolocation
// ============================================================================

#[tauri::command]
pub async fn detect_source_ip(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<IpLocationInfo, String> {
    let geo_cfg = state.data.lock().unwrap().settings.geoip.clone();
    let redact_logs = state.data.lock().unwrap().settings.privacy_redact_logs;
    let max_entries = state.data.lock().unwrap().settings.log_max_entries;

    let info = detect_ip_location(&geo_cfg, None).await?;
    {
        let mut s = state.vpn.source_ip.lock().unwrap();
        *s = Some(info.clone());
    }
    state.logs.set_privacy(
        redact_logs && geo_cfg.redact_source_ip_in_logs,
        info.ipv4.clone(),
        max_entries,
    );
    state.logs.push(
        LogLevel::Info,
        LogCategory::Network,
        format!(
            "Source location detected via {}: {}, {} ({})",
            info.provider, info.city, info.country, info.isp
        ),
    );
    let _ = app.emit("source-ip-updated", &info);
    Ok(info)
}

#[tauri::command]
pub async fn detect_destination_ip(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<IpLocationInfo, String> {
    let proxy_url = state
        .vpn
        .runtime
        .lock()
        .unwrap()
        .local_proxy_url
        .clone()
        .ok_or_else(|| "VPN is not currently connected.".to_string())?;
    let geo_cfg = state.data.lock().unwrap().settings.geoip.clone();

    let info = detect_ip_location(&geo_cfg, Some(&proxy_url)).await?;
    {
        let mut d = state.vpn.dest_ip.lock().unwrap();
        *d = Some(info.clone());
    }
    state.logs.push(
        LogLevel::Info,
        LogCategory::Network,
        format!(
            "Verified VPN exit IP via {}: {} ({}, {} — {})",
            info.provider,
            info.ipv4.as_deref().or(info.ipv6.as_deref()).unwrap_or("Unknown"),
            info.city,
            info.country,
            info.isp
        ),
    );
    let _ = app.emit("dest-ip-updated", Some(&info));
    Ok(info)
}

#[tauri::command]
pub fn get_cached_ip_locations(
    state: State<'_, AppState>,
) -> (Option<IpLocationInfo>, Option<IpLocationInfo>) {
    let src = state.vpn.source_ip.lock().unwrap().clone();
    let dst = state.vpn.dest_ip.lock().unwrap().clone();
    (src, dst)
}

// ============================================================================
// Routing Profiles & Process Picker & Rule-sets
// ============================================================================

#[tauri::command]
pub fn save_routing_profiles(
    state: State<'_, AppState>,
    profiles: Vec<RoutingProfile>,
    active_profile_id: String,
) -> Result<Vec<RoutingProfile>, String> {
    if profiles.is_empty() {
        return Err("At least one routing profile is required.".to_string());
    }
    {
        let mut d = state.data.lock().unwrap();
        d.routing_profiles = profiles.clone();
        d.settings.active_routing_profile_id = active_profile_id;
    }
    persist_locked(&state)?;
    Ok(profiles)
}

#[tauri::command]
pub fn get_running_processes() -> Vec<RunningProcessInfo> {
    list_running_processes()
}

#[tauri::command]
pub async fn download_country_ruleset(
    state: State<'_, AppState>,
    kind: String,
    code: String,
) -> Result<String, String> {
    let proxy = state.vpn.runtime.lock().unwrap().local_proxy_url.clone();
    let path = crate::core::rulesets::download_ruleset(
        &state.paths.rulesets_dir,
        &kind,
        &code,
        proxy.as_deref(),
    )
    .await?;
    state.logs.push(
        LogLevel::Info,
        LogCategory::Network,
        format!("Cached rule-set {kind}-{code}.srs locally."),
    );
    Ok(path.to_string_lossy().to_string())
}

// ============================================================================
// DNS Testing & Cache Flush
// ============================================================================

#[tauri::command]
pub async fn test_dns(
    state: State<'_, AppState>,
    entry: DnsServerEntry,
    domain: String,
) -> Result<DnsTestResult, String> {
    let res = test_dns_server(&entry, &domain).await;
    state.logs.push(
        if res.success { LogLevel::Info } else { LogLevel::Warn },
        LogCategory::Dns,
        if res.success {
            format!(
                "DNS test {} ({:?}): {} ms -> [{}]",
                res.server,
                res.protocol,
                res.latency_ms.unwrap_or(0),
                res.resolved_ips.join(", ")
            )
        } else {
            format!(
                "DNS test {} ({:?}) failed: {}",
                res.server,
                res.protocol,
                res.error.as_deref().unwrap_or("Unknown error")
            )
        },
    );
    Ok(res)
}

#[tauri::command]
pub fn flush_windows_dns_cache(state: State<'_, AppState>) -> Result<String, String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let out = std::process::Command::new("ipconfig")
            .arg("/flushdns")
            .creation_flags(0x08000000)
            .output()
            .map_err(|e| format!("Failed running ipconfig /flushdns: {e}"))?;
        let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
        state.logs.push(
            LogLevel::Info,
            LogCategory::Dns,
            "Flushed Windows DNS resolver cache.",
        );
        Ok(if msg.is_empty() {
            "DNS resolver cache flushed.".to_string()
        } else {
            msg
        })
    }
    #[cfg(not(windows))]
    {
        let _ = state;
        Ok("DNS cache flush is Windows-only".to_string())
    }
}

// ============================================================================
// Traffic Statistics & History
// ============================================================================

#[tauri::command]
pub fn get_traffic_snapshot(state: State<'_, AppState>) -> TrafficSnapshot {
    state.vpn.stats.lock().unwrap().snapshot()
}

#[tauri::command]
pub fn get_traffic_history(state: State<'_, AppState>, range: String) -> TrafficHistoryPayload {
    state.vpn.stats.lock().unwrap().history(&range)
}

#[tauri::command]
pub fn reset_traffic_stats(state: State<'_, AppState>) -> TrafficSnapshot {
    let mut st = state.vpn.stats.lock().unwrap();
    st.reset_all(&state.paths.stats_file);
    st.snapshot()
}

// ============================================================================
// Logs & Diagnostics
// ============================================================================

#[tauri::command]
pub fn get_logs(
    state: State<'_, AppState>,
    category: Option<LogCategory>,
    query: Option<String>,
) -> Vec<LogEntry> {
    state.logs.list(category, query.as_deref())
}

#[tauri::command]
pub fn clear_logs(state: State<'_, AppState>) {
    state.logs.clear();
}

#[tauri::command]
pub fn export_logs(state: State<'_, AppState>, file_path: Option<String>) -> Result<String, String> {
    let text = state.logs.export_text();
    if let Some(fp) = file_path {
        std::fs::write(&fp, &text).map_err(|e| format!("Failed writing log file: {e}"))?;
    }
    Ok(text)
}

#[tauri::command]
pub fn get_diagnostic_report(state: State<'_, AppState>) -> String {
    let core = get_core_info(state.clone());
    let conn = state.vpn.status();
    let d = state.data.lock().unwrap();
    let recent_errors: Vec<String> = state
        .logs
        .list(Some(LogCategory::Error), None)
        .into_iter()
        .rev()
        .take(15)
        .map(|e| e.message)
        .collect();

    format!(
        "=== Hunnter_VPN Diagnostic Report ===\n\
         App Version: {}\n\
         Portable Mode: {}\n\
         Elevated Admin: {}\n\
         sing-box: {} (available={})\n\
         Xray-core: {} (available={})\n\
         Wintun DLL: {}\n\
         Connection State: {:?} | Mode: {:?} | Routing: {:?}\n\
         Servers: {} | Subscriptions: {} | Profiles: {}\n\
         Kill Switch Enabled: {} (Armed: {})\n\
         DNS Leak Protection: {} | Strategy: {}\n\
         --- Recent Redacted Errors ---\n{}\n",
        core.app_version,
        core.portable_mode,
        is_elevated(),
        core.singbox_version,
        core.singbox_available,
        core.xray_version,
        core.xray_available,
        core.wintun_available,
        conn.state,
        conn.mode,
        conn.routing_mode,
        d.servers.len(),
        d.subscriptions.len(),
        d.routing_profiles.len(),
        d.settings.kill_switch.enabled,
        conn.kill_switch_armed,
        d.settings.dns.leak_protection,
        d.settings.dns.strategy,
        if recent_errors.is_empty() {
            "None".to_string()
        } else {
            recent_errors.join("\n")
        }
    )
}

// ============================================================================
// Backup & Restore
// ============================================================================

#[tauri::command]
pub fn create_backup(
    state: State<'_, AppState>,
    target_path: Option<String>,
    password: Option<String>,
) -> Result<BackupFileInfo, String> {
    let data = state.data.lock().unwrap().clone();
    let info = if let Some(tp) = target_path.filter(|s| !s.trim().is_empty()) {
        create_backup_file(&PathBuf::from(tp), &data, password.as_deref())?
    } else {
        create_auto_backup(&state.paths, &data, password.as_deref())?
    };
    {
        let mut d = state.data.lock().unwrap();
        d.settings.backup.last_backup_at = Some(info.created_at);
    }
    let _ = persist_locked(&state);
    state.logs.push(
        LogLevel::Info,
        LogCategory::Connection,
        format!("Backup created: {} ({} bytes)", info.file_name, info.size_bytes),
    );
    Ok(info)
}

#[tauri::command]
pub fn list_available_backups(state: State<'_, AppState>) -> Vec<BackupFileInfo> {
    let custom = state.data.lock().unwrap().settings.backup.backup_folder.clone();
    list_backups(&state.paths, custom.as_deref())
}

#[tauri::command]
pub fn validate_backup(
    file_path: String,
    password: Option<String>,
) -> BackupValidationPreview {
    validate_backup_file(&PathBuf::from(file_path), password.as_deref())
}

#[tauri::command]
pub async fn restore_backup(
    app: AppHandle,
    state: State<'_, AppState>,
    file_path: String,
    password: Option<String>,
) -> Result<PersistedData, String> {
    let restored = restore_backup_file(&PathBuf::from(file_path), password.as_deref())?;
    let _ = state.vpn.disconnect(Some(app.clone())).await;
    {
        let mut d = state.data.lock().unwrap();
        *d = restored.clone();
    }
    persist_locked(&state)?;
    state.logs.push(
        LogLevel::Info,
        LogCategory::Connection,
        format!(
            "Backup restored: {} server(s), {} subscription(s), {} profile(s).",
            restored.servers.len(),
            restored.subscriptions.len(),
            restored.routing_profiles.len()
        ),
    );
    let _ = app.emit("data-restored", &restored);
    Ok(restored)
}

// ============================================================================
// Windows System Actions: Elevation, Emergency Recovery, Updates
// ============================================================================

#[tauri::command]
pub fn check_admin_status() -> bool {
    is_elevated()
}

#[tauri::command]
pub async fn elevate_application(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let _ = state.vpn.disconnect(Some(app.clone())).await;
    restart_as_administrator("")?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn emergency_restore_network(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let _ = state.vpn.disconnect(Some(app)).await;
    let msg = full_network_recovery(&state.paths.recovery_file)?;
    state.logs.push(LogLevel::Info, LogCategory::Network, &msg);
    Ok(msg)
}

#[tauri::command]
pub async fn check_app_updates(state: State<'_, AppState>) -> Result<UpdateCheckResult, String> {
    let url = state.data.lock().unwrap().settings.update_release_url.clone();
    let proxy = state.vpn.runtime.lock().unwrap().local_proxy_url.clone();
    Ok(check_for_updates(&url, proxy.as_deref()).await)
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err("Only http:// and https:// URLs are permitted".to_string());
    }
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let verb: Vec<u16> = OsStr::new("open").encode_wide().chain(std::iter::once(0)).collect();
        let target: Vec<u16> = OsStr::new(trimmed).encode_wide().chain(std::iter::once(0)).collect();
        let res = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if (res as isize) <= 32 {
            return Err("Failed to open external URL in Windows shell".to_string());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = trimmed;
        Ok(())
    }
}
