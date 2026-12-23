import { Logo } from './Logo';
import { IconBell, IconLock, IconMoon, IconSun } from './Icons';
import { api } from '../lib/api';
import type { AppTheme } from '../types';
import type { Dict } from '../i18n/en';

interface Props {
  theme: AppTheme;
  dict: Dict;
  notifications: { id: number; text: string; time: string }[];
  showNotifs: boolean;
  passwordEnabled: boolean;
  onToggleTheme: () => void;
  onToggleNotifs: () => void;
  onClearNotifs: () => void;
  onLock: () => void;
}

export function TitleBar({
  theme,
  dict,
  notifications,
  showNotifs,
  passwordEnabled,
  onToggleTheme,
  onToggleNotifs,
  onClearNotifs,
  onLock,
}: Props) {
  const isLight = theme === 'light';
  return (
    <header
      class="titlebar"
      onMouseDown={(e) => {
        if ((e.target as HTMLElement).closest('button')) return;
        api.startDrag();
      }}
    >
      <div class="titlebar-brand">
        <Logo size={26} glow />
        <div class="titlebar-brand-inline">
          <span class="brand-title">Hunnter_VPN</span>
          <span class="brand-sep">—</span>
          <span class="brand-slogan">{dict.slogan}</span>
        </div>
      </div>

      {/* Top Header Controls: Theme, Lock (if enabled), Notifications, Window Controls */}
      <div class="titlebar-controls">
        <button
          class="icon-btn"
          onClick={onToggleTheme}
          title={isLight ? 'Switch to Cosmic Liquid Glass (Dark)' : 'Switch to Arctic Crystal Glass (Light)'}
        >
          {isLight ? <IconMoon size={15} /> : <IconSun size={15} />}
        </button>

        {passwordEnabled && (
          <button class="icon-btn" onClick={onLock} title="Lock Application">
            <IconLock size={14} />
          </button>
        )}

        <div style="position:relative">
          <button class="icon-btn" onClick={onToggleNotifs} title="Notification Center">
            <IconBell size={15} />
            {notifications.length > 0 && <span class="notif-badge">{notifications.length}</span>}
          </button>
          {showNotifs && (
            <div
              class="card notif-popover"
              style="position:absolute;top:40px;inset-inline-end:0;width:316px;max-height:320px;overflow-y:auto;z-index:120"
            >
              <div class="row-between" style="margin-bottom:8px">
                <strong style="color:var(--accent-soft)">Notifications</strong>
                {notifications.length > 0 && (
                  <button class="btn btn-sm" onClick={onClearNotifs}>
                    Clear All
                  </button>
                )}
              </div>
              {notifications.length === 0 ? (
                <div style="color:var(--text-muted);font-size:12px;padding:6px 0">
                  No recent notifications.
                </div>
              ) : (
                <div class="col" style="gap:6px">
                  {notifications.map((n) => (
                    <div
                      key={n.id}
                      style="padding:7px 9px;border-radius:9px;background:var(--bg-input);border:1px solid var(--border-subtle);font-size:11.5px"
                    >
                      <div>{n.text}</div>
                      <div style="color:var(--text-muted);font-size:10px;margin-top:2px">{n.time}</div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>

        <span class="titlebar-sep" aria-hidden="true" />

        <button class="icon-btn win-ctrl" onClick={() => api.minimizeWindow()} title="Minimize">
          <svg width="11" height="11" viewBox="0 0 12 12" stroke="currentColor" strokeWidth="1.6">
            <line x1="1" y1="6" x2="11" y2="6" />
          </svg>
        </button>
        <button class="icon-btn win-ctrl" onClick={() => api.toggleMaximizeWindow()} title="Maximize / Restore">
          <svg width="11" height="11" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.5">
            <rect x="1.5" y="1.5" width="9" height="9" rx="1.2" />
          </svg>
        </button>
        <button class="icon-btn win-ctrl danger" onClick={() => api.closeWindow()} title="Close">
          <svg width="11" height="11" viewBox="0 0 12 12" stroke="currentColor" strokeWidth="1.6">
            <line x1="2" y1="2" x2="10" y2="10" />
            <line x1="10" y1="2" x2="2" y2="10" />
          </svg>
        </button>
      </div>
    </header>
  );
}
