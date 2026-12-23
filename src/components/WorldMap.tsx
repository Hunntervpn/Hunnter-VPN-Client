import { useMemo, useState } from 'preact/hooks';
import { CountryFlag } from './CountryFlag';
import { Globe3D, type GlobePoint, type GlobeState } from './Globe3D';
import {
  IconCopy,
  IconPin,
  IconPower,
  IconPulse,
  IconRefresh,
  IconStar,
  SignalIndicator5Bars,
} from './Icons';
import { latencyClass, protocolBadgeLabel } from '../lib/format';
import { countryCentroid, isValidLatLon } from '../lib/geo';
import type { ConnectionStatus, IpLocationInfo, ServerConfig } from '../types';
import type { Dict } from '../i18n/en';

interface Props {
  sourceIp: IpLocationInfo | null;
  destIp: IpLocationInfo | null;
  status: ConnectionStatus;
  /** Selected server — used to preview route & display active config in Plan 20 floating glass card */
  previewServer?: ServerConfig | null;
  servers?: ServerConfig[];
  displayPing?: number | null;
  loadingIp: boolean;
  testingCurrent?: boolean;
  dict: Dict;
  compact?: boolean;
  onRefreshIp: () => void;
  onToggleConnect?: () => void;
  onSelectServer?: (id: string) => void;
  onToggleFavorite?: (id: string) => void;
  onTestCurrent?: () => void;
}

function placeLabel(info: IpLocationInfo | null): string {
  if (!info) return '';
  const city = info.city && info.city !== 'Unknown' ? info.city : '';
  return city ? `${city}, ${info.country_code || info.country}` : info.country || '';
}

export function WorldMap({
  sourceIp,
  destIp,
  status,
  previewServer = null,
  servers = [],
  displayPing = null,
  loadingIp,
  testingCurrent = false,
  dict,
  compact = false,
  onRefreshIp,
  onToggleConnect,
  onSelectServer,
  onToggleFavorite,
  onTestCurrent,
}: Props) {
  const [copiedWhich, setCopiedWhich] = useState<'src' | 'dst' | null>(null);

  const isConnected = status.state === 'connected';
  const isConnecting = status.state === 'connecting' || status.state === 'reconnecting';
  const isDisconnecting = status.state === 'disconnecting';
  const isError = status.state === 'error';
  const isBusy = isConnecting || isDisconnecting;

  const copyIp = async (which: 'src' | 'dst', ip: string | null | undefined) => {
    if (!ip) return;
    try {
      await navigator.clipboard.writeText(ip);
      setCopiedWhich(which);
      window.setTimeout(() => setCopiedWhich((cur) => (cur === which ? null : cur)), 1400);
    } catch {
      // clipboard denied
    }
  };

  // ---- Real coordinates for the photorealistic 3D globe ----
  const globeSource: GlobePoint | null = useMemo(() => {
    if (sourceIp && isValidLatLon(sourceIp.lat, sourceIp.lon)) {
      return {
        lat: sourceIp.lat as number,
        lon: sourceIp.lon as number,
        label: placeLabel(sourceIp),
        cc: sourceIp.country_code || null,
      };
    }
    return null;
  }, [sourceIp]);

  const { globeDest, destPreview } = useMemo(() => {
    if (isConnected && destIp && isValidLatLon(destIp.lat, destIp.lon)) {
      return {
        globeDest: {
          lat: destIp.lat as number,
          lon: destIp.lon as number,
          label: `${placeLabel(destIp)}${displayPing != null ? ` · ${displayPing}ms` : ''}`,
          cc: destIp.country_code || null,
        } as GlobePoint,
        destPreview: false,
      };
    }
    if (!isConnected && previewServer?.country_code) {
      const c = countryCentroid(previewServer.country_code);
      if (c) {
        const srvLabel = previewServer.city
          ? `${previewServer.city}, ${previewServer.country_code}`
          : previewServer.country_name || previewServer.country_code;
        return {
          globeDest: {
            lat: c[0],
            lon: c[1],
            label: `${srvLabel}${previewServer.latency_ms != null ? ` · ${previewServer.latency_ms}ms` : ''}`,
            cc: previewServer.country_code,
          } as GlobePoint,
          destPreview: true,
        };
      }
    }
    return { globeDest: null, destPreview: false };
  }, [isConnected, destIp, previewServer, displayPing]);

  const srcTitle = sourceIp
    ? `${sourceIp.country}${sourceIp.city && sourceIp.city !== 'Unknown' ? ` – ${sourceIp.city}` : ''}`
    : loadingIp
    ? 'Detecting...'
    : 'Unknown';

  const dstTitle = !isConnected
    ? isConnecting
      ? 'Establishing Tunnel...'
      : previewServer?.country_name
      ? `${previewServer.country_name}${previewServer.city ? ` – ${previewServer.city}` : ''}`
      : 'Not Connected'
    : destIp
    ? `${destIp.country}${destIp.city && destIp.city !== 'Unknown' ? ` – ${destIp.city}` : ''}`
    : 'Verifying Exit IP...';

  const heroCountryHeading = isConnected
    ? destIp?.country || previewServer?.country_name || previewServer?.name || 'Encrypted Tunnel'
    : previewServer?.country_name || previewServer?.name || dict.status.clickToConnect;

  const statusHeading = isConnected
    ? 'PROTECTED'
    : isConnecting
    ? dict.status.connecting.toUpperCase()
    : isDisconnecting
    ? dict.status.disconnecting.toUpperCase()
    : isError
    ? 'ATTENTION'
    : 'UNPROTECTED';

  const buttonLabel = isConnected
    ? dict.status.connected
    : isConnecting
    ? dict.status.connecting
    : isDisconnecting
    ? dict.status.disconnecting
    : isError
    ? 'Retry'
    : dict.actions.connect;

  const pingValue = isConnected ? status.latency_ms ?? displayPing : previewServer?.latency_ms ?? null;
  const isRtl = typeof document !== 'undefined' && document.documentElement.getAttribute('dir') === 'rtl';

  // ---- Compact banner mode (used on ServersPage) ----
  if (compact) {
    const exitPillClass = isConnected ? 'on' : isBusy ? 'busy' : isError ? 'err' : 'off';
    const exitPillText = isConnected
      ? dict.status.connected
      : isConnecting
      ? dict.status.connecting
      : isDisconnecting
      ? dict.status.disconnecting
      : isError
      ? dict.status.error
      : dict.status.disconnected;

    return (
      <section class="hero-stage compact">
        <div class="hero-globe-clip">
          <Globe3D
            source={globeSource}
            dest={globeDest}
            destPreview={destPreview}
            state={status.state as GlobeState}
            compact
            centerXRatio={0.5}
          />
        </div>

        <div class="hero-panels">
          <div class="glass-card location-card source-hud">
            <div class="location-card-head">
              <div class="row" style="gap:7px;min-width:0">
                <span class="loc-pin-orb src">
                  <IconPin size={12} color="#0affef" />
                </span>
                <span class="location-card-title">{dict.dashboard.yourLocation}</span>
              </div>
              <button
                class="mini-icon-btn"
                onClick={onRefreshIp}
                disabled={loadingIp}
                title={dict.dashboard.refreshIp}
              >
                <IconRefresh size={11} />
              </button>
            </div>
            <div class="location-flag-row">
              <CountryFlag code={sourceIp?.country_code} width={36} height={24} />
              <div style="min-width:0;flex:1">
                <div class="location-place" title={srcTitle}>{srcTitle}</div>
                <div class="mono" style="font-size:11px;color:var(--accent-soft)">
                  {sourceIp?.ipv4 ?? sourceIp?.ipv6 ?? 'Detecting...'}
                </div>
              </div>
            </div>
          </div>

          <div
            class={`glass-card location-card exit-hud ${
              isConnected ? 'exit-connected' : isError ? 'exit-error' : ''
            }`}
          >
            <div class="location-card-head">
              <div class="row" style="gap:7px;min-width:0">
                <span class={`loc-pin-orb ${isConnected ? 'live' : 'idle'}`}>
                  <IconPin size={12} color={isConnected ? '#24f596' : '#0affef'} />
                </span>
                <span class="location-card-title">{dict.dashboard.vpnExit}</span>
              </div>
              <span class={`exit-status-pill ${exitPillClass}`}>
                <span class="exit-dot" />
                {exitPillText}
              </span>
            </div>
            <div class="location-flag-row">
              <CountryFlag
                code={isConnected ? destIp?.country_code : previewServer?.country_code}
                width={36}
                height={24}
              />
              <div style="min-width:0;flex:1">
                <div class="location-place" title={dstTitle}>{dstTitle}</div>
                <div class="mono" style="font-size:11px;color:var(--emerald)">
                  {!isConnected ? '—' : destIp?.ipv4 ?? destIp?.ipv6 ?? 'Verifying...'}
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>
    );
  }

  // ---- Plan 20 Cinematic Open Cosmic Hero + Floating Crystal-Glass Status Card ----
  return (
    <section class="hero-stage plan20-hero">
      <div class="hero-globe-clip">
        <Globe3D
          source={globeSource}
          dest={globeDest}
          destPreview={destPreview}
          state={status.state as GlobeState}
          compact={false}
          centerXRatio={isRtl ? 0.67 : 0.34}
        />
      </div>

      {/* Right Floating Crystal-Glass Status & Connect Panel (Plan 20) */}
      <div
        class={`hero-status-glass ${
          isConnected ? 'is-connected' : isBusy ? 'is-busy' : isError ? 'is-error' : ''
        }`}
      >
        {/* Top Status Line */}
        <div class="hero-status-top">
          <div class="hero-status-heading">
            <span
              class={`hero-status-orb ${
                isConnected ? 'on' : isBusy ? 'busy' : isError ? 'err' : 'off'
              }`}
            />
            <span class="hero-status-state">{statusHeading}</span>
            <span class="hero-status-dot">•</span>
            <span class="hero-status-country" title={heroCountryHeading}>
              {heroCountryHeading}
            </span>
          </div>

          <div class="row" style="gap:5px;flex-shrink:0">
            {previewServer && onToggleFavorite && (
              <button
                class="mini-icon-btn"
                onClick={() => onToggleFavorite(previewServer.id)}
                title={previewServer.favorite ? 'Remove from Favorites' : 'Add to Favorites'}
              >
                <IconStar size={11} filled={previewServer.favorite} color="var(--accent-primary)" />
              </button>
            )}
            <button
              class="mini-icon-btn"
              onClick={onRefreshIp}
              disabled={loadingIp}
              title={dict.dashboard.refreshIp}
            >
              <IconRefresh size={11} />
            </button>
          </div>
        </div>

        {/* Protocol Chip + Inline Server Switcher + Test Latency */}
        <div class="hero-proto-row">
          {previewServer ? (
            <span class="hero-proto-pill">
              <span class="proto-signal-ico" />
              <span>
                {protocolBadgeLabel(previewServer.protocol)}
                {previewServer.security !== 'none' ? ` ${previewServer.security.toUpperCase()}` : ''}
              </span>
              {pingValue !== null && (
                <span class={`mono ${latencyClass(pingValue, previewServer.available)}`}>
                  · {pingValue}ms
                </span>
              )}
            </span>
          ) : (
            <span class="hero-proto-pill muted">No Server Selected</span>
          )}

          {servers.length > 0 && onSelectServer && (
            <select
              class="select hero-server-select"
              value={previewServer?.id ?? ''}
              onChange={(e) => onSelectServer((e.target as HTMLSelectElement).value)}
              title="Select Active Server"
            >
              {servers.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name} ({protocolBadgeLabel(s.protocol)})
                </option>
              ))}
            </select>
          )}

          {previewServer && onTestCurrent && (
            <button
              class="mini-icon-btn"
              onClick={onTestCurrent}
              disabled={testingCurrent}
              title="Measure Real Latency for Selected Server"
            >
              <IconPulse size={12} color="var(--accent-primary)" />
            </button>
          )}
        </div>

        {/* Origin -> Exit IP Comparison Strip */}
        <div class="hero-ip-strip">
          <div class="hero-ip-col">
            <span class="hero-ip-label">
              {dict.dashboard.yourLocation}
              {sourceIp?.isp && sourceIp.isp !== 'Unknown' ? ` · ${sourceIp.isp}` : ''}
            </span>
            <div class="hero-ip-val-row">
              <CountryFlag code={sourceIp?.country_code} width={18} height={12} />
              <span class="mono hero-ip-num" title={sourceIp?.ipv4 ?? sourceIp?.ipv6 ?? 'Unknown'}>
                {sourceIp?.ipv4 ?? sourceIp?.ipv6 ?? (loadingIp ? 'Detecting...' : 'Unknown')}
              </span>
              {sourceIp?.ipv4 && (
                <button
                  class="mini-icon-btn copy-chip"
                  onClick={() => copyIp('src', sourceIp.ipv4)}
                  title="Copy Origin IP"
                >
                  {copiedWhich === 'src' ? '✓' : <IconCopy size={10} />}
                </button>
              )}
            </div>
          </div>

          <span class="hero-ip-arrow" aria-hidden="true">→</span>

          <div class="hero-ip-col">
            <span class="hero-ip-label">
              {dict.dashboard.vpnExit}
              {isConnected && destIp?.isp && destIp.isp !== 'Unknown' ? ` · ${destIp.isp}` : ''}
            </span>
            <div class="hero-ip-val-row">
              <CountryFlag
                code={isConnected ? destIp?.country_code : previewServer?.country_code}
                width={18}
                height={12}
              />
              <span
                class={`mono hero-ip-num ${isConnected ? 'live' : ''}`}
                title={isConnected ? destIp?.ipv4 ?? destIp?.ipv6 ?? 'Verifying...' : 'Tunnel Inactive'}
              >
                {!isConnected ? '—' : destIp?.ipv4 ?? destIp?.ipv6 ?? 'Verifying...'}
              </span>
              {isConnected && (destIp?.ipv4 || destIp?.ipv6) && (
                <button
                  class="mini-icon-btn copy-chip"
                  onClick={() => copyIp('dst', destIp?.ipv4 || destIp?.ipv6)}
                  title="Copy Exit IP"
                >
                  {copiedWhich === 'dst' ? '✓' : <IconCopy size={10} />}
                </button>
              )}
            </div>
          </div>
        </div>

        {/* Connect CTA Pill + 5-Bar Signal Meter (Plan 20 signature control) */}
        {onToggleConnect && (
          <div class="hero-action-row">
            <button
              class={`plan20-connect-btn ${
                isConnected ? 'connected' : isBusy ? 'busy' : isError ? 'error' : ''
              }`}
              onClick={onToggleConnect}
              disabled={isBusy}
              title={isConnected ? dict.actions.disconnect : dict.actions.connect}
            >
              <span class="btn-sheen" aria-hidden="true" />
              <IconPower size={17} color="currentColor" />
              <span>{buttonLabel}</span>
            </button>

            <div class="hero-signal-dock" title={pingValue !== null ? `Ping: ${pingValue} ms` : 'Signal Strength'}>
              <SignalIndicator5Bars
                latencyMs={isConnected ? pingValue : previewServer?.latency_ms ?? null}
                available={isConnected ? pingValue !== null : previewServer?.available ?? null}
                disconnected={!isConnected && !isConnecting && previewServer?.latency_ms == null}
                loading={isConnecting || testingCurrent}
                size="lg"
              />
            </div>
          </div>
        )}
      </div>
    </section>
  );
}
