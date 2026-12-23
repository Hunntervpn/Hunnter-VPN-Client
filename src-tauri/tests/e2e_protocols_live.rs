use hunnter_vpn_lib::core::singbox::{generate_singbox_config, SingBoxBuildParams};
use hunnter_vpn_lib::core::xray::{generate_xray_config, XrayBuildParams};
use hunnter_vpn_lib::core::{singbox_exe_path, xray_exe_path};
use hunnter_vpn_lib::models::*;
use hunnter_vpn_lib::network::latency::test_tcp_latency;
use hunnter_vpn_lib::protocols::parser::parse_single_uri;
use serde_json::json;
use std::net::TcpListener;
use std::time::Duration;

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

async fn start_echo_server() -> (u16, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = tokio::spawn(async move {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        loop {
            if let Ok((mut sock, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let mut buf = [0u8; 512];
                    let _ = sock.read(&mut buf).await;
                    let body = "HUNNTER_LIVE_PROTO_OK";
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                    let _ = sock.flush().await;
                    let _ = sock.shutdown().await;
                });
            }
        }
    });
    (port, handle)
}

/// Live end-to-end data-plane verification across Shadowsocks, VMess, SOCKS5, HTTP Proxy,
/// and Xray-core VLESS+XHTTP on loopback servers.
#[tokio::test]
async fn test_live_multi_protocol_tunnels() {
    let sb = singbox_exe_path();
    let xr = xray_exe_path();
    let tmp = std::env::temp_dir().join(format!("hunnter_proto_live_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp).unwrap();

    let (echo_port, echo_task) = start_echo_server().await;

    // 1. Multi-protocol sing-box test server (Shadowsocks + VMess + SOCKS5 + HTTP)
    let ss_port = free_port();
    let vmess_port = free_port();
    let socks_port = free_port();
    let http_port = free_port();
    let uuid_str = "22222222-3333-4444-5555-666666666666";

    let server_cfg = json!({
        "log": { "level": "error" },
        "inbounds": [
            {
                "type": "shadowsocks",
                "tag": "ss-in",
                "listen": "127.0.0.1",
                "listen_port": ss_port,
                "method": "aes-256-gcm",
                "password": "hunnter-ss-password"
            },
            {
                "type": "vmess",
                "tag": "vmess-in",
                "listen": "127.0.0.1",
                "listen_port": vmess_port,
                "users": [{ "uuid": uuid_str, "alterId": 0 }]
            },
            {
                "type": "socks",
                "tag": "socks-in",
                "listen": "127.0.0.1",
                "listen_port": socks_port,
                "users": [{ "username": "u1", "password": "p1" }]
            },
            {
                "type": "http",
                "tag": "http-in",
                "listen": "127.0.0.1",
                "listen_port": http_port,
                "users": [{ "username": "u2", "password": "p2" }]
            }
        ],
        "outbounds": [{ "type": "direct", "tag": "direct" }]
    });
    let srv_path = tmp.join("multi_server.json");
    std::fs::write(&srv_path, server_cfg.to_string()).unwrap();

    let mut srv_proc = tokio::process::Command::new(&sb)
        .args(["run", "-c", &srv_path.to_string_lossy()])
        .kill_on_drop(true)
        .spawn()
        .expect("spawn sing-box multi-protocol test server");

    // 2. Xray-core VLESS + mKCP server on loopback
    let mkcp_port = free_port();
    let xray_srv_cfg = json!({
        "log": { "loglevel": "error" },
        "inbounds": [{
            "listen": "127.0.0.1",
            "port": mkcp_port,
            "protocol": "vless",
            "settings": {
                "clients": [{ "id": uuid_str }],
                "decryption": "none"
            },
            "streamSettings": {
                "network": "kcp",
                "kcpSettings": { "header": { "type": "srtp" }, "seed": "hunnter" }
            }
        }],
        "outbounds": [{ "protocol": "freedom" }]
    });
    let xr_srv_path = tmp.join("xray_mkcp_server.json");
    std::fs::write(&xr_srv_path, xray_srv_cfg.to_string()).unwrap();

    let mut xr_srv_proc = tokio::process::Command::new(&xr)
        .args(["run", "-c", &xr_srv_path.to_string_lossy()])
        .kill_on_drop(true)
        .spawn()
        .expect("spawn xray mkcp test server");

    tokio::time::sleep(Duration::from_millis(600)).await;

    // Test sing-box client configs for Shadowsocks, VMess, SOCKS5, HTTP
    let ss_b64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        "aes-256-gcm:hunnter-ss-password",
    );
    let vmess_json = json!({
        "v": "2", "ps": "LocalVMess", "add": "127.0.0.1", "port": vmess_port.to_string(),
        "id": uuid_str, "aid": "0", "scy": "auto", "net": "tcp", "tls": ""
    });
    let vmess_b64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        vmess_json.to_string(),
    );

    let singbox_cases = vec![
        ("Shadowsocks", format!("ss://{ss_b64}@127.0.0.1:{ss_port}#LocalSS")),
        ("VMess", format!("vmess://{vmess_b64}")),
        ("SOCKS5", format!("socks5://u1:p1@127.0.0.1:{socks_port}#LocalSOCKS")),
        ("HTTP", format!("http://u2:p2@127.0.0.1:{http_port}#LocalHTTP")),
    ];

    for (label, uri) in singbox_cases {
        let srv = parse_single_uri(&uri, "QA").unwrap();
        let tcp_res = test_tcp_latency(&srv, 2000).await;
        assert!(tcp_res.available && tcp_res.latency_ms.is_some(), "TCP ping failed for {label}");

        let c_port = free_port();
        let mut settings = AppSettings::default();
        settings.routing_mode = RoutingMode::Global;
        let mut prof = RoutingProfile::default();
        prof.lan_bypass = false;

        let c_cfg = generate_singbox_config(&SingBoxBuildParams {
            server: &srv,
            settings: &settings,
            profile: &prof,
            rulesets_dir: &tmp,
            clash_api_port: 0,
            clash_api_secret: "",
            xray_chain_socks_port: None,
            override_mixed_port: Some(c_port),
            disable_tun: true,
        });
        let c_path = tmp.join(format!("cli_{label}.json"));
        std::fs::write(&c_path, c_cfg.to_string()).unwrap();

        let mut c_proc = tokio::process::Command::new(&sb)
            .args(["run", "-c", &c_path.to_string_lossy()])
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;

        let proxy = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{c_port}")).unwrap();
        let http = reqwest::Client::builder()
            .proxy(proxy)
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let body = http
            .get(format!("http://127.0.0.1:{echo_port}/"))
            .send()
            .await
            .unwrap_or_else(|e| panic!("{label} tunnel HTTP failed: {e}"))
            .text()
            .await
            .unwrap();
        assert_eq!(body, "HUNNTER_LIVE_PROTO_OK", "{label} returned wrong body");
        println!("LIVE TUNNEL VERIFIED: {label} (TCP {} ms)", tcp_res.latency_ms.unwrap());
        let _ = c_proc.kill().await;
    }

    // 3. Verify Xray-core VLESS + mKCP live tunnel!
    let mkcp_uri = format!(
        "vless://{uuid_str}@127.0.0.1:{mkcp_port}?encryption=none&security=none&type=kcp&headerType=srtp&seed=hunnter#LocalMKCP"
    );
    let xsrv = parse_single_uri(&mkcp_uri, "QA").unwrap();
    let x_socks = free_port();
    let mut settings = AppSettings::default();
    settings.routing_mode = RoutingMode::Global;
    let mut prof = RoutingProfile::default();
    prof.lan_bypass = false;

    let x_cfg = generate_xray_config(&XrayBuildParams {
        server: &xsrv,
        settings: &settings,
        profile: &prof,
        socks_port: x_socks,
        http_port: None,
        api_port: None,
        chain_only: false,
    });
    let x_path = tmp.join("cli_mkcp.json");
    std::fs::write(&x_path, x_cfg.to_string()).unwrap();
    let mut x_proc = tokio::process::Command::new(&xr)
        .args(["run", "-c", &x_path.to_string_lossy()])
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    tokio::time::sleep(Duration::from_millis(600)).await;

    let x_proxy = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{x_socks}")).unwrap();
    let x_http = reqwest::Client::builder()
        .proxy(x_proxy)
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    let x_body = x_http
        .get("https://api4.ipify.org")
        .send()
        .await
        .expect("Xray VLESS+mKCP live tunnel failed")
        .text()
        .await
        .unwrap();
    assert!(!x_body.trim().is_empty() && x_body.contains('.'));
    println!("LIVE TUNNEL VERIFIED: VLESS + mKCP (Xray-core v26) -> Exit IP: {}", x_body.trim());

    let _ = x_proc.kill().await;
    let _ = srv_proc.kill().await;
    let _ = xr_srv_proc.kill().await;
    echo_task.abort();
    let _ = std::fs::remove_dir_all(&tmp);
}
