use crate::models::{Protocol, SecurityType, ServerConfig, TransportType};
use crate::protocols::parser::decode_base64_flexible;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};

fn pct_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn format_host(host: &str) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_string()
    }
}

fn transport_str(t: &TransportType) -> &'static str {
    match t {
        TransportType::Tcp => "tcp",
        TransportType::Ws => "ws",
        TransportType::Grpc => "grpc",
        TransportType::H2 => "h2",
        TransportType::Quic => "quic",
        TransportType::Xhttp => "xhttp",
        TransportType::HttpUpgrade => "httpupgrade",
        TransportType::Mkcp => "kcp",
    }
}

fn security_str(s: &SecurityType) -> &'static str {
    match s {
        SecurityType::None => "none",
        SecurityType::Tls => "tls",
        SecurityType::Reality => "reality",
    }
}

pub fn server_to_uri(srv: &ServerConfig) -> String {
    if let Some(raw) = srv.raw_config.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        return raw.to_string();
    }
    server_to_uri_with_remark(srv, &srv.name)
}

fn country_code_to_flag_emoji(cc: &str) -> String {
    let code = cc.trim().to_uppercase();
    if code.len() != 2 || !code.bytes().all(|b| b.is_ascii_uppercase()) {
        return "🌐".to_string();
    }
    let chars: Vec<char> = code
        .bytes()
        .filter_map(|b| char::from_u32(0x1F1E6 + (b - b'A') as u32))
        .collect();
    if chars.len() == 2 {
        chars.into_iter().collect()
    } else {
        "🌐".to_string()
    }
}

fn transport_display(t: &TransportType) -> &'static str {
    match t {
        TransportType::Tcp => "TCP",
        TransportType::Ws => "WebSocket",
        TransportType::Grpc => "gRPC",
        TransportType::H2 => "HTTP/2",
        TransportType::Quic => "QUIC",
        TransportType::Xhttp => "XHTTP",
        TransportType::HttpUpgrade => "HTTPUpgrade",
        TransportType::Mkcp => "mKCP",
    }
}

/// Builds a human-readable structured label with detected country flag, country, city, server name, protocol, and transport.
pub fn format_server_country_label(srv: &ServerConfig) -> String {
    let flag = srv
        .country_code
        .as_deref()
        .map(country_code_to_flag_emoji)
        .unwrap_or_else(|| "🌐".to_string());
    let country = srv
        .country_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Unknown");
    let loc = match srv.city.as_deref().filter(|s| !s.trim().is_empty() && *s != "Unknown") {
        Some(city) if country != "Unknown" => format!("{flag} {country} — {city}"),
        _ => format!("{flag} {country}"),
    };
    format!(
        "{loc} Server: {} Protocol: {} Transport: {}",
        srv.name,
        srv.protocol.display_name(),
        transport_display(&srv.transport)
    )
}

/// Copies a configuration WITH its detected country & server label without modifying ANY protocol-critical parameter.
/// - Preserves original `raw_config` byte-for-byte before `#` when available.
/// - VMess base64 JSON links: updates ONLY the `"ps"` display remark field inside original JSON.
/// - WireGuard (or non-fragment raw formats): prepends structured `# ...` metadata line followed by untouched raw config.
pub fn server_to_labeled_uri(srv: &ServerConfig) -> String {
    let label = format_server_country_label(srv);
    if let Some(raw) = srv.raw_config.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let lower = raw.to_lowercase();
        if srv.protocol == Protocol::WireGuard || raw.contains("[Interface]") {
            return format!("# {label}\n{raw}");
        }
        if lower.starts_with("vmess://") {
            let body = &raw[8..];
            if let Some(decoded) = decode_base64_flexible(body) {
                if let Ok(mut v) = serde_json::from_str::<Value>(&decoded) {
                    if let Some(obj) = v.as_object_mut() {
                        obj.insert("ps".to_string(), Value::String(label));
                        return format!("vmess://{}", B64.encode(v.to_string()));
                    }
                }
            }
        }
        if lower.starts_with("vless://")
            || lower.starts_with("trojan://")
            || lower.starts_with("ss://")
            || lower.starts_with("hysteria2://")
            || lower.starts_with("hy2://")
            || lower.starts_with("tuic://")
            || lower.starts_with("socks5://")
            || lower.starts_with("socks://")
            || lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("ssh://")
            || lower.starts_with("vmess://")
        {
            let base = raw.split('#').next().unwrap_or(raw);
            return format!("{base}#{}", pct_encode(&label));
        }
        return format!("# {label}\n{raw}");
    }

    match srv.protocol {
        Protocol::WireGuard => {
            let raw = server_to_uri(srv);
            format!("# {label}\n{raw}")
        }
        _ => server_to_uri_with_remark(srv, &label),
    }
}

fn server_to_uri_with_remark(srv: &ServerConfig, remark: &str) -> String {
    let host = format_host(&srv.address);
    let frag = pct_encode(remark);

    match srv.protocol {
        Protocol::Vless => {
            let uuid = srv.uuid.as_deref().unwrap_or("");
            let mut params = vec![
                format!("encryption={}", srv.encryption.as_deref().unwrap_or("none")),
                format!("security={}", security_str(&srv.security)),
                format!("type={}", transport_str(&srv.transport)),
            ];
            if let Some(f) = srv.flow.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("flow={}", pct_encode(f)));
            }
            if let Some(sni) = srv.sni.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("sni={}", pct_encode(sni)));
            }
            if let Some(fp) = srv.fingerprint.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("fp={}", pct_encode(fp)));
            }
            if !srv.alpn.is_empty() {
                params.push(format!("alpn={}", pct_encode(&srv.alpn.join(","))));
            }
            if srv.allow_insecure {
                params.push("allowInsecure=1".to_string());
            }
            if let Some(pbk) = srv.reality_public_key.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("pbk={}", pct_encode(pbk)));
            }
            if let Some(sid) = srv.reality_short_id.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("sid={}", pct_encode(sid)));
            }
            if let Some(spx) = srv.reality_spider_x.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("spx={}", pct_encode(spx)));
            }
            if let Some(p) = srv.path.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("path={}", pct_encode(p)));
            }
            if let Some(h) = srv.host.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("host={}", pct_encode(h)));
            }
            if let Some(g) = srv.grpc_service_name.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("serviceName={}", pct_encode(g)));
            }
            if let Some(m) = srv.xhttp_mode.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("mode={}", pct_encode(m)));
            }
            if let Some(kh) = srv.kcp_header_type.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("headerType={}", pct_encode(kh)));
            }
            if let Some(ks) = srv.kcp_seed.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("seed={}", pct_encode(ks)));
            }
            format!("vless://{uuid}@{host}:{}?{}#{frag}", srv.port, params.join("&"))
        }
        Protocol::Vmess => {
            let obj = json!({
                "v": "2",
                "ps": remark,
                "add": srv.address,
                "port": srv.port.to_string(),
                "id": srv.uuid.as_deref().unwrap_or(""),
                "aid": srv.alter_id.unwrap_or(0).to_string(),
                "scy": srv.method.as_deref().unwrap_or("auto"),
                "net": transport_str(&srv.transport),
                "type": srv.kcp_header_type.as_deref().unwrap_or("none"),
                "host": srv.host.as_deref().unwrap_or(""),
                "path": srv.path.as_deref().or(srv.grpc_service_name.as_deref()).unwrap_or(""),
                "tls": if srv.security == SecurityType::Tls { "tls" } else { "" },
                "sni": srv.sni.as_deref().unwrap_or(""),
                "alpn": srv.alpn.join(","),
                "fp": srv.fingerprint.as_deref().unwrap_or(""),
                "allowInsecure": srv.allow_insecure,
            });
            format!("vmess://{}", B64.encode(obj.to_string()))
        }
        Protocol::Trojan => {
            let pw = pct_encode(srv.password.as_deref().unwrap_or(""));
            let mut params = vec![
                format!("security={}", security_str(&srv.security)),
                format!("type={}", transport_str(&srv.transport)),
            ];
            if let Some(sni) = srv.sni.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("sni={}", pct_encode(sni)));
            }
            if let Some(fp) = srv.fingerprint.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("fp={}", pct_encode(fp)));
            }
            if !srv.alpn.is_empty() {
                params.push(format!("alpn={}", pct_encode(&srv.alpn.join(","))));
            }
            if srv.allow_insecure {
                params.push("allowInsecure=1".to_string());
            }
            if let Some(p) = srv.path.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("path={}", pct_encode(p)));
            }
            if let Some(h) = srv.host.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("host={}", pct_encode(h)));
            }
            if let Some(g) = srv.grpc_service_name.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("serviceName={}", pct_encode(g)));
            }
            format!("trojan://{pw}@{host}:{}?{}#{frag}", srv.port, params.join("&"))
        }
        Protocol::Shadowsocks => {
            let userinfo = B64.encode(format!(
                "{}:{}",
                srv.method.as_deref().unwrap_or("aes-256-gcm"),
                srv.password.as_deref().unwrap_or("")
            ));
            format!("ss://{userinfo}@{host}:{}#{frag}", srv.port)
        }
        Protocol::Socks5 => {
            let auth = match (srv.username.as_deref(), srv.password.as_deref()) {
                (Some(u), Some(p)) if !u.is_empty() => format!("{}:{}@", pct_encode(u), pct_encode(p)),
                (Some(u), None) if !u.is_empty() => format!("{}@", pct_encode(u)),
                _ => String::new(),
            };
            format!("socks5://{auth}{host}:{}#{frag}", srv.port)
        }
        Protocol::Http | Protocol::Https => {
            let scheme = if srv.protocol == Protocol::Https { "https" } else { "http" };
            let auth = match (srv.username.as_deref(), srv.password.as_deref()) {
                (Some(u), Some(p)) if !u.is_empty() => format!("{}:{}@", pct_encode(u), pct_encode(p)),
                (Some(u), None) if !u.is_empty() => format!("{}@", pct_encode(u)),
                _ => String::new(),
            };
            let mut query = Vec::new();
            if let Some(sni) = srv.sni.as_deref().filter(|s| !s.is_empty()) {
                query.push(format!("sni={}", pct_encode(sni)));
            }
            if srv.allow_insecure {
                query.push("insecure=1".to_string());
            }
            let qs = if query.is_empty() { String::new() } else { format!("?{}", query.join("&")) };
            format!("{scheme}://{auth}{host}:{}{qs}#{frag}", srv.port)
        }
        Protocol::Hysteria2 => {
            let pw = pct_encode(srv.password.as_deref().unwrap_or(""));
            let mut params = Vec::new();
            if let Some(sni) = srv.sni.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("sni={}", pct_encode(sni)));
            }
            if srv.allow_insecure {
                params.push("insecure=1".to_string());
            }
            if let Some(obfs) = srv.hy2_obfs.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("obfs={}", pct_encode(obfs)));
            }
            if let Some(opw) = srv.hy2_obfs_password.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("obfs-password={}", pct_encode(opw)));
            }
            let qs = if params.is_empty() { String::new() } else { format!("?{}", params.join("&")) };
            format!("hysteria2://{pw}@{host}:{}{qs}#{frag}", srv.port)
        }
        Protocol::Tuic => {
            let uuid = pct_encode(srv.uuid.as_deref().unwrap_or(""));
            let pw = pct_encode(srv.password.as_deref().unwrap_or(""));
            let mut params = Vec::new();
            if let Some(sni) = srv.sni.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("sni={}", pct_encode(sni)));
            }
            if !srv.alpn.is_empty() {
                params.push(format!("alpn={}", pct_encode(&srv.alpn.join(","))));
            }
            if let Some(cc) = srv.tuic_congestion.as_deref() {
                params.push(format!("congestion_control={cc}"));
            }
            if let Some(udp) = srv.tuic_udp_relay_mode.as_deref() {
                params.push(format!("udp_relay_mode={udp}"));
            }
            if srv.allow_insecure {
                params.push("allow_insecure=1".to_string());
            }
            let qs = if params.is_empty() { String::new() } else { format!("?{}", params.join("&")) };
            format!("tuic://{uuid}:{pw}@{host}:{}{qs}#{frag}", srv.port)
        }
        Protocol::WireGuard => {
            let pk = pct_encode(srv.wg_private_key.as_deref().unwrap_or(""));
            let mut params = Vec::new();
            if let Some(pubk) = srv.wg_public_key.as_deref() {
                params.push(format!("publickey={}", pct_encode(pubk)));
            }
            if let Some(psk) = srv.wg_preshared_key.as_deref().filter(|s| !s.is_empty()) {
                params.push(format!("presharedkey={}", pct_encode(psk)));
            }
            if !srv.wg_local_address.is_empty() {
                params.push(format!("address={}", pct_encode(&srv.wg_local_address.join(","))));
            }
            if let Some(mtu) = srv.wg_mtu {
                params.push(format!("mtu={mtu}"));
            }
            format!("wireguard://{pk}@{host}:{}?{}#{frag}", srv.port, params.join("&"))
        }
        Protocol::Ssh => {
            let user = pct_encode(srv.username.as_deref().unwrap_or("root"));
            let auth = match srv.password.as_deref().filter(|s| !s.is_empty()) {
                Some(p) => format!("{user}:{}", pct_encode(p)),
                None => user,
            };
            format!("ssh://{auth}@{host}:{}#{frag}", srv.port)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocols::parser::parse_import_text;

    #[test]
    fn test_raw_and_country_labeled_copy_preserve_protocol_fields() {
        let mut srv = ServerConfig::default();
        srv.name = "FM-NZR".to_string();
        srv.protocol = Protocol::Vless;
        srv.address = "example.com".to_string();
        srv.port = 443;
        srv.uuid = Some("11111111-2222-3333-4444-555555555555".to_string());
        srv.security = SecurityType::Tls;
        srv.transport = TransportType::Ws;
        srv.sni = Some("cdn.example.com".to_string());
        srv.path = Some("/ws".to_string());
        srv.country_code = Some("US".to_string());
        srv.country_name = Some("United States".to_string());
        srv.city = Some("New York".to_string());

        let raw = server_to_uri(&srv);
        let labeled = server_to_labeled_uri(&srv);

        // Protocol portion before '#' MUST be byte-for-byte identical
        assert_eq!(raw.split('#').next(), labeled.split('#').next());
        assert!(labeled.contains("#"));

        // Labeled URI must cleanly re-import with exact UUID, host, port, SNI, path preserved
        let parsed = parse_import_text(&labeled, "Test");
        assert_eq!(parsed.servers.len(), 1);
        let p = &parsed.servers[0];
        assert_eq!(p.uuid.as_deref(), Some("11111111-2222-3333-4444-555555555555"));
        assert_eq!(p.address, "example.com");
        assert_eq!(p.port, 443);
        assert_eq!(p.sni.as_deref(), Some("cdn.example.com"));
        assert_eq!(p.path.as_deref(), Some("/ws"));
        assert!(p.name.contains("United States"));
        assert!(p.name.contains("FM-NZR"));
    }

    #[test]
    fn test_wireguard_labeled_copy_preserves_raw_uri() {
        let mut srv = ServerConfig::default();
        srv.name = "WG-DE".to_string();
        srv.protocol = Protocol::WireGuard;
        srv.address = "1.2.3.4".to_string();
        srv.port = 51820;
        srv.wg_private_key = Some("cHJpdmF0ZWtleTEyMzQ1Njc4OTAxMjM0NTY3ODkwMTI=".to_string());
        srv.wg_public_key = Some("cHVibGlja2V5MTIzNDU2Nzg5MDEyMzQ1Njc4OTAxMjM=".to_string());
        srv.country_code = Some("DE".to_string());
        srv.country_name = Some("Germany".to_string());

        let raw = server_to_uri(&srv);
        let labeled = server_to_labeled_uri(&srv);
        assert!(labeled.starts_with("# "));
        assert!(labeled.contains("Germany"));
        assert!(labeled.ends_with(&raw));
    }
}
