import { CountryFlag } from './CountryFlag';
import {
  IconCopy,
  IconGlobe,
  IconPulse,
  IconQr,
  IconRefresh,
  IconStar,
  IconTag,
  IconX,
  SignalIndicator5Bars,
} from './Icons';
import { formatTimestamp, latencyClass, protocolBadgeLabel } from '../lib/format';
import type { ServerConfig } from '../types';

interface Props {
  server: ServerConfig;
  isConnected: boolean;
  isTesting: boolean;
  onClose: () => void;
  onConnect: () => void;
  onDisconnect: () => void;
  onTestLatency: () => void;
  onRefreshGeo: () => void;
  onCopyRaw: () => void;
  onCopyLabeled: () => void;
  onShowQr: () => void;
  onToggleFavorite: () => void;
}

export function ServerDetailsModal({
  server,
  isConnected,
  isTesting,
  onClose,
  onConnect,
  onDisconnect,
  onTestLatency,
  onRefreshGeo,
  onCopyRaw,
  onCopyLabeled,
  onShowQr,
  onToggleFavorite,
}: Props) {
  return (
    <div class="modal-backdrop" onClick={onClose}>
      <div class="modal-box col" style="gap:12px" onClick={(e) => e.stopPropagation()}>
        {/* Header */}
        <div class="row-between">
          <div class="row" style="gap:10px;min-width:0">
            <CountryFlag code={server.country_code} width={40} height={27} />
            <div style="min-width:0">
              <div
                style="font-size:15.5px;font-weight:800;white-space:nowrap;overflow:hidden;text-overflow:ellipsis"
                title={server.name}
              >
                {server.name}
              </div>
              <div class="row" style="gap:6px;margin-top:2px">
                <span class={`badge ${isConnected ? 'badge-green' : ''}`}>
                  {isConnected ? 'Connected' : 'Standby'}
                </span>
                <span class="badge badge-proto">{protocolBadgeLabel(server.protocol)}</span>
                <span class="badge badge-blue">{server.transport.toUpperCase()}</span>
                {server.security !== 'none' && (
                  <span class="badge badge-green">{server.security.toUpperCase()}</span>
                )}
              </div>
            </div>
          </div>

          <div class="row" style="gap:6px">
            <button
              class="icon-btn"
              onClick={onToggleFavorite}
              title={server.favorite ? 'Remove Favorite' : 'Add Favorite'}
            >
              <IconStar size={15} filled={server.favorite} color="var(--accent-primary)" />
            </button>
            <button class="icon-btn" onClick={onClose} title="Close">
              <IconX size={15} />
            </button>
          </div>
        </div>

        {/* Endpoint & Geolocation Section */}
        <div class="details-section">
          <div class="row-between" style="margin-bottom:6px">
            <div class="details-section-title" style="margin-bottom:0">
              Endpoint &amp; Geolocation
            </div>
            <button
              class="btn btn-sm"
              style="padding:3px 8px;font-size:11px"
              onClick={onRefreshGeo}
              title="Re-resolve DNS and refresh endpoint geolocation"
            >
              <IconRefresh size={12} color="var(--accent-primary)" />
              <span>Refresh GeoIP</span>
            </button>
          </div>
          <div class="details-kv-grid">
            <div class="details-kv">
              <span>Endpoint Hostname / Address</span>
              <strong class="mono" title={server.address}>{server.address}</strong>
            </div>
            <div class="details-kv">
              <span>Port</span>
              <strong class="mono">{server.port}</strong>
            </div>
            <div class="details-kv">
              <span>Resolved Endpoint IP</span>
              <strong class="mono">{server.resolved_ip || 'Not Resolved'}</strong>
            </div>
            <div class="details-kv">
              <span>Detected Country (Endpoint)</span>
              <strong>
                {server.country_name
                  ? `${server.country_name}${server.country_code ? ` (${server.country_code})` : ''}`
                  : 'Unknown'}
              </strong>
            </div>
            <div class="details-kv">
              <span>Region / City</span>
              <strong>
                {[server.city, server.region].filter(Boolean).join(', ') || 'Unknown'}
              </strong>
            </div>
            <div class="details-kv">
              <span>Provider / ISP &amp; ASN</span>
              <strong title={[server.isp, server.asn].filter(Boolean).join(' • ')}>
                {[server.isp, server.asn].filter(Boolean).join(' • ') || 'Unknown'}
              </strong>
            </div>
          </div>
          <div style="margin-top:8px;font-size:10.5px;color:var(--text-muted);display:flex;align-items:center;gap:5px">
            <IconGlobe size={12} color="var(--accent-primary)" />
            <span>
              Endpoint geolocation reflects the server&apos;s resolved IP; actual VPN exit IP is verified after connection.
            </span>
          </div>
        </div>

        {/* Protocol & Diagnostics Section (No Credentials Exposed) */}
        <div class="details-section">
          <div class="details-section-title">Protocol &amp; Connectivity Diagnostics</div>
          <div class="details-kv-grid">
            <div class="details-kv">
              <span>Protocol</span>
              <strong>{protocolBadgeLabel(server.protocol)}</strong>
            </div>
            <div class="details-kv">
              <span>Transport &amp; Security</span>
              <strong>
                {server.transport.toUpperCase()} / {server.security.toUpperCase()}
              </strong>
            </div>
            <div class="details-kv">
              <span>Group</span>
              <strong>{server.group || 'Manual'}</strong>
            </div>
            <div class="details-kv">
              <span>Core Engine Preference</span>
              <strong>{server.preferred_core.toUpperCase()}</strong>
            </div>
            <div class="details-kv">
              <span>Measured Latency</span>
              <div class="row" style="gap:7px;margin-top:2px">
                <SignalIndicator5Bars
                  latencyMs={server.latency_ms}
                  available={server.available}
                  loading={isTesting}
                  size="sm"
                />
                <strong class={latencyClass(server.latency_ms, server.available)}>
                  {isTesting
                    ? 'Testing...'
                    : server.available === false
                    ? 'Unreachable'
                    : server.latency_ms !== null
                    ? `${server.latency_ms} ms`
                    : 'Untested'}
                </strong>
              </div>
            </div>
            <div class="details-kv">
              <span>Last Latency Test</span>
              <strong>{formatTimestamp(server.last_tested)}</strong>
            </div>
            <div class="details-kv">
              <span>Credentials Protection</span>
              <strong style="color:var(--emerald)">Protected (Hidden)</strong>
            </div>
            <div class="details-kv">
              <span>Added At</span>
              <strong>{formatTimestamp(server.created_at)}</strong>
            </div>
          </div>
        </div>

        {/* Actions Footer */}
        <div class="modal-footer" style="justify-content:space-between;flex-wrap:wrap">
          <div class="row" style="flex-wrap:wrap;gap:6px">
            <button class="btn btn-sm" onClick={onTestLatency} disabled={isTesting}>
              <IconPulse size={13} color="var(--accent-primary)" />
              <span>{isTesting ? 'Testing...' : 'Test Latency'}</span>
            </button>
            <button class="btn btn-sm" onClick={onCopyRaw} title="Copy Exact Raw Configuration">
              <IconCopy size={13} />
              <span>Copy Raw</span>
            </button>
            <button class="btn btn-sm" onClick={onCopyLabeled} title="Copy with Country & Server Label">
              <IconTag size={13} color="var(--accent-primary)" />
              <span>Copy Labeled</span>
            </button>
            <button class="btn btn-sm" onClick={onShowQr} title="Show QR Code">
              <IconQr size={13} />
              <span>QR Code</span>
            </button>
          </div>

          <div class="row" style="gap:6px">
            <button class="btn btn-sm" onClick={onClose}>Close</button>
            {isConnected ? (
              <button class="btn btn-sm btn-danger" onClick={onDisconnect}>
                Disconnect
              </button>
            ) : (
              <button class="btn btn-sm btn-primary" onClick={onConnect}>
                Connect Now
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
