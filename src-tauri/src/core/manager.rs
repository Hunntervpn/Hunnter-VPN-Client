use crate::core::singbox::{generate_singbox_config, SingBoxBuildParams};
use crate::core::xray::{generate_xray_config, XrayBuildParams};
use crate::core::{singbox_exe_path, wintun_dll_path, xray_exe_path};
use crate::models::{
    AppSettings, ConnectionMode, ConnectionState, ConnectionStatus, IpLocationInfo, LogCategory,
    LogLevel, RoutingProfile, ServerConfig,
};
use crate::network::geoip::detect_ip_location;
use crate::network::killswitch::{
    arm_kill_switch, disarm_kill_switch, engage_emergency_block, release_emergency_block,
};
use crate::network::sysproxy::{enable_system_proxy, restore_system_proxy, NetworkRecoveryState};
use crate::protocols::{resolve_engine, validate_server};
use crate::storage::stats_store::StatsStore;
use crate::storage::AppPaths;
use crate::system::elevation::is_elevated;
use crate::system::logger::LogStore;
use futures_util::StreamExt;
use rand::Rng;
use serde_json::Value;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::sync::{watch, Mutex as AsyncMutex};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn pick_free_port() -> Result<u16, String> {
    let l = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("Port allocation error: {e}"))?;
    Ok(l.local_addr().map_err(|e| e.to_string())?.port())
}

fn random_secret() -> String {
    let mut rng = rand::thread_rng();
    (0..32)
        .map(|_| format!("{:x}", rng.gen::<u8>() & 0x0F))
        .collect()
}

pub struct ActiveSession {
    pub primary_child: Child,
    pub aux_child: Option<Child>,
    pub runtime_files: Vec<PathBuf>,
    pub stop_tx: watch::Sender<bool>,
    pub local_proxy_url: String,
    pub clash_api_port: Option<u16>,
    pub clash_api_secret: Option<String>,
    pub engine_label: String,
}

pub struct CoreRuntimeState {
    pub state: ConnectionState,
    pub active_server_id: Option<String>,
    pub active_server_name: Option<String>,
    pub active_core: Option<String>,
    pub mode: ConnectionMode,
    pub routing_mode: crate::models::RoutingMode,
    pub connected_since: Option<i64>,
    pub latency_ms: Option<u32>,
    pub error_message: Option<String>,
    pub kill_switch_armed: bool,
    pub system_proxy_active: bool,
    pub tun_active: bool,
    pub active_connections: u32,
    pub local_proxy_url: Option<String>,
}

impl Default for CoreRuntimeState {
    fn default() -> Self {
        Self {
            state: ConnectionState::Disconnected,
            active_server_id: None,
            active_server_name: None,
            active_core: None,
            mode: ConnectionMode::SystemProxy,
            routing_mode: crate::models::RoutingMode::Rule,
            connected_since: None,
            latency_ms: None,
            error_message: None,
            kill_switch_armed: false,
            system_proxy_active: false,
            tun_active: false,
            active_connections: 0,
            local_proxy_url: None,
        }
    }
}

pub struct VpnManager {
    pub runtime: Arc<Mutex<CoreRuntimeState>>,
    pub session: Arc<AsyncMutex<Option<ActiveSession>>>,
    pub intentional_stop: Arc<AtomicBool>,
    pub stats: Arc<Mutex<StatsStore>>,
    pub logs: Arc<LogStore>,
    pub paths: AppPaths,
    pub source_ip: Arc<Mutex<Option<IpLocationInfo>>>,
    pub dest_ip: Arc<Mutex<Option<IpLocationInfo>>>,
}

impl VpnManager {
    pub fn new(paths: AppPaths, logs: Arc<LogStore>) -> Self {
        let stats = StatsStore::load(&paths.stats_file);
        Self {
            runtime: Arc::new(Mutex::new(CoreRuntimeState::default())),
            session: Arc::new(AsyncMutex::new(None)),
            intentional_stop: Arc::new(AtomicBool::new(false)),
            stats: Arc::new(Mutex::new(stats)),
            logs,
            paths,
            source_ip: Arc::new(Mutex::new(None)),
            dest_ip: Arc::new(Mutex::new(None)),
        }
    }

    pub fn status(&self) -> ConnectionStatus {
        let rt = self.runtime.lock().unwrap();
        let uptime_secs = rt
            .connected_since
            .map(|since| (chrono::Utc::now().timestamp() - since).max(0) as u64)
            .unwrap_or(0);
        ConnectionStatus {
            state: rt.state.clone(),
            active_server_id: rt.active_server_id.clone(),
            active_server_name: rt.active_server_name.clone(),
            active_core: rt.active_core.clone(),
            mode: rt.mode.clone(),
            routing_mode: rt.routing_mode.clone(),
            connected_since: rt.connected_since,
            uptime_secs,
            latency_ms: rt.latency_ms,
            error_message: rt.error_message.clone(),
            is_elevated: is_elevated(),
            kill_switch_armed: rt.kill_switch_armed,
            system_proxy_active: rt.system_proxy_active,
            tun_active: rt.tun_active,
            active_connections: rt.active_connections,
        }
    }

    pub fn emit_status(&self, app: &AppHandle) {
        let st = self.status();
        let _ = app.emit("connection-status", &st);
        crate::update_tray_visuals(app, &st.state);
    }

    pub async fn connect(
        self: &Arc<Self>,
        app: AppHandle,
        server: ServerConfig,
        settings: AppSettings,
        profile: RoutingProfile,
    ) -> Result<ConnectionStatus, String> {
        validate_server(&server)?;

        // Pre-flight checks for TUN and Kill Switch elevation
        if settings.connection_mode == ConnectionMode::Tun {
            if !wintun_dll_path().exists() {
                return Err(
                    "wintun.dll is missing from the application bin directory. Reinstall Hunnter_VPN to enable TUN mode."
                        .to_string(),
                );
            }
            if !is_elevated() {
                return Err(
                    "Windows TUN Mode (Wintun) requires Administrator privileges. Click 'Restart as Administrator' on the TUN Mode page or bottom bar."
                        .to_string(),
                );
            }
        }
        if settings.kill_switch.enabled && !is_elevated() {
            return Err(
                "Kill Switch requires Administrator privileges to manage Windows Firewall rules. Disable Kill Switch or click 'Restart as Administrator'."
                    .to_string(),
            );
        }

        // Stop any existing connection cleanly first
        self.disconnect(Some(app.clone())).await?;
        self.intentional_stop.store(false, Ordering::SeqCst);

        let engine = resolve_engine(&server, &settings.default_core);
        let need_tun_chain = engine == "xray" && settings.connection_mode == ConnectionMode::Tun;

        let sb_exe = singbox_exe_path();
        let xr_exe = xray_exe_path();
        if (engine == "sing-box" || need_tun_chain) && !sb_exe.exists() {
            return Err(format!("sing-box binary not found at {}", sb_exe.display()));
        }
        if engine == "xray" && !xr_exe.exists() {
            return Err(format!("Xray-core binary not found at {}", xr_exe.display()));
        }

        {
            let mut rt = self.runtime.lock().unwrap();
            rt.state = ConnectionState::Connecting;
            rt.active_server_id = Some(server.id.clone());
            rt.active_server_name = Some(server.name.clone());
            rt.mode = settings.connection_mode.clone();
            rt.routing_mode = settings.routing_mode.clone();
            rt.error_message = None;
            rt.latency_ms = None;
            rt.connected_since = None;
        }
        self.emit_status(&app);

        self.logs.push(
            LogLevel::Info,
            LogCategory::Connection,
            format!(
                "Connecting to '{}' ({}, {}:{}) via {} in {:?} / {:?} mode",
                server.name,
                server.protocol.display_name(),
                server.address,
                server.port,
                if need_tun_chain { "xray+sing-box(TUN)" } else { engine },
                settings.connection_mode,
                settings.routing_mode
            ),
        );

        let mut runtime_files = Vec::new();
        let (stop_tx, stop_rx) = watch::channel(false);

        let (
            primary_child,
            aux_child,
            check_port,
            local_proxy_url,
            clash_port_opt,
            clash_secret_opt,
            xray_api_port_opt,
            engine_label,
            active_core_exe,
        ) = if engine == "xray" && !need_tun_chain {
            // Standalone Xray-core in System Proxy mode
            let api_port = pick_free_port()?;
            let cfg = generate_xray_config(&XrayBuildParams {
                server: &server,
                settings: &settings,
                profile: &profile,
                socks_port: settings.socks_port,
                http_port: Some(settings.mixed_port),
                api_port: Some(api_port),
                chain_only: false,
            });
            let cfg_path = self.paths.runtime_dir.join("active_xray.json");
            std::fs::write(
                &cfg_path,
                serde_json::to_string_pretty(&cfg).unwrap_or_default(),
            )
            .map_err(|e| format!("Failed writing Xray config: {e}"))?;
            runtime_files.push(cfg_path.clone());

            let child = spawn_core_process(
                &xr_exe,
                &["run", "-c", &cfg_path.to_string_lossy()],
                self.logs.clone(),
                "xray",
            )?;

            (
                child,
                None,
                settings.mixed_port,
                format!("socks5h://127.0.0.1:{}", settings.socks_port),
                None,
                None,
                Some(api_port),
                "Xray-core".to_string(),
                xr_exe.clone(),
            )
        } else {
            // sing-box primary (or sing-box TUN chained with Xray for XHTTP/mKCP)
            let mut aux = None;
            let mut chain_port = None;

            if need_tun_chain {
                let cp = pick_free_port()?;
                let xcfg = generate_xray_config(&XrayBuildParams {
                    server: &server,
                    settings: &settings,
                    profile: &profile,
                    socks_port: cp,
                    http_port: None,
                    api_port: None,
                    chain_only: true,
                });
                let xcfg_path = self.paths.runtime_dir.join("active_xray_chain.json");
                std::fs::write(
                    &xcfg_path,
                    serde_json::to_string_pretty(&xcfg).unwrap_or_default(),
                )
                .map_err(|e| format!("Failed writing Xray chain config: {e}"))?;
                runtime_files.push(xcfg_path.clone());

                let xchild = spawn_core_process(
                    &xr_exe,
                    &["run", "-c", &xcfg_path.to_string_lossy()],
                    self.logs.clone(),
                    "xray-chain",
                )?;
                // Wait briefly for Xray loopback SOCKS port
                wait_for_port(cp, Duration::from_secs(5)).await.map_err(|_| {
                    "Xray-core chain failed to open local SOCKS5 port".to_string()
                })?;
                aux = Some(xchild);
                chain_port = Some(cp);
            }

            let clash_port = pick_free_port()?;
            let clash_secret = random_secret();
            let sb_cfg = generate_singbox_config(&SingBoxBuildParams {
                server: &server,
                settings: &settings,
                profile: &profile,
                rulesets_dir: &self.paths.rulesets_dir,
                clash_api_port: clash_port,
                clash_api_secret: &clash_secret,
                xray_chain_socks_port: chain_port,
                override_mixed_port: None,
                disable_tun: false,
            });
            let sb_cfg_path = self.paths.runtime_dir.join("active_singbox.json");
            std::fs::write(
                &sb_cfg_path,
                serde_json::to_string_pretty(&sb_cfg).unwrap_or_default(),
            )
            .map_err(|e| format!("Failed writing sing-box config: {e}"))?;
            runtime_files.push(sb_cfg_path.clone());

            let child = spawn_core_process(
                &sb_exe,
                &["run", "-c", &sb_cfg_path.to_string_lossy()],
                self.logs.clone(),
                "sing-box",
            )?;

            (
                child,
                aux,
                settings.mixed_port,
                format!("socks5h://127.0.0.1:{}", settings.mixed_port),
                Some(clash_port),
                Some(clash_secret),
                None,
                if need_tun_chain {
                    "Xray-core + sing-box TUN".to_string()
                } else {
                    "sing-box".to_string()
                },
                sb_exe.clone(),
            )
        };

        // Wait up to connection_timeout_secs for core local port readiness
        let timeout = Duration::from_secs(settings.connection_timeout_secs.clamp(5, 60) as u64);
        let ready = wait_for_port(check_port, timeout).await;
        if let Err(e) = ready {
            let mut pc = primary_child;
            let _ = pc.kill().await;
            if let Some(mut ac) = aux_child {
                let _ = ac.kill().await;
            }
            for f in runtime_files {
                let _ = std::fs::remove_file(f);
            }
            let msg = format!("VPN core failed to start within timeout: {e}");
            self.logs
                .push(LogLevel::Error, LogCategory::Error, &msg);
            {
                let mut rt = self.runtime.lock().unwrap();
                rt.state = ConnectionState::Error;
                rt.error_message = Some(msg.clone());
            }
            self.emit_status(&app);
            return Err(msg);
        }

        // Apply Windows System Proxy or TUN state marker
        let mut sys_proxy_on = false;
        let mut tun_on = false;
        if settings.connection_mode == ConnectionMode::SystemProxy {
            if settings.system_proxy.set_automatically {
                enable_system_proxy(
                    &self.paths.recovery_file,
                    "127.0.0.1",
                    settings.mixed_port,
                    &settings.system_proxy.bypass_domains,
                )?;
                sys_proxy_on = true;
                self.logs.push(
                    LogLevel::Info,
                    LogCategory::Network,
                    format!(
                        "Windows System Proxy enabled -> 127.0.0.1:{}",
                        settings.mixed_port
                    ),
                );
            }
        } else {
            tun_on = true;
            let mut rec = NetworkRecoveryState::load(&self.paths.recovery_file).unwrap_or_default();
            rec.tun_was_active = true;
            rec.save(&self.paths.recovery_file);
            self.logs.push(
                LogLevel::Info,
                LogCategory::Network,
                format!(
                    "Wintun interface '{}' active (MTU {}, stack {})",
                    settings.tun.interface_name, settings.tun.mtu, settings.tun.stack
                ),
            );
        }

        // Arm Kill Switch if enabled
        let mut ks_armed = false;
        if settings.kill_switch.enabled {
            // Resolve server IP if hostname
            let resolved_ip = tokio::net::lookup_host((server.address.as_str(), server.port))
                .await
                .ok()
                .and_then(|mut it| it.next().map(|a| a.ip().to_string()));
            if let Err(e) = arm_kill_switch(
                &self.paths.recovery_file,
                &active_core_exe,
                resolved_ip.as_deref(),
                settings.kill_switch.allow_lan,
                settings.kill_switch.block_plaintext_dns,
            ) {
                self.logs
                    .push(LogLevel::Warn, LogCategory::Network, format!("Kill Switch warning: {e}"));
            } else {
                ks_armed = true;
                self.logs.push(
                    LogLevel::Info,
                    LogCategory::Network,
                    "Kill Switch armed (Windows Firewall protection active).",
                );
            }
        }

        // Reset session traffic counters
        if let Ok(mut st) = self.stats.lock() {
            st.reset_session();
        }

        // Save active session
        {
            let mut sess_guard = self.session.lock().await;
            *sess_guard = Some(ActiveSession {
                primary_child,
                aux_child,
                runtime_files,
                stop_tx,
                local_proxy_url: local_proxy_url.clone(),
                clash_api_port: clash_port_opt,
                clash_api_secret: clash_secret_opt.clone(),
                engine_label: engine_label.clone(),
            });
        }

        {
            let mut rt = self.runtime.lock().unwrap();
            rt.state = ConnectionState::Connected;
            rt.active_core = Some(engine_label);
            rt.connected_since = Some(chrono::Utc::now().timestamp());
            rt.system_proxy_active = sys_proxy_on;
            rt.tun_active = tun_on;
            rt.kill_switch_armed = ks_armed;
            rt.local_proxy_url = Some(local_proxy_url.clone());
            rt.error_message = None;
        }
        self.emit_status(&app);

        self.logs.push(
            LogLevel::Info,
            LogCategory::Connection,
            format!("Connected securely to '{}'.", server.name),
        );

        // Spawn Real-Time Traffic Telemetry Task (Clash API WS or Xray Stats API)
        if let (Some(cp), Some(cs)) = (clash_port_opt, clash_secret_opt) {
            self.spawn_clash_telemetry(app.clone(), cp, cs, stop_rx.clone());
        } else if let Some(ap) = xray_api_port_opt {
            self.spawn_xray_telemetry(app.clone(), ap, stop_rx.clone());
        }

        // Spawn Real Latency Probe & Auto Destination Exit IP Verification Task
        self.spawn_post_connect_probes(
            app.clone(),
            local_proxy_url,
            settings.clone(),
            stop_rx.clone(),
        );

        // Spawn Core Process Watchdog & Auto-Reconnect Task
        self.spawn_watchdog(app.clone(), server, settings, profile, stop_rx);

        Ok(self.status())
    }

    pub async fn disconnect(&self, app: Option<AppHandle>) -> Result<ConnectionStatus, String> {
        self.intentional_stop.store(true, Ordering::SeqCst);

        // Emit explicit Disconnecting state when tearing down an active/connecting session
        let was_active = {
            let mut rt = self.runtime.lock().unwrap();
            let active_now = matches!(
                rt.state,
                ConnectionState::Connected
                    | ConnectionState::Connecting
                    | ConnectionState::Reconnecting
            );
            if active_now {
                rt.state = ConnectionState::Disconnecting;
            }
            active_now
        };
        if was_active {
            if let Some(ref handle) = app {
                self.emit_status(handle);
            }
        }

        let active = {
            let mut guard = self.session.lock().await;
            guard.take()
        };

        if let Some(mut sess) = active {
            let _ = sess.stop_tx.send(true);
            let _ = sess.primary_child.kill().await;
            let _ = sess.primary_child.wait().await;
            if let Some(mut aux) = sess.aux_child {
                let _ = aux.kill().await;
                let _ = aux.wait().await;
            }
            for f in sess.runtime_files {
                let _ = std::fs::remove_file(f);
            }
        }

        // Always safely restore Windows proxy and disarm Kill Switch
        let _ = restore_system_proxy(&self.paths.recovery_file);
        release_emergency_block();
        let _ = disarm_kill_switch(&self.paths.recovery_file);
        NetworkRecoveryState::clear(&self.paths.recovery_file);

        // Flush accumulated statistics to disk
        if let Ok(mut st) = self.stats.lock() {
            st.reset_session();
            st.save(&self.paths.stats_file);
        }

        // Clear destination exit IP when disconnected
        if let Ok(mut d) = self.dest_ip.lock() {
            *d = None;
        }

        {
            let mut rt = self.runtime.lock().unwrap();
            rt.state = ConnectionState::Disconnected;
            rt.active_core = None;
            rt.connected_since = None;
            rt.latency_ms = None;
            rt.system_proxy_active = false;
            rt.tun_active = false;
            rt.kill_switch_armed = false;
            rt.active_connections = 0;
            rt.local_proxy_url = None;
        }

        self.logs.push(
            LogLevel::Info,
            LogCategory::Connection,
            "Disconnected cleanly; Windows networking restored.",
        );

        if let Some(ref handle) = app {
            self.emit_status(handle);
            let _ = handle.emit("dest-ip-updated", Option::<IpLocationInfo>::None);
            let snap = self.stats.lock().unwrap().snapshot();
            let _ = handle.emit("traffic-update", &snap);
        }

        Ok(self.status())
    }

    fn spawn_clash_telemetry(
        self: &Arc<Self>,
        app: AppHandle,
        port: u16,
        secret: String,
        mut stop_rx: watch::Receiver<bool>,
    ) {
        let mgr = self.clone();
        tokio::spawn(async move {
            let ws_url = format!("ws://127.0.0.1:{port}/traffic?token={secret}");
            let conn_url = format!("http://127.0.0.1:{port}/connections");
            let http = reqwest::Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(2))
                .build()
                .ok();
            let mut tick_count: u64 = 0;
            let mut last_conns: u32 = 0;

            loop {
                if *stop_rx.borrow() {
                    break;
                }
                match tokio_tungstenite::connect_async(&ws_url).await {
                    Ok((mut ws_stream, _)) => loop {
                        tokio::select! {
                            _ = stop_rx.changed() => {
                                if *stop_rx.borrow() { return; }
                            }
                            msg = ws_stream.next() => {
                                match msg {
                                    Some(Ok(tokio_tungstenite::tungstenite::Message::Text(txt))) => {
                                        if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                                            let up = v["up"].as_u64().unwrap_or(0);
                                            let down = v["down"].as_u64().unwrap_or(0);
                                            tick_count += 1;
                                            if tick_count % 3 == 1 {
                                                if let Some(ref cli) = http {
                                                    if let Ok(resp) = cli.get(&conn_url).bearer_auth(&secret).send().await {
                                                        if let Ok(cv) = resp.json::<Value>().await {
                                                            last_conns = cv["connections"].as_array().map(|a| a.len() as u32).unwrap_or(0);
                                                        }
                                                    }
                                                }
                                            }
                                            if let Ok(mut rt) = mgr.runtime.lock() {
                                                rt.active_connections = last_conns;
                                            }
                                            let snap = {
                                                let mut st = mgr.stats.lock().unwrap();
                                                let s = st.record_sample(down, up, last_conns);
                                                st.save_if_due(&mgr.paths.stats_file);
                                                s
                                            };
                                            let _ = app.emit("traffic-update", &snap);
                                        }
                                    }
                                    Some(Ok(_)) => {}
                                    _ => break,
                                }
                            }
                        }
                    },
                    Err(_) => {
                        tokio::select! {
                            _ = stop_rx.changed() => { if *stop_rx.borrow() { return; } }
                            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
                        }
                    }
                }
            }
        });
    }

    fn spawn_xray_telemetry(
        self: &Arc<Self>,
        app: AppHandle,
        api_port: u16,
        mut stop_rx: watch::Receiver<bool>,
    ) {
        let mgr = self.clone();
        let xray_exe = xray_exe_path();
        tokio::spawn(async move {
            let mut prev_down: u64 = 0;
            let mut prev_up: u64 = 0;
            loop {
                tokio::select! {
                    _ = stop_rx.changed() => {
                        if *stop_rx.borrow() { return; }
                    }
                    _ = tokio::time::sleep(Duration::from_secs(1)) => {
                        let mut cmd = Command::new(&xray_exe);
                        cmd.args([
                            "api",
                            "statsquery",
                            &format!("--server=127.0.0.1:{api_port}"),
                            "-pattern",
                            "outbound>>>proxy>>>traffic",
                        ]);
                        #[cfg(windows)]
                        cmd.creation_flags(CREATE_NO_WINDOW);
                        if let Ok(out) = cmd.output().await {
                            let text = String::from_utf8_lossy(&out.stdout);
                            let mut cur_down = prev_down;
                            let mut cur_up = prev_up;
                            if let Ok(v) = serde_json::from_str::<Value>(&text) {
                                if let Some(arr) = v["stat"].as_array() {
                                    for item in arr {
                                        let name = item["name"].as_str().unwrap_or("");
                                        let val = item["value"]
                                            .as_u64()
                                            .or_else(|| item["value"].as_str().and_then(|s| s.parse().ok()))
                                            .unwrap_or(0);
                                        if name.ends_with("downlink") {
                                            cur_down = val;
                                        } else if name.ends_with("uplink") {
                                            cur_up = val;
                                        }
                                    }
                                }
                            }
                            let down_bps = cur_down.saturating_sub(prev_down);
                            let up_bps = cur_up.saturating_sub(prev_up);
                            prev_down = cur_down;
                            prev_up = cur_up;
                            let snap = {
                                let mut st = mgr.stats.lock().unwrap();
                                let s = st.record_sample(down_bps, up_bps, 0);
                                st.save_if_due(&mgr.paths.stats_file);
                                s
                            };
                            let _ = app.emit("traffic-update", &snap);
                        }
                    }
                }
            }
        });
    }

    fn spawn_post_connect_probes(
        self: &Arc<Self>,
        app: AppHandle,
        proxy_url: String,
        settings: AppSettings,
        mut stop_rx: watch::Receiver<bool>,
    ) {
        let mgr = self.clone();
        tokio::spawn(async move {
            // 1. Immediately verify actual external VPN Exit IP through the tunnel
            if settings.geoip.auto_refresh_on_connect {
                match detect_ip_location(&settings.geoip, Some(&proxy_url)).await {
                    Ok(info) => {
                        mgr.logs.push(
                            LogLevel::Info,
                            LogCategory::Network,
                            format!(
                                "Verified VPN Exit IP: {} ({}, {} — {})",
                                info.ipv4.as_deref().or(info.ipv6.as_deref()).unwrap_or("Unknown"),
                                info.city,
                                info.country,
                                info.isp
                            ),
                        );
                        if let Ok(mut d) = mgr.dest_ip.lock() {
                            *d = Some(info.clone());
                        }
                        let _ = app.emit("dest-ip-updated", Some(&info));
                    }
                    Err(e) => {
                        mgr.logs.push(
                            LogLevel::Warn,
                            LogCategory::Network,
                            format!("Destination exit IP verification failed: {e}"),
                        );
                    }
                }
            }

            // 2. Periodic real end-to-end tunnel latency measurement every 15 seconds
            let client = reqwest::Proxy::all(&proxy_url)
                .ok()
                .and_then(|p| {
                    reqwest::Client::builder()
                        .proxy(p)
                        .timeout(Duration::from_secs(6))
                        .build()
                        .ok()
                });

            let mut consecutive_failures: u8 = 0;
            loop {
                if let Some(ref cli) = client {
                    let t0 = Instant::now();
                    match cli.get(&settings.latency_test_url).send().await {
                        Ok(resp) if resp.status().as_u16() < 500 => {
                            consecutive_failures = 0;
                            let ms = (t0.elapsed().as_millis() as u32).max(1);
                            if let Ok(mut rt) = mgr.runtime.lock() {
                                rt.latency_ms = Some(ms);
                            }
                            mgr.emit_status(&app);
                        }
                        _ => {
                            consecutive_failures = consecutive_failures.saturating_add(1);
                            if consecutive_failures >= 2 {
                                if let Ok(mut rt) = mgr.runtime.lock() {
                                    if rt.latency_ms.is_some() {
                                        rt.latency_ms = None;
                                    }
                                }
                                mgr.emit_status(&app);
                            }
                        }
                    }
                }

                tokio::select! {
                    _ = stop_rx.changed() => {
                        if *stop_rx.borrow() { return; }
                    }
                    _ = tokio::time::sleep(Duration::from_secs(10)) => {}
                }
            }
        });
    }

    fn spawn_watchdog(
        self: &Arc<Self>,
        app: AppHandle,
        server: ServerConfig,
        settings: AppSettings,
        profile: RoutingProfile,
        mut stop_rx: watch::Receiver<bool>,
    ) {
        let mgr = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = stop_rx.changed() => {
                        if *stop_rx.borrow() { return; }
                    }
                    _ = tokio::time::sleep(Duration::from_secs(1)) => {
                        let exited = {
                            let mut guard = mgr.session.lock().await;
                            if let Some(ref mut sess) = *guard {
                                match sess.primary_child.try_wait() {
                                    Ok(Some(status)) => Some(format!("exit status {status}")),
                                    _ => None,
                                }
                            } else {
                                return;
                            }
                        };

                        if let Some(reason) = exited {
                            if mgr.intentional_stop.load(Ordering::SeqCst) {
                                return;
                            }
                            mgr.logs.push(
                                LogLevel::Error,
                                LogCategory::Error,
                                format!("VPN core exited unexpectedly ({reason})."),
                            );

                            // If Kill Switch is armed, block non-LAN traffic immediately until recovered or disconnected
                            if settings.kill_switch.enabled && is_elevated() {
                                let _ = engage_emergency_block();
                                mgr.logs.push(
                                    LogLevel::Warn,
                                    LogCategory::Network,
                                    "Kill Switch emergency block engaged after unexpected VPN drop.",
                                );
                            }

                            if settings.auto_reconnect {
                                {
                                    let mut rt = mgr.runtime.lock().unwrap();
                                    rt.state = ConnectionState::Reconnecting;
                                    rt.error_message = Some(format!("Core exited ({reason}); reconnecting..."));
                                }
                                mgr.emit_status(&app);

                                for attempt in 1..=3u32 {
                                    tokio::time::sleep(Duration::from_secs((attempt * 2) as u64)).await;
                                    if mgr.intentional_stop.load(Ordering::SeqCst) {
                                        return;
                                    }
                                    release_emergency_block();
                                    mgr.logs.push(
                                        LogLevel::Info,
                                        LogCategory::Connection,
                                        format!("Auto-reconnect attempt {attempt}/3..."),
                                    );
                                    if mgr.connect(app.clone(), server.clone(), settings.clone(), profile.clone()).await.is_ok() {
                                        return;
                                    }
                                }
                            }

                            // All reconnects failed or auto-reconnect disabled: restore safely
                            let _ = mgr.disconnect(Some(app.clone())).await;
                            {
                                let mut rt = mgr.runtime.lock().unwrap();
                                rt.state = ConnectionState::Error;
                                rt.error_message = Some(format!("VPN core stopped unexpectedly ({reason})."));
                            }
                            mgr.emit_status(&app);
                            return;
                        }
                    }
                }
            }
        });
    }
}

fn spawn_core_process(
    exe: &PathBuf,
    args: &[&str],
    logs: Arc<LogStore>,
    label: &'static str,
) -> Result<Child, String> {
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    if let Some(parent) = exe.parent() {
        // Ensures sing-box locates wintun.dll in the exact bin folder
        cmd.current_dir(parent);
    }
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed launching {label} ({}): {e}", exe.display()))?;

    if let Some(stdout) = child.stdout.take() {
        let l = logs.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if !line.trim().is_empty() {
                    let cat = if line.to_lowercase().contains("dns") {
                        LogCategory::Dns
                    } else {
                        LogCategory::Core
                    };
                    l.push(LogLevel::Info, cat, format!("[{label}] {line}"));
                }
            }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let l = logs.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if !line.trim().is_empty() {
                    let lower = line.to_lowercase();
                    let lvl = if lower.contains("error") || lower.contains("fatal") {
                        LogLevel::Error
                    } else if lower.contains("warn") {
                        LogLevel::Warn
                    } else {
                        LogLevel::Info
                    };
                    let cat = if lower.contains("dns") {
                        LogCategory::Dns
                    } else {
                        LogCategory::Core
                    };
                    l.push(lvl, cat, format!("[{label}] {line}"));
                }
            }
        });
    }

    Ok(child)
}

async fn wait_for_port(port: u16, timeout: Duration) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
    Err(format!("Local proxy port 127.0.0.1:{port} did not open"))
}
