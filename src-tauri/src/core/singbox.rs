use crate::core::rulesets::{ruleset_local_path, ruleset_remote_url};
use crate::models::{
    AntiDisruptionSettings, AppSettings, ConnectionMode, DnsProtocol, Protocol, RoutingMode,
    RoutingProfile, RuleAction, RuleMatchType, SecurityType, ServerConfig, TransportType,
};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::net::IpAddr;
use std::path::Path;

pub struct SingBoxBuildParams<'a> {
    pub server: &'a ServerConfig,
    pub settings: &'a AppSettings,
    pub profile: &'a RoutingProfile,
    pub rulesets_dir: &'a Path,
    pub clash_api_port: u16,
    pub clash_api_secret: &'a str,
    /// If Some(port), sing-box routes `proxy` outbound to local Xray SOCKS5 chain (for XHTTP/mKCP in TUN mode)
    pub xray_chain_socks_port: Option<u16>,
    /// Override mixed listen port (used for ephemeral latency tests)
    pub override_mixed_port: Option<u16>,
    /// Force disable TUN (used for ephemeral latency tests)
    pub disable_tun: bool,
}

fn is_ip_literal(s: &str) -> bool {
    s.trim_matches(|c| c == '[' || c == ']').parse::<IpAddr>().is_ok()
}

fn build_tls_object(
    srv: &ServerConfig,
    force_enable: bool,
    anti_disruption: Option<&AntiDisruptionSettings>,
) -> Option<Value> {
    if !force_enable && srv.security == SecurityType::None {
        return None;
    }
    let mut tls = Map::new();
    tls.insert("enabled".to_string(), json!(true));
    let sni = srv
        .sni
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&srv.address);
    if !sni.is_empty() && !is_ip_literal(sni) {
        tls.insert("server_name".to_string(), json!(sni));
    } else if let Some(explicit_sni) = srv.sni.as_deref().filter(|s| !s.trim().is_empty()) {
        tls.insert("server_name".to_string(), json!(explicit_sni));
    }
    if srv.allow_insecure {
        tls.insert("insecure".to_string(), json!(true));
    }
    if !srv.alpn.is_empty() {
        tls.insert("alpn".to_string(), json!(srv.alpn));
    }
    if let Some(fp) = srv.fingerprint.as_deref().filter(|s| !s.trim().is_empty()) {
        if !matches!(srv.protocol, Protocol::Hysteria2 | Protocol::Tuic) {
            tls.insert(
                "utls".to_string(),
                json!({ "enabled": true, "fingerprint": fp }),
            );
        }
    }
    if let Some(ad) = anti_disruption {
        let is_tcp_tls = !matches!(srv.protocol, Protocol::Hysteria2 | Protocol::Tuic)
            && !matches!(srv.transport, TransportType::Quic);
        if ad.enabled && is_tcp_tls {
            if ad.tls_fragment {
                tls.insert("fragment".to_string(), json!(true));
                let delay = ad.fragment_fallback_delay_ms.clamp(100, 5000);
                tls.insert(
                    "fragment_fallback_delay".to_string(),
                    json!(format!("{delay}ms")),
                );
            }
            if ad.tls_record_fragment {
                tls.insert("record_fragment".to_string(), json!(true));
            }
        }
    }
    if srv.security == SecurityType::Reality {
        let mut rl = Map::new();
        rl.insert("enabled".to_string(), json!(true));
        if let Some(pbk) = srv.reality_public_key.as_deref() {
            rl.insert("public_key".to_string(), json!(pbk));
        }
        if let Some(sid) = srv.reality_short_id.as_deref() {
            rl.insert("short_id".to_string(), json!(sid));
        }
        tls.insert("reality".to_string(), Value::Object(rl));
    }
    Some(Value::Object(tls))
}

fn build_transport_object(srv: &ServerConfig) -> Option<Value> {
    match srv.transport {
        TransportType::Tcp => None,
        TransportType::Ws => {
            let mut tr = Map::new();
            tr.insert("type".to_string(), json!("ws"));
            tr.insert(
                "path".to_string(),
                json!(srv.path.as_deref().unwrap_or("/")),
            );
            if let Some(h) = srv.host.as_deref().filter(|s| !s.trim().is_empty()) {
                tr.insert("headers".to_string(), json!({ "Host": h }));
            }
            Some(Value::Object(tr))
        }
        TransportType::Grpc => {
            let mut tr = Map::new();
            tr.insert("type".to_string(), json!("grpc"));
            tr.insert(
                "service_name".to_string(),
                json!(srv
                    .grpc_service_name
                    .as_deref()
                    .or(srv.path.as_deref())
                    .unwrap_or("")),
            );
            Some(Value::Object(tr))
        }
        TransportType::H2 => {
            let mut tr = Map::new();
            tr.insert("type".to_string(), json!("http"));
            if let Some(h) = srv.host.as_deref().filter(|s| !s.trim().is_empty()) {
                tr.insert("host".to_string(), json!([h]));
            }
            tr.insert(
                "path".to_string(),
                json!(srv.path.as_deref().unwrap_or("/")),
            );
            Some(Value::Object(tr))
        }
        TransportType::HttpUpgrade => {
            let mut tr = Map::new();
            tr.insert("type".to_string(), json!("httpupgrade"));
            tr.insert(
                "path".to_string(),
                json!(srv.path.as_deref().unwrap_or("/")),
            );
            if let Some(h) = srv.host.as_deref().filter(|s| !s.trim().is_empty()) {
                tr.insert("host".to_string(), json!(h));
            }
            Some(Value::Object(tr))
        }
        TransportType::Quic => {
            if matches!(srv.protocol, Protocol::Hysteria2 | Protocol::Tuic) {
                None // Native QUIC protocols do not use transport block
            } else {
                Some(json!({ "type": "quic" }))
            }
        }
        TransportType::Xhttp | TransportType::Mkcp => None,
    }
}

/// Builds a sing-box 1.14 compliant outbound (or endpoint for WireGuard).
/// Returns `(endpoints, proxy_outbound)`.
pub fn build_proxy_target(
    srv: &ServerConfig,
    xray_chain_port: Option<u16>,
    anti_disruption: Option<&AntiDisruptionSettings>,
) -> (Vec<Value>, Option<Value>) {
    if let Some(chain_port) = xray_chain_port {
        return (
            Vec::new(),
            Some(json!({
                "type": "socks",
                "tag": "proxy",
                "server": "127.0.0.1",
                "server_port": chain_port,
                "version": "5"
            })),
        );
    }

    if srv.protocol == Protocol::WireGuard {
        let mut peer = Map::new();
        peer.insert("address".to_string(), json!(srv.address));
        peer.insert("port".to_string(), json!(srv.port));
        peer.insert(
            "public_key".to_string(),
            json!(srv.wg_public_key.as_deref().unwrap_or("")),
        );
        if let Some(psk) = srv.wg_preshared_key.as_deref().filter(|s| !s.is_empty()) {
            peer.insert("pre_shared_key".to_string(), json!(psk));
        }
        peer.insert("allowed_ips".to_string(), json!(["0.0.0.0/0", "::/0"]));
        if srv.wg_reserved.len() == 3 {
            peer.insert("reserved".to_string(), json!(srv.wg_reserved));
        }
        let addrs = if srv.wg_local_address.is_empty() {
            vec!["10.0.0.2/32".to_string()]
        } else {
            srv.wg_local_address.clone()
        };
        let mut ep = Map::new();
        ep.insert("type".to_string(), json!("wireguard"));
        ep.insert("tag".to_string(), json!("proxy"));
        ep.insert("address".to_string(), json!(addrs));
        ep.insert(
            "private_key".to_string(),
            json!(srv.wg_private_key.as_deref().unwrap_or("")),
        );
        ep.insert("mtu".to_string(), json!(srv.wg_mtu.unwrap_or(1280)));
        ep.insert("peers".to_string(), json!([Value::Object(peer)]));
        return (vec![Value::Object(ep)], None);
    }

    let mut ob = Map::new();
    ob.insert("tag".to_string(), json!("proxy"));
    ob.insert("server".to_string(), json!(srv.address));
    ob.insert("server_port".to_string(), json!(srv.port));

    match srv.protocol {
        Protocol::Vless => {
            ob.insert("type".to_string(), json!("vless"));
            ob.insert("uuid".to_string(), json!(srv.uuid.as_deref().unwrap_or("")));
            if let Some(flow) = srv.flow.as_deref().filter(|s| !s.trim().is_empty()) {
                ob.insert("flow".to_string(), json!(flow));
            }
            if let Some(tls) = build_tls_object(srv, false, anti_disruption) {
                ob.insert("tls".to_string(), tls);
            }
            if let Some(tr) = build_transport_object(srv) {
                ob.insert("transport".to_string(), tr);
            }
        }
        Protocol::Vmess => {
            ob.insert("type".to_string(), json!("vmess"));
            ob.insert("uuid".to_string(), json!(srv.uuid.as_deref().unwrap_or("")));
            ob.insert(
                "security".to_string(),
                json!(srv.method.as_deref().unwrap_or("auto")),
            );
            ob.insert("alter_id".to_string(), json!(srv.alter_id.unwrap_or(0)));
            if let Some(tls) = build_tls_object(srv, false, anti_disruption) {
                ob.insert("tls".to_string(), tls);
            }
            if let Some(tr) = build_transport_object(srv) {
                ob.insert("transport".to_string(), tr);
            }
        }
        Protocol::Trojan => {
            ob.insert("type".to_string(), json!("trojan"));
            ob.insert(
                "password".to_string(),
                json!(srv.password.as_deref().unwrap_or("")),
            );
            if let Some(tls) = build_tls_object(srv, false, anti_disruption) {
                ob.insert("tls".to_string(), tls);
            }
            if let Some(tr) = build_transport_object(srv) {
                ob.insert("transport".to_string(), tr);
            }
        }
        Protocol::Shadowsocks => {
            ob.insert("type".to_string(), json!("shadowsocks"));
            ob.insert(
                "method".to_string(),
                json!(srv.method.as_deref().unwrap_or("aes-256-gcm")),
            );
            ob.insert(
                "password".to_string(),
                json!(srv.password.as_deref().unwrap_or("")),
            );
        }
        Protocol::Socks5 => {
            ob.insert("type".to_string(), json!("socks"));
            ob.insert("version".to_string(), json!("5"));
            if let Some(u) = srv.username.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("username".to_string(), json!(u));
            }
            if let Some(p) = srv.password.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("password".to_string(), json!(p));
            }
        }
        Protocol::Http => {
            ob.insert("type".to_string(), json!("http"));
            if let Some(u) = srv.username.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("username".to_string(), json!(u));
            }
            if let Some(p) = srv.password.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("password".to_string(), json!(p));
            }
        }
        Protocol::Https => {
            ob.insert("type".to_string(), json!("http"));
            if let Some(u) = srv.username.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("username".to_string(), json!(u));
            }
            if let Some(p) = srv.password.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("password".to_string(), json!(p));
            }
            if let Some(tls) = build_tls_object(srv, true, anti_disruption) {
                ob.insert("tls".to_string(), tls);
            }
        }
        Protocol::Hysteria2 => {
            ob.insert("type".to_string(), json!("hysteria2"));
            ob.insert(
                "password".to_string(),
                json!(srv.password.as_deref().unwrap_or("")),
            );
            if let Some(up) = srv.hy2_up_mbps.filter(|&v| v > 0) {
                ob.insert("up_mbps".to_string(), json!(up));
            }
            if let Some(down) = srv.hy2_down_mbps.filter(|&v| v > 0) {
                ob.insert("down_mbps".to_string(), json!(down));
            }
            if let Some(obfs) = srv.hy2_obfs.as_deref().filter(|s| !s.is_empty()) {
                ob.insert(
                    "obfs".to_string(),
                    json!({
                        "type": obfs,
                        "password": srv.hy2_obfs_password.as_deref().unwrap_or("")
                    }),
                );
            }
            if let Some(ports) = srv.hy2_ports.as_deref().filter(|s| !s.is_empty()) {
                let normalized: Vec<String> = ports
                    .split(',')
                    .map(|p| p.trim().replace('-', ":"))
                    .filter(|p| !p.is_empty())
                    .collect();
                if !normalized.is_empty() {
                    ob.insert("server_ports".to_string(), json!(normalized));
                }
            }
            if let Some(tls) = build_tls_object(srv, true, anti_disruption) {
                ob.insert("tls".to_string(), tls);
            }
        }
        Protocol::Tuic => {
            ob.insert("type".to_string(), json!("tuic"));
            ob.insert("uuid".to_string(), json!(srv.uuid.as_deref().unwrap_or("")));
            if let Some(p) = srv.password.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("password".to_string(), json!(p));
            }
            ob.insert(
                "congestion_control".to_string(),
                json!(srv.tuic_congestion.as_deref().unwrap_or("bbr")),
            );
            ob.insert(
                "udp_relay_mode".to_string(),
                json!(srv.tuic_udp_relay_mode.as_deref().unwrap_or("native")),
            );
            if let Some(tls) = build_tls_object(srv, true, anti_disruption) {
                ob.insert("tls".to_string(), tls);
            }
        }
        Protocol::Ssh => {
            ob.insert("type".to_string(), json!("ssh"));
            if let Some(u) = srv.username.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("user".to_string(), json!(u));
            }
            if let Some(p) = srv.password.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("password".to_string(), json!(p));
            }
            if let Some(pk) = srv.ssh_private_key.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("private_key".to_string(), json!(pk));
            }
            if let Some(pp) = srv.ssh_passphrase.as_deref().filter(|s| !s.is_empty()) {
                ob.insert("private_key_passphrase".to_string(), json!(pp));
            }
            if !srv.ssh_host_key.is_empty() {
                ob.insert("host_key".to_string(), json!(srv.ssh_host_key));
            }
        }
        Protocol::WireGuard => unreachable!(),
    }

    (Vec::new(), Some(Value::Object(ob)))
}

fn build_dns_section(settings: &AppSettings) -> Value {
    let mut dns_servers = Vec::new();
    let mut remote_tag: Option<String> = None;

    // Always add a reliable direct bootstrap IP DNS so outbounds & DoH/DoT domains can resolve
    let direct_ip = settings
        .dns
        .direct_dns
        .trim()
        .trim_start_matches("udp://")
        .split(':')
        .next()
        .filter(|s| is_ip_literal(s))
        .unwrap_or("8.8.8.8");

    dns_servers.push(json!({
        "tag": "dns-direct",
        "type": "udp",
        "server": direct_ip,
        "server_port": 53
    }));

    for (idx, entry) in settings.dns.servers.iter().enumerate() {
        if !entry.enabled || entry.server.trim().is_empty() {
            continue;
        }
        let tag = format!("dns-user-{idx}");
        let mut obj = Map::new();
        obj.insert("tag".to_string(), json!(tag));

        match entry.protocol {
            DnsProtocol::Local => {
                obj.insert("type".to_string(), json!("local"));
            }
            DnsProtocol::Udp => {
                obj.insert("type".to_string(), json!("udp"));
                obj.insert("server".to_string(), json!(entry.server.trim()));
                obj.insert("server_port".to_string(), json!(entry.port.unwrap_or(53)));
            }
            DnsProtocol::Tcp => {
                obj.insert("type".to_string(), json!("tcp"));
                obj.insert("server".to_string(), json!(entry.server.trim()));
                obj.insert("server_port".to_string(), json!(entry.port.unwrap_or(53)));
            }
            DnsProtocol::Doh => {
                obj.insert("type".to_string(), json!("https"));
                let host = entry
                    .server
                    .trim()
                    .trim_start_matches("https://")
                    .split('/')
                    .next()
                    .unwrap_or("1.1.1.1");
                obj.insert("server".to_string(), json!(host));
                obj.insert("server_port".to_string(), json!(entry.port.unwrap_or(443)));
                obj.insert(
                    "path".to_string(),
                    json!(entry.path.as_deref().unwrap_or("/dns-query")),
                );
            }
            DnsProtocol::Dot => {
                obj.insert("type".to_string(), json!("tls"));
                obj.insert("server".to_string(), json!(entry.server.trim()));
                obj.insert("server_port".to_string(), json!(entry.port.unwrap_or(853)));
            }
        }

        if entry.protocol != DnsProtocol::Local && !is_ip_literal(obj["server"].as_str().unwrap_or("")) {
            obj.insert("domain_resolver".to_string(), json!("dns-direct"));
        }

        if entry.detour == RuleAction::Proxy && settings.routing_mode != RoutingMode::Direct {
            obj.insert("detour".to_string(), json!("proxy"));
            if remote_tag.is_none() {
                remote_tag = Some(tag.clone());
            }
        }

        dns_servers.push(Value::Object(obj));
    }

    if remote_tag.is_none() && settings.routing_mode != RoutingMode::Direct {
        dns_servers.push(json!({
            "tag": "dns-remote",
            "type": "https",
            "server": "94.140.14.14",
            "server_port": 443,
            "path": "/dns-query",
            "detour": "proxy"
        }));
        remote_tag = Some("dns-remote".to_string());
    }

    let final_dns = if settings.routing_mode == RoutingMode::Direct {
        "dns-direct".to_string()
    } else {
        remote_tag.unwrap_or_else(|| "dns-direct".to_string())
    };

    let strategy = match settings.dns.strategy.as_str() {
        "prefer_ipv4" | "prefer_ipv6" | "ipv4_only" | "ipv6_only" => {
            settings.dns.strategy.as_str()
        }
        _ => "prefer_ipv4",
    };

    json!({
        "servers": dns_servers,
        "final": final_dns,
        "strategy": strategy,
        "disable_cache": !settings.dns.enable_cache
    })
}

/// Generates a complete, schema-valid sing-box v1.14.6 configuration JSON.
pub fn generate_singbox_config(params: &SingBoxBuildParams<'_>) -> Value {
    let listen = if params.settings.allow_lan_sharing && params.override_mixed_port.is_none() {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };
    let mixed_port = params
        .override_mixed_port
        .unwrap_or(params.settings.mixed_port);

    let mut inbounds = vec![json!({
        "type": "mixed",
        "tag": "mixed-in",
        "listen": listen,
        "listen_port": mixed_port
    })];

    if !params.disable_tun && params.settings.connection_mode == ConnectionMode::Tun {
        let mut addresses = vec![params.settings.tun.ipv4_address.clone()];
        if params.settings.tun.enable_ipv6 && !params.settings.tun.ipv6_address.is_empty() {
            addresses.push(params.settings.tun.ipv6_address.clone());
        }
        let mut tun = Map::new();
        tun.insert("type".to_string(), json!("tun"));
        tun.insert("tag".to_string(), json!("tun-in"));
        tun.insert(
            "interface_name".to_string(),
            json!(params.settings.tun.interface_name),
        );
        tun.insert("address".to_string(), json!(addresses));
        tun.insert("mtu".to_string(), json!(params.settings.tun.mtu.max(1280)));
        tun.insert("auto_route".to_string(), json!(params.settings.tun.auto_route));
        tun.insert(
            "strict_route".to_string(),
            json!(params.settings.tun.strict_route),
        );
        tun.insert("stack".to_string(), json!(params.settings.tun.stack));
        if params.settings.tun.lan_bypass {
            tun.insert(
                "route_exclude_address".to_string(),
                json!([
                    "10.0.0.0/8",
                    "172.16.0.0/12",
                    "192.168.0.0/16",
                    "127.0.0.0/8",
                    "169.254.0.0/16"
                ]),
            );
        }
        inbounds.push(Value::Object(tun));
    }

    let (endpoints, proxy_outbound) = build_proxy_target(
        params.server,
        params.xray_chain_socks_port,
        Some(&params.settings.anti_disruption),
    );

    let mut outbounds = Vec::new();
    if let Some(p) = proxy_outbound {
        outbounds.push(p);
    }
    outbounds.push(json!({ "type": "direct", "tag": "direct" }));

    // Route rules & rule_set declarations (sing-box 1.14 action-based routing)
    let mut rules: Vec<Value> = vec![
        json!({ "action": "sniff" }),
        json!({ "protocol": "dns", "action": "hijack-dns" }),
    ];
    if params.settings.anti_disruption.enabled && params.settings.anti_disruption.block_quic {
        rules.push(json!({
            "protocol": "quic",
            "action": "reject"
        }));
    }
    let mut needed_rulesets: BTreeSet<(String, String)> = BTreeSet::new();

    if params.profile.lan_bypass {
        rules.push(json!({
            "ip_is_private": true,
            "action": "route",
            "outbound": "direct"
        }));
    }

    let final_outbound = match params.settings.routing_mode {
        RoutingMode::Direct => "direct",
        RoutingMode::Global => "proxy",
        RoutingMode::Rule => {
            for r in &params.profile.rules {
                if !r.enabled || r.values.is_empty() {
                    continue;
                }
                let mut rule_obj = Map::new();
                match r.match_type {
                    RuleMatchType::Domain => {
                        rule_obj.insert("domain".to_string(), json!(r.values));
                    }
                    RuleMatchType::DomainSuffix => {
                        rule_obj.insert("domain_suffix".to_string(), json!(r.values));
                    }
                    RuleMatchType::DomainKeyword => {
                        rule_obj.insert("domain_keyword".to_string(), json!(r.values));
                    }
                    RuleMatchType::DomainRegex => {
                        rule_obj.insert("domain_regex".to_string(), json!(r.values));
                    }
                    RuleMatchType::IpCidr => {
                        rule_obj.insert("ip_cidr".to_string(), json!(r.values));
                    }
                    RuleMatchType::ProcessName => {
                        rule_obj.insert("process_name".to_string(), json!(r.values));
                    }
                    RuleMatchType::ProcessPath => {
                        rule_obj.insert("process_path".to_string(), json!(r.values));
                    }
                    RuleMatchType::CountryGeoIp => {
                        let tags: Vec<String> = r
                            .values
                            .iter()
                            .map(|c| {
                                let clean = c.trim().to_lowercase();
                                needed_rulesets.insert(("geoip".to_string(), clean.clone()));
                                format!("geoip-{clean}")
                            })
                            .collect();
                        rule_obj.insert("rule_set".to_string(), json!(tags));
                    }
                    RuleMatchType::CountryGeoSite => {
                        let tags: Vec<String> = r
                            .values
                            .iter()
                            .map(|c| {
                                let clean = c.trim().to_lowercase();
                                needed_rulesets.insert(("geosite".to_string(), clean.clone()));
                                format!("geosite-{clean}")
                            })
                            .collect();
                        rule_obj.insert("rule_set".to_string(), json!(tags));
                    }
                }

                match r.action {
                    RuleAction::Block => {
                        rule_obj.insert("action".to_string(), json!("reject"));
                    }
                    RuleAction::Direct => {
                        rule_obj.insert("action".to_string(), json!("route"));
                        rule_obj.insert("outbound".to_string(), json!("direct"));
                    }
                    RuleAction::Proxy => {
                        rule_obj.insert("action".to_string(), json!("route"));
                        rule_obj.insert("outbound".to_string(), json!("proxy"));
                    }
                }
                rules.push(Value::Object(rule_obj));
            }

            match params.profile.default_action {
                RuleAction::Direct => "direct",
                RuleAction::Proxy | RuleAction::Block => "proxy",
            }
        }
    };

    let mut rule_sets = Vec::new();
    for (kind, code) in needed_rulesets {
        let tag = format!("{kind}-{code}");
        let local = ruleset_local_path(params.rulesets_dir, &kind, &code);
        if local.exists() {
            rule_sets.push(json!({
                "tag": tag,
                "type": "local",
                "format": "binary",
                "path": local.to_string_lossy()
            }));
        } else {
            rule_sets.push(json!({
                "tag": tag,
                "type": "remote",
                "format": "binary",
                "url": ruleset_remote_url(&kind, &code),
                "download_detour": "direct",
                "update_interval": "7d"
            }));
        }
    }

    let mut route = Map::new();
    route.insert("auto_detect_interface".to_string(), json!(true));
    route.insert("default_domain_resolver".to_string(), json!("dns-direct"));
    route.insert("rules".to_string(), json!(rules));
    route.insert("final".to_string(), json!(final_outbound));
    if !rule_sets.is_empty() {
        route.insert("rule_set".to_string(), json!(rule_sets));
    }

    let mut root = Map::new();
    root.insert(
        "log".to_string(),
        json!({
            "level": params.settings.log_level,
            "timestamp": true
        }),
    );
    root.insert("dns".to_string(), build_dns_section(params.settings));
    root.insert("inbounds".to_string(), json!(inbounds));
    if !endpoints.is_empty() {
        root.insert("endpoints".to_string(), json!(endpoints));
    }
    root.insert("outbounds".to_string(), json!(outbounds));
    root.insert("route".to_string(), Value::Object(route));

    if params.clash_api_port > 0 {
        root.insert(
            "experimental".to_string(),
            json!({
                "clash_api": {
                    "external_controller": format!("127.0.0.1:{}", params.clash_api_port),
                    "secret": params.clash_api_secret
                }
            }),
        );
    }

    Value::Object(root)
}
