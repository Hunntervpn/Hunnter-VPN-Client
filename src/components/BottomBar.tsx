import { IconLock, IconSettings, IconShield, IconTun } from './Icons';
import type { AppSettings, ConnectionStatus, PageId, RoutingMode } from '../types';
import type { Dict } from '../i18n/en';

interface Props {
  settings: AppSettings;
  status: ConnectionStatus;
  dict: Dict;
  onChangeMode: (mode: 'system_proxy' | 'tun') => void;
  onChangeRoutingMode: (rm: RoutingMode) => void;
  onToggleAutoConnect: () => void;
  onToggleKillSwitch: () => void;
  onNavigate: (p: PageId) => void;
}

export function BottomBar({
  settings,
  status,
  dict,
  onChangeMode,
  onChangeRoutingMode,
  onToggleAutoConnect,
  onToggleKillSwitch,
  onNavigate,
}: Props) {
  const isBusy =
    status.state === 'connecting' ||
    status.state === 'disconnecting' ||
    status.state === 'reconnecting';

  return (
    <footer class="bottom-bar">
      <div class="bottom-group">
        <button
          class={`mode-pill ${settings.connection_mode === 'system_proxy' ? 'active' : ''}`}
          onClick={() => onChangeMode('system_proxy')}
          disabled={isBusy}
          title="Routes applications honoring Windows System Proxy settings"
        >
          <IconShield
            size={14}
            color={settings.connection_mode === 'system_proxy' ? 'var(--accent-primary)' : 'var(--text-secondary)'}
          />
          <span>{dict.bottom.systemProxy}</span>
        </button>

        <button
          class={`mode-pill ${settings.connection_mode === 'tun' ? 'active' : ''}`}
          onClick={() => onChangeMode('tun')}
          disabled={isBusy}
          title="System-wide virtual network adapter via Wintun (requires Administrator)"
        >
          <IconTun
            size={14}
            color={settings.connection_mode === 'tun' ? 'var(--accent-primary)' : 'var(--text-secondary)'}
          />
          <span>{dict.bottom.tunMode}</span>
          {!status.is_elevated && <IconLock size={11} color="var(--amber)" />}
        </button>

        <select
          class="select bottom-select"
          value={settings.routing_mode}
          onChange={(e) => onChangeRoutingMode((e.target as HTMLSelectElement).value as RoutingMode)}
          title="Traffic Routing Mode"
        >
          <option value="rule">Rule Mode</option>
          <option value="global">Global Mode</option>
          <option value="direct">Direct Mode</option>
        </select>

        <div
          class={`toggle-pill ${settings.auto_connect_on_startup ? 'active' : ''}`}
          onClick={onToggleAutoConnect}
          role="switch"
          aria-checked={settings.auto_connect_on_startup}
          title="Automatically connect to selected VPN server on startup"
        >
          <span>{dict.bottom.autoConnect}</span>
          <div class={`switch ${settings.auto_connect_on_startup ? 'on' : ''}`}>
            <div class="switch-thumb" />
          </div>
        </div>

        <div
          class={`toggle-pill ${settings.kill_switch.enabled ? 'active' : ''}`}
          onClick={onToggleKillSwitch}
          role="switch"
          aria-checked={settings.kill_switch.enabled}
          title="Blocks outbound traffic leaks if VPN unexpectedly drops (Admin required)"
        >
          <IconShield
            size={13}
            color={settings.kill_switch.enabled ? 'var(--accent-primary)' : 'var(--text-secondary)'}
          />
          <span>{dict.bottom.killSwitch}</span>
          <div class={`switch ${settings.kill_switch.enabled ? 'on' : ''}`}>
            <div class="switch-thumb" />
          </div>
        </div>
      </div>

      <div class="bottom-group" style="font-size:11.5px;color:var(--text-secondary)">
        <span class="status-inline" title="DNS Leak Protection Status">
          <span
            class="tiny-dot"
            style={`background:${settings.dns.leak_protection ? 'var(--emerald)' : 'var(--amber)'};box-shadow:0 0 8px ${settings.dns.leak_protection ? 'var(--emerald)' : 'var(--amber)'}`}
          />
          {settings.dns.leak_protection ? dict.bottom.dnsSecure : dict.bottom.dnsStandard}
        </span>

        <span class="status-inline" title="System Network Connectivity">
          <span
            class="tiny-dot"
            style={`background:${status.state === 'error' ? 'var(--crimson)' : 'var(--emerald)'};box-shadow:0 0 8px ${status.state === 'error' ? 'var(--crimson)' : 'var(--emerald)'}`}
          />
          {status.state === 'error' ? 'Network: Attention' : dict.bottom.netOnline}
        </span>

        <button class="btn btn-sm bottom-settings-btn" onClick={() => onNavigate('settings')}>
          <IconSettings size={13} color="var(--accent-primary)" />
          <span>{dict.bottom.settings}</span>
        </button>
      </div>
    </footer>
  );
}
