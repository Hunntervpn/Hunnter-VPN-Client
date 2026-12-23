use crate::models::{ImportResult, Protocol, SecurityType, ServerConfig, TransportType};
use base64::{engine::general_purpose, Engine};
use serde_json::Value;
use std::collections::HashMap;
use url::Url;

pub fn decode_base64_flexible(input: &str) -> Option<String> {
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.is_empty() {
        return None;
    }
    let standard_padded = match cleaned.len() % 4 {
        2 => format!("{cleaned}=="),
        3 => format!("{cleaned}="),
        _ => cleaned.clone(),
    };
    let bytes = general_purpose::STANDARD
        .decode(&standard_padded)
        .or_else(|_| general_purpose::URL_SAFE.decode(&standard_padded))
        .or_else(|_| general_purpose::URL_SAFE_NO_PAD.decode(&cleaned))
        .or_else(|_| general_purpose::STANDARD_NO_PAD.decode(&cleaned))
        .ok()?;
    String::from_utf8(bytes).ok()
}

fn percent_decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h1), Some(h2)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h1 << 4) | h2);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn parse_query_map(url: &Url) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for (k, v) in url.query_pairs() {
        map.insert(k.to_lowercase(), v.to_string());
    }
    map
}

fn map_transport(s: &str) -> TransportType {
    match s.to_lowercase().as_str() {
        "ws" | "websocket" => TransportType::Ws,
        "grpc" => TransportType::Grpc,
        "h2" | "http" | "http2" => TransportType::H2,
        "quic" => TransportType::Quic,
        "xhttp" | "splithttp" => TransportType::Xhttp,
        "httpupgrade" => TransportType::HttpUpgrade,
        "kcp" | "mkcp" => TransportType::Mkcp,
        _ => TransportType::Tcp,
    }
}

fn map_security(s: &str) -> SecurityType {
    match s.to_lowercase().as_str() {
        "tls" | "xtls" => SecurityType::Tls,
        "reality" => SecurityType::Reality,
        _ => SecurityType::None,
    }
}

/// Parses arbitrary text input: single URI, multi-line URI list, Base64 subscription blob,
/// sing-box JSON, Xray JSON, Clash YAML, or WireGuard `.conf` INI.
pub fn parse_import_text(raw: &str, default_group: &str) -> ImportResult {
    let trimmed = raw.trim().trim_start_matches('\u{feff}');
    let mut servers = Vec::new();
    let mut warnings = Vec::new();

    if trimmed.is_empty() {
        warnings.push("Input is empty.".to_string());
        return ImportResult { servers, warnings };
    }

    // 1. WireGuard INI (.conf)
    if trimmed.contains("[Interface]") && trimmed.contains("[Peer]") {
        match parse_wireguard_conf(trimmed, default_group) {
            Ok(mut srv) => {
                // Store untouched WireGuard .conf (strip only a leading Hunnter comment line if re-imported from labeled export)
                let cleaned_wg: String = trimmed
                    .lines()
                    .skip_while(|line| line.trim().starts_with('#') || line.trim().is_empty())
                    .collect::<Vec<_>>()
                    .join("\n");
                srv.raw_config = Some(if cleaned_wg.is_empty() {
                    trimmed.to_string()
                } else {
                    cleaned_wg
                });
                servers.push(srv);
            }
            Err(e) => warnings.push(e),
        }
        return ImportResult { servers, warnings };
    }

    // 2. JSON (sing-box or Xray-core or Hunnter export)
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
            let (parsed, mut w) = parse_json_config(&val, default_group);
            servers.extend(parsed);
            warnings.append(&mut w);
            if !servers.is_empty() || !warnings.is_empty() {
                return ImportResult { servers, warnings };
            }
        }
    }

    // 3. Clash YAML
    if trimmed.contains("proxies:") {
        if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(trimmed) {
            let (parsed, mut w) = parse_clash_yaml(&val, default_group);
            servers.extend(parsed);
            warnings.append(&mut w);
            if !servers.is_empty() {
                return ImportResult { servers, warnings };
            }
        }
    }

    // 4. Plain URI lines OR Base64-encoded URI lines
    let has_scheme = [
        "vless://",
        "vmess://",
        "trojan://",
        "ss://",
        "socks://",
        "socks5://",
        "http://",
        "https://",
        "hysteria2://",
        "hy2://",
        "tuic://",
        "wireguard://",
        "wg://",
        "ssh://",
    ]
    .iter()
    .any(|p| trimmed.contains(p));

    let text_to_scan = if !has_scheme {
        if let Some(decoded) = decode_base64_flexible(trimmed) {
            decoded
        } else {
            trimmed.to_string()
        }
    } else {
        trimmed.to_string()
    };

    for (idx, line) in text_to_scan.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with("//") {
            continue;
        }
        match parse_single_uri(l, default_group) {
            Ok(srv) => servers.push(srv),
            Err(e) => warnings.push(format!("Line {}: {e}", idx + 1)),
        }
    }

    if servers.is_empty() && warnings.is_empty() {
        warnings.push("No supported VPN server configurations found in input.".to_string());
    }

    ImportResult { servers, warnings }
}

pub fn parse_single_uri(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let trimmed = uri.trim();
    let lower = trimmed.to_lowercase();
    let mut parsed = if lower.starts_with("vless://") {
        parse_vless(trimmed, group)
    } else if lower.starts_with("vmess://") {
        parse_vmess(trimmed, group)
    } else if lower.starts_with("trojan://") {
        parse_trojan(trimmed, group)
    } else if lower.starts_with("ss://") {
        parse_shadowsocks(trimmed, group)
    } else if lower.starts_with("socks5://") || lower.starts_with("socks://") {
        parse_socks5(trimmed, group)
    } else if lower.starts_with("https://") {
        parse_http_proxy(trimmed, group, true)
    } else if lower.starts_with("http://") {
        parse_http_proxy(trimmed, group, false)
    } else if lower.starts_with("hysteria2://") || lower.starts_with("hy2://") {
        parse_hysteria2(trimmed, group)
    } else if lower.starts_with("tuic://") {
        parse_tuic(trimmed, group)
    } else if lower.starts_with("wireguard://") || lower.starts_with("wg://") {
        parse_wireguard_uri(trimmed, group)
    } else if lower.starts_with("ssh://") {
        parse_ssh(trimmed, group)
    } else {
        Err("Unsupported protocol URI scheme".to_string())
    }?;
    parsed.raw_config = Some(trimmed.to_string());
    Ok(parsed)
}

fn extract_name(url: &Url, fallback: &str) -> String {
    url.fragment()
        .map(percent_decode)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn parse_vless(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let url = Url::parse(uri).map_err(|e| format!("Invalid VLESS URI: {e}"))?;
    let host = url
        .host_str()
        .ok_or_else(|| "VLESS missing host".to_string())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let port = url.port().unwrap_or(443);
    let uuid = percent_decode(url.username());
    if uuid.is_empty() {
        return Err("VLESS missing UUID".to_string());
    }
    let q = parse_query_map(&url);
    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::Vless;
    srv.name = extract_name(&url, &format!("VLESS {host}"));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = port;
    srv.uuid = Some(uuid);
    srv.encryption = Some(q.get("encryption").cloned().unwrap_or_else(|| "none".to_string()));
    srv.flow = q.get("flow").filter(|v| !v.is_empty()).cloned();
    srv.security = map_security(q.get("security").map(|s| s.as_str()).unwrap_or("none"));
    srv.transport = map_transport(q.get("type").map(|s| s.as_str()).unwrap_or("tcp"));
    srv.sni = q.get("sni").or_else(|| q.get("servername")).cloned();
    srv.fingerprint = q.get("fp").cloned();
    srv.alpn = q
        .get("alpn")
        .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
        .unwrap_or_default();
    srv.allow_insecure = matches!(
        q.get("allowinsecure").or_else(|| q.get("insecure")).map(|s| s.as_str()),
        Some("1" | "true")
    );
    srv.reality_public_key = q.get("pbk").cloned();
    srv.reality_short_id = q.get("sid").cloned();
    srv.reality_spider_x = q.get("spx").cloned();
    srv.path = q.get("path").cloned();
    srv.host = q.get("host").cloned();
    srv.grpc_service_name = q.get("servicename").cloned();
    srv.xhttp_mode = q.get("mode").cloned();
    srv.kcp_header_type = q.get("headertype").cloned();
    srv.kcp_seed = q.get("seed").cloned();
    Ok(srv)
}

fn parse_vmess(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let body = uri
        .trim()
        .strip_prefix("vmess://")
        .or_else(|| uri.trim().strip_prefix("VMESS://"))
        .ok_or_else(|| "Invalid VMess prefix".to_string())?;

    // Try classic v2rayN base64 JSON format first
    if let Some(decoded) = decode_base64_flexible(body) {
        if let Ok(v) = serde_json::from_str::<Value>(&decoded) {
            let address = v["add"]
                .as_str()
                .ok_or_else(|| "VMess missing server address (add)".to_string())?
                .to_string();
            let port = v["port"]
                .as_u64()
                .or_else(|| v["port"].as_str().and_then(|s| s.parse::<u64>().ok()))
                .ok_or_else(|| "VMess missing valid port".to_string())? as u16;
            let uuid = v["id"]
                .as_str()
                .ok_or_else(|| "VMess missing UUID (id)".to_string())?
                .to_string();
            let aid = v["aid"]
                .as_u64()
                .or_else(|| v["aid"].as_str().and_then(|s| s.parse::<u64>().ok()))
                .unwrap_or(0) as u16;
            let ps = v["ps"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("VMess {address}"));
            let net = v["net"].as_str().unwrap_or("tcp");
            let tls = v["tls"].as_str().unwrap_or("");
            let mut srv = ServerConfig::default();
            srv.protocol = Protocol::Vmess;
            srv.name = ps;
            srv.group = group.to_string();
            srv.address = address;
            srv.port = port;
            srv.uuid = Some(uuid);
            srv.alter_id = Some(aid);
            srv.method = Some(v["scy"].as_str().unwrap_or("auto").to_string());
            srv.transport = map_transport(net);
            srv.security = if tls.eq_ignore_ascii_case("tls") {
                SecurityType::Tls
            } else {
                SecurityType::None
            };
            srv.sni = v["sni"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or_else(|| v["host"].as_str().filter(|s| !s.is_empty()))
                .map(|s| s.to_string());
            srv.host = v["host"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string());
            srv.path = v["path"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string());
            if srv.transport == TransportType::Grpc {
                srv.grpc_service_name = srv.path.clone();
            }
            if srv.transport == TransportType::Mkcp {
                srv.kcp_header_type = v["type"].as_str().map(|s| s.to_string());
                srv.kcp_seed = v["path"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string());
            }
            srv.fingerprint = v["fp"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string());
            if let Some(alpn) = v["alpn"].as_str().filter(|s| !s.is_empty()) {
                srv.alpn = alpn.split(',').map(|x| x.trim().to_string()).collect();
            }
            srv.allow_insecure = v["allowInsecure"].as_bool().unwrap_or(false);
            return Ok(srv);
        }
    }

    // Fallback: standard URL-style vmess://uuid@host:port?params#name
    let url = Url::parse(uri).map_err(|e| format!("Invalid VMess URI: {e}"))?;
    let host = url
        .host_str()
        .ok_or_else(|| "VMess missing host".to_string())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let q = parse_query_map(&url);
    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::Vmess;
    srv.name = extract_name(&url, &format!("VMess {host}"));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = url.port().unwrap_or(443);
    srv.uuid = Some(percent_decode(url.username()));
    srv.alter_id = q.get("aid").and_then(|s| s.parse().ok()).or(Some(0));
    srv.method = Some(q.get("encryption").or_else(|| q.get("scy")).cloned().unwrap_or_else(|| "auto".to_string()));
    srv.transport = map_transport(q.get("type").map(|s| s.as_str()).unwrap_or("tcp"));
    srv.security = map_security(q.get("security").map(|s| s.as_str()).unwrap_or("none"));
    srv.sni = q.get("sni").cloned();
    srv.path = q.get("path").cloned();
    srv.host = q.get("host").cloned();
    srv.grpc_service_name = q.get("servicename").cloned();
    Ok(srv)
}

fn parse_trojan(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let url = Url::parse(uri).map_err(|e| format!("Invalid Trojan URI: {e}"))?;
    let host = url
        .host_str()
        .ok_or_else(|| "Trojan missing host".to_string())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let password = percent_decode(url.username());
    if password.is_empty() {
        return Err("Trojan missing password".to_string());
    }
    let q = parse_query_map(&url);
    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::Trojan;
    srv.name = extract_name(&url, &format!("Trojan {host}"));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = url.port().unwrap_or(443);
    srv.password = Some(password);
    srv.security = map_security(q.get("security").map(|s| s.as_str()).unwrap_or("tls"));
    srv.transport = map_transport(q.get("type").map(|s| s.as_str()).unwrap_or("tcp"));
    srv.sni = q.get("sni").or_else(|| q.get("peer")).cloned();
    srv.fingerprint = q.get("fp").cloned();
    srv.alpn = q
        .get("alpn")
        .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
        .unwrap_or_default();
    srv.allow_insecure = matches!(
        q.get("allowinsecure").or_else(|| q.get("insecure")).map(|s| s.as_str()),
        Some("1" | "true")
    );
    srv.reality_public_key = q.get("pbk").cloned();
    srv.reality_short_id = q.get("sid").cloned();
    srv.path = q.get("path").cloned();
    srv.host = q.get("host").cloned();
    srv.grpc_service_name = q.get("servicename").cloned();
    srv.xhttp_mode = q.get("mode").cloned();
    Ok(srv)
}

fn parse_shadowsocks(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let without_scheme = uri
        .trim()
        .strip_prefix("ss://")
        .or_else(|| uri.trim().strip_prefix("SS://"))
        .ok_or_else(|| "Invalid Shadowsocks prefix".to_string())?;

    let (main_part, fragment) = match without_scheme.split_once('#') {
        Some((m, f)) => (m, Some(percent_decode(f))),
        None => (without_scheme, None),
    };
    let main_no_query = main_part.split_once('?').map(|(a, _)| a).unwrap_or(main_part);

    let (method, password, host, port) = if let Some((userinfo, hostport)) = main_no_query.split_once('@') {
        let (m, p) = if userinfo.contains(':') {
            let (a, b) = userinfo.split_once(':').unwrap();
            (percent_decode(a), percent_decode(b))
        } else {
            let decoded = decode_base64_flexible(userinfo)
                .ok_or_else(|| "Invalid Shadowsocks base64 userinfo".to_string())?;
            let (a, b) = decoded
                .split_once(':')
                .ok_or_else(|| "Invalid Shadowsocks method:password".to_string())?;
            (a.to_string(), b.to_string())
        };
        let (h, po) = split_host_port(hostport)?;
        (m, p, h, po)
    } else {
        // Legacy full base64: ss://base64(method:password@host:port)
        let decoded = decode_base64_flexible(main_no_query)
            .ok_or_else(|| "Invalid legacy Shadowsocks base64 URI".to_string())?;
        let (mp, hp) = decoded
            .rsplit_once('@')
            .ok_or_else(|| "Invalid Shadowsocks decoded body".to_string())?;
        let (m, p) = mp
            .split_once(':')
            .ok_or_else(|| "Invalid Shadowsocks method:password".to_string())?;
        let (h, po) = split_host_port(hp)?;
        (m.to_string(), p.to_string(), h, po)
    };

    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::Shadowsocks;
    srv.name = fragment
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("SS {host}"));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = port;
    srv.method = Some(method);
    srv.password = Some(password);
    srv.security = SecurityType::None;
    srv.transport = TransportType::Tcp;
    Ok(srv)
}

fn split_host_port(hostport: &str) -> Result<(String, u16), String> {
    let cleaned = hostport.trim().trim_end_matches('/');
    if cleaned.starts_with('[') {
        let end = cleaned
            .find(']')
            .ok_or_else(|| "Malformed IPv6 host".to_string())?;
        let host = cleaned[1..end].to_string();
        let port_str = cleaned[end + 1..]
            .strip_prefix(':')
            .ok_or_else(|| "Missing port".to_string())?;
        let port = port_str
            .parse::<u16>()
            .map_err(|_| "Invalid port number".to_string())?;
        Ok((host, port))
    } else {
        let (h, p) = cleaned
            .rsplit_once(':')
            .ok_or_else(|| "Missing host:port separator".to_string())?;
        let port = p
            .parse::<u16>()
            .map_err(|_| "Invalid port number".to_string())?;
        Ok((h.to_string(), port))
    }
}

fn parse_socks5(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let normalized = if uri.to_lowercase().starts_with("socks://") {
        format!("socks5://{}", &uri[8..])
    } else {
        uri.to_string()
    };
    let url = Url::parse(&normalized).map_err(|e| format!("Invalid SOCKS5 URI: {e}"))?;
    let host = url
        .host_str()
        .ok_or_else(|| "SOCKS5 missing host".to_string())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::Socks5;
    srv.name = extract_name(&url, &format!("SOCKS5 {host}"));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = url.port().unwrap_or(1080);
    if !url.username().is_empty() {
        if url.password().is_none() {
            if let Some(dec) = decode_base64_flexible(url.username()) {
                if let Some((u, p)) = dec.split_once(':') {
                    srv.username = Some(u.to_string());
                    srv.password = Some(p.to_string());
                } else {
                    srv.username = Some(percent_decode(url.username()));
                }
            } else {
                srv.username = Some(percent_decode(url.username()));
            }
        } else {
            srv.username = Some(percent_decode(url.username()));
            srv.password = url.password().map(percent_decode);
        }
    }
    srv.security = SecurityType::None;
    srv.transport = TransportType::Tcp;
    Ok(srv)
}

fn parse_http_proxy(uri: &str, group: &str, is_https: bool) -> Result<ServerConfig, String> {
    let url = Url::parse(uri).map_err(|e| format!("Invalid HTTP(S) proxy URI: {e}"))?;
    let host = url
        .host_str()
        .ok_or_else(|| "Proxy missing host".to_string())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let q = parse_query_map(&url);
    let mut srv = ServerConfig::default();
    srv.protocol = if is_https { Protocol::Https } else { Protocol::Http };
    srv.name = extract_name(&url, &format!("{} {host}", if is_https { "HTTPS" } else { "HTTP" }));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = url.port().unwrap_or(if is_https { 443 } else { 8080 });
    if !url.username().is_empty() {
        srv.username = Some(percent_decode(url.username()));
    }
    srv.password = url.password().map(percent_decode);
    srv.security = if is_https { SecurityType::Tls } else { SecurityType::None };
    srv.sni = q.get("sni").cloned();
    srv.allow_insecure = matches!(
        q.get("insecure").or_else(|| q.get("allowinsecure")).map(|s| s.as_str()),
        Some("1" | "true")
    );
    srv.transport = TransportType::Tcp;
    Ok(srv)
}

fn parse_hysteria2(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let normalized = if uri.to_lowercase().starts_with("hy2://") {
        format!("hysteria2://{}", &uri[6..])
    } else {
        uri.to_string()
    };
    let url = Url::parse(&normalized).map_err(|e| format!("Invalid Hysteria2 URI: {e}"))?;
    let host = url
        .host_str()
        .ok_or_else(|| "Hysteria2 missing host".to_string())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let password = if let Some(pw) = url.password() {
        format!("{}:{}", percent_decode(url.username()), percent_decode(pw))
    } else {
        percent_decode(url.username())
    };
    if password.is_empty() {
        return Err("Hysteria2 missing auth password".to_string());
    }
    let q = parse_query_map(&url);
    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::Hysteria2;
    srv.name = extract_name(&url, &format!("Hysteria2 {host}"));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = url.port().unwrap_or(443);
    srv.password = Some(password);
    srv.security = SecurityType::Tls;
    srv.transport = TransportType::Quic;
    srv.sni = q.get("sni").cloned();
    srv.allow_insecure = matches!(
        q.get("insecure").or_else(|| q.get("allowinsecure")).map(|s| s.as_str()),
        Some("1" | "true")
    );
    srv.hy2_obfs = q.get("obfs").filter(|s| !s.is_empty()).cloned();
    srv.hy2_obfs_password = q.get("obfs-password").cloned();
    srv.hy2_up_mbps = q.get("upmbps").or_else(|| q.get("up")).and_then(|s| s.parse().ok());
    srv.hy2_down_mbps = q.get("downmbps").or_else(|| q.get("down")).and_then(|s| s.parse().ok());
    srv.hy2_ports = q.get("mport").or_else(|| q.get("ports")).cloned();
    Ok(srv)
}

fn parse_tuic(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let url = Url::parse(uri).map_err(|e| format!("Invalid TUIC URI: {e}"))?;
    let host = url
        .host_str()
        .ok_or_else(|| "TUIC missing host".to_string())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let uuid = percent_decode(url.username());
    if uuid.is_empty() {
        return Err("TUIC missing UUID".to_string());
    }
    let q = parse_query_map(&url);
    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::Tuic;
    srv.name = extract_name(&url, &format!("TUIC {host}"));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = url.port().unwrap_or(443);
    srv.uuid = Some(uuid);
    srv.password = url.password().map(percent_decode);
    srv.security = SecurityType::Tls;
    srv.transport = TransportType::Quic;
    srv.sni = q.get("sni").cloned();
    srv.alpn = q
        .get("alpn")
        .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
        .unwrap_or_else(|| vec!["h3".to_string()]);
    srv.allow_insecure = matches!(
        q.get("allow_insecure").or_else(|| q.get("insecure")).map(|s| s.as_str()),
        Some("1" | "true")
    );
    srv.tuic_congestion = q
        .get("congestion_control")
        .cloned()
        .or_else(|| Some("bbr".to_string()));
    srv.tuic_udp_relay_mode = q
        .get("udp_relay_mode")
        .cloned()
        .or_else(|| Some("native".to_string()));
    Ok(srv)
}

fn parse_wireguard_uri(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let normalized = if uri.to_lowercase().starts_with("wg://") {
        format!("wireguard://{}", &uri[5..])
    } else {
        uri.to_string()
    };
    let url = Url::parse(&normalized).map_err(|e| format!("Invalid WireGuard URI: {e}"))?;
    let host = url
        .host_str()
        .ok_or_else(|| "WireGuard missing endpoint host".to_string())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let q = parse_query_map(&url);
    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::WireGuard;
    srv.name = extract_name(&url, &format!("WireGuard {host}"));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = url.port().unwrap_or(51820);
    srv.wg_private_key = Some(percent_decode(url.username()).replace(' ', "+"));
    srv.wg_public_key = q
        .get("publickey")
        .or_else(|| q.get("peerpublickey"))
        .map(|s| s.replace(' ', "+"));
    srv.wg_preshared_key = q.get("presharedkey").map(|s| s.replace(' ', "+"));
    srv.wg_local_address = q
        .get("address")
        .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
        .unwrap_or_else(|| vec!["10.0.0.2/32".to_string()]);
    srv.wg_reserved = q
        .get("reserved")
        .map(|s| s.split(',').filter_map(|x| x.trim().parse::<u8>().ok()).collect())
        .unwrap_or_default();
    srv.wg_mtu = q.get("mtu").and_then(|s| s.parse().ok()).or(Some(1280));
    srv.security = SecurityType::None;
    srv.transport = TransportType::Tcp;
    Ok(srv)
}

fn parse_wireguard_conf(conf: &str, group: &str) -> Result<ServerConfig, String> {
    let mut section = "";
    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::WireGuard;
    srv.group = group.to_string();
    srv.security = SecurityType::None;
    srv.transport = TransportType::Tcp;

    for raw_line in conf.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = &line[1..line.len() - 1];
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_lowercase();
            let val = v.trim();
            match (section.to_lowercase().as_str(), key.as_str()) {
                ("interface", "privatekey") => srv.wg_private_key = Some(val.to_string()),
                ("interface", "address") => {
                    srv.wg_local_address = val
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
                ("interface", "mtu") => srv.wg_mtu = val.parse().ok(),
                ("peer", "publickey") => srv.wg_public_key = Some(val.to_string()),
                ("peer", "presharedkey") => srv.wg_preshared_key = Some(val.to_string()),
                ("peer", "endpoint") => {
                    let (h, p) = split_host_port(val)?;
                    srv.address = h;
                    srv.port = p;
                }
                _ => {}
            }
        }
    }
    if srv.address.is_empty() {
        return Err("WireGuard .conf missing [Peer] Endpoint".to_string());
    }
    srv.name = format!("WireGuard {}", srv.address);
    crate::protocols::validate_server(&srv)?;
    Ok(srv)
}

fn parse_ssh(uri: &str, group: &str) -> Result<ServerConfig, String> {
    let url = Url::parse(uri).map_err(|e| format!("Invalid SSH URI: {e}"))?;
    let host = url
        .host_str()
        .ok_or_else(|| "SSH missing host".to_string())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let q = parse_query_map(&url);
    let mut srv = ServerConfig::default();
    srv.protocol = Protocol::Ssh;
    srv.name = extract_name(&url, &format!("SSH {host}"));
    srv.group = group.to_string();
    srv.address = host;
    srv.port = url.port().unwrap_or(22);
    srv.username = Some(percent_decode(url.username()));
    srv.password = url.password().map(percent_decode);
    srv.ssh_private_key = q.get("private_key").or_else(|| q.get("key")).cloned();
    srv.ssh_passphrase = q.get("passphrase").cloned();
    if let Some(hk) = q.get("host_key") {
        srv.ssh_host_key = vec![hk.clone()];
    }
    srv.security = SecurityType::None;
    srv.transport = TransportType::Tcp;
    Ok(srv)
}

fn parse_json_config(val: &Value, group: &str) -> (Vec<ServerConfig>, Vec<String>) {
    let mut servers = Vec::new();
    let mut warnings = Vec::new();

    // Direct array of ServerConfig (Hunnter export)
    if let Some(arr) = val.as_array() {
        for item in arr {
            if let Ok(mut srv) = serde_json::from_value::<ServerConfig>(item.clone()) {
                srv.id = uuid::Uuid::new_v4().to_string();
                if srv.group.is_empty() {
                    srv.group = group.to_string();
                }
                servers.push(srv);
            }
        }
        if !servers.is_empty() {
            return (servers, warnings);
        }
    }

    // Single ServerConfig object
    if val.get("protocol").is_some() && val.get("address").is_some() {
        if let Ok(mut srv) = serde_json::from_value::<ServerConfig>(val.clone()) {
            srv.id = uuid::Uuid::new_v4().to_string();
            servers.push(srv);
            return (servers, warnings);
        }
    }

    // sing-box endpoints (WireGuard 1.14)
    if let Some(endpoints) = val.get("endpoints").and_then(|v| v.as_array()) {
        for ep in endpoints {
            if ep["type"].as_str() == Some("wireguard") {
                if let Some(peers) = ep["peers"].as_array() {
                    if let Some(peer) = peers.first() {
                        let mut srv = ServerConfig::default();
                        srv.protocol = Protocol::WireGuard;
                        srv.name = ep["tag"].as_str().unwrap_or("WireGuard").to_string();
                        srv.group = group.to_string();
                        srv.address = peer["address"].as_str().unwrap_or("").to_string();
                        srv.port = peer["port"].as_u64().unwrap_or(51820) as u16;
                        srv.wg_private_key = ep["private_key"].as_str().map(|s| s.to_string());
                        srv.wg_public_key = peer["public_key"].as_str().map(|s| s.to_string());
                        srv.wg_preshared_key = peer["pre_shared_key"].as_str().map(|s| s.to_string());
                        srv.wg_local_address = ep["address"]
                            .as_array()
                            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                            .unwrap_or_default();
                        if !srv.address.is_empty() {
                            servers.push(srv);
                        }
                    }
                }
            }
        }
    }

    // sing-box or Xray outbounds
    if let Some(outbounds) = val.get("outbounds").and_then(|v| v.as_array()) {
        for ob in outbounds {
            // sing-box format uses "type", Xray uses "protocol"
            if let Some(ob_type) = ob.get("type").and_then(|v| v.as_str()) {
                if matches!(ob_type, "direct" | "block" | "dns" | "selector" | "urltest") {
                    continue;
                }
                match parse_singbox_outbound(ob, group) {
                    Ok(srv) => servers.push(srv),
                    Err(e) => warnings.push(e),
                }
            } else if let Some(proto) = ob.get("protocol").and_then(|v| v.as_str()) {
                if matches!(proto, "freedom" | "blackhole" | "dns") {
                    continue;
                }
                match parse_xray_outbound(ob, group) {
                    Ok(srv) => servers.push(srv),
                    Err(e) => warnings.push(e),
                }
            }
        }
    }

    (servers, warnings)
}

fn parse_singbox_outbound(ob: &Value, group: &str) -> Result<ServerConfig, String> {
    let ob_type = ob["type"].as_str().unwrap_or("");
    let tag = ob["tag"].as_str().unwrap_or("Imported").to_string();
    let server = ob["server"].as_str().unwrap_or("").to_string();
    let port = ob["server_port"].as_u64().unwrap_or(443) as u16;
    if server.is_empty() {
        return Err(format!("sing-box outbound '{tag}' missing server"));
    }
    let mut srv = ServerConfig::default();
    srv.name = tag;
    srv.group = group.to_string();
    srv.address = server;
    srv.port = port;
    srv.security = SecurityType::None;
    srv.transport = TransportType::Tcp;

    match ob_type {
        "vless" => {
            srv.protocol = Protocol::Vless;
            srv.uuid = ob["uuid"].as_str().map(|s| s.to_string());
            srv.flow = ob["flow"].as_str().map(|s| s.to_string());
        }
        "vmess" => {
            srv.protocol = Protocol::Vmess;
            srv.uuid = ob["uuid"].as_str().map(|s| s.to_string());
            srv.alter_id = ob["alter_id"].as_u64().map(|v| v as u16);
            srv.method = ob["security"].as_str().map(|s| s.to_string());
        }
        "trojan" => {
            srv.protocol = Protocol::Trojan;
            srv.password = ob["password"].as_str().map(|s| s.to_string());
        }
        "shadowsocks" => {
            srv.protocol = Protocol::Shadowsocks;
            srv.method = ob["method"].as_str().map(|s| s.to_string());
            srv.password = ob["password"].as_str().map(|s| s.to_string());
        }
        "socks" => {
            srv.protocol = Protocol::Socks5;
            srv.username = ob["username"].as_str().map(|s| s.to_string());
            srv.password = ob["password"].as_str().map(|s| s.to_string());
        }
        "http" => {
            let tls_on = ob["tls"]["enabled"].as_bool().unwrap_or(false);
            srv.protocol = if tls_on { Protocol::Https } else { Protocol::Http };
            srv.username = ob["username"].as_str().map(|s| s.to_string());
            srv.password = ob["password"].as_str().map(|s| s.to_string());
        }
        "hysteria2" => {
            srv.protocol = Protocol::Hysteria2;
            srv.password = ob["password"].as_str().map(|s| s.to_string());
            srv.transport = TransportType::Quic;
            srv.security = SecurityType::Tls;
            srv.hy2_obfs = ob["obfs"]["type"].as_str().map(|s| s.to_string());
            srv.hy2_obfs_password = ob["obfs"]["password"].as_str().map(|s| s.to_string());
        }
        "tuic" => {
            srv.protocol = Protocol::Tuic;
            srv.uuid = ob["uuid"].as_str().map(|s| s.to_string());
            srv.password = ob["password"].as_str().map(|s| s.to_string());
            srv.transport = TransportType::Quic;
            srv.security = SecurityType::Tls;
            srv.tuic_congestion = ob["congestion_control"].as_str().map(|s| s.to_string());
            srv.tuic_udp_relay_mode = ob["udp_relay_mode"].as_str().map(|s| s.to_string());
        }
        "ssh" => {
            srv.protocol = Protocol::Ssh;
            srv.username = ob["user"].as_str().map(|s| s.to_string());
            srv.password = ob["password"].as_str().map(|s| s.to_string());
            srv.ssh_private_key = ob["private_key"].as_str().map(|s| s.to_string());
        }
        other => return Err(format!("Unsupported sing-box outbound type: {other}")),
    }

    if let Some(tls) = ob.get("tls") {
        if tls["enabled"].as_bool().unwrap_or(false) {
            srv.security = if tls["reality"]["enabled"].as_bool().unwrap_or(false) {
                srv.reality_public_key = tls["reality"]["public_key"].as_str().map(|s| s.to_string());
                srv.reality_short_id = tls["reality"]["short_id"].as_str().map(|s| s.to_string());
                SecurityType::Reality
            } else {
                SecurityType::Tls
            };
            srv.sni = tls["server_name"].as_str().map(|s| s.to_string());
            srv.allow_insecure = tls["insecure"].as_bool().unwrap_or(false);
            srv.fingerprint = tls["utls"]["fingerprint"].as_str().map(|s| s.to_string());
        }
    }
    if let Some(tr) = ob.get("transport") {
        if let Some(t) = tr["type"].as_str() {
            srv.transport = map_transport(t);
            srv.path = tr["path"].as_str().map(|s| s.to_string());
            srv.grpc_service_name = tr["service_name"].as_str().map(|s| s.to_string());
            srv.host = tr["headers"]["Host"]
                .as_str()
                .or_else(|| tr["host"].as_str())
                .map(|s| s.to_string());
        }
    }
    Ok(srv)
}

fn parse_xray_outbound(ob: &Value, group: &str) -> Result<ServerConfig, String> {
    let proto = ob["protocol"].as_str().unwrap_or("");
    let tag = ob["tag"].as_str().unwrap_or("Xray Server").to_string();
    let mut srv = ServerConfig::default();
    srv.name = tag;
    srv.group = group.to_string();

    match proto {
        "vless" | "vmess" => {
            let vnext = ob["settings"]["vnext"]
                .as_array()
                .and_then(|a| a.first())
                .ok_or_else(|| "Xray vnext missing".to_string())?;
            let user = vnext["users"]
                .as_array()
                .and_then(|a| a.first())
                .ok_or_else(|| "Xray user missing".to_string())?;
            srv.protocol = if proto == "vless" { Protocol::Vless } else { Protocol::Vmess };
            srv.address = vnext["address"].as_str().unwrap_or("").to_string();
            srv.port = vnext["port"].as_u64().unwrap_or(443) as u16;
            srv.uuid = user["id"].as_str().map(|s| s.to_string());
            srv.flow = user["flow"].as_str().map(|s| s.to_string());
            srv.encryption = user["encryption"].as_str().map(|s| s.to_string());
            srv.method = user["security"].as_str().map(|s| s.to_string());
        }
        "trojan" => {
            let s = ob["settings"]["servers"]
                .as_array()
                .and_then(|a| a.first())
                .ok_or_else(|| "Xray trojan server missing".to_string())?;
            srv.protocol = Protocol::Trojan;
            srv.address = s["address"].as_str().unwrap_or("").to_string();
            srv.port = s["port"].as_u64().unwrap_or(443) as u16;
            srv.password = s["password"].as_str().map(|x| x.to_string());
        }
        "shadowsocks" => {
            let s = ob["settings"]["servers"]
                .as_array()
                .and_then(|a| a.first())
                .ok_or_else(|| "Xray ss server missing".to_string())?;
            srv.protocol = Protocol::Shadowsocks;
            srv.address = s["address"].as_str().unwrap_or("").to_string();
            srv.port = s["port"].as_u64().unwrap_or(443) as u16;
            srv.method = s["method"].as_str().map(|x| x.to_string());
            srv.password = s["password"].as_str().map(|x| x.to_string());
        }
        other => return Err(format!("Unsupported Xray outbound protocol: {other}")),
    }

    if let Some(ss) = ob.get("streamSettings") {
        srv.transport = map_transport(ss["network"].as_str().unwrap_or("tcp"));
        srv.security = map_security(ss["security"].as_str().unwrap_or("none"));
        if let Some(tls) = ss.get("tlsSettings") {
            srv.sni = tls["serverName"].as_str().map(|s| s.to_string());
            srv.allow_insecure = tls["allowInsecure"].as_bool().unwrap_or(false);
            srv.fingerprint = tls["fingerprint"].as_str().map(|s| s.to_string());
        }
        if let Some(rl) = ss.get("realitySettings") {
            srv.sni = rl["serverName"].as_str().map(|s| s.to_string());
            srv.reality_public_key = rl["publicKey"].as_str().map(|s| s.to_string());
            srv.reality_short_id = rl["shortId"].as_str().map(|s| s.to_string());
            srv.fingerprint = rl["fingerprint"].as_str().map(|s| s.to_string());
        }
        if let Some(ws) = ss.get("wsSettings") {
            srv.path = ws["path"].as_str().map(|s| s.to_string());
            srv.host = ws["host"].as_str().or_else(|| ws["headers"]["Host"].as_str()).map(|s| s.to_string());
        }
        if let Some(xh) = ss.get("xhttpSettings").or_else(|| ss.get("splithttpSettings")) {
            srv.path = xh["path"].as_str().map(|s| s.to_string());
            srv.host = xh["host"].as_str().map(|s| s.to_string());
            srv.xhttp_mode = xh["mode"].as_str().map(|s| s.to_string());
        }
        if let Some(gr) = ss.get("grpcSettings") {
            srv.grpc_service_name = gr["serviceName"].as_str().map(|s| s.to_string());
        }
        if let Some(kcp) = ss.get("kcpSettings") {
            srv.kcp_header_type = kcp["header"]["type"].as_str().map(|s| s.to_string());
            srv.kcp_seed = kcp["seed"].as_str().map(|s| s.to_string());
        }
    }

    Ok(srv)
}

fn parse_clash_yaml(val: &serde_yaml::Value, group: &str) -> (Vec<ServerConfig>, Vec<String>) {
    let mut servers = Vec::new();
    let mut warnings = Vec::new();
    let Some(proxies) = val.get("proxies").and_then(|v| v.as_sequence()) else {
        return (servers, warnings);
    };
    for p in proxies {
        let ptype = p.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let name = p.get("name").and_then(|v| v.as_str()).unwrap_or("Clash Node").to_string();
        let server = p.get("server").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let port = p.get("port").and_then(|v| v.as_u64()).unwrap_or(443) as u16;
        if server.is_empty() {
            continue;
        }
        let mut srv = ServerConfig::default();
        srv.name = name;
        srv.group = group.to_string();
        srv.address = server;
        srv.port = port;
        srv.security = SecurityType::None;
        srv.transport = TransportType::Tcp;
        match ptype {
            "vless" => {
                srv.protocol = Protocol::Vless;
                srv.uuid = p.get("uuid").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.flow = p.get("flow").and_then(|v| v.as_str()).map(|s| s.to_string());
                if p.get("tls").and_then(|v| v.as_bool()).unwrap_or(false) {
                    srv.security = if p.get("reality-opts").is_some() {
                        SecurityType::Reality
                    } else {
                        SecurityType::Tls
                    };
                }
                if let Some(ro) = p.get("reality-opts") {
                    srv.reality_public_key = ro.get("public-key").and_then(|v| v.as_str()).map(|s| s.to_string());
                    srv.reality_short_id = ro.get("short-id").and_then(|v| v.as_str()).map(|s| s.to_string());
                }
            }
            "vmess" => {
                srv.protocol = Protocol::Vmess;
                srv.uuid = p.get("uuid").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.alter_id = p.get("alterId").and_then(|v| v.as_u64()).map(|n| n as u16);
                srv.method = p.get("cipher").and_then(|v| v.as_str()).map(|s| s.to_string());
                if p.get("tls").and_then(|v| v.as_bool()).unwrap_or(false) {
                    srv.security = SecurityType::Tls;
                }
            }
            "trojan" => {
                srv.protocol = Protocol::Trojan;
                srv.password = p.get("password").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.security = SecurityType::Tls;
            }
            "ss" => {
                srv.protocol = Protocol::Shadowsocks;
                srv.method = p.get("cipher").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.password = p.get("password").and_then(|v| v.as_str()).map(|s| s.to_string());
            }
            "hysteria2" => {
                srv.protocol = Protocol::Hysteria2;
                srv.password = p.get("password").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.security = SecurityType::Tls;
                srv.transport = TransportType::Quic;
            }
            "tuic" => {
                srv.protocol = Protocol::Tuic;
                srv.uuid = p.get("uuid").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.password = p.get("password").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.security = SecurityType::Tls;
                srv.transport = TransportType::Quic;
            }
            "socks5" => {
                srv.protocol = Protocol::Socks5;
                srv.username = p.get("username").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.password = p.get("password").and_then(|v| v.as_str()).map(|s| s.to_string());
            }
            "http" => {
                let tls = p.get("tls").and_then(|v| v.as_bool()).unwrap_or(false);
                srv.protocol = if tls { Protocol::Https } else { Protocol::Http };
                srv.security = if tls { SecurityType::Tls } else { SecurityType::None };
                srv.username = p.get("username").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.password = p.get("password").and_then(|v| v.as_str()).map(|s| s.to_string());
            }
            "wireguard" => {
                srv.protocol = Protocol::WireGuard;
                srv.wg_private_key = p.get("private-key").and_then(|v| v.as_str()).map(|s| s.to_string());
                srv.wg_public_key = p.get("public-key").and_then(|v| v.as_str()).map(|s| s.to_string());
                if let Some(ip) = p.get("ip").and_then(|v| v.as_str()) {
                    srv.wg_local_address.push(if ip.contains('/') { ip.to_string() } else { format!("{ip}/32") });
                }
            }
            other => {
                warnings.push(format!("Skipped unsupported Clash proxy type: {other}"));
                continue;
            }
        }
        srv.sni = p
            .get("sni")
            .or_else(|| p.get("servername"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        srv.allow_insecure = p
            .get("skip-cert-verify")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if let Some(net) = p.get("network").and_then(|v| v.as_str()) {
            srv.transport = map_transport(net);
        }
        if let Some(ws) = p.get("ws-opts") {
            srv.path = ws.get("path").and_then(|v| v.as_str()).map(|s| s.to_string());
            srv.host = ws
                .get("headers")
                .and_then(|h| h.get("Host"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
        }
        if let Some(gr) = p.get("grpc-opts") {
            srv.grpc_service_name = gr
                .get("grpc-service-name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
        }
        servers.push(srv);
    }
    (servers, warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_all_11_protocols() {
        let uris = vec![
            "vless://11111111-2222-3333-4444-555555555555@example.com:443?encryption=none&security=reality&sni=www.cloudflare.com&fp=chrome&pbk=TESTKEY&sid=abcd&type=tcp&flow=xtls-rprx-vision#VLESS%20Reality",
            "vmess://eyJ2IjoiMiIsInBzIjoiVk1lc3MgV1MiLCJhZGQiOiJleGFtcGxlLmNvbSIsInBvcnQiOiI0NDMiLCJpZCI6IjExMTExMTExLTIyMjItMzMzMy00NDQ0LTU1NTU1NTU1NTU1NSIsImFpZCI6IjAiLCJzY3kiOiJhdXRvIiwibmV0Ijoid3MiLCJob3N0IjoiY2RuLmV4YW1wbGUuY29tIiwicGF0aCI6Ii93cyIsInRscyI6InRscyJ9",
            "trojan://secretpass@trojan.example.com:443?security=tls&sni=trojan.example.com&type=grpc&serviceName=tr#Trojan%20gRPC",
            "ss://YWVzLTI1Ni1nY206bXlwYXNz@ss.example.com:8388#SS%20Node",
            "socks5://user:pass@socks.example.com:1080#SOCKS5%20Node",
            "http://user:pass@http.example.com:8080#HTTP%20Node",
            "https://user:pass@https.example.com:443?sni=https.example.com#HTTPS%20Node",
            "hysteria2://hy2pass@hy2.example.com:443?sni=hy2.example.com&obfs=salamander&obfs-password=obfspw#HY2%20Node",
            "tuic://11111111-2222-3333-4444-555555555555:tuicpass@tuic.example.com:443?sni=tuic.example.com&congestion_control=bbr#TUIC%20Node",
            "wireguard://PRIVKEY123@wg.example.com:51820?publickey=PUBKEY456&address=10.0.0.2/32&mtu=1280#WG%20Node",
            "ssh://root:sshpass@ssh.example.com:22#SSH%20Node",
        ];

        for u in uris {
            let srv = parse_single_uri(u, "Test").unwrap_or_else(|e| panic!("Failed {u}: {e}"));
            crate::protocols::validate_server(&srv)
                .unwrap_or_else(|e| panic!("Validation failed for {}: {e}", srv.name));
        }
    }

    #[test]
    fn test_parse_vless_xhttp_and_mkcp() {
        let xhttp = parse_single_uri(
            "vless://11111111-2222-3333-4444-555555555555@xh.example.com:443?type=xhttp&security=tls&path=/xhttp&mode=auto#XHTTP",
            "Test",
        )
        .unwrap();
        assert_eq!(xhttp.transport, TransportType::Xhttp);
        assert_eq!(
            crate::protocols::resolve_engine(&xhttp, &crate::models::CoreEngine::Auto),
            "xray"
        );

        let mkcp = parse_single_uri(
            "vless://11111111-2222-3333-4444-555555555555@kcp.example.com:4000?type=kcp&headerType=srtp&seed=myseed#mKCP",
            "Test",
        )
        .unwrap();
        assert_eq!(mkcp.transport, TransportType::Mkcp);
        assert_eq!(
            crate::protocols::resolve_engine(&mkcp, &crate::models::CoreEngine::Auto),
            "xray"
        );
    }
}
