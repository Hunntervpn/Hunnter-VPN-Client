use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Vless,
    Vmess,
    Trojan,
    Shadowsocks,
    Socks5,
    Http,
    Https,
    Hysteria2,
    Tuic,
    WireGuard,
    Ssh,
}

impl Protocol {
    pub fn display_name(&self) -> &'static str {
        match self {
            Protocol::Vless => "VLESS",
            Protocol::Vmess => "VMess",
            Protocol::Trojan => "Trojan",
            Protocol::Shadowsocks => "Shadowsocks",
            Protocol::Socks5 => "SOCKS5",
            Protocol::Http => "HTTP Proxy",
            Protocol::Https => "HTTPS Proxy",
            Protocol::Hysteria2 => "Hysteria2",
            Protocol::Tuic => "TUIC",
            Protocol::WireGuard => "WireGuard",
            Protocol::Ssh => "SSH",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TransportType {
    Tcp,
    Ws,
    Grpc,
    H2,
    Quic,
    Xhttp,
    HttpUpgrade,
    Mkcp,
}

impl Default for TransportType {
    fn default() -> Self {
        Self::Tcp
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SecurityType {
    None,
    Tls,
    Reality,
}

impl Default for SecurityType {
    fn default() -> Self {
        Self::None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CoreEngine {
    Auto,
    SingBox,
    Xray,
}

impl Default for CoreEngine {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub id: String,
    pub name: String,
    pub group: String,
    pub subscription_id: Option<String>,
    pub favorite: bool,
    pub protocol: Protocol,
    pub address: String,
    pub port: u16,

    // Auth / Identity
    pub uuid: Option<String>,
    pub password: Option<String>,
    pub username: Option<String>,
    pub method: Option<String>,       // Shadowsocks cipher or VMess security
    pub flow: Option<String>,         // VLESS xtls-rprx-vision
    pub encryption: Option<String>,   // VLESS encryption ("none")
    pub alter_id: Option<u16>,        // VMess alterId

    // Transport & Security
    pub security: SecurityType,
    pub transport: TransportType,
    pub sni: Option<String>,
    pub alpn: Vec<String>,
    pub fingerprint: Option<String>,
    pub allow_insecure: bool,

    // REALITY
    pub reality_public_key: Option<String>,
    pub reality_short_id: Option<String>,
    pub reality_spider_x: Option<String>,

    // WS / H2 / HTTPUpgrade / XHTTP / gRPC / mKCP
    pub path: Option<String>,
    pub host: Option<String>,
    pub grpc_service_name: Option<String>,
    pub xhttp_mode: Option<String>,
    pub kcp_header_type: Option<String>,
    pub kcp_seed: Option<String>,

    // Hysteria2
    pub hy2_obfs: Option<String>,
    pub hy2_obfs_password: Option<String>,
    pub hy2_up_mbps: Option<u32>,
    pub hy2_down_mbps: Option<u32>,
    pub hy2_ports: Option<String>,

    // TUIC
    pub tuic_congestion: Option<String>,
    pub tuic_udp_relay_mode: Option<String>,

    // WireGuard
    pub wg_private_key: Option<String>,
    pub wg_public_key: Option<String>,
    pub wg_preshared_key: Option<String>,
    pub wg_local_address: Vec<String>,
    pub wg_reserved: Vec<u8>,
    pub wg_mtu: Option<u16>,

    // SSH
    pub ssh_private_key: Option<String>,
    pub ssh_passphrase: Option<String>,
    pub ssh_host_key: Vec<String>,

    // Core preference
    pub preferred_core: CoreEngine,

    // Measured metadata (never fabricated; None until measured)
    pub latency_ms: Option<u32>,
    pub last_tested: Option<i64>,
    pub available: Option<bool>,
    pub country_code: Option<String>,
    pub country_name: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
    pub isp: Option<String>,
    pub asn: Option<String>,
    pub resolved_ip: Option<String>,
    pub geo_detected_at: Option<i64>,
    pub geo_address: Option<String>,
    pub raw_config: Option<String>,
    pub created_at: i64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "New Server".to_string(),
            group: "Manual".to_string(),
            subscription_id: None,
            favorite: false,
            protocol: Protocol::Vless,
            address: String::new(),
            port: 443,
            uuid: None,
            password: None,
            username: None,
            method: None,
            flow: None,
            encryption: Some("none".to_string()),
            alter_id: Some(0),
            security: SecurityType::Tls,
            transport: TransportType::Tcp,
            sni: None,
            alpn: Vec::new(),
            fingerprint: Some("chrome".to_string()),
            allow_insecure: false,
            reality_public_key: None,
            reality_short_id: None,
            reality_spider_x: None,
            path: None,
            host: None,
            grpc_service_name: None,
            xhttp_mode: None,
            kcp_header_type: None,
            kcp_seed: None,
            hy2_obfs: None,
            hy2_obfs_password: None,
            hy2_up_mbps: None,
            hy2_down_mbps: None,
            hy2_ports: None,
            tuic_congestion: Some("bbr".to_string()),
            tuic_udp_relay_mode: Some("native".to_string()),
            wg_private_key: None,
            wg_public_key: None,
            wg_preshared_key: None,
            wg_local_address: Vec::new(),
            wg_reserved: Vec::new(),
            wg_mtu: Some(1280),
            ssh_private_key: None,
            ssh_passphrase: None,
            ssh_host_key: Vec::new(),
            preferred_core: CoreEngine::Auto,
            latency_ms: None,
            last_tested: None,
            available: None,
            country_code: None,
            country_name: None,
            region: None,
            city: None,
            isp: None,
            asn: None,
            resolved_ip: None,
            geo_detected_at: None,
            geo_address: None,
            raw_config: None,
            created_at: chrono::Utc::now().timestamp(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Subscription {
    pub id: String,
    pub name: String,
    pub url: String,
    pub enabled: bool,
    pub auto_refresh: bool,
    pub refresh_interval_hours: u32,
    pub last_updated: Option<i64>,
    pub last_error: Option<String>,
    pub server_count: usize,
    // Strictly parsed from Subscription-Userinfo header when provided; None otherwise
    pub upload_bytes: Option<u64>,
    pub download_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub expire_timestamp: Option<i64>,
}

impl Default for Subscription {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Subscription".to_string(),
            url: String::new(),
            enabled: true,
            auto_refresh: true,
            refresh_interval_hours: 12,
            last_updated: None,
            last_error: None,
            server_count: 0,
            upload_bytes: None,
            download_bytes: None,
            total_bytes: None,
            expire_timestamp: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionMode {
    SystemProxy,
    Tun,
}

impl Default for ConnectionMode {
    fn default() -> Self {
        Self::SystemProxy
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RoutingMode {
    Rule,
    Global,
    Direct,
}

impl Default for RoutingMode {
    fn default() -> Self {
        Self::Rule
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuleMatchType {
    Domain,
    DomainSuffix,
    DomainKeyword,
    DomainRegex,
    IpCidr,
    CountryGeoIp,
    CountryGeoSite,
    ProcessName,
    ProcessPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    Proxy,
    Direct,
    Block,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RoutingRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub match_type: RuleMatchType,
    pub values: Vec<String>,
    pub action: RuleAction,
}

impl Default for RoutingRule {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Custom Rule".to_string(),
            enabled: true,
            match_type: RuleMatchType::DomainSuffix,
            values: Vec::new(),
            action: RuleAction::Proxy,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RoutingProfile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub lan_bypass: bool,
    pub default_action: RuleAction,
    pub rules: Vec<RoutingRule>,
}

impl Default for RoutingProfile {
    fn default() -> Self {
        Self {
            id: "default-smart".to_string(),
            name: "Smart Bypass LAN".to_string(),
            description: "Bypasses private LAN & local networks, routes internet traffic via VPN.".to_string(),
            lan_bypass: true,
            default_action: RuleAction::Proxy,
            rules: vec![
                RoutingRule {
                    id: "rule-local-domains".to_string(),
                    name: "Local & Intranet Domains".to_string(),
                    enabled: true,
                    match_type: RuleMatchType::DomainSuffix,
                    values: vec![
                        "local".to_string(),
                        "localhost".to_string(),
                        "lan".to_string(),
                        "home.arpa".to_string(),
                    ],
                    action: RuleAction::Direct,
                },
            ],
        }
    }
}

pub fn default_routing_profiles() -> Vec<RoutingProfile> {
    vec![
        RoutingProfile::default(),
        RoutingProfile {
            id: "iran-direct-global-proxy".to_string(),
            name: "Bypass Iran + Global Proxy".to_string(),
            description: "Direct access for Iranian websites (.ir & GeoIP IR) and LAN; everything else through VPN.".to_string(),
            lan_bypass: true,
            default_action: RuleAction::Proxy,
            rules: vec![
                RoutingRule {
                    id: "rule-ir-tld".to_string(),
                    name: "Iran Top-Level Domain (.ir)".to_string(),
                    enabled: true,
                    match_type: RuleMatchType::DomainSuffix,
                    values: vec!["ir".to_string()],
                    action: RuleAction::Direct,
                },
                RoutingRule {
                    id: "rule-ir-geoip".to_string(),
                    name: "Iran GeoIP Range".to_string(),
                    enabled: true,
                    match_type: RuleMatchType::CountryGeoIp,
                    values: vec!["ir".to_string()],
                    action: RuleAction::Direct,
                },
                RoutingRule {
                    id: "rule-ir-geosite".to_string(),
                    name: "Iran GeoSite Services".to_string(),
                    enabled: true,
                    match_type: RuleMatchType::CountryGeoSite,
                    values: vec!["ir".to_string()],
                    action: RuleAction::Direct,
                },
            ],
        },
        RoutingProfile {
            id: "adblock-proxy".to_string(),
            name: "Ad-Block + Global Proxy".to_string(),
            description: "Blocks known advertising & tracking domains while routing all other traffic through VPN.".to_string(),
            lan_bypass: true,
            default_action: RuleAction::Proxy,
            rules: vec![
                RoutingRule {
                    id: "rule-ads-block".to_string(),
                    name: "Block Ads & Trackers".to_string(),
                    enabled: true,
                    match_type: RuleMatchType::CountryGeoSite,
                    values: vec!["category-ads-all".to_string()],
                    action: RuleAction::Block,
                },
            ],
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DnsProtocol {
    Udp,
    Tcp,
    Doh,
    Dot,
    Local,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DnsServerEntry {
    pub id: String,
    pub name: String,
    pub protocol: DnsProtocol,
    pub server: String,
    pub port: Option<u16>,
    pub path: Option<String>,      // for DoH, e.g., "/dns-query"
    pub detour: RuleAction,        // Proxy or Direct
    pub enabled: bool,
}

impl Default for DnsServerEntry {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "AdGuard DoH".to_string(),
            protocol: DnsProtocol::Doh,
            server: "94.140.14.14".to_string(),
            port: Some(443),
            path: Some("/dns-query".to_string()),
            detour: RuleAction::Proxy,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DnsSettings {
    pub servers: Vec<DnsServerEntry>,
    pub strategy: String,          // prefer_ipv4, prefer_ipv6, ipv4_only, ipv6_only
    pub enable_cache: bool,
    pub leak_protection: bool,
    pub direct_dns: String,        // plain IP for bootstrap/direct rules
    pub remote_dns: String,        // DoH/DoT/UDP routed through VPN
    pub enable_ipv6_dns: bool,
}

impl Default for DnsSettings {
    fn default() -> Self {
        Self {
            servers: vec![
                DnsServerEntry {
                    id: "dns-adguard-doh".to_string(),
                    name: "AdGuard DoH (Hamrah Aval Optimal)".to_string(),
                    protocol: DnsProtocol::Doh,
                    server: "94.140.14.14".to_string(),
                    port: Some(443),
                    path: Some("/dns-query".to_string()),
                    detour: RuleAction::Proxy,
                    enabled: true,
                },
                DnsServerEntry {
                    id: "dns-google-doh".to_string(),
                    name: "Google DoH (Remote)".to_string(),
                    protocol: DnsProtocol::Doh,
                    server: "8.8.8.8".to_string(),
                    port: Some(443),
                    path: Some("/dns-query".to_string()),
                    detour: RuleAction::Proxy,
                    enabled: true,
                },
                DnsServerEntry {
                    id: "dns-quad9-dot".to_string(),
                    name: "Quad9 DoT (Remote)".to_string(),
                    protocol: DnsProtocol::Dot,
                    server: "9.9.9.9".to_string(),
                    port: Some(853),
                    path: None,
                    detour: RuleAction::Proxy,
                    enabled: true,
                },
                DnsServerEntry {
                    id: "dns-direct-udp".to_string(),
                    name: "Direct Bootstrap DNS (Google)".to_string(),
                    protocol: DnsProtocol::Udp,
                    server: "8.8.8.8".to_string(),
                    port: Some(53),
                    path: None,
                    detour: RuleAction::Direct,
                    enabled: true,
                },
            ],
            strategy: "prefer_ipv4".to_string(),
            enable_cache: true,
            leak_protection: true,
            direct_dns: "8.8.8.8".to_string(),
            remote_dns: "https://94.140.14.14/dns-query".to_string(),
            enable_ipv6_dns: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AntiDisruptionSettings {
    pub enabled: bool,
    pub tls_fragment: bool,
    pub tls_record_fragment: bool,
    pub fragment_fallback_delay_ms: u32,
    pub xray_fragment_length: String,
    pub xray_fragment_interval: String,
    pub block_quic: bool,
    pub tcp_keepalive_secs: u32,
}

impl Default for AntiDisruptionSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            tls_fragment: true,
            tls_record_fragment: true,
            fragment_fallback_delay_ms: 500,
            xray_fragment_length: "10-20".to_string(),
            xray_fragment_interval: "10-20".to_string(),
            block_quic: true,
            tcp_keepalive_secs: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TunSettings {
    pub interface_name: String,
    pub ipv4_address: String,
    pub ipv6_address: String,
    pub enable_ipv6: bool,
    pub mtu: u16,
    pub auto_route: bool,
    pub strict_route: bool,
    pub stack: String, // "system", "gvisor", "mixed"
    pub lan_bypass: bool,
}

impl Default for TunSettings {
    fn default() -> Self {
        Self {
            interface_name: "HunnterTUN".to_string(),
            ipv4_address: "172.19.0.1/30".to_string(),
            ipv6_address: "fdfe:dcba:9876::1/126".to_string(),
            enable_ipv6: false,
            mtu: 9000,
            auto_route: true,
            strict_route: true,
            stack: "mixed".to_string(),
            lan_bypass: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SystemProxySettings {
    pub bypass_domains: String,
    pub set_automatically: bool,
}

impl Default for SystemProxySettings {
    fn default() -> Self {
        Self {
            bypass_domains: "localhost;127.*;10.*;172.16.*;172.17.*;172.18.*;172.19.*;172.20.*;172.21.*;172.22.*;172.23.*;172.24.*;172.25.*;172.26.*;172.27.*;172.28.*;172.29.*;172.30.*;172.31.*;192.168.*;<local>".to_string(),
            set_automatically: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KillSwitchSettings {
    pub enabled: bool,
    pub allow_lan: bool,
    pub block_plaintext_dns: bool,
    pub auto_restore_on_exit: bool,
}

impl Default for KillSwitchSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            allow_lan: true,
            block_plaintext_dns: true,
            auto_restore_on_exit: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeoIpSettings {
    pub preferred_provider: String, // "auto", "ipwho", "ipinfo", "ipapi", "freeipapi"
    pub custom_endpoint: Option<String>,
    pub auto_detect_on_start: bool,
    pub auto_refresh_on_connect: bool,
    pub redact_source_ip_in_logs: bool,
}

impl Default for GeoIpSettings {
    fn default() -> Self {
        Self {
            preferred_provider: "auto".to_string(),
            custom_endpoint: None,
            auto_detect_on_start: true,
            auto_refresh_on_connect: true,
            redact_source_ip_in_logs: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupSettings {
    pub auto_backup: bool,
    pub interval_hours: u32,
    pub max_backups: usize,
    pub backup_folder: Option<String>,
    pub last_backup_at: Option<i64>,
}

impl Default for BackupSettings {
    fn default() -> Self {
        Self {
            auto_backup: true,
            interval_hours: 24,
            max_backups: 10,
            backup_folder: None,
            last_backup_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    // 1. General & Appearance & Language & Themes
    pub theme: String,            // "dark" | "light"
    pub language: String,         // "en" | "fa"
    pub reduce_animations: bool,
    pub close_to_tray: bool,

    // 2. Startup & Auto-Connect & Reconnect & Timeout
    pub start_with_windows: bool,
    pub start_minimized: bool,
    pub auto_connect_on_startup: bool,
    pub auto_reconnect: bool,
    pub connection_timeout_secs: u32,
    pub auto_select_fastest: bool,

    // 3. Connection & Routing Modes
    pub connection_mode: ConnectionMode,
    pub routing_mode: RoutingMode,
    pub active_routing_profile_id: String,
    pub selected_server_id: Option<String>,

    // 4. Network Ports
    pub mixed_port: u16,
    pub socks_port: u16,
    pub http_port: u16,
    pub allow_lan_sharing: bool,
    pub enable_ipv6: bool,

    // 5. Sub-configurations
    pub dns: DnsSettings,
    pub anti_disruption: AntiDisruptionSettings,
    pub tun: TunSettings,
    pub system_proxy: SystemProxySettings,
    pub kill_switch: KillSwitchSettings,
    pub geoip: GeoIpSettings,
    pub backup: BackupSettings,

    // 6. Notifications & Updates & Core & Logging & Privacy
    pub notifications_enabled: bool,
    pub check_updates_on_start: bool,
    pub update_release_url: String,
    pub default_core: CoreEngine,
    pub log_level: String, // "debug", "info", "warn", "error"
    pub log_max_entries: usize,
    pub privacy_redact_logs: bool,
    pub latency_test_url: String,
    pub latency_test_timeout_ms: u32,
    pub latency_test_concurrency: usize,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            language: "en".to_string(),
            reduce_animations: false,
            close_to_tray: true,
            start_with_windows: false,
            start_minimized: false,
            auto_connect_on_startup: false,
            auto_reconnect: true,
            connection_timeout_secs: 15,
            auto_select_fastest: false,
            connection_mode: ConnectionMode::Tun,
            routing_mode: RoutingMode::Rule,
            active_routing_profile_id: "default-smart".to_string(),
            selected_server_id: None,
            mixed_port: 10808,
            socks_port: 10809,
            http_port: 10810,
            allow_lan_sharing: false,
            enable_ipv6: false,
            dns: DnsSettings::default(),
            anti_disruption: AntiDisruptionSettings::default(),
            tun: TunSettings::default(),
            system_proxy: SystemProxySettings::default(),
            kill_switch: KillSwitchSettings::default(),
            geoip: GeoIpSettings::default(),
            backup: BackupSettings::default(),
            notifications_enabled: true,
            check_updates_on_start: false,
            update_release_url: "https://api.github.com/repos/Hunntervpn/Hunnter-VPN-Client/releases/latest".to_string(),
            default_core: CoreEngine::Auto,
            log_level: "info".to_string(),
            log_max_entries: 1500,
            privacy_redact_logs: true,
            latency_test_url: "https://www.gstatic.com/generate_204".to_string(),
            latency_test_timeout_ms: 5000,
            latency_test_concurrency: 8,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpLocationInfo {
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
    pub country: String,
    pub country_code: String,
    pub region: String,
    pub city: String,
    pub isp: String,
    pub asn: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub provider: String,
    pub detected_at: i64,
    pub is_approximate: bool,
}

impl IpLocationInfo {
    pub fn unknown(provider: &str) -> Self {
        Self {
            ipv4: None,
            ipv6: None,
            country: "Unknown".to_string(),
            country_code: "".to_string(),
            region: "Unknown".to_string(),
            city: "Unknown".to_string(),
            isp: "Unknown".to_string(),
            asn: "Unknown".to_string(),
            lat: None,
            lon: None,
            provider: provider.to_string(),
            detected_at: chrono::Utc::now().timestamp(),
            is_approximate: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Disconnecting,
    Reconnecting,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStatus {
    pub state: ConnectionState,
    pub active_server_id: Option<String>,
    pub active_server_name: Option<String>,
    pub active_core: Option<String>,
    pub mode: ConnectionMode,
    pub routing_mode: RoutingMode,
    pub connected_since: Option<i64>,
    pub uptime_secs: u64,
    pub latency_ms: Option<u32>,
    pub error_message: Option<String>,
    pub is_elevated: bool,
    pub kill_switch_armed: bool,
    pub system_proxy_active: bool,
    pub tun_active: bool,
    pub active_connections: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficPoint {
    pub timestamp: i64,
    pub down_bps: u64,
    pub up_bps: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficSnapshot {
    pub down_bps: u64,
    pub up_bps: u64,
    pub session_down_bytes: u64,
    pub session_up_bytes: u64,
    pub total_down_bytes: u64,
    pub total_up_bytes: u64,
    pub active_connections: u32,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficHistoryPayload {
    pub range: String, // "live" | "1h" | "6h" | "24h" | "7d"
    pub points: Vec<TrafficPoint>,
    pub total_down_bytes: u64,
    pub total_up_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LogCategory {
    Connection,
    Error,
    Core,
    Dns,
    Network,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: u64,
    pub timestamp: i64,
    pub level: LogLevel,
    pub category: LogCategory,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatencyTestResult {
    pub server_id: String,
    pub latency_ms: Option<u32>,
    pub available: bool,
    pub method: String, // "url_through_core" | "tcp"
    pub error: Option<String>,
    #[serde(default)]
    pub exit_country_code: Option<String>,
    #[serde(default)]
    pub exit_country_name: Option<String>,
    #[serde(default)]
    pub exit_region: Option<String>,
    #[serde(default)]
    pub exit_city: Option<String>,
    #[serde(default)]
    pub exit_isp: Option<String>,
    #[serde(default)]
    pub exit_asn: Option<String>,
    #[serde(default)]
    pub exit_ip: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsTestResult {
    pub server: String,
    pub protocol: DnsProtocol,
    pub latency_ms: Option<u32>,
    pub resolved_ips: Vec<String>,
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunningProcessInfo {
    pub name: String,
    pub pid: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreVersionInfo {
    pub singbox_version: String,
    pub singbox_available: bool,
    pub xray_version: String,
    pub xray_available: bool,
    pub wintun_available: bool,
    pub app_version: String,
    pub data_dir: String,
    pub portable_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_url: Option<String>,
    pub notes: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultStatus {
    pub password_enabled: bool,
    pub is_locked: bool,
    pub dpapi_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub servers: Vec<ServerConfig>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupBundle {
    pub format_version: u32,
    pub app_version: String,
    pub created_at: i64,
    pub servers: Vec<ServerConfig>,
    pub subscriptions: Vec<Subscription>,
    pub routing_profiles: Vec<RoutingProfile>,
    pub settings: AppSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFileInfo {
    pub path: String,
    pub file_name: String,
    pub created_at: i64,
    pub size_bytes: u64,
    pub encrypted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolCapability {
    pub protocol: Protocol,
    pub display_name: String,
    pub transports: Vec<TransportType>,
    pub securities: Vec<SecurityType>,
    pub supported_cores: Vec<String>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedData {
    pub servers: Vec<ServerConfig>,
    pub subscriptions: Vec<Subscription>,
    pub routing_profiles: Vec<RoutingProfile>,
    pub settings: AppSettings,
}

impl Default for PersistedData {
    fn default() -> Self {
        Self {
            servers: Vec::new(),
            subscriptions: Vec::new(),
            routing_profiles: default_routing_profiles(),
            settings: AppSettings::default(),
        }
    }
}
