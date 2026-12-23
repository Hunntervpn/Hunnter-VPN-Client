use crate::core::singbox::{generate_singbox_config, SingBoxBuildParams};
use crate::core::xray::{generate_xray_config, XrayBuildParams};
use crate::core::{singbox_exe_path, xray_exe_path};
use crate::models::{AppSettings, LatencyTestResult, RoutingProfile, ServerConfig};
use crate::network::geoip::detect_proxy_exit_geo;
use crate::protocols::resolve_engine;
use std::net::TcpListener;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::process::Command;
use tokio::sync::Semaphore;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const DEFAULT_CF_TEST_URL: &str = "http://cp.cloudflare.com/generate_204";

fn empty_result(server_id: &str, method: &str, error: Option<String>) -> LatencyTestResult {
    LatencyTestResult {
        server_id: server_id.to_string(),
        latency_ms: None,
        available: false,
        method: method.to_string(),
        error,
        exit_country_code: None,
        exit_country_name: None,
        exit_region: None,
        exit_city: None,
        exit_isp: None,
        exit_asn: None,
        exit_ip: None,
    }
}

fn pick_free_port() -> Result<u16, String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Failed finding free local port: {e}"))?;
    Ok(listener.local_addr().map_err(|e| e.to_string())?.port())
}

/// Real TCP connection latency test (never fabricated).
pub async fn test_tcp_latency(server: &ServerConfig, timeout_ms: u32) -> LatencyTestResult {
    let start = Instant::now();
    let res = tokio::time::timeout(
        Duration::from_millis(timeout_ms as u64),
        TcpStream::connect((server.address.as_str(), server.port)),
    )
    .await;

    match res {
        Ok(Ok(_stream)) => LatencyTestResult {
            server_id: server.id.clone(),
            latency_ms: Some((start.elapsed().as_millis() as u32).max(1)),
            available: true,
            method: "tcp".to_string(),
            error: None,
            exit_country_code: None,
            exit_country_name: None,
            exit_region: None,
            exit_city: None,
            exit_isp: None,
            exit_asn: None,
            exit_ip: None,
        },
        Ok(Err(e)) => empty_result(&server.id, "tcp", Some(e.to_string())),
        Err(_) => empty_result(&server.id, "tcp", Some("TCP connection timed out".to_string())),
    }
}

/// Genuine End-to-End URL latency test through an ephemeral sing-box or Xray instance.
/// Uses Cloudflare's lightweight HTTP 204 endpoint (`http://cp.cloudflare.com/generate_204`)
/// with a warm-up + measured 2nd RTT request so cold handshake overhead doesn't inflate ping,
/// and also detects the server's TRUE VPN exit country through the active test tunnel.
pub async fn test_server_url_latency(
    server: &ServerConfig,
    settings: &AppSettings,
    runtime_dir: &Path,
    rulesets_dir: &Path,
) -> LatencyTestResult {
    let timeout_ms = settings.latency_test_timeout_ms.clamp(1500, 15000);
    let port = match pick_free_port() {
        Ok(p) => p,
        Err(e) => return empty_result(&server.id, "url_through_core", Some(e)),
    };

    // Upgrade legacy gstatic HTTPS default automatically to Cloudflare HTTP 204
    let test_url = {
        let u = settings.latency_test_url.trim();
        if u.is_empty() || u == "https://www.gstatic.com/generate_204" {
            DEFAULT_CF_TEST_URL
        } else {
            u
        }
    };

    let engine = resolve_engine(server, &settings.default_core);
    let cfg_path = runtime_dir.join(format!("test_{}_{}.json", server.id, port));
    let mut test_settings = settings.clone();
    test_settings.routing_mode = crate::models::RoutingMode::Global;
    test_settings.log_level = "error".to_string();
    let empty_profile = RoutingProfile::default();

    let (exe, args, cfg_json) = if engine == "xray" {
        let cfg = generate_xray_config(&XrayBuildParams {
            server,
            settings: &test_settings,
            profile: &empty_profile,
            socks_port: port,
            http_port: None,
            api_port: None,
            chain_only: true,
        });
        (
            xray_exe_path(),
            vec!["run".to_string(), "-c".to_string(), cfg_path.to_string_lossy().to_string()],
            cfg,
        )
    } else {
        let cfg = generate_singbox_config(&SingBoxBuildParams {
            server,
            settings: &test_settings,
            profile: &empty_profile,
            rulesets_dir,
            clash_api_port: 0,
            clash_api_secret: "",
            xray_chain_socks_port: None,
            override_mixed_port: Some(port),
            disable_tun: true,
        });
        (
            singbox_exe_path(),
            vec!["run".to_string(), "-c".to_string(), cfg_path.to_string_lossy().to_string()],
            cfg,
        )
    };

    if !exe.exists() {
        return test_tcp_latency(server, timeout_ms).await;
    }

    if let Err(e) = std::fs::write(&cfg_path, cfg_json.to_string()) {
        return empty_result(
            &server.id,
            "url_through_core",
            Some(format!("Failed writing test config: {e}")),
        );
    }

    let mut cmd = Command::new(&exe);
    cmd.args(&args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = std::fs::remove_file(&cfg_path);
            return empty_result(
                &server.id,
                "url_through_core",
                Some(format!("Failed spawning core: {e}")),
            );
        }
    };

    // Wait briefly until local proxy port starts accepting connections (up to 1200ms)
    let mut ready = false;
    for _ in 0..24 {
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            ready = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let mut outcome = if !ready {
        empty_result(
            &server.id,
            "url_through_core",
            Some("VPN core did not initialize local test port".to_string()),
        )
    } else {
        let proxy_url = format!("socks5h://127.0.0.1:{port}");
        let client_res = reqwest::Proxy::all(&proxy_url).ok().and_then(|p| {
            reqwest::Client::builder()
                .proxy(p)
                .pool_max_idle_per_host(2)
                .timeout(Duration::from_millis(timeout_ms as u64))
                .build()
                .ok()
        });

        if let Some(client) = client_res {
            // Request 1: establishes tunnel & warms keep-alive connection
            let t1 = Instant::now();
            match client.get(test_url).send().await {
                Ok(resp1) if resp1.status().as_u16() < 500 => {
                    let first_ms = (t1.elapsed().as_millis() as u32).max(1);
                    let _ = resp1.bytes().await;

                    // Request 2: measures accurate warmed tunnel RTT (matches v2rayN / Hiddify RealDelay)
                    let t2 = Instant::now();
                    let measured_ms = match client.get(test_url).send().await {
                        Ok(resp2) if resp2.status().as_u16() < 500 => {
                            (t2.elapsed().as_millis() as u32).max(1)
                        }
                        _ => first_ms,
                    };

                    // Also detect true VPN exit country through the active test tunnel
                    let exit_geo = detect_proxy_exit_geo(&client).await;

                    LatencyTestResult {
                        server_id: server.id.clone(),
                        latency_ms: Some(measured_ms),
                        available: true,
                        method: "url_through_core".to_string(),
                        error: None,
                        exit_country_code: exit_geo.as_ref().and_then(|g| g.country_code.clone()),
                        exit_country_name: exit_geo.as_ref().and_then(|g| g.country_name.clone()),
                        exit_region: exit_geo.as_ref().and_then(|g| g.region.clone()),
                        exit_city: exit_geo.as_ref().and_then(|g| g.city.clone()),
                        exit_isp: exit_geo.as_ref().and_then(|g| g.isp.clone()),
                        exit_asn: exit_geo.as_ref().and_then(|g| g.asn.clone()),
                        exit_ip: exit_geo.as_ref().and_then(|g| g.resolved_ip.clone()),
                    }
                }
                Ok(resp) => empty_result(
                    &server.id,
                    "url_through_core",
                    Some(format!("HTTP {}", resp.status().as_u16())),
                ),
                Err(e) => empty_result(&server.id, "url_through_core", Some(e.to_string())),
            }
        } else {
            empty_result(
                &server.id,
                "url_through_core",
                Some("Failed creating proxy test client".to_string()),
            )
        }
    };

    let _ = child.kill().await;
    let _ = child.wait().await;
    let _ = std::fs::remove_file(&cfg_path);
    // Avoid unused mut warning
    outcome.server_id = server.id.clone();
    outcome
}

/// Concurrent real latency tester across all servers.
pub async fn test_servers_concurrent(
    servers: Vec<ServerConfig>,
    settings: AppSettings,
    runtime_dir: std::path::PathBuf,
    rulesets_dir: std::path::PathBuf,
    use_core_url_test: bool,
) -> Vec<LatencyTestResult> {
    let concurrency = settings.latency_test_concurrency.clamp(1, 16);
    let sem = Arc::new(Semaphore::new(concurrency));
    let mut handles = Vec::with_capacity(servers.len());

    for srv in servers {
        let sem_c = sem.clone();
        let st = settings.clone();
        let rt = runtime_dir.clone();
        let rs = rulesets_dir.clone();
        handles.push(tokio::spawn(async move {
            let _permit = sem_c.acquire().await;
            if use_core_url_test {
                test_server_url_latency(&srv, &st, &rt, &rs).await
            } else {
                test_tcp_latency(&srv, st.latency_test_timeout_ms).await
            }
        }));
    }

    let mut results = Vec::with_capacity(handles.len());
    for h in handles {
        if let Ok(r) = h.await {
            results.push(r);
        }
    }
    results
}
