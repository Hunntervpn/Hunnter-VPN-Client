use crate::models::{
    AntiDisruptionSettings, AppSettings, Protocol, RoutingMode, RoutingProfile, RuleAction,
    RuleMatchType, SecurityType, ServerConfig, TransportType,
};
use serde_json::{json, Map, Value};

pub struct XrayBuildParams<'a> {
    pub server: &'a ServerConfig,
    pub settings: &'a AppSettings,
    pub profile: &'a RoutingProfile,
    pub socks_port: u16,
    pub http_port: Option<u16>,
    pub api_port: Option<u16>,
    pub chain_only: bool,
}

fn should_use_xray_fragment(srv: &ServerConfig, ad: &AntiDisruptionSettings) -> bool {
    ad.enabled
        && ad.tls_fragment
        && matches!(srv.security, SecurityType::Tls | SecurityType::Reality)
        && !matches!(srv.transport, TransportType::Quic | TransportType::Mkcp)
}

fn build_stream_settings(srv: &ServerConfig, ad: &AntiDisruptionSettings) -> Value {
    let network = match srv.transport {
        TransportType::Tcp => "tcp",
        TransportType::Ws => "ws",
        TransportType::Grpc => "grpc",
        TransportType::H2 => "http",
        TransportType::Quic => "quic",
        TransportType::Xhttp => "xhttp",
        TransportType::HttpUpgrade => "httpupgrade",
        TransportType::Mkcp => "kcp",
    };

    let security = match srv.security {
        SecurityType::None => "none",
        SecurityType::Tls => "tls",
        SecurityType::Reality => "reality",
    };

    let mut ss = Map::new();
    ss.insert("network".to_string(), json!(network));
    ss.insert("security".to_string(), json!(security));

    if srv.security == SecurityType::Tls {
        let mut tls = Map::new();
        if let Some(sni) = srv.sni.as_deref().filter(|s| !s.is_empty()) {
            tls.insert("serverName".to_string(), json!(sni));
        }
        tls.insert("allowInsecure".to_string(), json!(srv.allow_insecure));
        if !srv.alpn.is_empty() {
            tls.insert("alpn".to_string(), json!(srv.alpn));
        }
        if let Some(fp) = srv.fingerprint.as_deref().filter(|s| !s.is_empty()) {
            tls.insert("fingerprint".to_string(), json!(fp));
        }
        ss.insert("tlsSettings".to_string(), Value::Object(tls));
    } else if srv.security == SecurityType::Reality {
        let mut rl = Map::new();
        if let Some(sni) = srv.sni.as_deref().filter(|s| !s.is_empty()) {
            rl.insert("serverName".to_string(), json!(sni));
        }
        rl.insert(
            "publicKey".to_string(),
            json!(srv.reality_public_key.as_deref().unwrap_or("")),
        );
        rl.insert(
            "shortId".to_string(),
            json!(srv.reality_short_id.as_deref().unwrap_or("")),
        );
        rl.insert(
            "fingerprint".to_string(),
            json!(srv.fingerprint.as_deref().unwrap_or("chrome")),
        );
        if let Some(spx) = srv.reality_spider_x.as_deref().filter(|s| !s.is_empty()) {
            rl.insert("spiderX".to_string(), json!(spx));
        }
        ss.insert("realitySettings".to_string(), Value::Object(rl));
    }

    match srv.transport {
        TransportType::Ws => {
            let mut ws = Map::new();
            ws.insert("path".to_string(), json!(srv.path.as_deref().unwrap_or("/")));
            if let Some(h) = srv.host.as_deref().filter(|s| !s.is_empty()) {
                ws.insert("host".to_string(), json!(h));
            }
            ss.insert("wsSettings".to_string(), Value::Object(ws));
        }
        TransportType::Grpc => {
            ss.insert(
                "grpcSettings".to_string(),
                json!({
                    "serviceName": srv.grpc_service_name.as_deref().or(srv.path.as_deref()).unwrap_or("")
                }),
            );
        }
        TransportType::Xhttp => {
            let mut xh = Map::new();
            xh.insert("path".to_string(), json!(srv.path.as_deref().unwrap_or("/")));
            if let Some(h) = srv.host.as_deref().filter(|s| !s.is_empty()) {
                xh.insert("host".to_string(), json!(h));
            }
            xh.insert(
                "mode".to_string(),
                json!(srv.xhttp_mode.as_deref().unwrap_or("auto")),
            );
            ss.insert("xhttpSettings".to_string(), Value::Object(xh));
        }
        TransportType::HttpUpgrade => {
            let mut hu = Map::new();
            hu.insert("path".to_string(), json!(srv.path.as_deref().unwrap_or("/")));
            if let Some(h) = srv.host.as_deref().filter(|s| !s.is_empty()) {
                hu.insert("host".to_string(), json!(h));
            }
            ss.insert("httpupgradeSettings".to_string(), Value::Object(hu));
        }
        TransportType::Mkcp => {
            let mut kcp = Map::new();
            kcp.insert(
                "header".to_string(),
                json!({ "type": srv.kcp_header_type.as_deref().unwrap_or("none") }),
            );
            if let Some(seed) = srv.kcp_seed.as_deref().filter(|s| !s.is_empty()) {
                kcp.insert("seed".to_string(), json!(seed));
            }
            ss.insert("kcpSettings".to_string(), Value::Object(kcp));
        }
        TransportType::H2 => {
            let mut h2 = Map::new();
            h2.insert("path".to_string(), json!(srv.path.as_deref().unwrap_or("/")));
            if let Some(h) = srv.host.as_deref().filter(|s| !s.is_empty()) {
                h2.insert("host".to_string(), json!([h]));
            }
            ss.insert("httpSettings".to_string(), Value::Object(h2));
        }
        _ => {}
    }

    if should_use_xray_fragment(srv, ad) {
        let keepalive = ad.tcp_keepalive_secs.clamp(10, 300);
        ss.insert(
            "sockopt".to_string(),
            json!({
                "dialerProxy": "fragment",
                "tcpNoDelay": true,
                "tcpKeepAliveIdle": keepalive
            }),
        );
    }

    Value::Object(ss)
}

fn build_proxy_outbound(srv: &ServerConfig, ad: &AntiDisruptionSettings) -> Value {
    let stream = build_stream_settings(srv, ad);
    match srv.protocol {
        Protocol::Vless => {
            let mut user = Map::new();
            user.insert("id".to_string(), json!(srv.uuid.as_deref().unwrap_or("")));
            user.insert(
                "encryption".to_string(),
                json!(srv.encryption.as_deref().unwrap_or("none")),
            );
            if let Some(flow) = srv.flow.as_deref().filter(|s| !s.is_empty()) {
                user.insert("flow".to_string(), json!(flow));
            }
            json!({
                "tag": "proxy",
                "protocol": "vless",
                "settings": {
                    "vnext": [{
                        "address": srv.address,
                        "port": srv.port,
                        "users": [Value::Object(user)]
                    }]
                },
                "streamSettings": stream
            })
        }
        Protocol::Vmess => {
            json!({
                "tag": "proxy",
                "protocol": "vmess",
                "settings": {
                    "vnext": [{
                        "address": srv.address,
                        "port": srv.port,
                        "users": [{
                            "id": srv.uuid.as_deref().unwrap_or(""),
                            "security": srv.method.as_deref().unwrap_or("auto")
                        }]
                    }]
                },
                "streamSettings": stream
            })
        }
        Protocol::Trojan => {
            json!({
                "tag": "proxy",
                "protocol": "trojan",
                "settings": {
                    "servers": [{
                        "address": srv.address,
                        "port": srv.port,
                        "password": srv.password.as_deref().unwrap_or("")
                    }]
                },
                "streamSettings": stream
            })
        }
        Protocol::Shadowsocks => {
            json!({
                "tag": "proxy",
                "protocol": "shadowsocks",
                "settings": {
                    "servers": [{
                        "address": srv.address,
                        "port": srv.port,
                        "method": srv.method.as_deref().unwrap_or("aes-256-gcm"),
                        "password": srv.password.as_deref().unwrap_or("")
                    }]
                }
            })
        }
        _ => {
            json!({
                "tag": "proxy",
                "protocol": "socks",
                "settings": {
                    "servers": [{
                        "address": srv.address,
                        "port": srv.port
                    }]
                }
            })
        }
    }
}

/// Generates a complete, schema-valid Xray-core v26 configuration JSON.
pub fn generate_xray_config(params: &XrayBuildParams<'_>) -> Value {
    let listen = if params.settings.allow_lan_sharing && !params.chain_only {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };

    let mut inbounds = vec![json!({
        "tag": "socks-in",
        "listen": listen,
        "port": params.socks_port,
        "protocol": "socks",
        "settings": { "udp": true },
        "sniffing": {
            "enabled": true,
            "destOverride": ["http", "tls", "quic"],
            "routeOnly": true
        }
    })];

    if let Some(hp) = params.http_port {
        inbounds.push(json!({
            "tag": "http-in",
            "listen": listen,
            "port": hp,
            "protocol": "http",
            "sniffing": {
                "enabled": true,
                "destOverride": ["http", "tls"],
                "routeOnly": true
            }
        }));
    }

    if let Some(ap) = params.api_port {
        inbounds.push(json!({
            "tag": "api-in",
            "listen": "127.0.0.1",
            "port": ap,
            "protocol": "dokodemo-door",
            "settings": { "address": "127.0.0.1" }
        }));
    }

    let use_fragment = should_use_xray_fragment(params.server, &params.settings.anti_disruption);
    let mut outbounds = vec![
        build_proxy_outbound(params.server, &params.settings.anti_disruption),
        json!({ "tag": "direct", "protocol": "freedom" }),
        json!({ "tag": "block", "protocol": "blackhole" }),
    ];
    if use_fragment {
        let frag_len = if params.settings.anti_disruption.xray_fragment_length.trim().is_empty() {
            "10-20"
        } else {
            params.settings.anti_disruption.xray_fragment_length.trim()
        };
        let frag_int = if params.settings.anti_disruption.xray_fragment_interval.trim().is_empty() {
            "10-20"
        } else {
            params.settings.anti_disruption.xray_fragment_interval.trim()
        };
        outbounds.push(json!({
            "tag": "fragment",
            "protocol": "freedom",
            "settings": {
                "fragment": {
                    "packets": "tlshello",
                    "length": frag_len,
                    "interval": frag_int
                }
            }
        }));
    }

    let mut rules = Vec::new();
    if params.api_port.is_some() {
        rules.push(json!({
            "type": "field",
            "inboundTag": ["api-in"],
            "outboundTag": "api"
        }));
    }

    if !params.chain_only {
        if params.settings.anti_disruption.enabled && params.settings.anti_disruption.block_quic {
            rules.push(json!({
                "type": "field",
                "protocol": ["quic"],
                "outboundTag": "block"
            }));
        }
        if params.profile.lan_bypass {
            rules.push(json!({
                "type": "field",
                "ip": ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "127.0.0.0/8", "::1/128"],
                "outboundTag": "direct"
            }));
        }

        match params.settings.routing_mode {
            RoutingMode::Direct => {
                rules.push(json!({
                    "type": "field",
                    "port": "0-65535",
                    "outboundTag": "direct"
                }));
            }
            RoutingMode::Global => {}
            RoutingMode::Rule => {
                for r in &params.profile.rules {
                    if !r.enabled || r.values.is_empty() {
                        continue;
                    }
                    let target = match r.action {
                        RuleAction::Proxy => "proxy",
                        RuleAction::Direct => "direct",
                        RuleAction::Block => "block",
                    };
                    let mut robj = Map::new();
                    robj.insert("type".to_string(), json!("field"));
                    robj.insert("outboundTag".to_string(), json!(target));
                    match r.match_type {
                        RuleMatchType::Domain => {
                            let vals: Vec<String> =
                                r.values.iter().map(|v| format!("full:{v}")).collect();
                            robj.insert("domain".to_string(), json!(vals));
                        }
                        RuleMatchType::DomainSuffix => {
                            let vals: Vec<String> =
                                r.values.iter().map(|v| format!("domain:{v}")).collect();
                            robj.insert("domain".to_string(), json!(vals));
                        }
                        RuleMatchType::DomainKeyword => {
                            robj.insert("domain".to_string(), json!(r.values));
                        }
                        RuleMatchType::DomainRegex => {
                            let vals: Vec<String> =
                                r.values.iter().map(|v| format!("regexp:{v}")).collect();
                            robj.insert("domain".to_string(), json!(vals));
                        }
                        RuleMatchType::IpCidr => {
                            robj.insert("ip".to_string(), json!(r.values));
                        }
                        _ => continue,
                    }
                    rules.push(Value::Object(robj));
                }
            }
        }
    }

    let mut root = Map::new();
    root.insert(
        "log".to_string(),
        json!({
            "loglevel": match params.settings.log_level.as_str() {
                "debug" => "debug",
                "warn" => "warning",
                "error" => "error",
                _ => "info"
            }
        }),
    );
    root.insert("inbounds".to_string(), json!(inbounds));
    root.insert("outbounds".to_string(), json!(outbounds));
    root.insert(
        "routing".to_string(),
        json!({
            "domainStrategy": "AsIs",
            "rules": rules
        }),
    );

    if params.api_port.is_some() {
        root.insert("stats".to_string(), json!({}));
        root.insert(
            "api".to_string(),
            json!({
                "tag": "api",
                "services": ["StatsService"]
            }),
        );
        root.insert(
            "policy".to_string(),
            json!({
                "system": {
                    "statsOutboundUplink": true,
                    "statsOutboundDownlink": true
                }
            }),
        );
    }

    Value::Object(root)
}
