/**
 * DEV-ONLY preview backend. Loaded exclusively by `npm run dev` in a plain browser
 * (no Tauri runtime) so the UI can be visually verified. It is tree-shaken out of
 * production builds (guarded by import.meta.env.DEV in main.tsx).
 */
const now = Math.floor(Date.now() / 1000);

function mkServer(
  i: number,
  name: string,
  host: string,
  cc: string,
  country: string,
  city: string,
  group: string,
  ms: number | null,
  extra: Record<string, unknown> = {}
) {
  return {
    id: `srv-${i}`,
    name,
    group,
    subscription_id: null,
    favorite: i % 3 === 0,
    protocol: 'vless',
    address: host,
    port: 443,
    uuid: 'x',
    password: null,
    username: null,
    method: null,
    flow: null,
    encryption: 'none',
    alter_id: null,
    security: 'tls',
    transport: 'ws',
    sni: host,
    alpn: [],
    fingerprint: 'chrome',
    allow_insecure: false,
    reality_public_key: null,
    reality_short_id: null,
    reality_spider_x: null,
    path: '/',
    host,
    grpc_service_name: null,
    xhttp_mode: null,
    kcp_header_type: null,
    kcp_seed: null,
    hy2_obfs: null,
    hy2_obfs_password: null,
    hy2_up_mbps: null,
    hy2_down_mbps: null,
    hy2_ports: null,
    tuic_congestion: null,
    tuic_udp_relay_mode: null,
    wg_private_key: null,
    wg_public_key: null,
    wg_preshared_key: null,
    wg_local_address: [],
    wg_reserved: [],
    wg_mtu: null,
    ssh_private_key: null,
    ssh_passphrase: null,
    ssh_host_key: [],
    preferred_core: 'auto',
    latency_ms: ms,
    last_tested: ms === null ? null : now - i * 40,
    available: ms === null ? null : true,
    country_code: cc,
    country_name: country,
    region: null,
    city,
    isp: 'M247 Europe SRL',
    asn: 'AS9009',
    resolved_ip: '146.70.186.188',
    geo_detected_at: now,
    geo_address: host,
    created_at: now - i * 3600,
    ...extra,
  };
}

const SERVERS = [
  mkServer(1, 'US - New York', 'us.ny.hunnter.net', 'US', 'United States', 'New York', 'Global', 151),
  mkServer(2, 'DE - Frankfurt', 'de.fra.hunnter.net', 'DE', 'Germany', 'Frankfurt', 'Europe', 89),
  mkServer(3, 'TR - Istanbul', 'tr.ist.hunnter.net', 'TR', 'Turkey', 'Istanbul', 'Europe', 97),
  mkServer(4, 'NL - Amsterdam', 'nl.ams.hunnter.net', 'NL', 'Netherlands', 'Amsterdam', 'Europe', 104),
  mkServer(5, 'FR - Paris', 'fr.par.hunnter.net', 'FR', 'France', 'Paris', 'Europe', 112),
  mkServer(6, 'GB - London', 'gb.lon.hunnter.net', 'GB', 'United Kingdom', 'London', 'Europe', 115),
  mkServer(7, 'CA - Toronto', 'ca.tor.hunnter.net', 'CA', 'Canada', 'Toronto', 'America', 128),
  mkServer(8, 'JP - Tokyo', 'jp.tok.hunnter.net', 'JP', 'Japan', 'Tokyo', 'Asia', 145),
  mkServer(9, 'SG - Singapore', 'sg.sin.hunnter.net', 'SG', 'Singapore', 'Singapore', 'Asia', 162),
  mkServer(10, 'AU - Sydney', 'au.syd.hunnter.net', 'AU', 'Australia', 'Sydney', 'Oceania', 170),
];

const params = new URLSearchParams(location.search);
const MODE = params.get('state') || 'connected'; // connected | disconnected | connecting | error
const DEST = params.get('dest') || 'ny';

const SOURCE = {
  ipv4: '5.116.133.22',
  ipv6: null,
  country: 'Iran',
  country_code: 'IR',
  region: 'Tehran',
  city: 'Tehran',
  isp: 'Iran Telecommunication Co.',
  asn: 'AS197207',
  lat: 35.6892,
  lon: 51.389,
  provider: 'mock',
  detected_at: now,
  is_approximate: true,
};

const DESTS: Record<string, any> = {
  ny: { ipv4: '146.70.186.188', ipv6: null, country: 'United States', country_code: 'US', region: 'New York', city: 'New York', isp: 'M247 Europe SRL', asn: 'AS9009', lat: 40.7128, lon: -74.006, provider: 'mock', detected_at: now, is_approximate: true },
  de: { ipv4: '91.198.10.4', ipv6: null, country: 'Germany', country_code: 'DE', region: 'Hesse', city: 'Frankfurt', isp: 'Hetzner Online', asn: 'AS24940', lat: 50.1109, lon: 8.6821, provider: 'mock', detected_at: now, is_approximate: true },
  sg: { ipv4: '103.4.5.6', ipv6: null, country: 'Singapore', country_code: 'SG', region: 'Singapore', city: 'Singapore', isp: 'DigitalOcean', asn: 'AS14061', lat: 1.3521, lon: 103.8198, provider: 'mock', detected_at: now, is_approximate: true },
  au: { ipv4: '1.2.3.4', ipv6: null, country: 'Australia', country_code: 'AU', region: 'NSW', city: 'Sydney', isp: 'Vultr', asn: 'AS20473', lat: -33.8688, lon: 151.2093, provider: 'mock', detected_at: now, is_approximate: true },
};

const connected = MODE === 'connected';
const STATUS = {
  state: MODE,
  active_server_id: connected || MODE === 'connecting' ? 'srv-1' : null,
  active_server_name: connected ? 'US - New York' : null,
  active_core: 'sing-box',
  mode: 'system_proxy',
  routing_mode: 'rule',
  connected_since: connected ? now - 2057 : null,
  uptime_secs: connected ? 2057 : 0,
  latency_ms: connected ? 42 : null,
  error_message: MODE === 'error' ? 'Core exited unexpectedly' : null,
  is_elevated: true,
  kill_switch_armed: false,
  system_proxy_active: connected,
  tun_active: false,
  active_connections: 14,
};

const SETTINGS = {
  theme: 'dark',
  language: 'en',
  reduce_animations: false,
  close_to_tray: true,
  start_with_windows: false,
  start_minimized: false,
  auto_connect_on_startup: true,
  auto_reconnect: true,
  connection_timeout_secs: 15,
  auto_select_fastest: false,
  connection_mode: 'system_proxy',
  routing_mode: 'rule',
  active_routing_profile_id: 'default',
  selected_server_id: 'srv-1',
  mixed_port: 10808,
  socks_port: 10809,
  http_port: 10810,
  allow_lan_sharing: false,
  enable_ipv6: false,
  dns: { servers: [], strategy: 'prefer_ipv4', enable_cache: true, leak_protection: true, direct_dns: '8.8.8.8', remote_dns: 'https://94.140.14.14/dns-query', enable_ipv6_dns: false },
  anti_disruption: { enabled: true, tls_fragment: true, tls_record_fragment: true, fragment_fallback_delay_ms: 500, xray_fragment_length: '10-20', xray_fragment_interval: '10-20', block_quic: true, tcp_keepalive_secs: 30 },
  tun: { interface_name: 'hunnter', ipv4_address: '172.19.0.1/30', ipv6_address: '', enable_ipv6: false, mtu: 9000, auto_route: true, strict_route: true, stack: 'mixed', lan_bypass: true },
  system_proxy: { bypass_domains: '', set_automatically: true },
  kill_switch: { enabled: true, allow_lan: true, block_plaintext_dns: true, auto_restore_on_exit: true },
  geoip: { preferred_provider: 'ipwho', custom_endpoint: null, auto_detect_on_start: true, auto_refresh_on_connect: true, redact_source_ip_in_logs: true },
  backup: { auto_backup: false, interval_hours: 24, max_backups: 5, backup_folder: null, last_backup_at: null },
  notifications_enabled: true,
  check_updates_on_start: false,
  update_release_url: '',
  default_core: 'auto',
  log_level: 'info',
  log_max_entries: 1000,
  privacy_redact_logs: true,
  latency_test_url: 'http://cp.cloudflare.com/generate_204',
  latency_test_timeout_ms: 5000,
  latency_test_concurrency: 8,
};

function history(range: string) {
  const n = range === 'live' ? 60 : 90;
  const pts = [] as { timestamp: number; down_bps: number; up_bps: number }[];
  for (let i = 0; i < n; i++) {
    const base = 1.2e6 + Math.sin(i / 3) * 0.8e6 + Math.sin(i / 1.3) * 0.5e6;
    const spike = i % 17 === 0 ? 2.2e6 : 0;
    pts.push({
      timestamp: now - (n - i),
      down_bps: Math.max(1e4, base + spike),
      up_bps: Math.max(1e3, 3e5 + Math.sin(i / 2.2) * 2.2e5),
    });
  }
  return { range, points: pts, total_down_bytes: 3.1e7, total_up_bytes: 1.33e7 };
}

const TRAFFIC = {
  down_bps: 2.85 * 1024 * 1024,
  up_bps: 514,
  session_down_bytes: 3.1e7,
  session_up_bytes: 1.3e7,
  total_down_bytes: 31.1 * 1024 * 1024,
  total_up_bytes: 13.3 * 1024 * 1024,
  active_connections: 14,
  timestamp: now,
};

const DATA = {
  servers: SERVERS,
  subscriptions: [],
  routing_profiles: [{ id: 'default', name: 'Default', description: '', lan_bypass: true, default_action: 'proxy', rules: [] }],
  settings: SETTINGS,
};

const handlers: Record<string, (args: any) => unknown> = {
  get_vault_status: () => ({ password_enabled: false, is_locked: false, dpapi_active: true }),
  get_connection_status: () => STATUS,
  get_core_info: () => ({ singbox_version: '1.12', singbox_available: true, xray_version: '25', xray_available: true, wintun_available: true, app_version: '2.1.0', data_dir: 'C:/data', portable_mode: true }),
  get_protocol_capabilities: () => [],
  get_traffic_snapshot: () => TRAFFIC,
  get_app_data: () => DATA,
  get_cached_ip_locations: () => [SOURCE, connected ? DESTS[DEST] : null],
  detect_source_ip: () => SOURCE,
  detect_destination_ip: () => DESTS[DEST],
  get_traffic_history: (a) => history(a?.range || 'live'),
  resolve_all_servers_geoip: () => 0,
  update_settings: (a) => a.settings,
  toggle_favorite_server: () => true,
  test_server_latency: (a) => ({ server_id: a.serverId, latency_ms: 88, available: true, method: 'url_through_core', error: null }),
  test_all_servers: () => [],
  export_server_uri: () => 'vless://mock@host:443?type=ws#mock',
  export_server_labeled: () => 'vless://mock@host:443?type=ws#%F0%9F%87%BA%F0%9F%87%B8%20mock',
};

let cbId = 1;
(window as any).__TAURI_INTERNALS__ = {
  metadata: {
    currentWindow: { label: 'main' },
    currentWebview: { windowLabel: 'main', label: 'main' },
    windows: [{ label: 'main' }],
    webviews: [{ windowLabel: 'main', label: 'main' }],
  },
  transformCallback: () => cbId++,
  unregisterCallback: () => {},
  convertFileSrc: (p: string) => p,
  invoke: async (cmd: string, args: any) => {
    if (cmd.startsWith('plugin:event|listen')) return cbId++;
    if (cmd.startsWith('plugin:')) return null;
    const h = handlers[cmd];
    if (h) return h(args);
    return null;
  },
};
