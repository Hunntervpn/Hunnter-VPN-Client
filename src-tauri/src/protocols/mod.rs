pub mod parser;
pub mod serializer;

use crate::models::{CoreEngine, Protocol, ProtocolCapability, SecurityType, ServerConfig, TransportType};

/// Returns the exact, genuine protocol/transport/security capability matrix
/// supported by Hunnter_VPN's bundled sing-box v1.14.6 + Xray-core v26.11.9 engines.
pub fn protocol_capabilities() -> Vec<ProtocolCapability> {
    vec![
        ProtocolCapability {
            protocol: Protocol::Vless,
            display_name: "VLESS".to_string(),
            transports: vec![
                TransportType::Tcp,
                TransportType::Ws,
                TransportType::Grpc,
                TransportType::H2,
                TransportType::HttpUpgrade,
                TransportType::Xhttp,
                TransportType::Mkcp,
            ],
            securities: vec![SecurityType::None, SecurityType::Tls, SecurityType::Reality],
            supported_cores: vec!["sing-box".to_string(), "xray".to_string()],
            notes: "XHTTP and mKCP run via Xray-core (chained with sing-box Wintun in TUN mode).".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::Vmess,
            display_name: "VMess".to_string(),
            transports: vec![
                TransportType::Tcp,
                TransportType::Ws,
                TransportType::Grpc,
                TransportType::H2,
                TransportType::Quic,
                TransportType::HttpUpgrade,
                TransportType::Xhttp,
                TransportType::Mkcp,
            ],
            securities: vec![SecurityType::None, SecurityType::Tls],
            supported_cores: vec!["sing-box".to_string(), "xray".to_string()],
            notes: "Supports AEAD and legacy VMess. XHTTP and mKCP use Xray-core.".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::Trojan,
            display_name: "Trojan".to_string(),
            transports: vec![
                TransportType::Tcp,
                TransportType::Ws,
                TransportType::Grpc,
                TransportType::H2,
                TransportType::HttpUpgrade,
                TransportType::Xhttp,
            ],
            securities: vec![SecurityType::Tls, SecurityType::Reality, SecurityType::None],
            supported_cores: vec!["sing-box".to_string(), "xray".to_string()],
            notes: "TLS/REALITY Trojan with TCP, WS, gRPC, H2, HTTPUpgrade, and XHTTP.".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::Shadowsocks,
            display_name: "Shadowsocks".to_string(),
            transports: vec![TransportType::Tcp],
            securities: vec![SecurityType::None],
            supported_cores: vec!["sing-box".to_string(), "xray".to_string()],
            notes: "Supports AEAD (aes-256-gcm, chacha20-ietf-poly1305) and 2022 ciphers.".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::Socks5,
            display_name: "SOCKS5".to_string(),
            transports: vec![TransportType::Tcp],
            securities: vec![SecurityType::None],
            supported_cores: vec!["sing-box".to_string()],
            notes: "Standard SOCKS5 TCP/UDP proxy with optional username/password authentication.".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::Http,
            display_name: "HTTP Proxy".to_string(),
            transports: vec![TransportType::Tcp],
            securities: vec![SecurityType::None],
            supported_cores: vec!["sing-box".to_string()],
            notes: "Standard HTTP CONNECT proxy with optional Basic authentication.".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::Https,
            display_name: "HTTPS Proxy".to_string(),
            transports: vec![TransportType::Tcp],
            securities: vec![SecurityType::Tls],
            supported_cores: vec!["sing-box".to_string()],
            notes: "TLS-encrypted HTTP CONNECT proxy via sing-box.".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::Hysteria2,
            display_name: "Hysteria2".to_string(),
            transports: vec![TransportType::Quic],
            securities: vec![SecurityType::Tls],
            supported_cores: vec!["sing-box".to_string()],
            notes: "QUIC-based high-throughput protocol with optional Salamander obfs & port hopping.".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::Tuic,
            display_name: "TUIC".to_string(),
            transports: vec![TransportType::Quic],
            securities: vec![SecurityType::Tls],
            supported_cores: vec!["sing-box".to_string()],
            notes: "TUIC v5 over QUIC with configurable congestion control and UDP relay mode.".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::WireGuard,
            display_name: "WireGuard".to_string(),
            transports: vec![TransportType::Tcp],
            securities: vec![SecurityType::None],
            supported_cores: vec!["sing-box".to_string()],
            notes: "Native WireGuard UDP endpoint via sing-box 1.14 endpoints schema.".to_string(),
        },
        ProtocolCapability {
            protocol: Protocol::Ssh,
            display_name: "SSH".to_string(),
            transports: vec![TransportType::Tcp],
            securities: vec![SecurityType::None],
            supported_cores: vec!["sing-box".to_string()],
            notes: "SSH tunnel outbound via sing-box supporting password or private key auth.".to_string(),
        },
    ]
}

/// Resolves which VPN core genuinely executes a given server configuration.
pub fn resolve_engine(server: &ServerConfig, global_default: &CoreEngine) -> &'static str {
    // XHTTP and mKCP strictly require Xray-core
    if matches!(server.transport, TransportType::Xhttp | TransportType::Mkcp) {
        return "xray";
    }
    // Protocols exclusive to sing-box
    if matches!(
        server.protocol,
        Protocol::Hysteria2
            | Protocol::Tuic
            | Protocol::Ssh
            | Protocol::Https
            | Protocol::WireGuard
            | Protocol::Socks5
            | Protocol::Http
    ) {
        return "sing-box";
    }
    // Check per-server then global preference for VLESS/VMess/Trojan/Shadowsocks
    let pref = match server.preferred_core {
        CoreEngine::Auto => global_default,
        ref explicit => explicit,
    };
    match pref {
        CoreEngine::Xray => "xray",
        CoreEngine::SingBox | CoreEngine::Auto => "sing-box",
    }
}

pub fn validate_server(server: &ServerConfig) -> Result<(), String> {
    if server.address.trim().is_empty() {
        return Err("Server address cannot be empty".to_string());
    }
    if server.port == 0 {
        return Err("Server port must be between 1 and 65535".to_string());
    }
    match server.protocol {
        Protocol::Vless | Protocol::Vmess => {
            if server.uuid.as_deref().unwrap_or("").trim().is_empty() {
                return Err(format!("{} requires a valid UUID", server.protocol.display_name()));
            }
        }
        Protocol::Trojan | Protocol::Hysteria2 => {
            if server.password.as_deref().unwrap_or("").trim().is_empty() {
                return Err(format!("{} requires a password", server.protocol.display_name()));
            }
        }
        Protocol::Shadowsocks => {
            if server.method.as_deref().unwrap_or("").trim().is_empty() {
                return Err("Shadowsocks requires a cipher method".to_string());
            }
            if server.password.as_deref().unwrap_or("").trim().is_empty() {
                return Err("Shadowsocks requires a password".to_string());
            }
        }
        Protocol::Tuic => {
            if server.uuid.as_deref().unwrap_or("").trim().is_empty() {
                return Err("TUIC requires a UUID".to_string());
            }
        }
        Protocol::WireGuard => {
            if server.wg_private_key.as_deref().unwrap_or("").trim().is_empty() {
                return Err("WireGuard requires a client private key".to_string());
            }
            if server.wg_public_key.as_deref().unwrap_or("").trim().is_empty() {
                return Err("WireGuard requires a peer public key".to_string());
            }
            if server.wg_local_address.is_empty() {
                return Err("WireGuard requires at least one local interface CIDR (e.g. 10.0.0.2/32)".to_string());
            }
        }
        Protocol::Ssh => {
            if server.username.as_deref().unwrap_or("").trim().is_empty() {
                return Err("SSH requires a username".to_string());
            }
            let has_pw = !server.password.as_deref().unwrap_or("").is_empty();
            let has_key = !server.ssh_private_key.as_deref().unwrap_or("").is_empty();
            if !has_pw && !has_key {
                return Err("SSH requires either a password or a private key".to_string());
            }
        }
        Protocol::Socks5 | Protocol::Http | Protocol::Https => {}
    }

    if server.security == SecurityType::Reality
        && server.reality_public_key.as_deref().unwrap_or("").trim().is_empty()
    {
        return Err("REALITY security requires a public key (pbk)".to_string());
    }

    Ok(())
}
