import { useEffect, useState } from 'preact/hooks';
import { api } from '../lib/api';
import { formatBytes, formatTimestamp } from '../lib/format';
import type {
  AppSettings,
  BackupFileInfo,
  BackupValidationPreview,
  CoreEngine,
  CoreVersionInfo,
  UpdateCheckResult,
  VaultStatus,
} from '../types';

interface Props {
  settings: AppSettings;
  coreInfo: CoreVersionInfo | null;
  vaultStatus: VaultStatus;
  onSaveSettings: (s: AppSettings) => Promise<void>;
  onReloadAll: () => Promise<void>;
  onVaultStatusChange: (vs: VaultStatus) => void;
  notify: (msg: string, type?: 'info' | 'success' | 'error') => void;
}

type SettingsTab = 'general' | 'network' | 'security' | 'geo_core' | 'backup';

export function SettingsPage({
  settings,
  coreInfo,
  vaultStatus,
  onSaveSettings,
  onReloadAll,
  onVaultStatusChange,
  notify,
}: Props) {
  const [tab, setTab] = useState<SettingsTab>('general');
  const [backups, setBackups] = useState<BackupFileInfo[]>([]);
  const [backupPw, setBackupPw] = useState('');
  const [restorePath, setRestorePath] = useState('');
  const [restorePw, setRestorePw] = useState('');
  const [preview, setPreview] = useState<BackupValidationPreview | null>(null);

  const [curAppPw, setCurAppPw] = useState('');
  const [newAppPw, setNewAppPw] = useState('');
  const [updateResult, setUpdateResult] = useState<UpdateCheckResult | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);

  const refreshBackups = () => {
    api.listAvailableBackups().then(setBackups).catch(() => {});
  };

  useEffect(() => {
    if (tab === 'backup') refreshBackups();
  }, [tab]);

  const patch = (partial: Partial<AppSettings>) => onSaveSettings({ ...settings, ...partial });

  const handleSetPassword = async (remove: boolean) => {
    try {
      const vs = await api.setAppPassword(
        vaultStatus.password_enabled ? curAppPw : null,
        remove ? null : newAppPw
      );
      onVaultStatusChange(vs);
      setCurAppPw('');
      setNewAppPw('');
      notify(remove ? 'Application password removed.' : 'Application password saved & vault encrypted.', 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleCreateBackup = async () => {
    try {
      const info = await api.createBackup(null, backupPw || null);
      refreshBackups();
      notify(`Created backup: ${info.file_name} (${formatBytes(info.size_bytes)})`, 'success');
      setBackupPw('');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleValidateBackup = async (path: string, pw: string) => {
    setRestorePath(path);
    const p = await api.validateBackup(path, pw || null);
    setPreview(p);
  };

  const handleRestore = async () => {
    if (!restorePath) return;
    try {
      await api.restoreBackup(restorePath, restorePw || null);
      await onReloadAll();
      setPreview(null);
      setRestorePw('');
      notify('Backup restored successfully!', 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleCheckUpdates = async () => {
    setCheckingUpdate(true);
    try {
      const res = await api.checkAppUpdates();
      setUpdateResult(res);
    } finally {
      setCheckingUpdate(false);
    }
  };

  return (
    <div class="col" style="gap:12px">
      {/* Sub-navigation Tabs */}
      <div class="card row" style="flex-wrap:wrap">
        <button class={`btn btn-sm ${tab === 'general' ? 'btn-gold' : ''}`} onClick={() => setTab('general')}>
          🎨 General, Theme & Startup
        </button>
        <button class={`btn btn-sm ${tab === 'network' ? 'btn-gold' : ''}`} onClick={() => setTab('network')}>
          🔌 System Proxy & Network
        </button>
        <button class={`btn btn-sm ${tab === 'security' ? 'btn-gold' : ''}`} onClick={() => setTab('security')}>
          🛡 Kill Switch, Privacy & Password
        </button>
        <button class={`btn btn-sm ${tab === 'geo_core' ? 'btn-gold' : ''}`} onClick={() => setTab('geo_core')}>
          🌍 GeoIP, VPN Core & Updates
        </button>
        <button class={`btn btn-sm ${tab === 'backup' ? 'btn-gold' : ''}`} onClick={() => setTab('backup')}>
          💾 Backup & Restore
        </button>
      </div>

      {/* TAB 1: General, Appearance, Language, Startup, Reconnect, Notifications */}
      {tab === 'general' && (
        <div class="col" style="gap:12px">
          <div class="card col">
            <div class="card-title">🎨 Appearance & Language</div>
            <div class="grid-3">
              <div>
                <label class="field-label">Theme</label>
                <select
                  class="select"
                  value={settings.theme === 'light' ? 'light' : 'dark'}
                  onChange={(e) => patch({ theme: (e.target as HTMLSelectElement).value as 'dark' | 'light' })}
                >
                  <option value="dark">Cosmic Liquid Glass (Dark)</option>
                  <option value="light">Arctic Crystal Glass (Light)</option>
                </select>
              </div>
              <div>
                <label class="field-label">Language</label>
                <select
                  class="select"
                  value={settings.language}
                  onChange={(e) => patch({ language: (e.target as HTMLSelectElement).value as 'en' | 'fa' })}
                >
                  <option value="en">English</option>
                  <option value="fa">فارسی (Persian RTL)</option>
                </select>
              </div>
              <div style="display:flex;align-items:flex-end">
                <label class="row" style="cursor:pointer;padding-bottom:6px">
                  <div class={`switch ${settings.reduce_animations ? 'on' : ''}`} onClick={() => patch({ reduce_animations: !settings.reduce_animations })}>
                    <div class="switch-thumb" />
                  </div>
                  <span>Reduce Animations (Ultra-Low CPU)</span>
                </label>
              </div>
            </div>
          </div>

          <div class="card col">
            <div class="card-title">🚀 Startup, Auto-Connect & Notifications</div>
            <div class="grid-2">
              <label class="row" style="cursor:pointer">
                <div class={`switch ${settings.start_with_windows ? 'on' : ''}`} onClick={() => patch({ start_with_windows: !settings.start_with_windows })}>
                  <div class="switch-thumb" />
                </div>
                <span>Launch Hunnter_VPN at Windows Startup</span>
              </label>
              <label class="row" style="cursor:pointer">
                <div class={`switch ${settings.start_minimized ? 'on' : ''}`} onClick={() => patch({ start_minimized: !settings.start_minimized })}>
                  <div class="switch-thumb" />
                </div>
                <span>Start Minimized to System Tray</span>
              </label>
              <label class="row" style="cursor:pointer">
                <div class={`switch ${settings.close_to_tray ? 'on' : ''}`} onClick={() => patch({ close_to_tray: !settings.close_to_tray })}>
                  <div class="switch-thumb" />
                </div>
                <span>Minimize to Tray when Closing Window</span>
              </label>
              <label class="row" style="cursor:pointer">
                <div class={`switch ${settings.auto_connect_on_startup ? 'on' : ''}`} onClick={() => patch({ auto_connect_on_startup: !settings.auto_connect_on_startup })}>
                  <div class="switch-thumb" />
                </div>
                <span>Auto-Connect Last Server on Startup</span>
              </label>
              <label class="row" style="cursor:pointer">
                <div class={`switch ${settings.auto_reconnect ? 'on' : ''}`} onClick={() => patch({ auto_reconnect: !settings.auto_reconnect })}>
                  <div class="switch-thumb" />
                </div>
                <span>Automatic Reconnection on Core Drop</span>
              </label>
              <label class="row" style="cursor:pointer">
                <div class={`switch ${settings.notifications_enabled ? 'on' : ''}`} onClick={() => patch({ notifications_enabled: !settings.notifications_enabled })}>
                  <div class="switch-thumb" />
                </div>
                <span>Enable Connection Notifications</span>
              </label>
            </div>
            <div class="grid-3" style="margin-top:8px">
              <div>
                <label class="field-label">Connection Timeout (seconds)</label>
                <input
                  class="input mono"
                  type="number"
                  min="5"
                  max="60"
                  value={settings.connection_timeout_secs}
                  onBlur={(e) => patch({ connection_timeout_secs: Number((e.target as HTMLInputElement).value) || 15 })}
                />
              </div>
              <div>
                <label class="field-label">Latency Test URL</label>
                <input
                  class="input mono"
                  value={settings.latency_test_url}
                  onBlur={(e) => patch({ latency_test_url: (e.target as HTMLInputElement).value.trim() || 'https://www.gstatic.com/generate_204' })}
                />
              </div>
              <div>
                <label class="field-label">Test Concurrency (1–16)</label>
                <input
                  class="input mono"
                  type="number"
                  min="1"
                  max="16"
                  value={settings.latency_test_concurrency}
                  onBlur={(e) => patch({ latency_test_concurrency: Number((e.target as HTMLInputElement).value) || 8 })}
                />
              </div>
            </div>
          </div>
        </div>
      )}

      {/* TAB 2: System Proxy, Network Ports & Anti-Disruption */}
      {tab === 'network' && (
        <div class="col" style="gap:12px">
        <div class="card col">
          <div class="row-between">
            <div class="card-title">🛡️ Anti-Disruption Engine (Hamrah Aval / DPI Bypass)</div>
            <button
              class="btn btn-primary btn-sm"
              onClick={() => {
                patch({
                  anti_disruption: {
                    enabled: true,
                    tls_fragment: true,
                    tls_record_fragment: true,
                    fragment_fallback_delay_ms: 500,
                    xray_fragment_length: '10-20',
                    xray_fragment_interval: '10-20',
                    block_quic: true,
                    tcp_keepalive_secs: 30,
                  },
                  dns: {
                    ...settings.dns,
                    direct_dns: '8.8.8.8',
                    remote_dns: 'https://94.140.14.14/dns-query',
                    servers: [
                      {
                        id: 'dns-adguard-doh',
                        name: 'AdGuard DoH (Hamrah Aval Optimal)',
                        protocol: 'doh',
                        server: '94.140.14.14',
                        port: 443,
                        path: '/dns-query',
                        detour: 'proxy',
                        enabled: true,
                      },
                      {
                        id: 'dns-google-doh',
                        name: 'Google DoH (Remote)',
                        protocol: 'doh',
                        server: '8.8.8.8',
                        port: 443,
                        path: '/dns-query',
                        detour: 'proxy',
                        enabled: true,
                      },
                      {
                        id: 'dns-quad9-dot',
                        name: 'Quad9 DoT (Remote)',
                        protocol: 'dot',
                        server: '9.9.9.9',
                        port: 853,
                        path: null,
                        detour: 'proxy',
                        enabled: true,
                      },
                      {
                        id: 'dns-direct-udp',
                        name: 'Direct Bootstrap DNS (Google)',
                        protocol: 'udp',
                        server: '8.8.8.8',
                        port: 53,
                        path: null,
                        detour: 'direct',
                        enabled: true,
                      },
                    ],
                  },
                });
                notify('Applied Hamrah Aval Optimal Preset (TLS Fragment + Record Split + Block QUIC + AdGuard/Google/Quad9 DoH).', 'success');
              }}
            >
              ⚡ Apply Hamrah Aval Optimal Preset
            </button>
          </div>
          <div style="font-size:11.5px;color:var(--text-secondary)">
            Defeats DPI fake-RST throttling & QUIC stalls on Iranian mobile/fixed networks by splitting TLS ClientHello/records and blocking stalled UDP/443 QUIC. Reconnect after changes.
          </div>
          <div class="grid-2" style="margin-top:4px">
            <label class="row" style="cursor:pointer">
              <div
                class={`switch ${settings.anti_disruption?.enabled ? 'on' : ''}`}
                onClick={() =>
                  patch({
                    anti_disruption: {
                      ...settings.anti_disruption,
                      enabled: !settings.anti_disruption?.enabled,
                    },
                  })
                }
              >
                <div class="switch-thumb" />
              </div>
              <span>Enable Anti-Disruption Shield (Master)</span>
            </label>
            <label class="row" style="cursor:pointer">
              <div
                class={`switch ${settings.anti_disruption?.tls_fragment ? 'on' : ''}`}
                onClick={() =>
                  patch({
                    anti_disruption: {
                      ...settings.anti_disruption,
                      tls_fragment: !settings.anti_disruption?.tls_fragment,
                    },
                  })
                }
              >
                <div class="switch-thumb" />
              </div>
              <span>TLS ClientHello Fragmentation (sing-box & Xray)</span>
            </label>
            <label class="row" style="cursor:pointer">
              <div
                class={`switch ${settings.anti_disruption?.tls_record_fragment ? 'on' : ''}`}
                onClick={() =>
                  patch({
                    anti_disruption: {
                      ...settings.anti_disruption,
                      tls_record_fragment: !settings.anti_disruption?.tls_record_fragment,
                    },
                  })
                }
              >
                <div class="switch-thumb" />
              </div>
              <span>TLS Record Splitting (rec_split)</span>
            </label>
            <label class="row" style="cursor:pointer">
              <div
                class={`switch ${settings.anti_disruption?.block_quic ? 'on' : ''}`}
                onClick={() =>
                  patch({
                    anti_disruption: {
                      ...settings.anti_disruption,
                      block_quic: !settings.anti_disruption?.block_quic,
                    },
                  })
                }
              >
                <div class="switch-thumb" />
              </div>
              <span>Block QUIC / HTTP3 (Prevent UDP/443 Stalls)</span>
            </label>
          </div>
          <div class="grid-3" style="margin-top:6px">
            <div>
              <label class="field-label">Xray Fragment Length (bytes)</label>
              <input
                class="input mono"
                value={settings.anti_disruption?.xray_fragment_length ?? '10-20'}
                onBlur={(e) =>
                  patch({
                    anti_disruption: {
                      ...settings.anti_disruption,
                      xray_fragment_length: (e.target as HTMLInputElement).value.trim() || '10-20',
                    },
                  })
                }
              />
            </div>
            <div>
              <label class="field-label">Xray Fragment Interval (ms)</label>
              <input
                class="input mono"
                value={settings.anti_disruption?.xray_fragment_interval ?? '10-20'}
                onBlur={(e) =>
                  patch({
                    anti_disruption: {
                      ...settings.anti_disruption,
                      xray_fragment_interval: (e.target as HTMLInputElement).value.trim() || '10-20',
                    },
                  })
                }
              />
            </div>
            <div>
              <label class="field-label">sing-box Fallback Delay (ms)</label>
              <input
                class="input mono"
                type="number"
                min="100"
                max="5000"
                value={settings.anti_disruption?.fragment_fallback_delay_ms ?? 500}
                onBlur={(e) =>
                  patch({
                    anti_disruption: {
                      ...settings.anti_disruption,
                      fragment_fallback_delay_ms: Number((e.target as HTMLInputElement).value) || 500,
                    },
                  })
                }
              />
            </div>
          </div>
        </div>

        <div class="card col">
          <div class="card-title">🔌 Local Proxy Ports & Windows System Proxy</div>
          <div class="grid-3">
            <div>
              <label class="field-label">Mixed HTTP/SOCKS Port</label>
              <input
                class="input mono"
                type="number"
                value={settings.mixed_port}
                onBlur={(e) => patch({ mixed_port: Number((e.target as HTMLInputElement).value) || 10808 })}
              />
            </div>
            <div>
              <label class="field-label">SOCKS5 Port (Xray)</label>
              <input
                class="input mono"
                type="number"
                value={settings.socks_port}
                onBlur={(e) => patch({ socks_port: Number((e.target as HTMLInputElement).value) || 10809 })}
              />
            </div>
            <div>
              <label class="field-label">Allow LAN Devices</label>
              <div style="padding-top:6px">
                <label class="row" style="cursor:pointer">
                  <div class={`switch ${settings.allow_lan_sharing ? 'on' : ''}`} onClick={() => patch({ allow_lan_sharing: !settings.allow_lan_sharing })}>
                    <div class="switch-thumb" />
                  </div>
                  <span>Bind to 0.0.0.0 (LAN Sharing)</span>
                </label>
              </div>
            </div>
          </div>

          <label class="row" style="cursor:pointer;margin-top:4px">
            <div
              class={`switch ${settings.system_proxy.set_automatically ? 'on' : ''}`}
              onClick={() =>
                patch({
                  system_proxy: {
                    ...settings.system_proxy,
                    set_automatically: !settings.system_proxy.set_automatically,
                  },
                })
              }
            >
              <div class="switch-thumb" />
            </div>
            <span>Automatically configure Windows System Proxy when connecting in System Proxy mode</span>
          </label>

          <div>
            <label class="field-label">Windows System Proxy Bypass List (`;` separated)</label>
            <textarea
              class="textarea mono"
              value={settings.system_proxy.bypass_domains}
              onBlur={(e) =>
                patch({
                  system_proxy: {
                    ...settings.system_proxy,
                    bypass_domains: (e.target as HTMLTextAreaElement).value,
                  },
                })
              }
            />
          </div>
        </div>
        </div>
      )}

      {/* TAB 3: Kill Switch, Privacy & Application Lock Password */}
      {tab === 'security' && (
        <div class="col" style="gap:12px">
          <div class="card col">
            <div class="card-title">🛡 Kill Switch (Windows Firewall Protection)</div>
            <p style="font-size:12px;color:var(--text-secondary)">
              When armed (requires Administrator privileges), blocks outbound internet traffic immediately if the VPN core crashes or drops unexpectedly, and automatically restores normal connectivity upon disconnect, clean exit, or uninstall.
            </p>
            <div class="grid-2">
              <label class="row" style="cursor:pointer">
                <div
                  class={`switch ${settings.kill_switch.enabled ? 'on' : ''}`}
                  onClick={() =>
                    patch({ kill_switch: { ...settings.kill_switch, enabled: !settings.kill_switch.enabled } })
                  }
                >
                  <div class="switch-thumb" />
                </div>
                <span>Enable Kill Switch Protection</span>
              </label>
              <label class="row" style="cursor:pointer">
                <div
                  class={`switch ${settings.kill_switch.allow_lan ? 'on' : ''}`}
                  onClick={() =>
                    patch({ kill_switch: { ...settings.kill_switch, allow_lan: !settings.kill_switch.allow_lan } })
                  }
                >
                  <div class="switch-thumb" />
                </div>
                <span>Allow Local LAN Access while Armed</span>
              </label>
              <label class="row" style="cursor:pointer">
                <div
                  class={`switch ${settings.kill_switch.block_plaintext_dns ? 'on' : ''}`}
                  onClick={() =>
                    patch({
                      kill_switch: {
                        ...settings.kill_switch,
                        block_plaintext_dns: !settings.kill_switch.block_plaintext_dns,
                      },
                    })
                  }
                >
                  <div class="switch-thumb" />
                </div>
                <span>Block Plaintext UDP:53 DNS Leaks</span>
              </label>
              <label class="row" style="cursor:pointer">
                <div
                  class={`switch ${settings.privacy_redact_logs ? 'on' : ''}`}
                  onClick={() => patch({ privacy_redact_logs: !settings.privacy_redact_logs })}
                >
                  <div class="switch-thumb" />
                </div>
                <span>Redact Source IP & Credentials in Logs</span>
              </label>
            </div>
          </div>

          <div class="card col">
            <div class="row-between">
              <div class="card-title">🔐 Encrypted Vault & Application Password</div>
              <span class="badge badge-green">
                {vaultStatus.password_enabled
                  ? 'AES-256-GCM + Argon2id Password Active'
                  : vaultStatus.dpapi_active
                  ? 'Windows DPAPI OS Encryption Active'
                  : 'Local Vault'}
              </span>
            </div>
            <div class="grid-2">
              {vaultStatus.password_enabled && (
                <div>
                  <label class="field-label">Current Password</label>
                  <input
                    class="input"
                    type="password"
                    value={curAppPw}
                    onInput={(e) => setCurAppPw((e.target as HTMLInputElement).value)}
                  />
                </div>
              )}
              <div>
                <label class="field-label">New Application Password (min 4 chars)</label>
                <input
                  class="input"
                  type="password"
                  value={newAppPw}
                  onInput={(e) => setNewAppPw((e.target as HTMLInputElement).value)}
                />
              </div>
            </div>
            <div class="row">
              <button class="btn btn-gold" onClick={() => handleSetPassword(false)} disabled={newAppPw.length < 4}>
                {vaultStatus.password_enabled ? 'Change Password' : 'Enable App Password'}
              </button>
              {vaultStatus.password_enabled && (
                <button class="btn btn-danger" onClick={() => handleSetPassword(true)}>
                  Remove App Password
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      {/* TAB 4: IP Geolocation, VPN Cores, Logging & Updates */}
      {tab === 'geo_core' && (
        <div class="col" style="gap:12px">
          <div class="card col">
            <div class="card-title">🌍 IP Geolocation & Privacy</div>
            <div class="grid-2">
              <div>
                <label class="field-label">Preferred Geolocation Provider</label>
                <select
                  class="select"
                  value={settings.geoip.preferred_provider}
                  onChange={(e) =>
                    patch({ geoip: { ...settings.geoip, preferred_provider: (e.target as HTMLSelectElement).value } })
                  }
                >
                  <option value="auto">Auto Fallback Cascade (Recommended)</option>
                  <option value="ipwho">ipwho.is (HTTPS)</option>
                  <option value="ipapi">ip-api.com</option>
                  <option value="ipinfo">ipinfo.io (HTTPS)</option>
                  <option value="freeipapi">freeipapi.com (HTTPS)</option>
                </select>
              </div>
              <div>
                <label class="field-label">Custom Geolocation Endpoint URL (optional)</label>
                <input
                  class="input mono"
                  placeholder="https://your-geo-api.example/json"
                  value={settings.geoip.custom_endpoint ?? ''}
                  onBlur={(e) =>
                    patch({
                      geoip: {
                        ...settings.geoip,
                        custom_endpoint: (e.target as HTMLInputElement).value.trim() || null,
                      },
                    })
                  }
                />
              </div>
            </div>
            <div class="row" style="gap:18px;flex-wrap:wrap">
              <label class="row" style="cursor:pointer">
                <div
                  class={`switch ${settings.geoip.auto_detect_on_start ? 'on' : ''}`}
                  onClick={() =>
                    patch({ geoip: { ...settings.geoip, auto_detect_on_start: !settings.geoip.auto_detect_on_start } })
                  }
                >
                  <div class="switch-thumb" />
                </div>
                <span>Auto-Detect Source IP on Launch</span>
              </label>
              <label class="row" style="cursor:pointer">
                <div
                  class={`switch ${settings.geoip.auto_refresh_on_connect ? 'on' : ''}`}
                  onClick={() =>
                    patch({
                      geoip: { ...settings.geoip, auto_refresh_on_connect: !settings.geoip.auto_refresh_on_connect },
                    })
                  }
                >
                  <div class="switch-thumb" />
                </div>
                <span>Auto-Verify Exit IP on Connect</span>
              </label>
            </div>
          </div>

          <div class="card col">
            <div class="card-title">⚙ VPN Core Engines & Logging</div>
            <div class="grid-3">
              <div>
                <label class="field-label">Default Core Preference</label>
                <select
                  class="select"
                  value={settings.default_core}
                  onChange={(e) => patch({ default_core: (e.target as HTMLSelectElement).value as CoreEngine })}
                >
                  <option value="auto">Auto (sing-box + Xray for XHTTP/mKCP)</option>
                  <option value="singbox">Prefer sing-box</option>
                  <option value="xray">Prefer Xray-core (where supported)</option>
                </select>
              </div>
              <div>
                <label class="field-label">Core Log Level</label>
                <select
                  class="select"
                  value={settings.log_level}
                  onChange={(e) => patch({ log_level: (e.target as HTMLSelectElement).value })}
                >
                  <option value="error">Error</option>
                  <option value="warn">Warn</option>
                  <option value="info">Info</option>
                  <option value="debug">Debug</option>
                </select>
              </div>
              <div>
                <label class="field-label">Bundled Core Status</label>
                <div style="font-size:11.5px;color:var(--text-secondary)">
                  sing-box: <strong>{coreInfo?.singbox_version ?? '—'}</strong>
                  <br />
                  Xray-core: <strong>{coreInfo?.xray_version ?? '—'}</strong>
                </div>
              </div>
            </div>
          </div>

          <div class="card col">
            <div class="row-between">
              <div class="card-title">🔄 Application Updates</div>
              <button class="btn btn-gold btn-sm" onClick={handleCheckUpdates} disabled={checkingUpdate}>
                {checkingUpdate ? 'Checking...' : 'Check for Updates'}
              </button>
            </div>
            {updateResult && (
              <div class={`alert-banner ${updateResult.error ? 'error' : ''}`}>
                {updateResult.error
                  ? updateResult.error
                  : updateResult.update_available
                  ? `Update available: v${updateResult.latest_version} (current v${updateResult.current_version})`
                  : `Hunnter_VPN v${updateResult.current_version} is up to date.`}
              </div>
            )}
          </div>
        </div>
      )}

      {/* TAB 5: Complete Backup & Restore */}
      {tab === 'backup' && (
        <div class="col" style="gap:12px">
          <div class="card col">
            <div class="card-title">💾 Create Complete Backup</div>
            <p style="font-size:12px;color:var(--text-secondary)">
              Backs up all servers, subscriptions, routing profiles, DNS configs, and preferences to persistent storage (never `%TEMP%`). Survives app or Windows reinstalls.
            </p>
            <div class="grid-3">
              <div>
                <label class="field-label">Backup Folder (blank = default AppData/backups)</label>
                <input
                  class="input mono"
                  placeholder={coreInfo ? `${coreInfo.data_dir}\\backups` : ''}
                  value={settings.backup.backup_folder ?? ''}
                  onBlur={(e) =>
                    patch({
                      backup: {
                        ...settings.backup,
                        backup_folder: (e.target as HTMLInputElement).value.trim() || null,
                      },
                    })
                  }
                />
              </div>
              <div>
                <label class="field-label">Optional Encryption Password</label>
                <input
                  class="input"
                  type="password"
                  placeholder="Leave blank for standard .hvpn"
                  value={backupPw}
                  onInput={(e) => setBackupPw((e.target as HTMLInputElement).value)}
                />
              </div>
              <div style="display:flex;align-items:flex-end">
                <button class="btn btn-gold" style="width:100%" onClick={handleCreateBackup}>
                  💾 Create Backup Now
                </button>
              </div>
            </div>

            <div class="row" style="gap:18px;flex-wrap:wrap;padding-top:6px">
              <label class="row" style="cursor:pointer">
                <div
                  class={`switch ${settings.backup.auto_backup ? 'on' : ''}`}
                  onClick={() =>
                    patch({ backup: { ...settings.backup, auto_backup: !settings.backup.auto_backup } })
                  }
                >
                  <div class="switch-thumb" />
                </div>
                <span>Automatic Scheduled Backups</span>
              </label>
              <span style="font-size:11.5px;color:var(--text-secondary)">
                Last Backup: <strong>{formatTimestamp(settings.backup.last_backup_at)}</strong>
              </span>
            </div>
          </div>

          <div class="card col">
            <div class="row-between">
              <div class="card-title">📂 Saved Backups & Restore</div>
              <button class="btn btn-sm" onClick={refreshBackups}>↻ Refresh List</button>
            </div>
            <div class="row">
              <input
                class="input mono"
                placeholder="Or enter path to any .hvpn backup file..."
                value={restorePath}
                onInput={(e) => setRestorePath((e.target as HTMLInputElement).value)}
              />
              <input
                class="input"
                type="password"
                style="max-width:190px"
                placeholder="Password (if encrypted)"
                value={restorePw}
                onInput={(e) => setRestorePw((e.target as HTMLInputElement).value)}
              />
              <button class="btn" onClick={() => handleValidateBackup(restorePath, restorePw)}>
                Validate
              </button>
            </div>

            {preview && (
              <div class={`alert-banner ${preview.valid && !preview.error ? '' : 'error'}`}>
                <div>
                  {preview.valid && !preview.error ? (
                    <span>
                      ✓ Valid Backup (v{preview.app_version}): <strong>{preview.server_count}</strong> servers,{' '}
                      <strong>{preview.subscription_count}</strong> subscriptions,{' '}
                      <strong>{preview.profile_count}</strong> routing profiles.
                    </span>
                  ) : (
                    <span>⚠ {preview.error}</span>
                  )}
                </div>
                {preview.valid && !preview.error && (
                  <button class="btn btn-gold btn-sm" onClick={handleRestore}>
                    ↺ Restore Backup Now
                  </button>
                )}
              </div>
            )}

            {backups.length === 0 ? (
              <div style="color:var(--text-muted);font-size:12px">No saved backup files found in the backup folder yet.</div>
            ) : (
              <table class="data-table">
                <thead>
                  <tr>
                    <th>Backup File</th>
                    <th>Created</th>
                    <th>Size</th>
                    <th>Security</th>
                    <th style="text-align:end">Action</th>
                  </tr>
                </thead>
                <tbody>
                  {backups.map((b) => (
                    <tr key={b.path}>
                      <td class="mono">{b.file_name}</td>
                      <td>{formatTimestamp(b.created_at)}</td>
                      <td>{formatBytes(b.size_bytes)}</td>
                      <td>
                        <span class={`badge ${b.encrypted ? 'badge-green' : ''}`}>
                          {b.encrypted ? '🔒 Encrypted' : 'Standard'}
                        </span>
                      </td>
                      <td style="text-align:end">
                        <button
                          class="btn btn-sm btn-gold"
                          onClick={() => handleValidateBackup(b.path, restorePw)}
                        >
                          Inspect & Restore
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
