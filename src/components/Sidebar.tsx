import { Logo } from './Logo';
import {
  IconAbout,
  IconDashboard,
  IconDns,
  IconLogs,
  IconRouting,
  IconServers,
  IconSettings,
  IconSubscriptions,
  IconTelegram,
  IconTun,
} from './Icons';
import { api } from '../lib/api';
import type { PageId } from '../types';
import type { Dict } from '../i18n/en';

interface Props {
  activePage: PageId;
  onSelect: (p: PageId) => void;
  dict: Dict;
  isElevated: boolean;
  appVersion: string;
}

const ITEMS: {
  id: PageId;
  key: keyof Dict['nav'];
  renderIcon: (active: boolean) => preact.JSX.Element;
}[] = [
  { id: 'dashboard', key: 'dashboard', renderIcon: (a) => <IconDashboard size={19} color={a ? '#0affef' : 'currentColor'} /> },
  { id: 'servers', key: 'servers', renderIcon: (a) => <IconServers size={19} color={a ? '#0affef' : 'currentColor'} /> },
  { id: 'subscriptions', key: 'subscriptions', renderIcon: (a) => <IconSubscriptions size={19} color={a ? '#0affef' : 'currentColor'} /> },
  { id: 'routing', key: 'routing', renderIcon: (a) => <IconRouting size={19} color={a ? '#0affef' : 'currentColor'} /> },
  { id: 'dns', key: 'dns', renderIcon: (a) => <IconDns size={19} color={a ? '#0affef' : 'currentColor'} /> },
  { id: 'tun', key: 'tun', renderIcon: (a) => <IconTun size={19} color={a ? '#0affef' : 'currentColor'} /> },
  { id: 'logs', key: 'logs', renderIcon: (a) => <IconLogs size={19} color={a ? '#0affef' : 'currentColor'} /> },
  { id: 'settings', key: 'settings', renderIcon: (a) => <IconSettings size={19} color={a ? '#0affef' : 'currentColor'} /> },
  { id: 'about', key: 'about', renderIcon: (a) => <IconAbout size={19} color={a ? '#0affef' : 'currentColor'} /> },
];

export const TELEGRAM_CHANNEL_URL = 'https://t.me/hunnter_vpn';

/**
 * Plan 20 Floating Crystal-Glass Icon-Rail Sidebar.
 * Compact vertical rail with glowing active state, smooth glass tooltips, and Telegram shortcut.
 */
export function Sidebar({ activePage, onSelect, dict, isElevated, appVersion }: Props) {
  const openTelegram = () => {
    api.openExternalUrl(TELEGRAM_CHANNEL_URL).catch(() => {
      window.open(TELEGRAM_CHANNEL_URL, '_blank', 'noopener');
    });
  };

  return (
    <aside class="sidebar icon-rail">
      <div class="rail-brand" title={`Hunnter_VPN v${appVersion} (${isElevated ? 'Admin' : 'Standard'})`}>
        <Logo size={32} glow />
      </div>

      <nav class="sidebar-nav">
        {ITEMS.map((item) => {
          const isActive = activePage === item.id;
          const label = dict.nav[item.key];
          return (
            <button
              key={item.id}
              class={`nav-item rail-item ${isActive ? 'active' : ''}`}
              onClick={() => onSelect(item.id)}
              aria-label={label}
              data-tooltip={label}
            >
              {item.renderIcon(isActive)}
              <span class="rail-tooltip">{label}</span>
            </button>
          );
        })}
      </nav>

      <div class="sidebar-bottom-stack">
        <div
          class={`rail-ver-badge ${isElevated ? 'admin' : ''}`}
          title={`Hunnter_VPN v${appVersion} · ${isElevated ? 'Administrator (TUN Ready)' : 'Standard User'}`}
        >
          <span>v{appVersion.split('.').slice(0, 2).join('.')}</span>
        </div>

        <button
          class="rail-telegram-btn"
          onClick={openTelegram}
          aria-label="Join @hunnter_vpn on Telegram"
        >
          <IconTelegram size={20} />
          <span class="rail-tooltip">@hunnter_vpn</span>
        </button>
      </div>
    </aside>
  );
}
