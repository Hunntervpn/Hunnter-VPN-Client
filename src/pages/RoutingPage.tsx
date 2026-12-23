import { useState } from 'preact/hooks';
import { api } from '../lib/api';
import type {
  RoutingMode,
  RoutingProfile,
  RoutingRule,
  RuleAction,
  RuleMatchType,
  RunningProcessInfo,
} from '../types';

interface Props {
  profiles: RoutingProfile[];
  activeProfileId: string;
  routingMode: RoutingMode;
  onSaveProfiles: (profiles: RoutingProfile[], activeId: string) => Promise<void>;
  onChangeRoutingMode: (rm: RoutingMode) => void;
  notify: (msg: string, type?: 'info' | 'success' | 'error') => void;
}

export function RoutingPage({
  profiles,
  activeProfileId,
  routingMode,
  onSaveProfiles,
  onChangeRoutingMode,
  notify,
}: Props) {
  const [selectedId, setSelectedId] = useState(activeProfileId || profiles[0]?.id || '');
  const active = profiles.find((p) => p.id === selectedId) ?? profiles[0];

  const [newRuleName, setNewRuleName] = useState('');
  const [newType, setNewType] = useState<RuleMatchType>('domain_suffix');
  const [newValues, setNewValues] = useState('');
  const [newAction, setNewAction] = useState<RuleAction>('direct');
  const [newProfileName, setNewProfileName] = useState('');

  const [showProcPicker, setShowProcPicker] = useState(false);
  const [processes, setProcesses] = useState<RunningProcessInfo[]>([]);
  const [procSearch, setProcSearch] = useState('');
  const [downloadingRs, setDownloadingRs] = useState<string | null>(null);

  const updateCurrentProfile = async (updater: (p: RoutingProfile) => RoutingProfile) => {
    const next = profiles.map((p) => (p.id === active.id ? updater(p) : p));
    await onSaveProfiles(next, active.id);
  };

  const handleSelectProfile = async (id: string) => {
    setSelectedId(id);
    await onSaveProfiles(profiles, id);
    notify('Switched active routing profile. Reconnect to apply changes.', 'info');
  };

  const handleCreateProfile = async () => {
    const nm = newProfileName.trim();
    if (!nm) return;
    const created: RoutingProfile = {
      id: `prof-${Date.now()}`,
      name: nm,
      description: 'Custom routing profile',
      lan_bypass: true,
      default_action: 'proxy',
      rules: [],
    };
    await onSaveProfiles([...profiles, created], created.id);
    setSelectedId(created.id);
    setNewProfileName('');
    notify(`Created profile '${nm}'.`, 'success');
  };

  const handleDeleteProfile = async () => {
    if (profiles.length <= 1) {
      notify('At least one routing profile must remain.', 'error');
      return;
    }
    const remaining = profiles.filter((p) => p.id !== active.id);
    await onSaveProfiles(remaining, remaining[0].id);
    setSelectedId(remaining[0].id);
    notify(`Deleted profile '${active.name}'.`, 'info');
  };

  const handleAddRule = async (e: Event) => {
    e.preventDefault();
    const vals = newValues
      .split(/[\n,]/)
      .map((s) => s.trim())
      .filter(Boolean);
    if (vals.length === 0) return;
    const rule: RoutingRule = {
      id: `rule-${Date.now()}`,
      name: newRuleName.trim() || `${newType}: ${vals[0]}`,
      enabled: true,
      match_type: newType,
      values: vals,
      action: newAction,
    };
    await updateCurrentProfile((p) => ({ ...p, rules: [...p.rules, rule] }));
    setNewRuleName('');
    setNewValues('');
    notify('Added routing rule.', 'success');
  };

  const moveRule = async (idx: number, delta: number) => {
    const target = idx + delta;
    if (target < 0 || target >= active.rules.length) return;
    const copy = [...active.rules];
    const [item] = copy.splice(idx, 1);
    copy.splice(target, 0, item);
    await updateCurrentProfile((p) => ({ ...p, rules: copy }));
  };

  const openProcessPicker = async () => {
    const list = await api.getRunningProcesses();
    setProcesses(list);
    setShowProcPicker(true);
  };

  const handleCacheRuleset = async (kind: 'geoip' | 'geosite', code: string) => {
    const key = `${kind}-${code}`;
    setDownloadingRs(key);
    try {
      await api.downloadCountryRuleset(kind, code);
      notify(`Cached rule-set ${key}.srs locally for offline country routing.`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    } finally {
      setDownloadingRs(null);
    }
  };

  const handleExportProfile = async () => {
    const json = JSON.stringify(active, null, 2);
    await navigator.clipboard.writeText(json);
    notify(`Copied routing profile '${active.name}' JSON to clipboard.`, 'success');
  };

  const handleImportProfile = async () => {
    try {
      const txt = await navigator.clipboard.readText();
      const parsed = JSON.parse(txt) as RoutingProfile;
      if (!parsed.name || !Array.isArray(parsed.rules)) {
        throw new Error('Clipboard does not contain a valid routing profile JSON.');
      }
      parsed.id = `imported-${Date.now()}`;
      await onSaveProfiles([...profiles, parsed], parsed.id);
      setSelectedId(parsed.id);
      notify(`Imported routing profile '${parsed.name}'.`, 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  if (!active) return null;

  return (
    <div class="col" style="gap:12px">
      {/* Mode & Profile Selector */}
      <div class="card col">
        <div class="row-between" style="flex-wrap:wrap">
          <div class="card-title">⑂ Routing & Split Tunneling</div>
          <div class="row">
            <button
              class={`btn btn-sm ${routingMode === 'rule' ? 'btn-gold' : ''}`}
              onClick={() => onChangeRoutingMode('rule')}
            >
              Rule Mode
            </button>
            <button
              class={`btn btn-sm ${routingMode === 'global' ? 'btn-gold' : ''}`}
              onClick={() => onChangeRoutingMode('global')}
            >
              Global Mode
            </button>
            <button
              class={`btn btn-sm ${routingMode === 'direct' ? 'btn-gold' : ''}`}
              onClick={() => onChangeRoutingMode('direct')}
            >
              Direct Mode
            </button>
          </div>
        </div>

        <div class="grid-3">
          <div>
            <label class="field-label">Active Routing Profile</label>
            <select
              class="select"
              value={active.id}
              onChange={(e) => handleSelectProfile((e.target as HTMLSelectElement).value)}
            >
              {profiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name} ({p.rules.length} rules)
                </option>
              ))}
            </select>
          </div>
          <div>
            <label class="field-label">Create New Profile</label>
            <div class="row">
              <input
                class="input"
                placeholder="Profile name..."
                value={newProfileName}
                onInput={(e) => setNewProfileName((e.target as HTMLInputElement).value)}
              />
              <button class="btn btn-gold" onClick={handleCreateProfile}>Add</button>
            </div>
          </div>
          <div style="display:flex;align-items:flex-end;gap:6px;justify-content:flex-end">
            <button class="btn btn-sm" onClick={handleImportProfile}>📥 Import JSON</button>
            <button class="btn btn-sm" onClick={handleExportProfile}>📤 Export JSON</button>
            <button class="btn btn-sm btn-danger" onClick={handleDeleteProfile}>Delete</button>
          </div>
        </div>

        <div class="row-between" style="padding-top:6px;border-top:1px solid var(--border-subtle)">
          <label class="row" style="cursor:pointer">
            <div
              class={`switch ${active.lan_bypass ? 'on' : ''}`}
              onClick={() => updateCurrentProfile((p) => ({ ...p, lan_bypass: !p.lan_bypass }))}
            >
              <div class="switch-thumb" />
            </div>
            <span>Bypass Private LAN Networks (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16)</span>
          </label>

          <div class="row">
            <span style="font-size:11.5px;color:var(--text-secondary)">Default Route:</span>
            <select
              class="select"
              style="width:auto"
              value={active.default_action}
              onChange={(e) =>
                updateCurrentProfile((p) => ({
                  ...p,
                  default_action: (e.target as HTMLSelectElement).value as RuleAction,
                }))
              }
            >
              <option value="proxy">Proxy (VPN)</option>
              <option value="direct">Direct</option>
            </select>
          </div>
        </div>
      </div>

      {/* Add Rule Editor */}
      <form class="card col" onSubmit={handleAddRule}>
        <div class="row-between">
          <div class="card-title">+ Add Routing Rule (Evaluated Top-to-Bottom)</div>
          <button type="button" class="btn btn-sm" onClick={openProcessPicker}>
            🖥 Pick Running Windows App
          </button>
        </div>
        <div class="grid-3">
          <div>
            <label class="field-label">Rule Name</label>
            <input
              class="input"
              placeholder="e.g. Bypass Local Apps"
              value={newRuleName}
              onInput={(e) => setNewRuleName((e.target as HTMLInputElement).value)}
            />
          </div>
          <div>
            <label class="field-label">Match Type</label>
            <select
              class="select"
              value={newType}
              onChange={(e) => setNewType((e.target as HTMLSelectElement).value as RuleMatchType)}
            >
              <option value="domain_suffix">Domain Suffix (e.g. ir, google.com)</option>
              <option value="domain">Exact Domain</option>
              <option value="domain_keyword">Domain Keyword</option>
              <option value="domain_regex">Domain Regex</option>
              <option value="ip_cidr">IP / CIDR (e.g. 1.1.1.0/24)</option>
              <option value="country_geo_ip">Country GeoIP (.srs code: ir, us, de)</option>
              <option value="country_geo_site">Country / Category GeoSite (ir, category-ads-all)</option>
              <option value="process_name">Windows Application Name (e.g. steam.exe)</option>
              <option value="process_path">Windows Application Full Path</option>
            </select>
          </div>
          <div>
            <label class="field-label">Action</label>
            <select
              class="select"
              value={newAction}
              onChange={(e) => setNewAction((e.target as HTMLSelectElement).value as RuleAction)}
            >
              <option value="proxy">Proxy (Via VPN)</option>
              <option value="direct">Direct (Bypass VPN)</option>
              <option value="block">Block (Reject)</option>
            </select>
          </div>
        </div>
        <div class="row">
          <input
            class="input mono"
            placeholder="Comma-separated values (e.g. ir, digikala.com or firefox.exe)"
            value={newValues}
            onInput={(e) => setNewValues((e.target as HTMLInputElement).value)}
          />
          <button type="submit" class="btn btn-gold" style="white-space:nowrap">Add Rule</button>
        </div>
      </form>

      {/* Rule Priority List */}
      <div class="card" style="padding:0;overflow:hidden">
        <table class="data-table">
          <thead>
            <tr>
              <th>#</th>
              <th>Rule</th>
              <th>Type</th>
              <th>Values</th>
              <th>Action</th>
              <th style="text-align:end">Priority & Actions</th>
            </tr>
          </thead>
          <tbody>
            {active.rules.length === 0 ? (
              <tr>
                <td colSpan={6} style="text-align:center;color:var(--text-muted);padding:20px">
                  No custom rules in this profile. All non-LAN traffic uses the Default Route.
                </td>
              </tr>
            ) : (
              active.rules.map((r, idx) => (
                <tr key={r.id}>
                  <td style="color:var(--text-muted)">{idx + 1}</td>
                  <td>
                    <label class="row" style="cursor:pointer">
                      <input
                        type="checkbox"
                        checked={r.enabled}
                        onChange={() =>
                          updateCurrentProfile((p) => ({
                            ...p,
                            rules: p.rules.map((x) =>
                              x.id === r.id ? { ...x, enabled: !x.enabled } : x
                            ),
                          }))
                        }
                      />
                      <strong>{r.name}</strong>
                    </label>
                  </td>
                  <td><span class="badge badge-blue">{r.match_type}</span></td>
                  <td class="mono" style="font-size:11.5px;max-width:260px;overflow:hidden;text-overflow:ellipsis">
                    {r.values.join(', ')}
                  </td>
                  <td>
                    <span
                      class={`badge ${
                        r.action === 'proxy'
                          ? 'badge-green'
                          : r.action === 'block'
                          ? 'badge-red'
                          : ''
                      }`}
                    >
                      {r.action.toUpperCase()}
                    </span>
                  </td>
                  <td>
                    <div class="row" style="justify-content:flex-end;gap:4px">
                      <button class="btn btn-sm" onClick={() => moveRule(idx, -1)} disabled={idx === 0}>
                        ↑
                      </button>
                      <button
                        class="btn btn-sm"
                        onClick={() => moveRule(idx, 1)}
                        disabled={idx === active.rules.length - 1}
                      >
                        ↓
                      </button>
                      <button
                        class="btn btn-sm btn-danger"
                        onClick={() =>
                          updateCurrentProfile((p) => ({
                            ...p,
                            rules: p.rules.filter((x) => x.id !== r.id),
                          }))
                        }
                      >
                        🗑
                      </button>
                    </div>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>

      {/* Country .srs Rule-set Local Cache Manager */}
      <div class="card row-between" style="flex-wrap:wrap">
        <div>
          <strong>Country & Ad-Block Rule-Sets (sing-box `.srs`)</strong>
          <div style="font-size:11.5px;color:var(--text-muted)">
            Pre-cache compact binary rule-sets locally for instant offline country/category routing.
          </div>
        </div>
        <div class="row" style="flex-wrap:wrap">
          {[
            ['geoip', 'ir', 'GeoIP IR'],
            ['geosite', 'ir', 'GeoSite IR'],
            ['geosite', 'category-ads-all', 'Ads Block'],
            ['geoip', 'us', 'GeoIP US'],
            ['geoip', 'de', 'GeoIP DE'],
          ].map(([kind, code, label]) => {
            const key = `${kind}-${code}`;
            return (
              <button
                key={key}
                class="btn btn-sm"
                disabled={downloadingRs === key}
                onClick={() => handleCacheRuleset(kind as 'geoip' | 'geosite', code)}
              >
                {downloadingRs === key ? 'Caching...' : `⬇ ${label}`}
              </button>
            );
          })}
        </div>
      </div>

      {/* Running Windows Processes Modal */}
      {showProcPicker && (
        <div class="modal-backdrop" onClick={(e) => e.target === e.currentTarget && setShowProcPicker(false)}>
          <div class="modal-box">
            <div class="row-between" style="margin-bottom:10px">
              <h3 style="color:var(--gold-200)">Select Running Windows Application</h3>
              <button class="icon-btn" onClick={() => setShowProcPicker(false)}>✕</button>
            </div>
            <input
              class="input"
              placeholder="Filter process name (e.g. chrome.exe, steam.exe)..."
              value={procSearch}
              onInput={(e) => setProcSearch((e.target as HTMLInputElement).value)}
              style="margin-bottom:10px"
            />
            <div style="max-height:320px;overflow-y:auto" class="col">
              {processes
                .filter((p) => p.name.toLowerCase().includes(procSearch.toLowerCase()))
                .map((p) => (
                  <button
                    key={p.name}
                    class="btn btn-block row-between"
                    onClick={() => {
                      setNewType('process_name');
                      setNewRuleName(`App: ${p.name}`);
                      setNewValues(p.name);
                      setShowProcPicker(false);
                    }}
                  >
                    <span class="mono">{p.name}</span>
                    <span style="font-size:11px;color:var(--text-muted)">PID {p.pid}</span>
                  </button>
                ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
