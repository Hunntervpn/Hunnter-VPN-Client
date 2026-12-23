import { useEffect, useState } from 'preact/hooks';
import { WorldMap } from '../components/WorldMap';
import { MeterBar, NetworkTrafficGraph, Sparkline } from '../components/TrafficCharts';
import {
  IconArrowDown,
  IconArrowUp,
  IconBolt,
  IconChart,
  IconClock,
  IconCopy,
  IconDatabase,
  IconExport,
  IconFlask,
  IconQr,
  IconRefresh,
  IconSettings,
  IconShield,
  IconSubscriptions,
  IconTun,
} from '../components/Icons';
import { api } from '../lib/api';
import {
  formatBytes,
  formatDuration,
  formatSpeed,
  latencyClass,
} from '../lib/format';
import type {
  AppSettings,
  ConnectionStatus,
  IpLocationInfo,
  ServerConfig,
  TrafficPoint,
  TrafficSnapshot,
} from '../types';
import type { Dict } from '../i18n/en';

interface Props {
  status: ConnectionStatus;
  settings: AppSettings;
  sourceIp: IpLocationInfo | null;
  destIp: IpLocationInfo | null;
  loadingIp: boolean;
  traffic: TrafficSnapshot;
  liveSparkDown: number[];
  liveSparkUp: number[];
  activeServer: ServerConfig | null;
  servers: ServerConfig[];
  dict: Dict;
  onToggleConnect: () => void;
  onSelectServer: (id: string) => void;
  onToggleFavorite: (id: string) => void;
  onTestServer: (id: string) => Promise<void>;
  onRefreshIp: () => void;
  onChangeMode: (mode: 'system_proxy' | 'tun') => void;
  onToggleKillSwitch: () => void;
  onToggleAntiDisruption: () => void;
  onToggleAutoConnect: () => void;
  onQuickImportClipboard: () => void;
  onQuickImportSub: () => void;
  onQuickScanQr: () => void;
  onQuickTestAll: () => void;
  onQuickUpdateSubs: () => void;
  onQuickExport: () => void;
  onConnectFastest: () => void;
  onResetStats: () => void;
}

export function DashboardPage({
  status,
  settings,
  sourceIp,
  destIp,
  loadingIp,
  traffic,
  liveSparkDown,
  liveSparkUp,
  activeServer,
  servers,
  dict,
  onToggleConnect,
  onSelectServer,
  onToggleFavorite,
  onTestServer,
  onRefreshIp,
  onChangeMode,
  onToggleKillSwitch,
  onToggleAntiDisruption,
  onToggleAutoConnect,
  onQuickImportClipboard,
  onQuickImportSub,
  onQuickScanQr,
  onQuickTestAll,
  onQuickUpdateSubs,
  onQuickExport,
  onConnectFastest,
  onResetStats,
}: Props) {
  const [range, setRange] = useState<'live' | '1h' | '6h' | '24h' | '7d'>('live');
  const [historyPts, setHistoryPts] = useState<TrafficPoint[]>([]);
  const [uptimeTick, setUptimeTick] = useState(0);
  const [testingCurrent, setTestingCurrent] = useState(false);

  useEffect(() => {
    let active = true;
    const load = () => {
      api
        .getTrafficHistory(range)
        .then((res) => {
          if (active) setHistoryPts(res.points);
        })
        .catch(() => {});
    };
    load();
    const id = window.setInterval(load, range === 'live' ? 1500 : 15000);
    return () => {
      active = false;
      window.clearInterval(id);
    };
  }, [range, traffic.timestamp]);

  useEffect(() => {
    if (status.state !== 'connected') {
      setUptimeTick(0);
      return;
    }
    const id = window.setInterval(() => setUptimeTick((n) => n + 1), 1000);
    return () => window.clearInterval(id);
  }, [status.state, status.connected_since]);

  const displayDuration =
    status.state === 'connected' && status.connected_since
      ? Math.max(0, Math.floor(Date.now() / 1000) - status.connected_since)
      : 0;
  void uptimeTick;

  const displayPing =
    status.state === 'connected'
      ? status.latency_ms ?? activeServer?.latency_ms ?? null
      : activeServer?.latency_ms ?? null;

  const handleTestCurrent = async () => {
    if (!activeServer || testingCurrent) return;
    setTestingCurrent(true);
    try {
      await onTestServer(activeServer.id);
    } finally {
      setTestingCurrent(false);
    }
  };

  const isBusy =
    status.state === 'connecting' ||
    status.state === 'disconnecting' ||
    status.state === 'reconnecting';

  return (
    <div class="col dash-page-root plan20-dash" style="gap:10px;flex:1;min-height:0">
      {status.error_message && (
        <div class="alert-banner error">
          <span>{status.error_message}</span>
        </div>
      )}

      {/* Plan 20 Open Cosmic Photorealistic 3D Earth + Floating Crystal-Glass Status Card */}
      <WorldMap
        sourceIp={sourceIp}
        destIp={destIp}
        status={status}
        previewServer={activeServer}
        servers={servers}
        displayPing={displayPing}
        loadingIp={loadingIp}
        testingCurrent={testingCurrent}
        dict={dict}
        onRefreshIp={onRefreshIp}
        onToggleConnect={onToggleConnect}
        onSelectServer={onSelectServer}
        onToggleFavorite={onToggleFavorite}
        onTestCurrent={handleTestCurrent}
      />

      {/* Five Crystal-Glass Real-Time KPI Cards */}
      <div class="kpi-grid">
        <div class="kpi-card">
          <div>
            <div class="kpi-label">
              <IconArrowDown size={13} color="#0affef" />
              <span>{dict.dashboard.download}</span>
            </div>
            <div class="kpi-value">{formatSpeed(traffic.down_bps)}</div>
          </div>
          <Sparkline values={liveSparkDown} color="#0affef" id="down" />
        </div>

        <div class="kpi-card">
          <div>
            <div class="kpi-label">
              <IconArrowUp size={13} color="#a855f7" />
              <span>{dict.dashboard.upload}</span>
            </div>
            <div class="kpi-value">{formatSpeed(traffic.up_bps)}</div>
          </div>
          <Sparkline values={liveSparkUp} color="#a855f7" id="up" />
        </div>

        <div class="kpi-card">
          <div>
            <div class="kpi-label">
              <IconDatabase size={13} color="#0affef" />
              <span>{dict.dashboard.totalDown}</span>
            </div>
            <div class="kpi-value">{formatBytes(traffic.total_down_bytes)}</div>
          </div>
          <MeterBar bytes={traffic.total_down_bytes} accent="turquoise" />
        </div>

        <div class="kpi-card">
          <div>
            <div class="kpi-label">
              <IconDatabase size={13} color="#a855f7" />
              <span>{dict.dashboard.totalUp}</span>
            </div>
            <div class="kpi-value">{formatBytes(traffic.total_up_bytes)}</div>
          </div>
          <MeterBar bytes={traffic.total_up_bytes} accent="violet" />
        </div>

        <div class="kpi-card kpi-ping-card">
          <div class="kpi-label">
            <IconClock size={13} color="#0affef" />
            <span>{dict.dashboard.ping} & {dict.dashboard.duration}</span>
          </div>
          <div class="kpi-ping-inline">
            <span class={`mono ${latencyClass(displayPing, activeServer?.available ?? null)}`}>
              {displayPing !== null ? `${displayPing}ms` : '—'}
            </span>
            <span class="kpi-ping-dot">•</span>
            <span class="mono kpi-duration-num">{formatDuration(displayDuration)}</span>
          </div>
        </div>
      </div>

      {/* Plan 20 Bottom 65/35 Split Bento: Live Network Traffic | Quick Actions */}
      <div class="dash-lower-grid plan20-split">
        {/* Left (65%): Wide Live Network Traffic Card */}
        <div class="card col traffic-card-wide" style="justify-content:space-between;min-height:0">
          <div class="card-header" style="margin-bottom:2px">
            <div class="card-title">
              <IconChart size={15} color="var(--accent-primary)" />
              <span>{dict.dashboard.networkTraffic}</span>
            </div>
            <div class="row" style="gap:8px;flex-wrap:wrap">
              <span class="traffic-legend-item">
                <span class="tiny-dot" style="background:#0affef;box-shadow:0 0 7px #0affef" />
                <span>{dict.dashboard.download}</span>
              </span>
              <span class="traffic-legend-item">
                <span class="tiny-dot" style="background:#a855f7;box-shadow:0 0 7px #a855f7" />
                <span>{dict.dashboard.upload}</span>
              </span>
              <select
                class="select"
                style="width:auto;padding:3px 9px;font-size:11px;border-radius:999px"
                value={range}
                onChange={(e) =>
                  setRange(
                    (e.target as HTMLSelectElement).value as 'live' | '1h' | '6h' | '24h' | '7d'
                  )
                }
              >
                <option value="live">Live</option>
                <option value="1h">1 Hour</option>
                <option value="6h">6 Hours</option>
                <option value="24h">24 Hours</option>
                <option value="7d">7 Days</option>
              </select>
              <button
                class="mini-icon-btn"
                onClick={onResetStats}
                title="Reset Traffic History"
                style="width:24px;height:24px"
              >
                <IconRefresh size={11} />
              </button>
            </div>
          </div>

          <NetworkTrafficGraph points={historyPts} />

          <div class="row-between" style="font-size:11px;color:var(--text-muted)">
            <span>
              Session: <span style="color:#0affef;font-weight:700">↓ {formatBytes(traffic.session_down_bytes)}</span>{' '}
              /{' '}
              <span style="color:#c084fc;font-weight:700">↑ {formatBytes(traffic.session_up_bytes)}</span>
            </span>
            <span>Active Connections: <strong style="color:var(--text-secondary)">{status.active_connections}</strong></span>
          </div>
        </div>

        {/* Right (35%): Plan 20 Quick Actions — Live Switches + Compact Action Tiles */}
        <div class="card col quick-actions-card">
          <div class="card-header" style="margin-bottom:2px">
            <div class="card-title">
              <IconSettings size={14} color="var(--accent-primary)" />
              <span>{dict.dashboard.quickActions}</span>
            </div>
            <button
              class="mini-icon-btn"
              onClick={onQuickExport}
              title={dict.dashboard.exportConfig}
            >
              <IconExport size={11} />
            </button>
          </div>

          {/* Live Toggle Switches (Plan 20 Signature) */}
          <div class="qa-switches-stack">
            <div
              class={`qa-switch-row ${settings.connection_mode === 'tun' ? 'on' : ''}`}
              onClick={() => !isBusy && onChangeMode(settings.connection_mode === 'tun' ? 'system_proxy' : 'tun')}
              role="switch"
              aria-checked={settings.connection_mode === 'tun'}
              title="Toggle System-Wide Wintun TUN Mode"
            >
              <div class="row" style="gap:8px;min-width:0">
                <span class="qa-icon-badge"><IconTun size={13} color="#0affef" /></span>
                <span class="qa-switch-label">{dict.bottom.tunMode}</span>
              </div>
              <div class={`switch ${settings.connection_mode === 'tun' ? 'on' : ''}`}>
                <div class="switch-thumb" />
              </div>
            </div>

            <div
              class={`qa-switch-row ${settings.anti_disruption?.enabled ? 'on' : ''}`}
              onClick={onToggleAntiDisruption}
              role="switch"
              aria-checked={!!settings.anti_disruption?.enabled}
              title="Hamrah Aval / DPI Anti-Disruption (TLS Fragment + Record Split + Block QUIC)"
            >
              <div class="row" style="gap:8px;min-width:0">
                <span class="qa-icon-badge qa-emerald"><IconShield size={13} color="#0affef" /></span>
                <span class="qa-switch-label">Anti-Disruption (DPI)</span>
              </div>
              <div class={`switch ${settings.anti_disruption?.enabled ? 'on' : ''}`}>
                <div class="switch-thumb" />
              </div>
            </div>

            <div
              class={`qa-switch-row ${settings.kill_switch.enabled ? 'on' : ''}`}
              onClick={onToggleKillSwitch}
              role="switch"
              aria-checked={settings.kill_switch.enabled}
              title="Block outbound traffic leaks if VPN drops"
            >
              <div class="row" style="gap:8px;min-width:0">
                <span class="qa-icon-badge qa-violet"><IconShield size={13} color="#c084fc" /></span>
                <span class="qa-switch-label">{dict.bottom.killSwitch}</span>
              </div>
              <div class={`switch ${settings.kill_switch.enabled ? 'on' : ''}`}>
                <div class="switch-thumb" />
              </div>
            </div>

            <div
              class={`qa-switch-row ${settings.auto_connect_on_startup ? 'on' : ''}`}
              onClick={onToggleAutoConnect}
              role="switch"
              aria-checked={settings.auto_connect_on_startup}
              title="Auto-Connect to selected server at startup"
            >
              <div class="row" style="gap:8px;min-width:0">
                <span class="qa-icon-badge qa-emerald"><IconBolt size={13} color="#24f596" /></span>
                <span class="qa-switch-label">{dict.bottom.autoConnect}</span>
              </div>
              <div class={`switch ${settings.auto_connect_on_startup ? 'on' : ''}`}>
                <div class="switch-thumb" />
              </div>
            </div>
          </div>

          {/* Compact 2x3 Action Tiles preserving 100% of existing shortcuts */}
          <div class="qa-mini-grid">
            <button
              class="btn quick-tile-btn primary-tile"
              onClick={onConnectFastest}
              title="Test & Connect to Fastest Reachable Server"
            >
              <IconBolt size={13} color="#021820" />
              <span>{dict.actions.fastest}</span>
            </button>
            <button
              class="btn quick-tile-btn"
              onClick={onQuickTestAll}
              title={dict.dashboard.testAll}
            >
              <IconFlask size={13} color="#24f596" />
              <span>Test All</span>
            </button>
            <button
              class="btn quick-tile-btn"
              onClick={onQuickImportClipboard}
              title="Import from Clipboard (Ctrl+V)"
            >
              <IconCopy size={13} color="#0affef" />
              <span>Paste</span>
            </button>
            <button
              class="btn quick-tile-btn"
              onClick={onQuickScanQr}
              title={dict.dashboard.scanQr}
            >
              <IconQr size={13} color="#c084fc" />
              <span>Scan QR</span>
            </button>
            <button
              class="btn quick-tile-btn"
              onClick={onQuickImportSub}
              title={dict.dashboard.importSub}
            >
              <IconSubscriptions size={13} color="#38bdf8" />
              <span>Subs</span>
            </button>
            <button
              class="btn quick-tile-btn"
              onClick={onQuickUpdateSubs}
              title={dict.dashboard.updateSubs}
            >
              <IconRefresh size={13} color="#fbbf24" />
              <span>Sync Subs</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
