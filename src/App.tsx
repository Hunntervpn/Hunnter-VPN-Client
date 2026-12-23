import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import { TitleBar } from './components/TitleBar';
import { Sidebar } from './components/Sidebar';
import { BottomBar } from './components/BottomBar';
import { CosmicBackdropCanvas } from './components/CosmicBackdropCanvas';
import { ImportModal } from './components/ImportModal';
import { LockScreen } from './components/LockScreen';
import { DashboardPage } from './pages/DashboardPage';
import { ServersPage } from './pages/ServersPage';
import { SubscriptionsPage } from './pages/SubscriptionsPage';
import { RoutingPage } from './pages/RoutingPage';
import { DnsPage } from './pages/DnsPage';
import { TunPage } from './pages/TunPage';
import { LogsPage } from './pages/LogsPage';
import { SettingsPage } from './pages/SettingsPage';
import { AboutPage } from './pages/AboutPage';
import { api } from './lib/api';
import { getDict } from './i18n';
import type {
  AppSettings,
  ConnectionStatus,
  CoreVersionInfo,
  IpLocationInfo,
  PageId,
  PersistedData,
  ProtocolCapability,
  RoutingMode,
  RoutingProfile,
  TrafficSnapshot,
  VaultStatus,
} from './types';

const DEFAULT_STATUS: ConnectionStatus = {
  state: 'disconnected',
  active_server_id: null,
  active_server_name: null,
  active_core: null,
  mode: 'system_proxy',
  routing_mode: 'rule',
  connected_since: null,
  uptime_secs: 0,
  latency_ms: null,
  error_message: null,
  is_elevated: false,
  kill_switch_armed: false,
  system_proxy_active: false,
  tun_active: false,
  active_connections: 0,
};

const DEFAULT_TRAFFIC: TrafficSnapshot = {
  down_bps: 0,
  up_bps: 0,
  session_down_bytes: 0,
  session_up_bytes: 0,
  total_down_bytes: 0,
  total_up_bytes: 0,
  active_connections: 0,
  timestamp: 0,
};

export function App() {
  const [vaultStatus, setVaultStatus] = useState<VaultStatus>({
    password_enabled: false,
    is_locked: false,
    dpapi_active: true,
  });
  const [data, setData] = useState<PersistedData | null>(null);
  const [status, setStatus] = useState<ConnectionStatus>(DEFAULT_STATUS);
  const [coreInfo, setCoreInfo] = useState<CoreVersionInfo | null>(null);
  const [capabilities, setCapabilities] = useState<ProtocolCapability[]>([]);
  const [page, setPage] = useState<PageId>('dashboard');

  const [sourceIp, setSourceIp] = useState<IpLocationInfo | null>(null);
  const [destIp, setDestIp] = useState<IpLocationInfo | null>(null);
  const [loadingIp, setLoadingIp] = useState(false);

  const [traffic, setTraffic] = useState<TrafficSnapshot>(DEFAULT_TRAFFIC);
  const [sparkDown, setSparkDown] = useState<number[]>([]);
  const [sparkUp, setSparkUp] = useState<number[]>([]);

  const [importModalTab, setImportModalTab] = useState<'clipboard' | 'file' | 'qr' | null>(null);
  const [toasts, setToasts] = useState<{ id: number; text: string; type: string }[]>([]);
  const [notifications, setNotifications] = useState<{ id: number; text: string; time: string }[]>([]);
  const [showNotifs, setShowNotifs] = useState(false);
  const windowShownRef = useRef(false);

  const revealMainWindow = useCallback((startMinimized = false) => {
    if (windowShownRef.current || startMinimized) return;
    windowShownRef.current = true;
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        api.showWindow().catch(() => {});
      });
    });
  }, []);

  const notify = useCallback((text: string, type: 'info' | 'success' | 'error' = 'info') => {
    const id = Date.now() + Math.random();
    setToasts((prev) => [...prev.slice(-3), { id, text, type }]);
    setNotifications((prev) => [
      { id, text, time: new Date().toLocaleTimeString() },
      ...prev.slice(0, 29),
    ]);
    window.setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 4200);
  }, []);

  const loadAppData = useCallback(async () => {
    const d = await api.getAppData();
    setData(d);
    document.documentElement.setAttribute('data-theme', d.settings.theme);
    document.documentElement.setAttribute('dir', d.settings.language === 'fa' ? 'rtl' : 'ltr');
    document.documentElement.classList.toggle('reduce-motion', d.settings.reduce_animations);
    return d;
  }, []);

  const refreshIpInfo = useCallback(
    async (connectedNow?: boolean) => {
      setLoadingIp(true);
      try {
        const src = await api.detectSourceIp();
        setSourceIp(src);
        const isConn = connectedNow ?? status.state === 'connected';
        if (isConn) {
          const dst = await api.detectDestinationIp();
          setDestIp(dst);
        } else {
          setDestIp(null);
        }
      } catch (e) {
        notify(`IP detection note: ${e}`, 'error');
      } finally {
        setLoadingIp(false);
      }
    },
    [status.state, notify]
  );

  // Initial bootstrap + Tauri event listeners
  useEffect(() => {
    let unlisteners: (() => void)[] = [];
    (async () => {
      const [vs, st, core, caps, snap] = await Promise.all([
        api.getVaultStatus(),
        api.getConnectionStatus(),
        api.getCoreInfo(),
        api.getProtocolCapabilities(),
        api.getTrafficSnapshot(),
      ]);
      setVaultStatus(vs);
      setStatus(st);
      setCoreInfo(core);
      setCapabilities(caps);
      setTraffic(snap);

      if (!vs.is_locked) {
        const loaded = await loadAppData();
        revealMainWindow(loaded.settings.start_minimized);
        const [cachedSrc, cachedDst] = await api.getCachedIpLocations();
        if (cachedSrc) setSourceIp(cachedSrc);
        if (cachedDst) setDestIp(cachedDst);
        if (loaded.settings.geoip.auto_detect_on_start && !cachedSrc) {
          api
            .detectSourceIp()
            .then(setSourceIp)
            .catch(() => {});
        }
      } else {
        revealMainWindow(false);
      }

      const u1 = await api.onConnectionStatus((next) => setStatus(next));
      const u2 = await api.onTrafficUpdate((s) => {
        setTraffic(s);
        setSparkDown((prev) => [...prev.slice(-24), s.down_bps]);
        setSparkUp((prev) => [...prev.slice(-24), s.up_bps]);
      });
      const u3 = await api.onSourceIpUpdated((info) => setSourceIp(info));
      const u4 = await api.onDestIpUpdated((info) => setDestIp(info));
      const u5 = await api.onDataRestored((restored) => setData(restored));
      const u6 = await api.onServersUpdated(() => {
        loadAppData().catch(() => {});
      });
      unlisteners = [u1, u2, u3, u4, u5, u6];
    })();

    // Pause CSS animations automatically when hidden/minimized for near-0% idle CPU
    const onVis = () => {
      document.documentElement.classList.toggle('reduce-motion', document.hidden);
    };
    document.addEventListener('visibilitychange', onVis);

    return () => {
      unlisteners.forEach((fn) => fn());
      document.removeEventListener('visibilitychange', onVis);
    };
  }, [loadAppData, revealMainWindow]);

  const handleUnlock = async (password: string) => {
    const loaded = await api.unlockVault(password);
    setData(loaded);
    setVaultStatus((v) => ({ ...v, is_locked: false }));
    document.documentElement.setAttribute('data-theme', loaded.settings.theme);
    document.documentElement.setAttribute('dir', loaded.settings.language === 'fa' ? 'rtl' : 'ltr');
    if (loaded.settings.geoip.auto_detect_on_start) {
      api.detectSourceIp().then(setSourceIp).catch(() => {});
    }
  };

  const handleLock = async () => {
    try {
      const vs = await api.lockVault();
      setVaultStatus(vs);
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleSaveSettings = async (next: AppSettings) => {
    const saved = await api.updateSettings(next);
    setData((prev) => (prev ? { ...prev, settings: saved } : prev));
    document.documentElement.setAttribute('data-theme', saved.theme);
    document.documentElement.setAttribute('dir', saved.language === 'fa' ? 'rtl' : 'ltr');
    document.documentElement.classList.toggle('reduce-motion', saved.reduce_animations);
  };

  const handleImportFromText = useCallback(
    async (raw: string, sourceLabel: string): Promise<boolean> => {
      const trimmed = raw.trim();
      if (!trimmed) return false;

      // Smart detection: single HTTP/HTTPS URL (without proxy user:pass@) -> Subscription URL!
      const isSingleLine = !trimmed.includes('\n') && !trimmed.includes('\r') && !/\s/.test(trimmed);
      const looksLikeSubUrl =
        isSingleLine &&
        /^https?:\/\/[^@\s]+$/i.test(trimmed) &&
        !/^https?:\/\/[^/]+:\d+\/?$/i.test(trimmed);

      if (looksLikeSubUrl) {
        notify(`Detected subscription URL (${sourceLabel}). Fetching servers...`, 'info');
        try {
          const hostName = (() => {
            try {
              return new URL(trimmed).hostname;
            } catch {
              return 'Subscription';
            }
          })();
          const savedSub = await api.saveSubscription({
            id: '',
            name: hostName,
            url: trimmed,
            enabled: true,
            auto_refresh: true,
            refresh_interval_hours: 12,
            last_updated: null,
            last_error: null,
            server_count: 0,
            upload_bytes: null,
            download_bytes: null,
            total_bytes: null,
            expire_timestamp: null,
          });
          const refreshed = await api.refreshSubscription(savedSub.id);
          await loadAppData();
          notify(
            `Subscription '${refreshed.name}' added (${refreshed.server_count} server(s)).`,
            'success'
          );
          api.resolveAllServersGeoip(false).then((u) => { if (u > 0) loadAppData(); }).catch(() => {});
          return true;
        } catch (e) {
          notify(`Subscription import failed: ${e}`, 'error');
          return false;
        }
      }

      // Otherwise import VPN config links / Base64 / JSON / YAML / WireGuard
      try {
        const res = await api.importServersText(trimmed, 'Imported');
        if (res.servers.length === 0) {
          notify(res.warnings[0] || 'No valid VPN config or subscription URL found in clipboard.', 'error');
          return false;
        }
        await loadAppData();
        notify(
          `Imported ${res.servers.length} server(s) (${sourceLabel}).${res.warnings.length ? ` (${res.warnings.length} skipped)` : ''}`,
          'success'
        );
        api.resolveAllServersGeoip(false).then((u) => { if (u > 0) loadAppData(); }).catch(() => {});
        return true;
      } catch (e) {
        notify(String(e), 'error');
        return false;
      }
    },
    [loadAppData, notify]
  );

  const handleImportFromClipboard = useCallback(async () => {
    try {
      const clip = await navigator.clipboard.readText();
      if (!clip.trim()) {
        notify('Clipboard is empty. Copy a VPN config or subscription link first.', 'info');
        setImportModalTab('clipboard');
        return;
      }
      const ok = await handleImportFromText(clip, 'Clipboard');
      if (!ok) setImportModalTab('clipboard');
    } catch {
      setImportModalTab('clipboard');
    }
  }, [handleImportFromText, notify]);

  // Global Ctrl+V shortcut across Dashboard / Servers / Subscriptions (like v2rayN)
  useEffect(() => {
    const onGlobalPaste = (e: ClipboardEvent) => {
      if (importModalTab || vaultStatus.is_locked) return;
      const target = e.target as HTMLElement | null;
      const tag = target?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target?.isContentEditable) {
        return;
      }
      const clip = e.clipboardData?.getData('text') || '';
      if (!clip.trim()) return;
      e.preventDefault();
      void handleImportFromText(clip, 'Ctrl+V');
    };
    window.addEventListener('paste', onGlobalPaste);
    return () => window.removeEventListener('paste', onGlobalPaste);
  }, [importModalTab, vaultStatus.is_locked, handleImportFromText]);

  const handleToggleConnect = async () => {
    if (status.state === 'connected' || status.state === 'connecting' || status.state === 'reconnecting') {
      try {
        const st = await api.disconnectVpn();
        setStatus(st);
        setDestIp(null);
        notify('Disconnected cleanly.', 'info');
      } catch (e) {
        notify(String(e), 'error');
      }
    } else {
      try {
        const st = await api.connectVpn();
        setStatus(st);
        notify(`Connected to ${st.active_server_name ?? 'VPN'}.`, 'success');
      } catch (e) {
        notify(String(e), 'error');
      }
    }
  };

  const handleConnectServer = async (serverId: string) => {
    try {
      const st = await api.connectVpn(serverId);
      setStatus(st);
      await loadAppData();
      notify(`Connected to ${st.active_server_name ?? 'server'}.`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleConnectFastest = async () => {
    notify('Testing servers to find fastest reachable node...', 'info');
    try {
      const st = await api.connectFastestServer();
      setStatus(st);
      await loadAppData();
      notify(`Connected to fastest server: ${st.active_server_name}.`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleChangeMode = async (mode: 'system_proxy' | 'tun') => {
    if (!data) return;
    if (mode === 'tun' && !status.is_elevated) {
      notify('TUN Mode requires Administrator privileges. Open TUN Mode page to Restart Elevated.', 'error');
      setPage('tun');
      return;
    }
    await handleSaveSettings({ ...data.settings, connection_mode: mode });
    notify(`Switched mode to ${mode === 'tun' ? 'Wintun TUN Mode' : 'System Proxy'}. Reconnect to apply.`, 'info');
  };

  const handleChangeRoutingMode = async (routing_mode: RoutingMode) => {
    if (!data) return;
    await handleSaveSettings({ ...data.settings, routing_mode });
    notify(`Routing mode set to ${routing_mode.toUpperCase()}.`, 'info');
  };

  const handleToggleKillSwitch = async () => {
    if (!data) return;
    const nextEnabled = !data.settings.kill_switch.enabled;
    if (nextEnabled && !status.is_elevated) {
      notify('Kill Switch requires Administrator privileges. Restart as Administrator first.', 'error');
      setPage('tun');
      return;
    }
    await handleSaveSettings({
      ...data.settings,
      kill_switch: { ...data.settings.kill_switch, enabled: nextEnabled },
    });
    notify(nextEnabled ? 'Kill Switch enabled (arms on connect).' : 'Kill Switch disabled.', 'info');
  };

  if (vaultStatus.is_locked) {
    return (
      <div class="app-shell">
        <CosmicBackdropCanvas theme="dark" />
        <LockScreen onUnlock={handleUnlock} />
      </div>
    );
  }

  // Never show an ugly blank "Loading..." splash — window stays hidden until real UI is painted!
  if (!data) {
    return null;
  }

  const dict = getDict(data.settings.language);
  const activeServer =
    data.servers.find((s) => s.id === (status.active_server_id || data.settings.selected_server_id)) ??
    data.servers[0] ??
    null;

  return (
    <div class="app-shell">
      <CosmicBackdropCanvas theme={data.settings.theme} />
      <TitleBar
        theme={data.settings.theme}
        dict={dict}
        notifications={notifications}
        showNotifs={showNotifs}
        passwordEnabled={vaultStatus.password_enabled}
        onToggleTheme={() =>
          handleSaveSettings({
            ...data.settings,
            theme: data.settings.theme === 'light' ? 'dark' : 'light',
          })
        }
        onToggleNotifs={() => setShowNotifs(!showNotifs)}
        onClearNotifs={() => setNotifications([])}
        onLock={handleLock}
      />

      <div class="app-body">
        <Sidebar
          activePage={page}
          onSelect={setPage}
          dict={dict}
          isElevated={status.is_elevated}
          appVersion={coreInfo?.app_version ?? '2.2.0'}
        />

        <main class="main-content" key={page}>
          {page === 'dashboard' && (
            <DashboardPage
              status={status}
              settings={data.settings}
              sourceIp={sourceIp}
              destIp={destIp}
              loadingIp={loadingIp}
              traffic={traffic}
              liveSparkDown={sparkDown}
              liveSparkUp={sparkUp}
              activeServer={activeServer}
              servers={data.servers}
              dict={dict}
              onToggleConnect={handleToggleConnect}
              onChangeMode={handleChangeMode}
              onToggleKillSwitch={handleToggleKillSwitch}
              onToggleAntiDisruption={() => {
                const cur = data.settings.anti_disruption ?? {
                  enabled: true,
                  tls_fragment: true,
                  tls_record_fragment: true,
                  fragment_fallback_delay_ms: 500,
                  xray_fragment_length: '10-20',
                  xray_fragment_interval: '10-20',
                  block_quic: true,
                  tcp_keepalive_secs: 30,
                };
                const next = !cur.enabled;
                handleSaveSettings({
                  ...data.settings,
                  anti_disruption: { ...cur, enabled: next },
                });
                notify(
                  next
                    ? 'Anti-Disruption Shield enabled (TLS Fragment + QUIC Block). Reconnect to apply.'
                    : 'Anti-Disruption Shield disabled.',
                  'info'
                );
              }}
              onToggleAutoConnect={() =>
                handleSaveSettings({
                  ...data.settings,
                  auto_connect_on_startup: !data.settings.auto_connect_on_startup,
                })
              }
              onSelectServer={async (id) => {
                await handleSaveSettings({ ...data.settings, selected_server_id: id });
                if (status.state === 'connected') {
                  await handleConnectServer(id);
                }
              }}
              onToggleFavorite={async (id) => {
                await api.toggleFavoriteServer(id);
                await loadAppData();
              }}
              onTestServer={async (id) => {
                const res = await api.testServerLatency(id, true);
                await loadAppData();
                if (res.available && res.latency_ms != null) {
                  notify(`Latency: ${res.latency_ms} ms (${res.method})`, 'success');
                } else {
                  notify(`Server unreachable (${res.error || 'Timeout'})`, 'error');
                }
              }}
              onRefreshIp={() => refreshIpInfo()}
              onQuickImportClipboard={handleImportFromClipboard}
              onQuickImportSub={() => setPage('subscriptions')}
              onQuickScanQr={() => setImportModalTab('qr')}
              onQuickTestAll={async () => {
                if (data.servers.length === 0) {
                  notify('Add servers first before running latency tests.', 'info');
                  setPage('servers');
                  return;
                }
                notify('Running concurrent real latency tests...', 'info');
                const res = await api.testAllServers(true);
                await loadAppData();
                notify(`Tested ${res.length} servers (${res.filter((r) => r.available).length} reachable).`, 'success');
              }}
              onQuickUpdateSubs={async () => {
                if (data.subscriptions.length === 0) {
                  setPage('subscriptions');
                  return;
                }
                notify('Refreshing all enabled subscriptions...', 'info');
                await api.refreshAllSubscriptions();
                await loadAppData();
                notify('Subscriptions updated.', 'success');
              }}
              onQuickExport={async () => {
                if (data.servers.length === 0) {
                  notify('No servers to export yet.', 'info');
                  return;
                }
                const out = await api.exportServersBundle('uri');
                await navigator.clipboard.writeText(out);
                notify(`Copied ${data.servers.length} server link(s) to clipboard.`, 'success');
              }}
              onConnectFastest={handleConnectFastest}
              onResetStats={async () => {
                const s = await api.resetTrafficStats();
                setTraffic(s);
                setSparkDown([]);
                setSparkUp([]);
                notify('Traffic history reset.', 'info');
              }}
            />
          )}

          {page === 'servers' && (
            <ServersPage
              servers={data.servers}
              status={status}
              sourceIp={sourceIp}
              destIp={destIp}
              loadingIp={loadingIp}
              selectedServerId={data.settings.selected_server_id}
              capabilities={capabilities}
              dict={dict}
              onRefreshData={async () => { await loadAppData(); }}
              onRefreshIp={() => refreshIpInfo()}
              onConnect={handleConnectServer}
              onDisconnect={handleToggleConnect}
              onConnectFastest={handleConnectFastest}
              onImportClipboard={handleImportFromClipboard}
              onOpenImport={(tab = 'clipboard') => setImportModalTab(tab)}
              notify={notify}
            />
          )}

          {page === 'subscriptions' && (
            <SubscriptionsPage
              subscriptions={data.subscriptions}
              onRefreshData={async () => { await loadAppData(); }}
              notify={notify}
            />
          )}

          {page === 'routing' && (
            <RoutingPage
              profiles={data.routing_profiles}
              activeProfileId={data.settings.active_routing_profile_id}
              routingMode={data.settings.routing_mode}
              onSaveProfiles={async (profiles: RoutingProfile[], activeId: string) => {
                await api.saveRoutingProfiles(profiles, activeId);
                await loadAppData();
              }}
              onChangeRoutingMode={handleChangeRoutingMode}
              notify={notify}
            />
          )}

          {page === 'dns' && (
            <DnsPage
              settings={data.settings}
              onSaveSettings={handleSaveSettings}
              notify={notify}
            />
          )}

          {page === 'tun' && (
            <TunPage
              settings={data.settings}
              status={status}
              coreInfo={coreInfo}
              onSaveSettings={handleSaveSettings}
              notify={notify}
            />
          )}

          {page === 'logs' && <LogsPage notify={notify} />}

          {page === 'settings' && (
            <SettingsPage
              settings={data.settings}
              coreInfo={coreInfo}
              vaultStatus={vaultStatus}
              onSaveSettings={handleSaveSettings}
              onReloadAll={async () => { await loadAppData(); }}
              onVaultStatusChange={setVaultStatus}
              notify={notify}
            />
          )}

          {page === 'about' && <AboutPage coreInfo={coreInfo} capabilities={capabilities} />}
        </main>
      </div>

      <BottomBar
        settings={data.settings}
        status={status}
        dict={dict}
        onChangeMode={handleChangeMode}
        onChangeRoutingMode={handleChangeRoutingMode}
        onToggleAutoConnect={() =>
          handleSaveSettings({
            ...data.settings,
            auto_connect_on_startup: !data.settings.auto_connect_on_startup,
          })
        }
        onToggleKillSwitch={handleToggleKillSwitch}
        onNavigate={setPage}
      />

      {importModalTab && (
        <ImportModal
          initialTab={importModalTab}
          onImported={async (count, warnings) => {
            await loadAppData();
            notify(
              `Imported ${count} server(s).${warnings.length ? ` (${warnings.length} skipped)` : ''}`,
              'success'
            );
          }}
          onClose={() => setImportModalTab(null)}
        />
      )}

      {/* Toast stack */}
      {toasts.length > 0 && (
        <div class="toast-stack">
          {toasts.map((t) => (
            <div key={t.id} class={`toast-item ${t.type}`}>
              {t.text}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
