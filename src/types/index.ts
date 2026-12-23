export type Protocol =
  | 'vless'
  | 'vmess'
  | 'trojan'
  | 'shadowsocks'
  | 'socks5'
  | 'http'
  | 'https'
  | 'hysteria2'
  | 'tuic'
  | 'wireguard'
  | 'ssh';

export type TransportType =
  | 'tcp'
  | 'ws'
  | 'grpc'
  | 'h2'
  | 'quic'
  | 'xhttp'
  | 'httpupgrade'
  | 'mkcp';

export type SecurityType = 'none' | 'tls' | 'reality';
export type CoreEngine = 'auto' | 'singbox' | 'xray';
export type ConnectionMode = 'system_proxy' | 'tun';
export type RoutingMode = 'rule' | 'global' | 'direct';
export type ConnectionState =
  | 'disconnected'
  | 'connecting'
  | 'connected'
  | 'disconnecting'
  | 'reconnecting'
  | 'error';

export interface ServerConfig {
  id: string;
  name: string;
  group: string;
  subscription_id: string | null;
  favorite: boolean;
  protocol: Protocol;
  address: string;
  port: number;
  uuid: string | null;
  password: string | null;
  username: string | null;
  method: string | null;
  flow: string | null;
  encryption: string | null;
  alter_id: number | null;
  security: SecurityType;
  transport: TransportType;
  sni: string | null;
  alpn: string[];
  fingerprint: string | null;
  allow_insecure: boolean;
  reality_public_key: string | null;
  reality_short_id: string | null;
  reality_spider_x: string | null;
  path: string | null;
  host: string | null;
  grpc_service_name: string | null;
  xhttp_mode: string | null;
  kcp_header_type: string | null;
  kcp_seed: string | null;
  hy2_obfs: string | null;
  hy2_obfs_password: string | null;
  hy2_up_mbps: number | null;
  hy2_down_mbps: number | null;
  hy2_ports: string | null;
  tuic_congestion: string | null;
  tuic_udp_relay_mode: string | null;
  wg_private_key: string | null;
  wg_public_key: string | null;
  wg_preshared_key: string | null;
  wg_local_address: string[];
  wg_reserved: number[];
  wg_mtu: number | null;
  ssh_private_key: string | null;
  ssh_passphrase: string | null;
  ssh_host_key: string[];
  preferred_core: CoreEngine;
  latency_ms: number | null;
  last_tested: number | null;
  available: boolean | null;
  country_code: string | null;
  country_name: string | null;
  region: string | null;
  city: string | null;
  isp: string | null;
  asn: string | null;
  resolved_ip: string | null;
  geo_detected_at: number | null;
  geo_address: string | null;
  raw_config?: string | null;
  created_at: number;
}

export interface Subscription {
  id: string;
  name: string;
  url: string;
  enabled: boolean;
  auto_refresh: boolean;
  refresh_interval_hours: number;
  last_updated: number | null;
  last_error: string | null;
  server_count: number;
  upload_bytes: number | null;
  download_bytes: number | null;
  total_bytes: number | null;
  expire_timestamp: number | null;
}

export type RuleMatchType =
  | 'domain'
  | 'domain_suffix'
  | 'domain_keyword'
  | 'domain_regex'
  | 'ip_cidr'
  | 'country_geo_ip'
  | 'country_geo_site'
  | 'process_name'
  | 'process_path';

export type RuleAction = 'proxy' | 'direct' | 'block';

export interface RoutingRule {
  id: string;
  name: string;
  enabled: boolean;
  match_type: RuleMatchType;
  values: string[];
  action: RuleAction;
}

export interface RoutingProfile {
  id: string;
  name: string;
  description: string;
  lan_bypass: boolean;
  default_action: RuleAction;
  rules: RoutingRule[];
}

export type DnsProtocol = 'udp' | 'tcp' | 'doh' | 'dot' | 'local';

export interface DnsServerEntry {
  id: string;
  name: string;
  protocol: DnsProtocol;
  server: string;
  port: number | null;
  path: string | null;
  detour: RuleAction;
  enabled: boolean;
}

export interface DnsSettings {
  servers: DnsServerEntry[];
  strategy: string;
  enable_cache: boolean;
  leak_protection: boolean;
  direct_dns: string;
  remote_dns: string;
  enable_ipv6_dns: boolean;
}

export interface AntiDisruptionSettings {
  enabled: boolean;
  tls_fragment: boolean;
  tls_record_fragment: boolean;
  fragment_fallback_delay_ms: number;
  xray_fragment_length: string;
  xray_fragment_interval: string;
  block_quic: boolean;
  tcp_keepalive_secs: number;
}

export interface TunSettings {
  interface_name: string;
  ipv4_address: string;
  ipv6_address: string;
  enable_ipv6: boolean;
  mtu: number;
  auto_route: boolean;
  strict_route: boolean;
  stack: string;
  lan_bypass: boolean;
}

export interface SystemProxySettings {
  bypass_domains: string;
  set_automatically: boolean;
}

export interface KillSwitchSettings {
  enabled: boolean;
  allow_lan: boolean;
  block_plaintext_dns: boolean;
  auto_restore_on_exit: boolean;
}

export interface GeoIpSettings {
  preferred_provider: string;
  custom_endpoint: string | null;
  auto_detect_on_start: boolean;
  auto_refresh_on_connect: boolean;
  redact_source_ip_in_logs: boolean;
}

export interface BackupSettings {
  auto_backup: boolean;
  interval_hours: number;
  max_backups: number;
  backup_folder: string | null;
  last_backup_at: number | null;
}

export type AppTheme = 'dark' | 'cosmic' | 'light';

export interface AppSettings {
  theme: AppTheme;
  language: 'en' | 'fa';
  reduce_animations: boolean;
  close_to_tray: boolean;
  start_with_windows: boolean;
  start_minimized: boolean;
  auto_connect_on_startup: boolean;
  auto_reconnect: boolean;
  connection_timeout_secs: number;
  auto_select_fastest: boolean;
  connection_mode: ConnectionMode;
  routing_mode: RoutingMode;
  active_routing_profile_id: string;
  selected_server_id: string | null;
  mixed_port: number;
  socks_port: number;
  http_port: number;
  allow_lan_sharing: boolean;
  enable_ipv6: boolean;
  dns: DnsSettings;
  anti_disruption: AntiDisruptionSettings;
  tun: TunSettings;
  system_proxy: SystemProxySettings;
  kill_switch: KillSwitchSettings;
  geoip: GeoIpSettings;
  backup: BackupSettings;
  notifications_enabled: boolean;
  check_updates_on_start: boolean;
  update_release_url: string;
  default_core: CoreEngine;
  log_level: string;
  log_max_entries: number;
  privacy_redact_logs: boolean;
  latency_test_url: string;
  latency_test_timeout_ms: number;
  latency_test_concurrency: number;
}

export interface PersistedData {
  servers: ServerConfig[];
  subscriptions: Subscription[];
  routing_profiles: RoutingProfile[];
  settings: AppSettings;
}

export interface IpLocationInfo {
  ipv4: string | null;
  ipv6: string | null;
  country: string;
  country_code: string;
  region: string;
  city: string;
  isp: string;
  asn: string;
  lat: number | null;
  lon: number | null;
  provider: string;
  detected_at: number;
  is_approximate: boolean;
}

export interface ConnectionStatus {
  state: ConnectionState;
  active_server_id: string | null;
  active_server_name: string | null;
  active_core: string | null;
  mode: ConnectionMode;
  routing_mode: RoutingMode;
  connected_since: number | null;
  uptime_secs: number;
  latency_ms: number | null;
  error_message: string | null;
  is_elevated: boolean;
  kill_switch_armed: boolean;
  system_proxy_active: boolean;
  tun_active: boolean;
  active_connections: number;
}

export interface TrafficPoint {
  timestamp: number;
  down_bps: number;
  up_bps: number;
}

export interface TrafficSnapshot {
  down_bps: number;
  up_bps: number;
  session_down_bytes: number;
  session_up_bytes: number;
  total_down_bytes: number;
  total_up_bytes: number;
  active_connections: number;
  timestamp: number;
}

export interface TrafficHistoryPayload {
  range: string;
  points: TrafficPoint[];
  total_down_bytes: number;
  total_up_bytes: number;
}

export type LogCategory = 'connection' | 'error' | 'core' | 'dns' | 'network';
export type LogLevel = 'debug' | 'info' | 'warn' | 'error';

export interface LogEntry {
  id: number;
  timestamp: number;
  level: LogLevel;
  category: LogCategory;
  message: string;
}

export interface LatencyTestResult {
  server_id: string;
  latency_ms: number | null;
  available: boolean;
  method: string;
  error: string | null;
}

export interface DnsTestResult {
  server: string;
  protocol: DnsProtocol;
  latency_ms: number | null;
  resolved_ips: string[];
  success: boolean;
  error: string | null;
}

export interface RunningProcessInfo {
  name: string;
  pid: number;
}

export interface CoreVersionInfo {
  singbox_version: string;
  singbox_available: boolean;
  xray_version: string;
  xray_available: boolean;
  wintun_available: boolean;
  app_version: string;
  data_dir: string;
  portable_mode: boolean;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string | null;
  update_available: boolean;
  release_url: string | null;
  notes: string | null;
  error: string | null;
}

export interface VaultStatus {
  password_enabled: boolean;
  is_locked: boolean;
  dpapi_active: boolean;
}

export interface ImportResult {
  servers: ServerConfig[];
  warnings: string[];
}

export interface BackupFileInfo {
  path: string;
  file_name: string;
  created_at: number;
  size_bytes: number;
  encrypted: boolean;
}

export interface BackupValidationPreview {
  valid: boolean;
  encrypted: boolean;
  format_version: number;
  created_at: number;
  app_version: string | null;
  server_count: number | null;
  subscription_count: number | null;
  profile_count: number | null;
  error: string | null;
}

export interface ProtocolCapability {
  protocol: Protocol;
  display_name: string;
  transports: TransportType[];
  securities: SecurityType[];
  supported_cores: string[];
  notes: string;
}

export type PageId =
  | 'dashboard'
  | 'servers'
  | 'subscriptions'
  | 'routing'
  | 'dns'
  | 'tun'
  | 'logs'
  | 'settings'
  | 'about';
