import { useState } from 'preact/hooks';
import { api } from '../lib/api';
import type { AppSettings, DnsProtocol, DnsServerEntry, DnsTestResult, RuleAction } from '../types';

interface Props {
  settings: AppSettings;
  onSaveSettings: (s: AppSettings) => Promise<void>;
  notify: (msg: string, type?: 'info' | 'success' | 'error') => void;
}

export function DnsPage({ settings, onSaveSettings, notify }: Props) {
  const [name, setName] = useState('');
  const [protocol, setProtocol] = useState<DnsProtocol>('doh');
  const [server, setServer] = useState('1.1.1.1');
  const [port, setPort] = useState('443');
  const [path, setPath] = useState('/dns-query');
  const [detour, setDetour] = useState<RuleAction>('proxy');

  const [testDomain, setTestDomain] = useState('cloudflare.com');
  const [testingId, setTestingId] = useState<string | null>(null);
  const [testResults, setTestResults] = useState<Record<string, DnsTestResult>>({});

  const updateDns = (patch: Partial<AppSettings['dns']>) =>
    onSaveSettings({ ...settings, dns: { ...settings.dns, ...patch } });

  const handleAddDns = async (e: Event) => {
    e.preventDefault();
    if (!server.trim()) return;
    const entry: DnsServerEntry = {
      id: `dns-${Date.now()}`,
      name: name.trim() || `${protocol.toUpperCase()} ${server.trim()}`,
      protocol,
      server: server.trim(),
      port: port ? Number(port) : null,
      path: protocol === 'doh' ? path || '/dns-query' : null,
      detour,
      enabled: true,
    };
    await updateDns({ servers: [...settings.dns.servers, entry] });
    setName('');
    notify(`Added DNS server '${entry.name}'.`, 'success');
  };

  const handleTest = async (entry: DnsServerEntry) => {
    setTestingId(entry.id);
    try {
      const res = await api.testDns(entry, testDomain);
      setTestResults((prev) => ({ ...prev, [entry.id]: res }));
      if (res.success) {
        notify(`${entry.name}: ${res.latency_ms} ms -> ${res.resolved_ips.join(', ')}`, 'success');
      } else {
        notify(`${entry.name} failed: ${res.error}`, 'error');
      }
    } catch (e) {
      notify(String(e), 'error');
    } finally {
      setTestingId(null);
    }
  };

  const handleFlush = async () => {
    try {
      const msg = await api.flushWindowsDnsCache();
      notify(msg, 'success');
    } catch (e) {
      notify(String(e), 'error');
    }
  };

  return (
    <div class="col" style="gap:12px">
      {/* Global DNS Strategy & Leak Protection */}
      <div class="card col">
        <div class="row-between">
          <div class="card-title">🌐 DNS Management & Leak Protection</div>
          <button class="btn btn-sm" onClick={handleFlush}>🧹 Flush Windows DNS Cache</button>
        </div>

        <div class="grid-3">
          <div>
            <label class="field-label">IP Resolution Strategy</label>
            <select
              class="select"
              value={settings.dns.strategy}
              onChange={(e) => updateDns({ strategy: (e.target as HTMLSelectElement).value })}
            >
              <option value="prefer_ipv4">Prefer IPv4 (Recommended)</option>
              <option value="ipv4_only">IPv4 Only</option>
              <option value="prefer_ipv6">Prefer IPv6</option>
              <option value="ipv6_only">IPv6 Only</option>
            </select>
          </div>
          <div>
            <label class="field-label">Direct Bootstrap DNS (IPv4)</label>
            <input
              class="input mono"
              value={settings.dns.direct_dns}
              onBlur={(e) => updateDns({ direct_dns: (e.target as HTMLInputElement).value.trim() || '1.1.1.1' })}
            />
          </div>
          <div>
            <label class="field-label">DNS Test Domain</label>
            <input
              class="input mono"
              value={testDomain}
              onInput={(e) => setTestDomain((e.target as HTMLInputElement).value)}
            />
          </div>
        </div>

        <div class="row" style="gap:20px;flex-wrap:wrap;padding-top:6px">
          <label class="row" style="cursor:pointer">
            <div
              class={`switch ${settings.dns.leak_protection ? 'on' : ''}`}
              onClick={() => updateDns({ leak_protection: !settings.dns.leak_protection })}
            >
              <div class="switch-thumb" />
            </div>
            <span>DNS Leak Protection (Hijack DNS in TUN & Route Remote DNS via VPN)</span>
          </label>
          <label class="row" style="cursor:pointer">
            <div
              class={`switch ${settings.dns.enable_cache ? 'on' : ''}`}
              onClick={() => updateDns({ enable_cache: !settings.dns.enable_cache })}
            >
              <div class="switch-thumb" />
            </div>
            <span>Enable DNS Cache</span>
          </label>
        </div>
      </div>

      {/* Add Custom DNS Server */}
      <form class="card col" onSubmit={handleAddDns}>
        <div class="card-title">+ Add Custom DNS Server (UDP / TCP / DoH / DoT)</div>
        <div class="grid-3">
          <div>
            <label class="field-label">Label</label>
            <input
              class="input"
              placeholder="e.g. Quad9 DoH"
              value={name}
              onInput={(e) => setName((e.target as HTMLInputElement).value)}
            />
          </div>
          <div>
            <label class="field-label">Protocol</label>
            <select
              class="select"
              value={protocol}
              onChange={(e) => {
                const p = (e.target as HTMLSelectElement).value as DnsProtocol;
                setProtocol(p);
                setPort(p === 'doh' ? '443' : p === 'dot' ? '853' : '53');
              }}
            >
              <option value="doh">DNS over HTTPS (DoH)</option>
              <option value="dot">DNS over TLS (DoT)</option>
              <option value="udp">Standard UDP</option>
              <option value="tcp">Standard TCP</option>
              <option value="local">System Local DNS</option>
            </select>
          </div>
          <div>
            <label class="field-label">DNS Routing</label>
            <select
              class="select"
              value={detour}
              onChange={(e) => setDetour((e.target as HTMLSelectElement).value as RuleAction)}
            >
              <option value="proxy">Through VPN Tunnel (Leak-Safe)</option>
              <option value="direct">Direct (Local Bootstrap)</option>
            </select>
          </div>
        </div>

        <div class="grid-3">
          <div>
            <label class="field-label">Server Host / IP</label>
            <input
              class="input mono"
              required
              placeholder="1.1.1.1 or dns.quad9.net"
              value={server}
              onInput={(e) => setServer((e.target as HTMLInputElement).value)}
            />
          </div>
          <div>
            <label class="field-label">Port</label>
            <input
              class="input mono"
              type="number"
              value={port}
              onInput={(e) => setPort((e.target as HTMLInputElement).value)}
            />
          </div>
          <div>
            <label class="field-label">{protocol === 'doh' ? 'DoH Path' : 'Add'}</label>
            <div class="row">
              {protocol === 'doh' && (
                <input
                  class="input mono"
                  value={path}
                  onInput={(e) => setPath((e.target as HTMLInputElement).value)}
                />
              )}
              <button type="submit" class="btn btn-gold" style="white-space:nowrap">Add DNS</button>
            </div>
          </div>
        </div>
      </form>

      {/* Configured DNS Servers + Live Test Results */}
      <div class="card" style="padding:0;overflow:hidden">
        <table class="data-table">
          <thead>
            <tr>
              <th>DNS Server</th>
              <th>Protocol</th>
              <th>Endpoint</th>
              <th>Route</th>
              <th>Live Test Result</th>
              <th style="text-align:end">Actions</th>
            </tr>
          </thead>
          <tbody>
            {settings.dns.servers.map((d) => {
              const tr = testResults[d.id];
              return (
                <tr key={d.id}>
                  <td>
                    <label class="row" style="cursor:pointer">
                      <input
                        type="checkbox"
                        checked={d.enabled}
                        onChange={() =>
                          updateDns({
                            servers: settings.dns.servers.map((x) =>
                              x.id === d.id ? { ...x, enabled: !x.enabled } : x
                            ),
                          })
                        }
                      />
                      <strong>{d.name}</strong>
                    </label>
                  </td>
                  <td><span class="badge badge-blue">{d.protocol.toUpperCase()}</span></td>
                  <td class="mono" style="font-size:11.5px">
                    {d.server}:{d.port ?? 53}
                    {d.protocol === 'doh' ? d.path ?? '/dns-query' : ''}
                  </td>
                  <td>
                    <span class={`badge ${d.detour === 'proxy' ? 'badge-green' : ''}`}>
                      {d.detour.toUpperCase()}
                    </span>
                  </td>
                  <td style="font-size:11.5px">
                    {testingId === d.id ? (
                      <span style="color:var(--gold-400)">Testing...</span>
                    ) : tr ? (
                      tr.success ? (
                        <span class="ping-good">
                          {tr.latency_ms} ms ({tr.resolved_ips.slice(0, 2).join(', ')})
                        </span>
                      ) : (
                        <span class="ping-dead">{tr.error}</span>
                      )
                    ) : (
                      <span style="color:var(--text-muted)">Not tested</span>
                    )}
                  </td>
                  <td>
                    <div class="row" style="justify-content:flex-end">
                      <button
                        class="btn btn-sm btn-gold"
                        onClick={() => handleTest(d)}
                        disabled={testingId === d.id}
                      >
                        ⚡ Test
                      </button>
                      <button
                        class="btn btn-sm btn-danger"
                        onClick={() =>
                          updateDns({
                            servers: settings.dns.servers.filter((x) => x.id !== d.id),
                          })
                        }
                      >
                        🗑
                      </button>
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
