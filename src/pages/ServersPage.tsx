import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { WorldMap } from '../components/WorldMap';
import { ServerModal } from '../components/ServerModal';
import { ServerDetailsModal } from '../components/ServerDetailsModal';
import { QrModal } from '../components/QrModal';
import { CountryFlag } from '../components/CountryFlag';
import {
  IconBolt,
  IconCheck,
  IconChevronDown,
  IconCopy,
  IconDuplicate,
  IconEdit,
  IconExport,
  IconEye,
  IconGlobe,
  IconImport,
  IconPlus,
  IconPulse,
  IconQr,
  IconRefresh,
  IconSearch,
  IconStar,
  IconTag,
  IconTrash,
  SignalIndicator5Bars,
} from '../components/Icons';
import { api } from '../lib/api';
import { latencyClass, protocolBadgeLabel } from '../lib/format';
import type {
  ConnectionStatus,
  IpLocationInfo,
  ProtocolCapability,
  ServerConfig,
} from '../types';
import type { Dict } from '../i18n/en';

interface Props {
  servers: ServerConfig[];
  status: ConnectionStatus;
  sourceIp: IpLocationInfo | null;
  destIp: IpLocationInfo | null;
  loadingIp: boolean;
  selectedServerId: string | null;
  capabilities: ProtocolCapability[];
  dict: Dict;
  onRefreshData: () => Promise<void>;
  onRefreshIp: () => void;
  onConnect: (serverId: string) => Promise<void>;
  onDisconnect: () => Promise<void>;
  onConnectFastest: () => Promise<void>;
  onImportClipboard: () => Promise<void>;
  onOpenImport: (tab?: 'clipboard' | 'file' | 'qr') => void;
  notify: (msg: string, type?: 'info' | 'success' | 'error') => void;
}

type ViewFilter = 'all' | 'available' | 'unreachable' | 'recent_added' | 'recent_tested';
type SortKey = 'recent' | 'latency' | 'country' | 'name' | 'protocol' | 'tested';

export function ServersPage({
  servers,
  status,
  sourceIp,
  destIp,
  loadingIp,
  selectedServerId,
  capabilities,
  dict,
  onRefreshData,
  onRefreshIp,
  onConnect,
  onDisconnect,
  onConnectFastest,
  onImportClipboard,
  onOpenImport,
  notify,
}: Props) {
  const [search, setSearch] = useState('');
  const [protoFilter, setProtoFilter] = useState('all');
  const [groupFilter, setGroupFilter] = useState('all');
  const [selectedCountries, setSelectedCountries] = useState<string[]>([]);
  const [countryMenuOpen, setCountryMenuOpen] = useState(false);
  const [countrySearch, setCountrySearch] = useState('');
  const [onlyFav, setOnlyFav] = useState(false);
  const [viewFilter, setViewFilter] = useState<ViewFilter>('all');
  const [groupByCountry, setGroupByCountry] = useState(false);
  const [sortBy, setSortBy] = useState<SortKey>('recent');

  const [checkedIds, setCheckedIds] = useState<Set<string>>(new Set());
  const [testingIds, setTestingIds] = useState<Set<string>>(new Set());
  const [testingAll, setTestingAll] = useState(false);
  const [resolvingGeo, setResolvingGeo] = useState(false);
  const [openMoreId, setOpenMoreId] = useState<string | null>(null);

  const [editing, setEditing] = useState<ServerConfig | null | 'new'>(null);
  const [detailsServerId, setDetailsServerId] = useState<string | null>(null);
  const [qrTarget, setQrTarget] = useState<{ name: string; uri: string } | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<ServerConfig | null>(null);
  const [exportMenuOpen, setExportMenuOpen] = useState(false);
  const [renamingId, setRenamingId] = useState<string | null>(null);
  const [renameVal, setRenameVal] = useState('');

  const autoGeoTriggeredRef = useRef(false);

  // Automatically trigger cached endpoint country detection for any server missing country_code
  useEffect(() => {
    const missingGeo = servers.some((s) => !s.country_code);
    if (missingGeo && !autoGeoTriggeredRef.current) {
      autoGeoTriggeredRef.current = true;
      api
        .resolveAllServersGeoip(false)
        .then((updated) => {
          if (updated > 0) onRefreshData();
        })
        .catch(() => {});
    }
  }, [servers, onRefreshData]);

  // Close popovers on outside click
  useEffect(() => {
    const onDocClick = (e: MouseEvent) => {
      const target = e.target as HTMLElement;
      if (!target.closest('.country-dropdown-wrap')) setCountryMenuOpen(false);
      if (!target.closest('.row-more-wrap')) setOpenMoreId(null);
      if (!target.closest('.export-dropdown-wrap')) setExportMenuOpen(false);
    };
    document.addEventListener('click', onDocClick);
    return () => document.removeEventListener('click', onDocClick);
  }, []);

  // Dynamic groups & countries generated strictly from actual servers
  const groups = useMemo(() => {
    const s = new Set<string>();
    servers.forEach((srv) => s.add(srv.group || 'Manual'));
    return Array.from(s).sort();
  }, [servers]);

  const dynamicCountries = useMemo(() => {
    const map = new Map<string, { code: string; name: string; count: number }>();
    for (const srv of servers) {
      const code = (srv.country_code || 'UNKNOWN').toUpperCase();
      const name = srv.country_name || (code === 'UNKNOWN' ? 'Unknown' : code);
      const cur = map.get(code);
      if (cur) {
        cur.count += 1;
      } else {
        map.set(code, { code, name, count: 1 });
      }
    }
    return Array.from(map.values()).sort((a, b) => {
      if (a.code === 'UNKNOWN') return 1;
      if (b.code === 'UNKNOWN') return -1;
      return a.name.localeCompare(b.name);
    });
  }, [servers]);

  const visibleCountryOptions = useMemo(() => {
    const q = countrySearch.trim().toLowerCase();
    if (!q) return dynamicCountries;
    return dynamicCountries.filter(
      (c) => c.name.toLowerCase().includes(q) || c.code.toLowerCase().includes(q)
    );
  }, [dynamicCountries, countrySearch]);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return servers
      .filter((s) => !onlyFav || s.favorite)
      .filter((s) => protoFilter === 'all' || s.protocol === protoFilter)
      .filter((s) => groupFilter === 'all' || (s.group || 'Manual') === groupFilter)
      .filter((s) => {
        if (selectedCountries.length === 0) return true;
        const code = (s.country_code || 'UNKNOWN').toUpperCase();
        return selectedCountries.includes(code);
      })
      .filter((s) => {
        if (viewFilter === 'available') return s.available === true;
        if (viewFilter === 'unreachable') return s.available === false;
        if (viewFilter === 'recent_tested') return s.last_tested !== null;
        return true;
      })
      .filter((s) => {
        if (!q) return true;
        return (
          s.name.toLowerCase().includes(q) ||
          s.address.toLowerCase().includes(q) ||
          (s.resolved_ip && s.resolved_ip.toLowerCase().includes(q)) ||
          (s.country_name && s.country_name.toLowerCase().includes(q)) ||
          (s.country_code && s.country_code.toLowerCase().includes(q)) ||
          (s.city && s.city.toLowerCase().includes(q)) ||
          s.protocol.toLowerCase().includes(q) ||
          s.group.toLowerCase().includes(q)
        );
      })
      .sort((a, b) => {
        if (viewFilter === 'recent_tested' || sortBy === 'tested') {
          return (b.last_tested ?? 0) - (a.last_tested ?? 0);
        }
        if (sortBy === 'name') return a.name.localeCompare(b.name);
        if (sortBy === 'protocol') return a.protocol.localeCompare(b.protocol);
        if (sortBy === 'country') {
          const ca = a.country_name || 'ZZZ';
          const cb = b.country_name || 'ZZZ';
          return ca.localeCompare(cb) || a.name.localeCompare(b.name);
        }
        if (sortBy === 'latency') {
          const la = a.available === false ? 999999 : a.latency_ms ?? 999998;
          const lb = b.available === false ? 999999 : b.latency_ms ?? 999998;
          return la - lb;
        }
        return b.created_at - a.created_at;
      });
  }, [
    servers,
    search,
    protoFilter,
    groupFilter,
    selectedCountries,
    onlyFav,
    viewFilter,
    sortBy,
  ]);

  // Optional grouping by Country
  const groupedSections = useMemo(() => {
    if (!groupByCountry) {
      return [{ key: '__flat', title: '', code: null as string | null, items: filtered }];
    }
    const map = new Map<string, { code: string | null; title: string; items: ServerConfig[] }>();
    for (const s of filtered) {
      const code = s.country_code ? s.country_code.toUpperCase() : null;
      const title = s.country_name || 'Unknown Country';
      const key = code || 'UNKNOWN';
      const entry = map.get(key);
      if (entry) {
        entry.items.push(s);
      } else {
        map.set(key, { code, title, items: [s] });
      }
    }
    return Array.from(map.entries())
      .sort(([ka, a], [kb, b]) => {
        if (ka === 'UNKNOWN') return 1;
        if (kb === 'UNKNOWN') return -1;
        return a.title.localeCompare(b.title);
      })
      .map(([key, v]) => ({ key, ...v }));
  }, [filtered, groupByCountry]);

  const detailsServer = useMemo(
    () => servers.find((s) => s.id === detailsServerId) ?? null,
    [servers, detailsServerId]
  );

  const toggleCountry = (code: string) => {
    setSelectedCountries((prev) =>
      prev.includes(code) ? prev.filter((c) => c !== code) : [...prev, code]
    );
  };

  const toggleCheck = (id: string) => {
    setCheckedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const toggleCheckAllVisible = () => {
    if (filtered.length === 0) return;
    const allChecked = filtered.every((s) => checkedIds.has(s.id));
    if (allChecked) {
      setCheckedIds(new Set());
    } else {
      setCheckedIds(new Set(filtered.map((s) => s.id)));
    }
  };

  const handleSaveServer = async (srv: ServerConfig) => {
    const saved = await api.saveServer(srv);
    await onRefreshData();
    notify(`Saved server '${saved.name || saved.address}'.`, 'success');
    api
      .resolveServerGeoip(saved.id, false)
      .then(() => onRefreshData())
      .catch(() => {});
  };

  const handleConfirmDelete = async () => {
    if (!deleteTarget) return;
    const target = deleteTarget;
    setDeleteTarget(null);
    await api.deleteServer(target.id);
    setCheckedIds((prev) => {
      const next = new Set(prev);
      next.delete(target.id);
      return next;
    });
    await onRefreshData();
    notify(`Deleted '${target.name}'.`, 'info');
  };

  const handleDuplicate = async (srv: ServerConfig) => {
    await api.duplicateServer(srv.id);
    await onRefreshData();
    notify(`Duplicated '${srv.name}'.`, 'success');
  };

  const handleFav = async (srv: ServerConfig) => {
    await api.toggleFavoriteServer(srv.id);
    await onRefreshData();
  };

  const handleRenameSubmit = async (srv: ServerConfig) => {
    if (renameVal.trim()) {
      await api.saveServer({ ...srv, name: renameVal.trim() });
      await onRefreshData();
    }
    setRenamingId(null);
  };

  const handleTestOne = async (srv: ServerConfig) => {
    setTestingIds((prev) => new Set(prev).add(srv.id));
    try {
      const res = await api.testServerLatency(srv.id, true);
      await onRefreshData();
      if (res.available && res.latency_ms != null) {
        notify(`${srv.name}: ${res.latency_ms} ms (${res.method})`, 'success');
      } else {
        notify(`${srv.name}: Unreachable (${res.error || 'Timeout'})`, 'error');
      }
    } catch (e) {
      notify(String(e), 'error');
    } finally {
      setTestingIds((prev) => {
        const next = new Set(prev);
        next.delete(srv.id);
        return next;
      });
    }
  };

  const handleTestAll = async () => {
    if (servers.length === 0) return;
    setTestingAll(true);
    try {
      const results = await api.testAllServers(true);
      await onRefreshData();
      const online = results.filter((r) => r.available).length;
      notify(`Latency test complete: ${online}/${results.length} servers reachable.`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    } finally {
      setTestingAll(false);
    }
  };

  const handleTestSelected = async () => {
    const ids = Array.from(checkedIds);
    if (ids.length === 0) return;
    setTestingIds(new Set(ids));
    try {
      const results = await api.testSelectedServers(ids, true);
      await onRefreshData();
      const online = results.filter((r) => r.available).length;
      notify(`Tested ${results.length} selected server(s): ${online} reachable.`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    } finally {
      setTestingIds(new Set());
    }
  };

  const handleResolveAllGeo = async (forceRefresh = false) => {
    if (servers.length === 0 || resolvingGeo) return;
    setResolvingGeo(true);
    try {
      const count = await api.resolveAllServersGeoip(forceRefresh);
      await onRefreshData();
      notify(`Updated endpoint geolocation for ${count} server(s).`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    } finally {
      setResolvingGeo(false);
    }
  };

  const handleResolveOneGeo = async (srv: ServerConfig) => {
    try {
      await api.resolveServerGeoip(srv.id, true);
      await onRefreshData();
      notify(`Refreshed endpoint country for '${srv.name}'.`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleCopyRaw = async (srv: ServerConfig) => {
    try {
      const uri = await api.exportServerUri(srv.id);
      await navigator.clipboard.writeText(uri);
      notify(`Copied raw configuration for '${srv.name}'.`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleCopyLabeled = async (srv: ServerConfig) => {
    try {
      const labeled = await api.exportServerLabeled(srv.id);
      await navigator.clipboard.writeText(labeled);
      notify(`Copied '${srv.name}' with country label.`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleShowQr = async (srv: ServerConfig) => {
    try {
      const uri = await api.exportServerUri(srv.id);
      setQrTarget({ name: srv.name, uri });
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const handleExport = async (withCountryLabel: boolean, onlySelected: boolean) => {
    setExportMenuOpen(false);
    try {
      const ids = onlySelected ? Array.from(checkedIds) : servers.map((s) => s.id);
      if (ids.length === 0) {
        notify('No servers selected to export.', 'info');
        return;
      }
      const out = await api.exportSelectedServers(ids, 'uri', withCountryLabel);
      await navigator.clipboard.writeText(out);
      notify(
        `Copied ${ids.length} server(s) (${withCountryLabel ? 'with country labels' : 'raw'}) to clipboard.`,
        'success'
      );
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  const countryFilterLabel =
    selectedCountries.length === 0
      ? `All Countries (${dynamicCountries.length})`
      : selectedCountries.length === 1
      ? dynamicCountries.find((c) => c.code === selectedCountries[0])?.name || selectedCountries[0]
      : `${selectedCountries.length} Countries Selected`;

  const allVisibleChecked =
    filtered.length > 0 && filtered.every((s) => checkedIds.has(s.id));

  return (
    <div class="col" style="gap:9px;flex:1;min-height:0">
      {/* Compact Hero 3D Earth + Source & VPN Exit Banner (Matches Reference Image 2) */}
      <WorldMap
        sourceIp={sourceIp}
        destIp={destIp}
        status={status}
        previewServer={
          servers.find((s) => s.id === (status.active_server_id || selectedServerId)) ?? null
        }
        loadingIp={loadingIp}
        dict={dict}
        compact
        onRefreshIp={onRefreshIp}
      />

      {/* Primary Search, Filters & Actions Toolbar */}
      <div class="card hud-card servers-toolbar">
        <div class="row" style="flex-wrap:wrap;gap:7px;flex:1;min-width:0">
          {/* Search Input */}
          <div class="search-field-wrap">
            <span class="search-ico">
              <IconSearch size={14} color="var(--accent-primary)" />
            </span>
            <input
              class="input"
              placeholder="Search name, host, IP, country, protocol..."
              value={search}
              onInput={(e) => setSearch((e.target as HTMLInputElement).value)}
            />
          </div>

          {/* Protocol Filter */}
          <select
            class="select"
            style="width:auto;border-radius:999px;padding:6.5px 11px"
            value={protoFilter}
            onChange={(e) => setProtoFilter((e.target as HTMLSelectElement).value)}
            title="Filter by Protocol"
          >
            <option value="all">All Protocols</option>
            <option value="vless">VLESS</option>
            <option value="vmess">VMess</option>
            <option value="trojan">Trojan</option>
            <option value="shadowsocks">Shadowsocks</option>
            <option value="hysteria2">Hysteria2</option>
            <option value="tuic">TUIC</option>
            <option value="wireguard">WireGuard</option>
            <option value="socks5">SOCKS5</option>
            <option value="http">HTTP</option>
            <option value="https">HTTPS</option>
            <option value="ssh">SSH</option>
          </select>

          {/* Dynamic Multi-Select Country Filter */}
          <div class="country-dropdown-wrap">
            <button
              class={`btn btn-sm ${selectedCountries.length > 0 ? 'btn-primary' : ''}`}
              style="border-radius:999px;padding:6.5px 12px"
              onClick={() => setCountryMenuOpen(!countryMenuOpen)}
              title="Filter by Detected Country (Multi-select)"
            >
              <IconGlobe size={13} />
              <span>{countryFilterLabel}</span>
              <IconChevronDown size={13} />
            </button>

            {countryMenuOpen && (
              <div class="country-dropdown-menu">
                <input
                  class="input"
                  style="padding:5.5px 9px;font-size:11.5px"
                  placeholder="Search country..."
                  value={countrySearch}
                  onInput={(e) => setCountrySearch((e.target as HTMLInputElement).value)}
                />
                <div class="row-between" style="font-size:11px">
                  <button
                    class="btn btn-sm"
                    style="padding:2px 8px;font-size:10.5px"
                    onClick={() => setSelectedCountries([])}
                  >
                    Show All
                  </button>
                  <span style="color:var(--text-muted)">
                    {selectedCountries.length} selected
                  </span>
                </div>
                <div class="country-dropdown-list">
                  {visibleCountryOptions.map((c) => {
                    const isSel = selectedCountries.includes(c.code);
                    return (
                      <button
                        key={c.code}
                        class={`country-opt-row ${isSel ? 'selected' : ''}`}
                        onClick={() => toggleCountry(c.code)}
                      >
                        <div class="row" style="gap:7px;min-width:0">
                          <CountryFlag
                            code={c.code === 'UNKNOWN' ? null : c.code}
                            width={22}
                            height={15}
                          />
                          <span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis">
                            {c.name}
                          </span>
                        </div>
                        <div class="row" style="gap:6px">
                          <span style="font-size:10.5px;color:var(--text-muted)">({c.count})</span>
                          {isSel && <IconCheck size={13} color="var(--accent-primary)" />}
                        </div>
                      </button>
                    );
                  })}
                  {visibleCountryOptions.length === 0 && (
                    <div style="padding:10px;text-align:center;color:var(--text-muted);font-size:11.5px">
                      No matching countries
                    </div>
                  )}
                </div>
              </div>
            )}
          </div>

          {/* Group Filter */}
          <select
            class="select"
            style="width:auto;border-radius:999px;padding:6.5px 11px"
            value={groupFilter}
            onChange={(e) => setGroupFilter((e.target as HTMLSelectElement).value)}
            title="Filter by Group"
          >
            <option value="all">All Groups ({servers.length})</option>
            {groups.map((g) => (
              <option key={g} value={g}>{g}</option>
            ))}
          </select>

          {/* Sort Dropdown */}
          <select
            class="select"
            style="width:auto;border-radius:999px;padding:6.5px 11px"
            value={sortBy}
            onChange={(e) => setSortBy((e.target as HTMLSelectElement).value as SortKey)}
            title="Sort Servers"
          >
            <option value="recent">Sort: Recently Added</option>
            <option value="latency">Sort: Lowest Latency</option>
            <option value="country">Sort: Country</option>
            <option value="name">Sort: Server Name</option>
            <option value="protocol">Sort: Protocol</option>
            <option value="tested">Sort: Recently Tested</option>
          </select>

          {/* Favorites Filter */}
          <button
            class={`btn btn-sm ${onlyFav ? 'btn-primary' : ''}`}
            style="border-radius:999px;padding:6.5px 12px"
            onClick={() => setOnlyFav(!onlyFav)}
            title="Show Favorite Servers Only"
          >
            <IconStar size={13} filled={onlyFav} color={onlyFav ? '#03161d' : 'var(--accent-primary)'} />
            <span>Favorites</span>
          </button>
        </div>

        {/* Right Primary Actions */}
        <div class="row" style="flex-wrap:wrap;gap:6px">
          <button
            class="btn btn-sm btn-primary"
            style="border-radius:999px;padding:6.5px 13px"
            onClick={onConnectFastest}
            disabled={servers.length === 0}
            title="Test & Connect to Fastest Reachable Server"
          >
            <IconBolt size={13} color="#03161d" />
            <span>Fastest</span>
          </button>

          <button
            class="btn btn-sm"
            style="border-radius:999px;padding:6.5px 12px"
            onClick={checkedIds.size > 0 ? handleTestSelected : handleTestAll}
            disabled={testingAll || servers.length === 0}
            title={checkedIds.size > 0 ? 'Test Selected Servers' : 'Test All Servers'}
          >
            <IconPulse size={13} color="var(--accent-primary)" />
            <span>
              {testingAll
                ? 'Testing...'
                : checkedIds.size > 0
                ? `Test Selected (${checkedIds.size})`
                : 'Test All Servers'}
            </span>
          </button>

          <button
            class="btn btn-sm"
            style="border-radius:999px;padding:6.5px 11px"
            onClick={() => handleResolveAllGeo(true)}
            disabled={resolvingGeo || servers.length === 0}
            title="Refresh Endpoint Country GeoIP for All Servers"
          >
            <IconRefresh size={13} color="var(--accent-primary)" />
            <span>{resolvingGeo ? 'Detecting...' : 'Refresh'}</span>
          </button>
        </div>
      </div>

      {/* Organization Chips + Add / Import / Export Bar */}
      <div class="row-between" style="flex-wrap:wrap;gap:8px;padding:0 2px">
        <div class="view-chip-bar">
          <button
            class={`view-chip ${viewFilter === 'all' ? 'active' : ''}`}
            onClick={() => setViewFilter('all')}
          >
            All ({servers.length})
          </button>
          <button
            class={`view-chip ${viewFilter === 'available' ? 'active' : ''}`}
            onClick={() => setViewFilter('available')}
          >
            Available ({servers.filter((s) => s.available === true).length})
          </button>
          <button
            class={`view-chip ${viewFilter === 'unreachable' ? 'active' : ''}`}
            onClick={() => setViewFilter('unreachable')}
          >
            Unreachable ({servers.filter((s) => s.available === false).length})
          </button>
          <button
            class={`view-chip ${viewFilter === 'recent_tested' ? 'active' : ''}`}
            onClick={() => setViewFilter('recent_tested')}
          >
            Recently Tested
          </button>
          <button
            class={`view-chip ${groupByCountry ? 'active' : ''}`}
            onClick={() => setGroupByCountry(!groupByCountry)}
            title="Group server rows automatically by detected country"
          >
            Group by Country
          </button>
        </div>

        <div class="row" style="gap:6px;flex-wrap:wrap">
          <button
            class="btn btn-sm btn-primary"
            onClick={onImportClipboard}
            title="Import copied VPN config(s) or subscription URL from Clipboard (or press Ctrl+V)"
          >
            <IconCopy size={13} color="#03161d" />
            <span>Import Clipboard</span>
          </button>
          <button class="btn btn-sm" onClick={() => setEditing('new')}>
            <IconPlus size={13} color="var(--accent-primary)" />
            <span>Add Server</span>
          </button>
          <button class="btn btn-sm" onClick={() => onOpenImport('clipboard')}>
            <IconImport size={13} color="var(--accent-primary)" />
            <span>Import File / Text</span>
          </button>
          <button class="btn btn-sm" onClick={() => onOpenImport('qr')}>
            <IconQr size={13} color="var(--accent-primary)" />
            <span>QR Import</span>
          </button>

          <div class="export-dropdown-wrap" style="position:relative">
            <button
              class="btn btn-sm"
              onClick={() => setExportMenuOpen(!exportMenuOpen)}
              disabled={servers.length === 0}
            >
              <IconExport size={13} color="var(--accent-primary)" />
              <span>Export</span>
              <IconChevronDown size={12} />
            </button>
            {exportMenuOpen && (
              <div class="row-more-menu" style="min-width:225px">
                <button class="row-more-item" onClick={() => handleExport(false, false)}>
                  <IconCopy size={13} />
                  <span>Export All (Raw URIs)</span>
                </button>
                <button class="row-more-item" onClick={() => handleExport(true, false)}>
                  <IconTag size={13} color="var(--accent-primary)" />
                  <span>Export All (With Country Label)</span>
                </button>
                {checkedIds.size > 0 && (
                  <>
                    <button class="row-more-item" onClick={() => handleExport(false, true)}>
                      <IconCopy size={13} />
                      <span>Export Selected ({checkedIds.size}) Raw</span>
                    </button>
                    <button class="row-more-item" onClick={() => handleExport(true, true)}>
                      <IconTag size={13} color="var(--accent-primary)" />
                      <span>Export Selected ({checkedIds.size}) Labeled</span>
                    </button>
                  </>
                )}
              </div>
            )}
          </div>
        </div>
      </div>

      {/* Main Redesigned Server Table (Matches Reference Image 2) */}
      <div class="card hud-card server-table-card">
        {filtered.length === 0 ? (
          <div style="padding:40px 24px;text-align:center;color:var(--text-muted)">
            <div style="margin-bottom:8px;display:flex;justify-content:center">
              <IconGlobe size={32} color="var(--accent-primary)" />
            </div>
            <div style="font-size:13.5px;color:var(--text-primary);font-weight:600;margin-bottom:4px">
              No servers match your current filter
            </div>
            <div style="font-size:12px">
              Click <strong>Add Server</strong> or <strong>Import</strong> to add VPN configurations.
            </div>
          </div>
        ) : (
          <table class="data-table">
            <thead>
              <tr>
                <th style="width:62px">
                  <div class="row" style="gap:6px">
                    <input
                      type="checkbox"
                      checked={allVisibleChecked}
                      onChange={toggleCheckAllVisible}
                      title="Select All Visible Servers"
                      style="accent-color:#00f0e0;cursor:pointer"
                    />
                    <IconStar size={12} color="var(--accent-primary)" />
                  </div>
                </th>
                <th>Server</th>
                <th>Country</th>
                <th>Protocol &amp; Transport</th>
                <th>Group</th>
                <th>Latency</th>
                <th>Status</th>
                <th style="text-align:end">Actions</th>
              </tr>
            </thead>
            <tbody>
              {groupedSections.map((section) => (
                <>
                  {groupByCountry && (
                    <tr key={`grp-${section.key}`} class="server-group-header">
                      <td colSpan={8}>
                        <div class="row" style="gap:8px">
                          <CountryFlag code={section.code} width={22} height={15} />
                          <span>{section.title}</span>
                          <span style="color:var(--text-muted);font-weight:500">
                            ({section.items.length})
                          </span>
                        </div>
                      </td>
                    </tr>
                  )}
                  {section.items.map((srv) => {
                    const isActive =
                      status.state === 'connected' && status.active_server_id === srv.id;
                    const isConnectingThis =
                      (status.state === 'connecting' || status.state === 'reconnecting') &&
                      status.active_server_id === srv.id;
                    const isSelected = selectedServerId === srv.id;
                    const isTesting = testingIds.has(srv.id);
                    const isDead = srv.available === false;

                    const statusDotColor = isActive
                      ? '#22e58b'
                      : isDead
                      ? '#ff4d5e'
                      : srv.latency_ms !== null && srv.latency_ms > 250
                      ? '#f59e0b'
                      : srv.available === true
                      ? '#00f0e0'
                      : '#5d788a';

                    return (
                      <tr
                        key={srv.id}
                        class={`${isActive ? 'row-connected' : ''} ${isDead ? 'row-unreachable' : ''}`}
                        style={!isActive && isSelected ? 'background:rgba(0,240,224,0.045)' : undefined}
                      >
                        {/* Checkbox + Favorite */}
                        <td>
                          <div class="row" style="gap:6px">
                            <input
                              type="checkbox"
                              checked={checkedIds.has(srv.id)}
                              onChange={() => toggleCheck(srv.id)}
                              style="accent-color:#00f0e0;cursor:pointer"
                            />
                            <button
                              class="mini-icon-btn"
                              style="border:none;background:transparent"
                              onClick={() => handleFav(srv)}
                              title={srv.favorite ? 'Remove Favorite' : 'Add Favorite'}
                            >
                              <IconStar
                                size={14}
                                filled={srv.favorite}
                                color={srv.favorite ? '#00f0e0' : 'var(--text-muted)'}
                              />
                            </button>
                          </div>
                        </td>

                        {/* Server Name + Host */}
                        <td>
                          <div class="row" style="gap:8px;min-width:0">
                            <span
                              class="tiny-dot"
                              style={`background:${statusDotColor};box-shadow:0 0 8px ${statusDotColor}`}
                            />
                            <div style="min-width:0">
                              {renamingId === srv.id ? (
                                <div class="row" style="gap:4px">
                                  <input
                                    class="input"
                                    style="padding:3px 7px;width:155px;font-size:12px"
                                    value={renameVal}
                                    onInput={(e) => setRenameVal((e.target as HTMLInputElement).value)}
                                    onKeyDown={(e) => e.key === 'Enter' && handleRenameSubmit(srv)}
                                  />
                                  <button
                                    class="btn btn-sm btn-primary"
                                    onClick={() => handleRenameSubmit(srv)}
                                  >
                                    <IconCheck size={12} />
                                  </button>
                                </div>
                              ) : (
                                <div
                                  style="font-weight:700;cursor:pointer;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:210px"
                                  onDblClick={() => {
                                    setRenamingId(srv.id);
                                    setRenameVal(srv.name);
                                  }}
                                  title={`${srv.name} (Double-click to rename)`}
                                >
                                  {srv.name}
                                </div>
                              )}
                              <div
                                class="mono"
                                style="font-size:10.8px;color:var(--text-muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:210px"
                                title={`${srv.address}:${srv.port}`}
                              >
                                {srv.address}:{srv.port}
                              </div>
                            </div>
                          </div>
                        </td>

                        {/* Detected Country Flag + Name */}
                        <td>
                          <div class="row" style="gap:8px">
                            <CountryFlag code={srv.country_code} width={28} height={19} />
                            <div style="min-width:0">
                              <div style="font-weight:600;white-space:nowrap">
                                {srv.country_name || 'Unknown'}
                              </div>
                              {srv.city && srv.city !== 'Unknown' && (
                                <div style="font-size:10.5px;color:var(--text-muted)">
                                  {srv.city}
                                </div>
                              )}
                            </div>
                          </div>
                        </td>

                        {/* Protocol & Transport Pills */}
                        <td style="white-space:nowrap">
                          <div class="row" style="flex-wrap:nowrap;gap:4px">
                            <span class="badge badge-proto">{protocolBadgeLabel(srv.protocol)}</span>
                            <span class="badge badge-blue">{srv.transport.toUpperCase()}</span>
                            {srv.security !== 'none' && (
                              <span class="badge badge-green">{srv.security.toUpperCase()}</span>
                            )}
                          </div>
                        </td>

                        {/* Group */}
                        <td style="color:var(--text-secondary);white-space:nowrap">
                          {srv.group || 'Manual'}
                        </td>

                        {/* Real Latency + 5-Bar Mini Signal */}
                        <td style="white-space:nowrap">
                          <div class="row" style="gap:7px;flex-wrap:nowrap">
                            <SignalIndicator5Bars
                              latencyMs={srv.latency_ms}
                              available={srv.available}
                              loading={isTesting}
                              size="sm"
                            />
                            {isTesting ? (
                              <span style="color:var(--accent-primary);font-size:11.5px;white-space:nowrap">Testing...</span>
                            ) : isDead ? (
                              <span class="ping-dead" style="white-space:nowrap">Unreachable</span>
                            ) : srv.latency_ms !== null ? (
                              <span class={`mono ${latencyClass(srv.latency_ms, srv.available)}`} style="white-space:nowrap">
                                {srv.latency_ms} ms
                              </span>
                            ) : (
                              <span class="ping-none" style="white-space:nowrap">Untested</span>
                            )}
                          </div>
                        </td>

                        {/* Connection Status */}
                        <td>
                          {isActive ? (
                            <span class="badge badge-green">Connected</span>
                          ) : isConnectingThis ? (
                            <span class="badge" style="color:var(--amber);border-color:var(--amber)">
                              Connecting
                            </span>
                          ) : isDead ? (
                            <span class="badge badge-red">Offline</span>
                          ) : (
                            <span style="font-size:11.5px;color:var(--text-muted)">Ready</span>
                          )}
                        </td>

                        {/* Complete Functional Action Toolbar */}
                        <td>
                          <div class="row" style="justify-content:flex-end;gap:4px">
                            {isActive ? (
                              <button
                                class="btn btn-sm btn-danger"
                                style="border-radius:999px;padding:4.5px 12px"
                                onClick={onDisconnect}
                                title="Disconnect from this server"
                              >
                                Disconnect
                              </button>
                            ) : (
                              <button
                                class="btn btn-sm btn-primary"
                                style="border-radius:999px;padding:4.5px 13px"
                                onClick={() => onConnect(srv.id)}
                                disabled={isConnectingThis}
                                title="Connect to this server"
                              >
                                {isConnectingThis ? '...' : 'Connect'}
                              </button>
                            )}

                            <button
                              class="btn btn-sm btn-icon"
                              onClick={() => handleTestOne(srv)}
                              disabled={isTesting}
                              title="Test Real Latency"
                            >
                              <IconPulse size={13} color="var(--accent-primary)" />
                            </button>

                            <button
                              class="btn btn-sm btn-icon"
                              onClick={() => handleShowQr(srv)}
                              title="Show QR Code"
                            >
                              <IconQr size={13} />
                            </button>

                            <button
                              class="btn btn-sm btn-icon"
                              onClick={() => handleCopyRaw(srv)}
                              title="Copy Raw Configuration"
                            >
                              <IconCopy size={13} />
                            </button>

                            <button
                              class="btn btn-sm btn-icon"
                              onClick={() => handleCopyLabeled(srv)}
                              title="Copy with Country Label"
                            >
                              <IconTag size={13} color="var(--accent-primary)" />
                            </button>

                            <div class="row-more-wrap">
                              <button
                                class="btn btn-sm btn-icon"
                                onClick={(e) => {
                                  e.stopPropagation();
                                  setOpenMoreId(openMoreId === srv.id ? null : srv.id);
                                }}
                                title="More Actions"
                              >
                                ⋮
                              </button>
                              {openMoreId === srv.id && (
                                <div class="row-more-menu">
                                  <button
                                    class="row-more-item"
                                    onClick={() => {
                                      setOpenMoreId(null);
                                      setDetailsServerId(srv.id);
                                    }}
                                  >
                                    <IconEye size={13} color="var(--accent-primary)" />
                                    <span>View Details</span>
                                  </button>
                                  <button
                                    class="row-more-item"
                                    onClick={() => {
                                      setOpenMoreId(null);
                                      setEditing(srv);
                                    }}
                                  >
                                    <IconEdit size={13} />
                                    <span>Edit Configuration</span>
                                  </button>
                                  <button
                                    class="row-more-item"
                                    onClick={() => {
                                      setOpenMoreId(null);
                                      handleDuplicate(srv);
                                    }}
                                  >
                                    <IconDuplicate size={13} />
                                    <span>Duplicate Server</span>
                                  </button>
                                  <button
                                    class="row-more-item"
                                    onClick={() => {
                                      setOpenMoreId(null);
                                      handleResolveOneGeo(srv);
                                    }}
                                  >
                                    <IconGlobe size={13} color="var(--accent-primary)" />
                                    <span>Refresh Country GeoIP</span>
                                  </button>
                                  <button
                                    class="row-more-item danger"
                                    onClick={() => {
                                      setOpenMoreId(null);
                                      setDeleteTarget(srv);
                                    }}
                                  >
                                    <IconTrash size={13} />
                                    <span>Delete Server</span>
                                  </button>
                                </div>
                              )}
                            </div>
                          </div>
                        </td>
                      </tr>
                    );
                  })}
                </>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {/* Add / Edit Server Modal */}
      {editing && (
        <ServerModal
          initial={editing === 'new' ? null : editing}
          capabilities={capabilities}
          onSave={handleSaveServer}
          onClose={() => setEditing(null)}
        />
      )}

      {/* Server Details Modal */}
      {detailsServer && (
        <ServerDetailsModal
          server={detailsServer}
          isConnected={
            status.state === 'connected' && status.active_server_id === detailsServer.id
          }
          isTesting={testingIds.has(detailsServer.id)}
          onClose={() => setDetailsServerId(null)}
          onConnect={() => onConnect(detailsServer.id)}
          onDisconnect={onDisconnect}
          onTestLatency={() => handleTestOne(detailsServer)}
          onRefreshGeo={() => handleResolveOneGeo(detailsServer)}
          onCopyRaw={() => handleCopyRaw(detailsServer)}
          onCopyLabeled={() => handleCopyLabeled(detailsServer)}
          onShowQr={() => handleShowQr(detailsServer)}
          onToggleFavorite={() => handleFav(detailsServer)}
        />
      )}

      {/* QR Code Modal */}
      {qrTarget && (
        <QrModal
          serverName={qrTarget.name}
          uri={qrTarget.uri}
          onClose={() => setQrTarget(null)}
        />
      )}

      {/* Delete Confirmation Modal */}
      {deleteTarget && (
        <div class="modal-backdrop" onClick={() => setDeleteTarget(null)}>
          <div class="modal-box" style="width:min(420px,92vw)" onClick={(e) => e.stopPropagation()}>
            <div class="card-title" style="color:var(--crimson);margin-bottom:8px">
              <IconTrash size={16} color="var(--crimson)" />
              <span>Delete Server Configuration</span>
            </div>
            <p style="font-size:12.5px;color:var(--text-secondary);line-height:1.5">
              Are you sure you want to permanently delete{' '}
              <strong style="color:var(--text-primary)">{deleteTarget.name}</strong> (
              <span class="mono">{deleteTarget.address}:{deleteTarget.port}</span>)?
            </p>
            <div class="modal-footer">
              <button class="btn btn-sm" onClick={() => setDeleteTarget(null)}>
                Cancel
              </button>
              <button class="btn btn-sm btn-danger" onClick={handleConfirmDelete}>
                Delete Server
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
