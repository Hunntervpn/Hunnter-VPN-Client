import { Logo } from '../components/Logo';
import { IconLock, IconServers, IconTelegram } from '../components/Icons';
import { TELEGRAM_CHANNEL_URL } from '../components/Sidebar';
import { api } from '../lib/api';
import type { CoreVersionInfo, ProtocolCapability } from '../types';

interface Props {
  coreInfo: CoreVersionInfo | null;
  capabilities: ProtocolCapability[];
}

export function AboutPage({ coreInfo, capabilities }: Props) {
  const openTelegram = () => {
    api.openExternalUrl(TELEGRAM_CHANNEL_URL).catch(() => {
      window.open(TELEGRAM_CHANNEL_URL, '_blank', 'noopener');
    });
  };

  return (
    <div class="col" style="gap:12px">
      <div class="card row-between" style="gap:18px;padding:18px 20px;flex-wrap:wrap">
        <div class="row" style="gap:18px;flex:1;min-width:280px">
          <Logo size={68} withTile glow />
          <div class="col" style="gap:4px">
            <h2 style="color:var(--accent-soft)">Hunnter_VPN v{coreInfo?.app_version ?? '2.0.0'}</h2>
            <div style="color:var(--accent-primary);font-weight:600">Beyond Limits. Stay Connected.</div>
            <div style="font-size:12px;color:var(--text-secondary)">
              Native, lightweight Windows 10 & Windows 11 (64-bit) desktop VPN client built with Tauri 2, Rust, sing-box, Xray-core, and signed Wintun.
            </div>
            <div class="row" style="margin-top:4px;flex-wrap:wrap">
              <span class="badge badge-green">sing-box: {coreInfo?.singbox_version ?? '—'}</span>
              <span class="badge badge-blue">Xray-core: {coreInfo?.xray_version ?? '—'}</span>
              <span class="badge">
                {coreInfo?.wintun_available ? 'Wintun 0.14.1 Ready' : 'Wintun Missing'}
              </span>
              <span class="badge">
                {coreInfo?.portable_mode ? 'Portable Mode' : 'Installed Mode'}
              </span>
            </div>
          </div>
        </div>

        {/* Official Telegram Channel CTA */}
        <div class="about-telegram-box">
          <div class="row" style="gap:10px;margin-bottom:8px">
            <IconTelegram size={28} />
            <div>
              <div style="font-weight:700;font-size:13px;color:var(--text-primary)">
                Join Our Telegram Channel
              </div>
              <div class="mono" style="font-size:11.5px;color:var(--accent-primary)">
                @hunnter_vpn
              </div>
            </div>
          </div>
          <div style="font-size:11.5px;color:var(--text-secondary);margin-bottom:10px">
            Official releases, updates, tips, and announcements.
          </div>
          <button class="btn btn-primary btn-sm" style="width:100%" onClick={openTelegram}>
            Open t.me/hunnter_vpn
          </button>
        </div>
      </div>

      <div class="card col">
        <div class="card-title">
          <IconServers size={15} color="var(--accent-primary)" />
          <span>Genuine Supported Protocol & Transport Matrix</span>
        </div>
        <table class="data-table">
          <thead>
            <tr>
              <th>Protocol</th>
              <th>Transports</th>
              <th>Security</th>
              <th>Engines</th>
              <th>Notes</th>
            </tr>
          </thead>
          <tbody>
            {capabilities.map((c) => (
              <tr key={c.protocol}>
                <td><strong>{c.display_name}</strong></td>
                <td class="mono" style="font-size:11px">{c.transports.join(', ')}</td>
                <td class="mono" style="font-size:11px">{c.securities.join(', ')}</td>
                <td>{c.supported_cores.join(' / ')}</td>
                <td style="font-size:11.5px;color:var(--text-secondary)">{c.notes}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div class="card col" style="font-size:12px;color:var(--text-secondary)">
        <div class="card-title">
          <IconLock size={15} color="var(--accent-primary)" />
          <span>Geolocation & Privacy Transparency</span>
        </div>
        <p>
          • IP geolocation is approximate (ISP-level routing metadata, not GPS) and may report a nearby city or ISP registration region.
          <br />
          • Endpoint IP geolocation (displayed on the Servers page) identifies the resolved server endpoint IP, which is distinct from the verified VPN Exit IP confirmed through the active tunnel on the Dashboard.
          <br />
          • Source IP is detected directly prior to connection and kept in memory; sensitive credentials, keys, and optional source IP are automatically redacted from logs.
          <br />
          • Data Directory: <code class="mono">{coreInfo?.data_dir ?? '%APPDATA%\\Hunnter_VPN'}</code>
        </p>
      </div>
    </div>
  );
}
