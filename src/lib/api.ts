import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type {
  AppSettings,
  BackupFileInfo,
  BackupValidationPreview,
  ConnectionStatus,
  CoreVersionInfo,
  DnsServerEntry,
  DnsTestResult,
  ImportResult,
  IpLocationInfo,
  LatencyTestResult,
  LogCategory,
  LogEntry,
  PersistedData,
  ProtocolCapability,
  RoutingProfile,
  RunningProcessInfo,
  ServerConfig,
  Subscription,
  TrafficHistoryPayload,
  TrafficSnapshot,
  UpdateCheckResult,
  VaultStatus,
} from '../types';

export const api = {
  // Vault & App Lock
  getVaultStatus: () => invoke<VaultStatus>('get_vault_status'),
  unlockVault: (password: string) => invoke<PersistedData>('unlock_vault', { password }),
  lockVault: () => invoke<VaultStatus>('lock_vault'),
  setAppPassword: (currentPassword: string | null, newPassword: string | null) =>
    invoke<VaultStatus>('set_app_password', {
      currentPassword,
      newPassword,
    }),

  // App state & metadata
  getAppData: () => invoke<PersistedData>('get_app_data'),
  updateSettings: (settings: AppSettings) => invoke<AppSettings>('update_settings', { settings }),
  getProtocolCapabilities: () => invoke<ProtocolCapability[]>('get_protocol_capabilities'),
  getCoreInfo: () => invoke<CoreVersionInfo>('get_core_info'),

  // Servers
  saveServer: (server: ServerConfig) => invoke<ServerConfig>('save_server', { server }),
  deleteServer: (serverId: string) => invoke<void>('delete_server', { serverId }),
  duplicateServer: (serverId: string) => invoke<ServerConfig>('duplicate_server', { serverId }),
  toggleFavoriteServer: (serverId: string) => invoke<boolean>('toggle_favorite_server', { serverId }),
  importServersText: (rawText: string, group?: string) =>
    invoke<ImportResult>('import_servers_text', { rawText, group }),
  importServersFile: (filePath: string, group?: string) =>
    invoke<ImportResult>('import_servers_file', { filePath, group }),
  exportServerUri: (serverId: string) => invoke<string>('export_server_uri', { serverId }),
  exportServerLabeled: (serverId: string) => invoke<string>('export_server_labeled', { serverId }),
  exportServersBundle: (format: 'uri' | 'json' | 'singbox', filePath?: string) =>
    invoke<string>('export_servers_bundle', { format, filePath }),
  exportSelectedServers: (
    serverIds: string[],
    format: 'uri' | 'json',
    withCountryLabel: boolean,
    filePath?: string
  ) =>
    invoke<string>('export_selected_servers', {
      serverIds,
      format,
      withCountryLabel,
      filePath,
    }),

  // Endpoint GeoIP Country Detection
  resolveServerGeoip: (serverId: string, forceRefresh = false) =>
    invoke<ServerConfig>('resolve_server_geoip', { serverId, forceRefresh }),
  resolveAllServersGeoip: (forceRefresh = false) =>
    invoke<number>('resolve_all_servers_geoip', { forceRefresh }),

  // Latency
  testServerLatency: (serverId: string, useCoreUrlTest: boolean) =>
    invoke<LatencyTestResult>('test_server_latency', { serverId, useCoreUrlTest }),
  testSelectedServers: (serverIds: string[], useCoreUrlTest: boolean) =>
    invoke<LatencyTestResult[]>('test_selected_servers', { serverIds, useCoreUrlTest }),
  testAllServers: (useCoreUrlTest: boolean) =>
    invoke<LatencyTestResult[]>('test_all_servers', { useCoreUrlTest }),

  // Subscriptions
  saveSubscription: (sub: Subscription) => invoke<Subscription>('save_subscription', { sub }),
  deleteSubscription: (subscriptionId: string, removeServers: boolean) =>
    invoke<void>('delete_subscription', { subscriptionId, removeServers }),
  refreshSubscription: (subscriptionId: string) =>
    invoke<Subscription>('refresh_subscription', { subscriptionId }),
  refreshAllSubscriptions: () => invoke<Subscription[]>('refresh_all_subscriptions'),

  // Connection
  getConnectionStatus: () => invoke<ConnectionStatus>('get_connection_status'),
  connectVpn: (serverId?: string) => invoke<ConnectionStatus>('connect_vpn', { serverId }),
  connectFastestServer: () => invoke<ConnectionStatus>('connect_fastest_server'),
  disconnectVpn: () => invoke<ConnectionStatus>('disconnect_vpn'),

  // GeoIP
  detectSourceIp: () => invoke<IpLocationInfo>('detect_source_ip'),
  detectDestinationIp: () => invoke<IpLocationInfo>('detect_destination_ip'),
  getCachedIpLocations: () =>
    invoke<[IpLocationInfo | null, IpLocationInfo | null]>('get_cached_ip_locations'),

  // Routing & Processes
  saveRoutingProfiles: (profiles: RoutingProfile[], activeProfileId: string) =>
    invoke<RoutingProfile[]>('save_routing_profiles', { profiles, activeProfileId }),
  getRunningProcesses: () => invoke<RunningProcessInfo[]>('get_running_processes'),
  downloadCountryRuleset: (kind: 'geoip' | 'geosite', code: string) =>
    invoke<string>('download_country_ruleset', { kind, code }),

  // DNS
  testDns: (entry: DnsServerEntry, domain: string) =>
    invoke<DnsTestResult>('test_dns', { entry, domain }),
  flushWindowsDnsCache: () => invoke<string>('flush_windows_dns_cache'),

  // Stats
  getTrafficSnapshot: () => invoke<TrafficSnapshot>('get_traffic_snapshot'),
  getTrafficHistory: (range: 'live' | '1h' | '6h' | '24h' | '7d') =>
    invoke<TrafficHistoryPayload>('get_traffic_history', { range }),
  resetTrafficStats: () => invoke<TrafficSnapshot>('reset_traffic_stats'),

  // Logs & Diagnostics
  getLogs: (category?: LogCategory | null, query?: string) =>
    invoke<LogEntry[]>('get_logs', { category: category ?? null, query: query ?? null }),
  clearLogs: () => invoke<void>('clear_logs'),
  exportLogs: (filePath?: string) => invoke<string>('export_logs', { filePath }),
  getDiagnosticReport: () => invoke<string>('get_diagnostic_report'),

  // Backup & Restore
  createBackup: (targetPath?: string | null, password?: string | null) =>
    invoke<BackupFileInfo>('create_backup', {
      targetPath: targetPath ?? null,
      password: password ?? null,
    }),
  listAvailableBackups: () => invoke<BackupFileInfo[]>('list_available_backups'),
  validateBackup: (filePath: string, password?: string | null) =>
    invoke<BackupValidationPreview>('validate_backup', {
      filePath,
      password: password ?? null,
    }),
  restoreBackup: (filePath: string, password?: string | null) =>
    invoke<PersistedData>('restore_backup', {
      filePath,
      password: password ?? null,
    }),

  // Windows System
  checkAdminStatus: () => invoke<boolean>('check_admin_status'),
  elevateApplication: () => invoke<void>('elevate_application'),
  emergencyRestoreNetwork: () => invoke<string>('emergency_restore_network'),
  checkAppUpdates: () => invoke<UpdateCheckResult>('check_app_updates'),
  openExternalUrl: (url: string) => invoke<void>('open_external_url', { url }),

  // Window controls
  showWindow: () => getCurrentWindow().show(),
  minimizeWindow: () => getCurrentWindow().minimize(),
  toggleMaximizeWindow: () => getCurrentWindow().toggleMaximize(),
  closeWindow: () => getCurrentWindow().close(),
  startDrag: () => getCurrentWindow().startDragging(),

  // Events
  onConnectionStatus: (cb: (status: ConnectionStatus) => void): Promise<UnlistenFn> =>
    listen<ConnectionStatus>('connection-status', (e) => cb(e.payload)),
  onTrafficUpdate: (cb: (snap: TrafficSnapshot) => void): Promise<UnlistenFn> =>
    listen<TrafficSnapshot>('traffic-update', (e) => cb(e.payload)),
  onSourceIpUpdated: (cb: (info: IpLocationInfo) => void): Promise<UnlistenFn> =>
    listen<IpLocationInfo>('source-ip-updated', (e) => cb(e.payload)),
  onDestIpUpdated: (cb: (info: IpLocationInfo | null) => void): Promise<UnlistenFn> =>
    listen<IpLocationInfo | null>('dest-ip-updated', (e) => cb(e.payload)),
  onDataRestored: (cb: (data: PersistedData) => void): Promise<UnlistenFn> =>
    listen<PersistedData>('data-restored', (e) => cb(e.payload)),
  onServersUpdated: (cb: () => void): Promise<UnlistenFn> =>
    listen('servers-updated', () => cb()),
};
