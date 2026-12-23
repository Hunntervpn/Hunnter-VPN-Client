pub mod commands;
pub mod core;
pub mod models;
pub mod network;
pub mod protocols;
pub mod storage;
pub mod system;

use crate::core::manager::VpnManager;
use crate::models::{ConnectionState, LogCategory, LogLevel, PersistedData};
use crate::network::killswitch::full_network_recovery;
use crate::network::sysproxy::NetworkRecoveryState;
use crate::storage::{inspect_vault, load_persisted_data, AppPaths};
use crate::system::logger::LogStore;
use std::sync::{Arc, Mutex};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WindowEvent};

pub struct AppState {
    pub paths: AppPaths,
    pub data: Mutex<PersistedData>,
    pub vault_password: Mutex<Option<String>>,
    pub vault_unlocked: Mutex<bool>,
    pub logs: Arc<LogStore>,
    pub vpn: Arc<VpnManager>,
}

pub fn update_tray_visuals(app: &AppHandle, state: &ConnectionState) {
    let Some(tray) = app.tray_by_id("hunnter-tray") else {
        return;
    };
    let tooltip = match state {
        ConnectionState::Connected => "Hunnter_VPN — Connected",
        ConnectionState::Connecting => "Hunnter_VPN — Connecting...",
        ConnectionState::Disconnecting => "Hunnter_VPN — Disconnecting...",
        ConnectionState::Reconnecting => "Hunnter_VPN — Reconnecting...",
        ConnectionState::Error => "Hunnter_VPN — Connection Error",
        ConnectionState::Disconnected => "Hunnter_VPN — Disconnected",
    };
    let _ = tray.set_tooltip(Some(tooltip));

    let icon_bytes: &[u8] = match state {
        ConnectionState::Connected => include_bytes!("../icons/tray-connected.png"),
        ConnectionState::Connecting
        | ConnectionState::Disconnecting
        | ConnectionState::Reconnecting => include_bytes!("../icons/tray-connecting.png"),
        ConnectionState::Error => include_bytes!("../icons/tray-error.png"),
        ConnectionState::Disconnected => include_bytes!("../icons/tray-idle.png"),
    };
    if let Ok(img) = tauri::image::Image::from_bytes(icon_bytes) {
        let _ = tray.set_icon(Some(img));
    }
}

pub fn run() {
    let start_minimized_arg = std::env::args().any(|a| a == "--minimized");
    let paths = AppPaths::resolve();

    // Crash recovery sentinel: if previous session terminated uncleanly, safely restore Windows networking!
    if NetworkRecoveryState::load(&paths.recovery_file).is_some() {
        let _ = full_network_recovery(&paths.recovery_file);
    }

    let vault_st = inspect_vault(&paths);
    let (initial_data, unlocked) = if vault_st.password_enabled {
        (PersistedData::default(), false)
    } else {
        match load_persisted_data(&paths, None) {
            Ok(d) => (d, true),
            Err(_) => (PersistedData::default(), true),
        }
    };

    let logs = Arc::new(LogStore::new(initial_data.settings.log_max_entries));
    logs.push(
        LogLevel::Info,
        LogCategory::Connection,
        format!(
            "Hunnter_VPN v{} initialized (Data: {}, Portable: {}).",
            env!("CARGO_PKG_VERSION"),
            paths.data_dir.display(),
            paths.portable_mode
        ),
    );

    let vpn = Arc::new(VpnManager::new(paths.clone(), logs.clone()));
    let should_minimize = start_minimized_arg || initial_data.settings.start_minimized;

    let app_state = AppState {
        paths,
        data: Mutex::new(initial_data),
        vault_password: Mutex::new(None),
        vault_unlocked: Mutex::new(unlocked),
        logs,
        vpn,
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .manage(app_state)
        .setup(move |app| {
            // System Tray setup
            let show_i = MenuItem::with_id(app, "show", "Open Hunnter_VPN", true, None::<&str>)?;
            let connect_i = MenuItem::with_id(app, "toggle_connect", "Connect / Disconnect", true, None::<&str>)?;
            let recover_i = MenuItem::with_id(app, "recover_net", "Restore Windows Network", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit Hunnter_VPN", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &connect_i, &recover_i, &sep, &quit_i])?;

            let tray_img = tauri::image::Image::from_bytes(include_bytes!("../icons/tray-idle.png"))?;
            let _tray = TrayIconBuilder::with_id("hunnter-tray")
                .icon(tray_img)
                .tooltip("Hunnter_VPN — Disconnected")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            if w.is_visible().unwrap_or(false) {
                                let _ = w.hide();
                            } else {
                                let _ = w.show();
                                let _ = w.unminimize();
                                let _ = w.set_focus();
                            }
                        }
                    }
                })
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                    "toggle_connect" => {
                        let handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = handle.state::<AppState>();
                            let cur = st.vpn.status().state;
                            if cur == ConnectionState::Disconnected || cur == ConnectionState::Error {
                                let opt = {
                                    let d = st.data.lock().unwrap();
                                    let srv = d
                                        .settings
                                        .selected_server_id
                                        .as_deref()
                                        .and_then(|id| d.servers.iter().find(|s| s.id == id))
                                        .or_else(|| d.servers.first())
                                        .cloned();
                                    let prof = d
                                        .routing_profiles
                                        .iter()
                                        .find(|p| p.id == d.settings.active_routing_profile_id)
                                        .cloned()
                                        .unwrap_or_default();
                                    srv.map(|s| (s, d.settings.clone(), prof))
                                };
                                if let Some((srv, cfg, prof)) = opt {
                                    let _ = st.vpn.connect(handle.clone(), srv, cfg, prof).await;
                                }
                            } else {
                                let _ = st.vpn.disconnect(Some(handle.clone())).await;
                            }
                        });
                    }
                    "recover_net" => {
                        let handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = handle.state::<AppState>();
                            let _ = st.vpn.disconnect(Some(handle.clone())).await;
                            let _ = full_network_recovery(&st.paths.recovery_file);
                        });
                    }
                    "quit" => {
                        let handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = handle.state::<AppState>();
                            let _ = st.vpn.disconnect(None).await;
                            handle.exit(0);
                        });
                    }
                    _ => {}
                })
                .build(app)?;

            if should_minimize {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            } else {
                // Safety fallback: frontend calls showWindow() on first painted frame (zero loading screen).
                // Ensure the window always appears even if WebView startup is slow.
                let fallback_handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(900)).await;
                    if let Some(w) = fallback_handle.get_webview_window("main") {
                        if !w.is_visible().unwrap_or(true) {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                });
            }

            // Background maintenance scheduler (auto-backup & subscription refresh — low frequency, near-0% CPU)
            let bg_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                // Startup auto-connect if enabled & unlocked
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                {
                    let st = bg_handle.state::<AppState>();
                    let unlocked_now = *st.vault_unlocked.lock().unwrap();
                    if unlocked_now {
                        let auto = {
                            let d = st.data.lock().unwrap();
                            if d.settings.auto_connect_on_startup {
                                let srv = d
                                    .settings
                                    .selected_server_id
                                    .as_deref()
                                    .and_then(|id| d.servers.iter().find(|s| s.id == id))
                                    .or_else(|| d.servers.first())
                                    .cloned();
                                let prof = d
                                    .routing_profiles
                                    .iter()
                                    .find(|p| p.id == d.settings.active_routing_profile_id)
                                    .cloned()
                                    .unwrap_or_default();
                                srv.map(|s| (s, d.settings.clone(), prof))
                            } else {
                                None
                            }
                        };
                        if let Some((srv, cfg, prof)) = auto {
                            let _ = st.vpn.connect(bg_handle.clone(), srv, cfg, prof).await;
                        }
                    }
                }

                // Periodic hourly check for auto-backup & subscription refresh
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(1800)).await;
                    let st = bg_handle.state::<AppState>();
                    if !*st.vault_unlocked.lock().unwrap() {
                        continue;
                    }
                    let now = chrono::Utc::now().timestamp();
                    let due_backup = {
                        let d = st.data.lock().unwrap();
                        if d.settings.backup.auto_backup {
                            let interval_secs = (d.settings.backup.interval_hours.max(1) as i64) * 3600;
                            now - d.settings.backup.last_backup_at.unwrap_or(0) >= interval_secs
                        } else {
                            false
                        }
                    };
                    if due_backup {
                        let data_snap = st.data.lock().unwrap().clone();
                        if let Ok(info) =
                            crate::storage::backup::create_auto_backup(&st.paths, &data_snap, None)
                        {
                            let mut d = st.data.lock().unwrap();
                            d.settings.backup.last_backup_at = Some(info.created_at);
                        }
                    }
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let st = window.state::<AppState>();
                let close_to_tray = st.data.lock().unwrap().settings.close_to_tray;
                if close_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    let handle = window.app_handle().clone();
                    api.prevent_close();
                    tauri::async_runtime::spawn(async move {
                        let state = handle.state::<AppState>();
                        let _ = state.vpn.disconnect(None).await;
                        handle.exit(0);
                    });
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_vault_status,
            commands::unlock_vault,
            commands::lock_vault,
            commands::set_app_password,
            commands::get_app_data,
            commands::update_settings,
            commands::get_protocol_capabilities,
            commands::get_core_info,
            commands::save_server,
            commands::delete_server,
            commands::duplicate_server,
            commands::toggle_favorite_server,
            commands::import_servers_text,
            commands::import_servers_file,
            commands::export_server_uri,
            commands::export_server_labeled,
            commands::export_servers_bundle,
            commands::export_selected_servers,
            commands::resolve_server_geoip,
            commands::resolve_all_servers_geoip,
            commands::test_server_latency,
            commands::test_selected_servers,
            commands::test_all_servers,
            commands::save_subscription,
            commands::delete_subscription,
            commands::refresh_subscription,
            commands::refresh_all_subscriptions,
            commands::get_connection_status,
            commands::connect_vpn,
            commands::connect_fastest_server,
            commands::disconnect_vpn,
            commands::detect_source_ip,
            commands::detect_destination_ip,
            commands::get_cached_ip_locations,
            commands::save_routing_profiles,
            commands::get_running_processes,
            commands::download_country_ruleset,
            commands::test_dns,
            commands::flush_windows_dns_cache,
            commands::get_traffic_snapshot,
            commands::get_traffic_history,
            commands::reset_traffic_stats,
            commands::get_logs,
            commands::clear_logs,
            commands::export_logs,
            commands::get_diagnostic_report,
            commands::create_backup,
            commands::list_available_backups,
            commands::validate_backup,
            commands::restore_backup,
            commands::check_admin_status,
            commands::elevate_application,
            commands::emergency_restore_network,
            commands::check_app_updates,
            commands::open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Hunnter_VPN");
}
