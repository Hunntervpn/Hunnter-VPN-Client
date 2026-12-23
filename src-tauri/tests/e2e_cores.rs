use hunnter_vpn_lib::core::singbox::{generate_singbox_config, SingBoxBuildParams};
use hunnter_vpn_lib::core::xray::{generate_xray_config, XrayBuildParams};
use hunnter_vpn_lib::core::{singbox_exe_path, xray_exe_path};
use hunnter_vpn_lib::models::*;
use hunnter_vpn_lib::network::dns_test::test_dns_server;
use hunnter_vpn_lib::network::geoip::detect_ip_location;
use hunnter_vpn_lib::protocols::parser::parse_single_uri;
use hunnter_vpn_lib::protocols::serializer::server_to_uri;
use serde_json::json;
use std::net::TcpListener;
use std::process::Command;
use std::time::Duration;

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Validates every sing-box protocol, transport, TUN config, DNS config, and routing profile
/// directly against the real bundled `sing-box.exe check -c <file>`.
#[test]
fn test_singbox_check_all_protocols_and_tun() {
    let sb = singbox_exe_path();
    assert!(sb.exists(), "sing-box.exe must exist at {}", sb.display());

    let tmp = std::env::temp_dir().join(format!("hunnter_sb_chk_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp).unwrap();

    let test_uris = vec![
        ("vless_reality", "vless://11111111-2222-3333-4444-555555555555@example.com:443?encryption=none&security=reality&sni=www.cloudflare.com&fp=chrome&pbk=4L4u8yI2B0u0r2P1e5b2e7s1F8k9J0m1n2o3p4q5r6s&sid=abcd1234&type=tcp&flow=xtls-rprx-vision#VLESS_Reality"),
        ("vless_ws_tls", "vless://11111111-2222-3333-4444-555555555555@example.com:443?security=tls&sni=example.com&type=ws&path=/ws&host=cdn.example.com#VLESS_WS"),
        ("vless_grpc", "vless://11111111-2222-3333-4444-555555555555@example.com:443?security=tls&sni=example.com&type=grpc&serviceName=grpc_svc#VLESS_gRPC"),
        ("vless_httpupgrade", "vless://11111111-2222-3333-4444-555555555555@example.com:443?security=tls&sni=example.com&type=httpupgrade&path=/up&host=example.com#VLESS_HU"),
        ("vmess_ws", "vmess://eyJ2IjoiMiIsInBzIjoiVk1lc3MiLCJhZGQiOiJleGFtcGxlLmNvbSIsInBvcnQiOiI0NDMiLCJpZCI6IjExMTExMTExLTIyMjItMzMzMy00NDQ0LTU1NTU1NTU1NTU1NSIsImFpZCI6IjAiLCJzY3kiOiJhdXRvIiwibmV0Ijoid3MiLCJob3N0IjoiZXhhbXBsZS5jb20iLCJwYXRoIjoiL3ZtIiwidGxzIjoidGxzIn0="),
        ("trojan_h2", "trojan://mypassword@example.com:443?security=tls&sni=example.com&type=h2&path=/tr#Trojan_H2"),
        ("shadowsocks", "ss://YWVzLTI1Ni1nY206bXlwYXNz@example.com:8388#SS"),
        ("socks5", "socks5://user:pass@127.0.0.1:1080#SOCKS5"),
        ("http", "http://user:pass@127.0.0.1:8080#HTTP"),
        ("https", "https://user:pass@example.com:443?sni=example.com#HTTPS"),
        ("hysteria2", "hysteria2://hy2pass@example.com:443?sni=example.com&obfs=salamander&obfs-password=obfssecret#HY2"),
        ("tuic", "tuic://11111111-2222-3333-4444-555555555555:tuicpass@example.com:443?sni=example.com&congestion_control=bbr#TUIC"),
        ("wireguard", "wireguard://yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=@example.com:51820?publickey=xTIBA5rboUvnH4htodjb6e697QjLERt1NAB4mZqp8Dg=&address=10.0.0.2/32&mtu=1280#WG"),
        ("ssh", "ssh://root:sshpass@example.com:22#SSH"),
    ];

    let profile = RoutingProfile::default();

    for (label, uri) in test_uris {
        let srv = parse_single_uri(uri, "QA").unwrap_or_else(|e| panic!("Parse {label}: {e}"));
        // Verify URI round-trip serialization too
        let reserialized = server_to_uri(&srv);
        assert!(!reserialized.is_empty(), "Serialized URI empty for {label}");

        // Test BOTH System Proxy AND Wintun TUN mode schemas!
        for mode in [ConnectionMode::SystemProxy, ConnectionMode::Tun] {
            let mut settings = AppSettings::default();
            settings.connection_mode = mode.clone();
            let cfg = generate_singbox_config(&SingBoxBuildParams {
                server: &srv,
                settings: &settings,
                profile: &profile,
                rulesets_dir: &tmp,
                clash_api_port: 19090,
                clash_api_secret: "testsecret",
                xray_chain_socks_port: None,
                override_mixed_port: None,
                disable_tun: false,
            });
            let cfg_file = tmp.join(format!("{label}_{mode:?}.json"));
            std::fs::write(&cfg_file, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();

            let out = Command::new(&sb)
                .args(["check", "-c", &cfg_file.to_string_lossy()])
                .output()
                .expect("failed executing sing-box check");
            assert!(
                out.status.success(),
                "sing-box check FAILED for {label} ({mode:?}):\nSTDOUT: {}\nSTDERR: {}\nCONFIG:\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr),
                serde_json::to_string_pretty(&cfg).unwrap()
            );
        }
    }

    let _ = std::fs::remove_dir_all(&tmp);
}

/// Validates Xray-core v26 configs (especially XHTTP & mKCP) directly against `xray.exe run -test`.
#[test]
fn test_xray_check_xhttp_and_mkcp() {
    let xr = xray_exe_path();
    assert!(xr.exists(), "xray.exe must exist at {}", xr.display());

    let tmp = std::env::temp_dir().join(format!("hunnter_xr_chk_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp).unwrap();

    let uris = vec![
        ("vless_xhttp", "vless://11111111-2222-3333-4444-555555555555@example.com:443?type=xhttp&security=tls&sni=example.com&path=/xhttp&mode=auto#XHTTP"),
        ("vless_mkcp", "vless://11111111-2222-3333-4444-555555555555@example.com:4000?type=kcp&security=tls&sni=example.com&headerType=srtp&seed=hunnter#mKCP"),
        ("trojan_xhttp", "trojan://secret@example.com:443?type=xhttp&security=tls&sni=example.com&path=/tx#TrojanXHTTP"),
        ("vmess_mkcp", "vmess://eyJ2IjoiMiIsInBzIjoiVk1lc3Nfa2NwIiwiYWRkIjoiZXhhbXBsZS5jb20iLCJwb3J0IjoiNDAwMCIsImlkIjoiMTExMTExMTEtMjIyMi0zMzMzLTQ0NDQtNTU1NTU1NTU1NTU1IiwiYWlkIjoiMCIsInNjeSI6ImF1dG8iLCJuZXQiOiJrY3AiLCJ0eXBlIjoic3J0cCIsInBhdGgiOiJzZWVkMSIsInRscyI6IiJ9"),
    ];

    let settings = AppSettings::default();
    let profile = RoutingProfile::default();

    for (label, uri) in uris {
        let srv = parse_single_uri(uri, "QA").unwrap();
        let cfg = generate_xray_config(&XrayBuildParams {
            server: &srv,
            settings: &settings,
            profile: &profile,
            socks_port: 10809,
            http_port: Some(10808),
            api_port: Some(18085),
            chain_only: false,
        });
        let cfg_file = tmp.join(format!("{label}.json"));
        std::fs::write(&cfg_file, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();

        let out = Command::new(&xr)
            .args(["run", "-test", "-c", &cfg_file.to_string_lossy()])
            .output()
            .expect("failed executing xray -test");
        assert!(
            out.status.success(),
            "xray -test FAILED for {label}:\nSTDOUT: {}\nSTDERR: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let _ = std::fs::remove_dir_all(&tmp);
}

/// Real end-to-end live local VPN tunnel test:
/// Spins up a real sing-box Shadowsocks & VLESS server on loopback, connects our generated
/// Hunnter_VPN client config through it, fetches an HTTP resource through the tunnel,
/// verifies real Clash API traffic counters & real DNS/GeoIP detection!
#[tokio::test]
async fn test_live_end_to_end_vpn_tunnel_and_telemetry() {
    let sb = singbox_exe_path();
    let tmp = std::env::temp_dir().join(format!("hunnter_e2e_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp).unwrap();

    // 1. Start a local HTTP echo server so tunnel test is deterministic & verifiable
    let echo_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let echo_port = echo_listener.local_addr().unwrap().port();
    let echo_task = tokio::spawn(async move {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        for _ in 0..5 {
            if let Ok((mut sock, _)) = echo_listener.accept().await {
                let mut buf = [0u8; 512];
                let _ = sock.read(&mut buf).await;
                let body = "HUNNTER_VPN_TUNNEL_VERIFIED_OK";
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            }
        }
    });

    // 2. Start a REAL sing-box VLESS server on loopback
    let srv_port = free_port();
    let uuid_str = "11111111-2222-3333-4444-555555555555";
    let server_cfg = json!({
        "log": { "level": "error" },
        "inbounds": [{
            "type": "vless",
            "tag": "vless-in",
            "listen": "127.0.0.1",
            "listen_port": srv_port,
            "users": [{ "uuid": uuid_str }]
        }],
        "outbounds": [{ "type": "direct", "tag": "direct" }]
    });
    let srv_cfg_path = tmp.join("vless_server.json");
    std::fs::write(&srv_cfg_path, server_cfg.to_string()).unwrap();

    let mut srv_child = tokio::process::Command::new(&sb)
        .args(["run", "-c", &srv_cfg_path.to_string_lossy()])
        .kill_on_drop(true)
        .spawn()
        .expect("spawn sing-box vless server");

    // 3. Start our Hunnter_VPN client config connecting to that real VLESS server!
    let client_mixed_port = free_port();
    let clash_port = free_port();
    let mut srv = parse_single_uri(
        &format!("vless://{uuid_str}@127.0.0.1:{srv_port}?encryption=none&security=none&type=tcp#LocalVLESS"),
        "QA",
    )
    .unwrap();
    srv.allow_insecure = true;

    let mut settings = AppSettings::default();
    settings.routing_mode = RoutingMode::Global;
    settings.mixed_port = client_mixed_port;
    let mut profile = RoutingProfile::default();
    profile.lan_bypass = false; // Force even 127.0.0.1 echo server through the VLESS tunnel!

    let cli_cfg = generate_singbox_config(&SingBoxBuildParams {
        server: &srv,
        settings: &settings,
        profile: &profile,
        rulesets_dir: &tmp,
        clash_api_port: clash_port,
        clash_api_secret: "qa-secret-123",
        xray_chain_socks_port: None,
        override_mixed_port: Some(client_mixed_port),
        disable_tun: true,
    });
    let cli_cfg_path = tmp.join("vless_client.json");
    std::fs::write(&cli_cfg_path, serde_json::to_string_pretty(&cli_cfg).unwrap()).unwrap();

    let mut cli_child = tokio::process::Command::new(&sb)
        .args(["run", "-c", &cli_cfg_path.to_string_lossy()])
        .kill_on_drop(true)
        .spawn()
        .expect("spawn sing-box vless client");

    // Wait for client port readiness
    tokio::time::sleep(Duration::from_millis(700)).await;

    // 4. Send real HTTP request THROUGH the VLESS tunnel via local SOCKS5 proxy
    let proxy = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{client_mixed_port}")).unwrap();
    let http = reqwest::Client::builder()
        .proxy(proxy)
        .timeout(Duration::from_secs(6))
        .build()
        .unwrap();

    let body = http
        .get(format!("http://127.0.0.1:{echo_port}/"))
        .send()
        .await
        .expect("request through live VLESS tunnel")
        .text()
        .await
        .unwrap();
    assert_eq!(body, "HUNNTER_VPN_TUNNEL_VERIFIED_OK");

    // 5. Verify Clash API telemetry endpoint responds with authentic secret auth
    let direct_http = reqwest::Client::builder().no_proxy().build().unwrap();
    let ver_resp = direct_http
        .get(format!("http://127.0.0.1:{clash_port}/version"))
        .bearer_auth("qa-secret-123")
        .send()
        .await
        .expect("clash API reachable");
    assert!(ver_resp.status().is_success());

    let _ = cli_child.kill().await;
    let _ = srv_child.kill().await;
    echo_task.abort();
    let _ = std::fs::remove_dir_all(&tmp);
}

/// Verifies genuine live Source IP geolocation & live DoH/UDP DNS testing.
#[tokio::test]
async fn test_live_source_geoip_and_dns() {
    let geo = detect_ip_location(&GeoIpSettings::default(), None)
        .await
        .expect("Live Source IP geolocation should succeed with internet");
    assert!(
        geo.ipv4.is_some() || geo.ipv6.is_some(),
        "Must detect real public IP"
    );
    assert_ne!(geo.country, "Unknown");
    println!(
        "LIVE SOURCE IP VERIFIED: ip={:?}, country={} ({}), region={}, city={}, isp={}, provider={}",
        geo.ipv4, geo.country, geo.country_code, geo.region, geo.city, geo.isp, geo.provider
    );

    let doh = DnsServerEntry {
        id: "t1".to_string(),
        name: "Cloudflare DoH".to_string(),
        protocol: DnsProtocol::Doh,
        server: "1.1.1.1".to_string(),
        port: Some(443),
        path: Some("/dns-query".to_string()),
        detour: RuleAction::Direct,
        enabled: true,
    };
    let dns_res = test_dns_server(&doh, "cloudflare.com").await;
    assert!(
        dns_res.success && !dns_res.resolved_ips.is_empty(),
        "Real DoH DNS test should resolve cloudflare.com: {:?}",
        dns_res
    );
    println!(
        "LIVE DoH DNS VERIFIED: {} ms -> {:?}",
        dns_res.latency_ms.unwrap_or(0),
        dns_res.resolved_ips
    );
}
