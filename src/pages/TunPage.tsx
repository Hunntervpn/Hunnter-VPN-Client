import { api } from '../lib/api';
import type { AppSettings, ConnectionStatus, CoreVersionInfo } from '../types';

interface Props {
  settings: AppSettings;
  status: ConnectionStatus;
  coreInfo: CoreVersionInfo | null;
  onSaveSettings: (s: AppSettings) => Promise<void>;
  notify: (msg: string, type?: 'info' | 'success' | 'error') => void;
}

export function TunPage({ settings, status, coreInfo, onSaveSettings, notify }: Props) {
  const updateTun = (patch: Partial<AppSettings['tun']>) =>
    onSaveSettings({ ...settings, tun: { ...settings.tun, ...patch } });

  const handleElevate = async () => {
    try {
      await api.elevateApplication();
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleRecover = async () => {
    try {
      const msg = await api.emergencyRestoreNetwork();
      notify(msg, 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  return (
    <div class="col" style="gap:12px">
      {/* Status & Elevation Header */}
      <div class="card col">
        <div class="row-between" style="flex-wrap:wrap">
          <div class="card-title">📡 Windows TUN Mode (Wintun Driver) & System Proxy</div>
          <div class="row">
            <span class={`badge ${coreInfo?.wintun_available ? 'badge-green' : 'badge-red'}`}>
              {coreInfo?.wintun_available ? '✓ wintun.dll Ready' : '✕ wintun.dll Missing'}
            </span>
            <span class={`badge ${status.is_elevated ? 'badge-green' : 'badge-red'}`}>
              {status.is_elevated ? '🛡 Running as Administrator' : '🔒 Standard User (Elevation Required)'}
            </span>
          </div>
        </div>

        {!status.is_elevated && (
          <div class="alert-banner">
            <div>
              <strong>Administrator Permission Required for Wintun TUN & Firewall Kill Switch.</strong>
              <div style="font-size:11.5px;color:var(--text-secondary)">
                Windows requires elevated privileges to create the virtual Wintun adapter and configure system-wide routes.
              </div>
            </div>
            <button class="btn btn-gold" onClick={handleElevate} style="white-space:nowrap">
              🛡 Restart as Administrator (UAC)
            </button>
          </div>
        )}

        <div class="grid-2">
          <div
            class="card"
            style={`cursor:pointer;border-color:${
              settings.connection_mode === 'system_proxy' ? 'var(--gold-border-strong)' : 'var(--border-subtle)'
            }`}
            onClick={() => onSaveSettings({ ...settings, connection_mode: 'system_proxy' })}
          >
            <div class="row-between" style="margin-bottom:6px">
              <strong>🛡 System Proxy Mode</strong>
              {settings.connection_mode === 'system_proxy' && <span class="badge badge-green">SELECTED</span>}
            </div>
            <p style="font-size:11.5px;color:var(--text-secondary)">
              Configures Windows WinINet proxy (`127.0.0.1:{settings.mixed_port}`). Works without Administrator privileges.
              <br />
              <strong>Note:</strong> Only affects applications that honor Windows system proxy settings (browsers, Electron apps, etc.).
            </p>
          </div>

          <div
            class="card"
            style={`cursor:pointer;border-color:${
              settings.connection_mode === 'tun' ? 'var(--gold-border-strong)' : 'var(--border-subtle)'
            }`}
            onClick={() => onSaveSettings({ ...settings, connection_mode: 'tun' })}
          >
            <div class="row-between" style="margin-bottom:6px">
              <strong>📡 Wintun TUN Mode (System-Wide)</strong>
              {settings.connection_mode === 'tun' && <span class="badge badge-green">SELECTED</span>}
            </div>
            <p style="font-size:11.5px;color:var(--text-secondary)">
              Creates a genuine Windows virtual network adapter (`{settings.tun.interface_name}`) via signed `wintun.dll`.
              Routes all TCP/UDP/DNS traffic across all Windows apps, games, and CLI tools according to your routing rules.
            </p>
          </div>
        </div>
      </div>

      {/* Wintun Interface Settings */}
      <div class="card col">
        <div class="card-title">⚙ Virtual Interface Configuration</div>
        <div class="grid-3">
          <div>
            <label class="field-label">Interface Name</label>
            <input
              class="input mono"
              value={settings.tun.interface_name}
              onBlur={(e) =>
                updateTun({ interface_name: (e.target as HTMLInputElement).value.trim() || 'HunnterTUN' })
              }
            />
          </div>
          <div>
            <label class="field-label">MTU (1280 – 9000)</label>
            <input
              class="input mono"
              type="number"
              min="1280"
              max="9000"
              value={settings.tun.mtu}
              onBlur={(e) => updateTun({ mtu: Number((e.target as HTMLInputElement).value) || 9000 })}
            />
          </div>
          <div>
            <label class="field-label">Network Stack</label>
            <select
              class="select"
              value={settings.tun.stack}
              onChange={(e) => updateTun({ stack: (e.target as HTMLSelectElement).value })}
            >
              <option value="mixed">Mixed (Recommended — System TCP + gVisor UDP)</option>
              <option value="system">System (Native Windows TCP/IP)</option>
              <option value="gvisor">gVisor (Userspace Stack)</option>
            </select>
          </div>
        </div>

        <div class="grid-2">
          <div>
            <label class="field-label">IPv4 Interface CIDR</label>
            <input
              class="input mono"
              value={settings.tun.ipv4_address}
              onBlur={(e) => updateTun({ ipv4_address: (e.target as HTMLInputElement).value.trim() || '172.19.0.1/30' })}
            />
          </div>
          <div>
            <label class="field-label">IPv6 Interface CIDR</label>
            <input
              class="input mono"
              disabled={!settings.tun.enable_ipv6}
              value={settings.tun.ipv6_address}
              onBlur={(e) => updateTun({ ipv6_address: (e.target as HTMLInputElement).value.trim() })}
            />
          </div>
        </div>

        <div class="grid-2" style="padding-top:6px">
          <label class="row" style="cursor:pointer">
            <div class={`switch ${settings.tun.auto_route ? 'on' : ''}`} onClick={() => updateTun({ auto_route: !settings.tun.auto_route })}>
              <div class="switch-thumb" />
            </div>
            <span>Auto Route System Traffic (`auto_route`)</span>
          </label>
          <label class="row" style="cursor:pointer">
            <div class={`switch ${settings.tun.strict_route ? 'on' : ''}`} onClick={() => updateTun({ strict_route: !settings.tun.strict_route })}>
              <div class="switch-thumb" />
            </div>
            <span>Strict Route (`strict_route` — prevents route bypass)</span>
          </label>
          <label class="row" style="cursor:pointer">
            <div class={`switch ${settings.tun.lan_bypass ? 'on' : ''}`} onClick={() => updateTun({ lan_bypass: !settings.tun.lan_bypass })}>
              <div class="switch-thumb" />
            </div>
            <span>Exclude Private LAN Subnets from TUN</span>
          </label>
          <label class="row" style="cursor:pointer">
            <div class={`switch ${settings.tun.enable_ipv6 ? 'on' : ''}`} onClick={() => updateTun({ enable_ipv6: !settings.tun.enable_ipv6 })}>
              <div class="switch-thumb" />
            </div>
            <span>Enable IPv6 on Wintun Interface</span>
          </label>
        </div>
      </div>

      {/* Crash Safety & Emergency Network Restore */}
      <div class="card row-between" style="flex-wrap:wrap">
        <div>
          <strong>🛟 Safe Shutdown & Crash Recovery Protection</strong>
          <div style="font-size:11.5px;color:var(--text-secondary)">
            Hunnter_VPN snapshots your original Windows proxy state before connecting and automatically restores networking on disconnect, exit, crash restart, or uninstall.
          </div>
        </div>
        <button class="btn btn-danger" onClick={handleRecover}>
          🛟 Restore Windows Network Now
        </button>
      </div>
    </div>
  );
}
