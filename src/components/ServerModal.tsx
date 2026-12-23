import { useState } from 'preact/hooks';
import type {
  CoreEngine,
  Protocol,
  ProtocolCapability,
  SecurityType,
  ServerConfig,
  TransportType,
} from '../types';

interface Props {
  initial?: ServerConfig | null;
  capabilities: ProtocolCapability[];
  onSave: (srv: ServerConfig) => Promise<void>;
  onClose: () => void;
}

function createBlankServer(): ServerConfig {
  return {
    id: '',
    name: '',
    group: 'Manual',
    subscription_id: null,
    favorite: false,
    protocol: 'vless',
    address: '',
    port: 443,
    uuid: '',
    password: null,
    username: null,
    method: 'aes-256-gcm',
    flow: null,
    encryption: 'none',
    alter_id: 0,
    security: 'tls',
    transport: 'tcp',
    sni: null,
    alpn: [],
    fingerprint: 'chrome',
    allow_insecure: false,
    reality_public_key: null,
    reality_short_id: null,
    reality_spider_x: null,
    path: null,
    host: null,
    grpc_service_name: null,
    xhttp_mode: null,
    kcp_header_type: null,
    kcp_seed: null,
    hy2_obfs: null,
    hy2_obfs_password: null,
    hy2_up_mbps: null,
    hy2_down_mbps: null,
    hy2_ports: null,
    tuic_congestion: 'bbr',
    tuic_udp_relay_mode: 'native',
    wg_private_key: null,
    wg_public_key: null,
    wg_preshared_key: null,
    wg_local_address: ['10.0.0.2/32'],
    wg_reserved: [],
    wg_mtu: 1280,
    ssh_private_key: null,
    ssh_passphrase: null,
    ssh_host_key: [],
    preferred_core: 'auto',
    latency_ms: null,
    last_tested: null,
    available: null,
    country_code: null,
    country_name: null,
    region: null,
    city: null,
    isp: null,
    asn: null,
    resolved_ip: null,
    geo_detected_at: null,
    geo_address: null,
    created_at: Math.floor(Date.now() / 1000),
  };
}

export function ServerModal({ initial, capabilities, onSave, onClose }: Props) {
  const [form, setForm] = useState<ServerConfig>(() => (initial ? { ...initial } : createBlankServer()));
  const [saving, setSaving] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const cap = capabilities.find((c) => c.protocol === form.protocol);
  const allowedTransports = cap?.transports ?? ['tcp'];
  const allowedSecurities = cap?.securities ?? ['none'];

  const setProtocol = (p: Protocol) => {
    const nextCap = capabilities.find((c) => c.protocol === p);
    const nextTransport = (nextCap?.transports[0] ?? 'tcp') as TransportType;
    const nextSecurity = (nextCap?.securities[0] ?? 'none') as SecurityType;
    const defaultPort =
      p === 'socks5' ? 1080 : p === 'http' ? 8080 : p === 'wireguard' ? 51820 : p === 'ssh' ? 22 : 443;
    setForm({
      ...form,
      protocol: p,
      port: initial ? form.port : defaultPort,
      transport: nextTransport,
      security: nextSecurity,
    });
  };

  const handleSubmit = async (e: Event) => {
    e.preventDefault();
    setSaving(true);
    setErr(null);
    try {
      await onSave(form);
      onClose();
    } catch (ex) {
      setErr(String(ex));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div class="modal-backdrop" onClick={(e) => e.target === e.currentTarget && onClose()}>
      <form class="modal-box" onSubmit={handleSubmit}>
        <div class="row-between" style="margin-bottom:12px">
          <h3 style="color:var(--gold-200)">{initial ? 'Edit Server' : 'Add Server Manually'}</h3>
          <button type="button" class="icon-btn" onClick={onClose}>✕</button>
        </div>

        {err && <div class="alert-banner error" style="margin-bottom:10px">{err}</div>}

        <div class="col">
          <div class="grid-3">
            <div>
              <label class="field-label">Protocol</label>
              <select
                class="select"
                value={form.protocol}
                onChange={(e) => setProtocol((e.target as HTMLSelectElement).value as Protocol)}
              >
                <option value="vless">VLESS</option>
                <option value="vmess">VMess</option>
                <option value="trojan">Trojan</option>
                <option value="shadowsocks">Shadowsocks</option>
                <option value="hysteria2">Hysteria2</option>
                <option value="tuic">TUIC</option>
                <option value="wireguard">WireGuard</option>
                <option value="socks5">SOCKS5</option>
                <option value="http">HTTP Proxy</option>
                <option value="https">HTTPS Proxy</option>
                <option value="ssh">SSH</option>
              </select>
            </div>
            <div>
              <label class="field-label">Server Name</label>
              <input
                class="input"
                placeholder="e.g. Frankfurt Premium"
                value={form.name}
                onInput={(e) => setForm({ ...form, name: (e.target as HTMLInputElement).value })}
              />
            </div>
            <div>
              <label class="field-label">Group</label>
              <input
                class="input"
                value={form.group}
                onInput={(e) => setForm({ ...form, group: (e.target as HTMLInputElement).value })}
              />
            </div>
          </div>

          {cap && (
            <div style="font-size:11px;color:var(--text-muted)">
              Engines: <strong style="color:var(--gold-400)">{cap.supported_cores.join(' / ')}</strong> — {cap.notes}
            </div>
          )}

          <div class="grid-3">
            <div style="grid-column:span 2">
              <label class="field-label">Server Host / IP</label>
              <input
                class="input mono"
                required
                placeholder="example.com or 1.2.3.4"
                value={form.address}
                onInput={(e) => setForm({ ...form, address: (e.target as HTMLInputElement).value.trim() })}
              />
            </div>
            <div>
              <label class="field-label">Port</label>
              <input
                class="input mono"
                type="number"
                min="1"
                max="65535"
                required
                value={form.port}
                onInput={(e) => setForm({ ...form, port: Number((e.target as HTMLInputElement).value) || 443 })}
              />
            </div>
          </div>

          {/* Protocol-specific credentials */}
          {(form.protocol === 'vless' || form.protocol === 'vmess' || form.protocol === 'tuic') && (
            <div class="grid-2">
              <div>
                <label class="field-label">UUID</label>
                <input
                  class="input mono"
                  required
                  value={form.uuid ?? ''}
                  onInput={(e) => setForm({ ...form, uuid: (e.target as HTMLInputElement).value.trim() })}
                />
              </div>
              {form.protocol === 'vless' && (
                <div>
                  <label class="field-label">Flow (optional)</label>
                  <select
                    class="select"
                    value={form.flow ?? ''}
                    onChange={(e) =>
                      setForm({ ...form, flow: (e.target as HTMLSelectElement).value || null })
                    }
                  >
                    <option value="">None</option>
                    <option value="xtls-rprx-vision">xtls-rprx-vision</option>
                  </select>
                </div>
              )}
              {form.protocol === 'vmess' && (
                <div>
                  <label class="field-label">Cipher / Security</label>
                  <select
                    class="select"
                    value={form.method ?? 'auto'}
                    onChange={(e) => setForm({ ...form, method: (e.target as HTMLSelectElement).value })}
                  >
                    <option value="auto">auto</option>
                    <option value="aes-128-gcm">aes-128-gcm</option>
                    <option value="chacha20-poly1305">chacha20-poly1305</option>
                    <option value="zero">zero</option>
                  </select>
                </div>
              )}
              {form.protocol === 'tuic' && (
                <div>
                  <label class="field-label">Password</label>
                  <input
                    class="input mono"
                    type="password"
                    value={form.password ?? ''}
                    onInput={(e) => setForm({ ...form, password: (e.target as HTMLInputElement).value })}
                  />
                </div>
              )}
            </div>
          )}

          {(form.protocol === 'trojan' || form.protocol === 'hysteria2') && (
            <div class="grid-2">
              <div>
                <label class="field-label">Password</label>
                <input
                  class="input mono"
                  type="password"
                  required
                  value={form.password ?? ''}
                  onInput={(e) => setForm({ ...form, password: (e.target as HTMLInputElement).value })}
                />
              </div>
              {form.protocol === 'hysteria2' && (
                <div>
                  <label class="field-label">Salamander Obfs Password (optional)</label>
                  <input
                    class="input mono"
                    value={form.hy2_obfs_password ?? ''}
                    onInput={(e) => {
                      const v = (e.target as HTMLInputElement).value;
                      setForm({
                        ...form,
                        hy2_obfs: v ? 'salamander' : null,
                        hy2_obfs_password: v || null,
                      });
                    }}
                  />
                </div>
              )}
            </div>
          )}

          {form.protocol === 'shadowsocks' && (
            <div class="grid-2">
              <div>
                <label class="field-label">Cipher Method</label>
                <select
                  class="select"
                  value={form.method ?? 'aes-256-gcm'}
                  onChange={(e) => setForm({ ...form, method: (e.target as HTMLSelectElement).value })}
                >
                  <option value="aes-256-gcm">aes-256-gcm</option>
                  <option value="aes-128-gcm">aes-128-gcm</option>
                  <option value="chacha20-ietf-poly1305">chacha20-ietf-poly1305</option>
                  <option value="2022-blake3-aes-128-gcm">2022-blake3-aes-128-gcm</option>
                  <option value="2022-blake3-aes-256-gcm">2022-blake3-aes-256-gcm</option>
                  <option value="2022-blake3-chacha20-poly1305">2022-blake3-chacha20-poly1305</option>
                </select>
              </div>
              <div>
                <label class="field-label">Password</label>
                <input
                  class="input mono"
                  type="password"
                  required
                  value={form.password ?? ''}
                  onInput={(e) => setForm({ ...form, password: (e.target as HTMLInputElement).value })}
                />
              </div>
            </div>
          )}

          {(form.protocol === 'socks5' ||
            form.protocol === 'http' ||
            form.protocol === 'https' ||
            form.protocol === 'ssh') && (
            <div class="grid-2">
              <div>
                <label class="field-label">Username</label>
                <input
                  class="input"
                  value={form.username ?? ''}
                  onInput={(e) => setForm({ ...form, username: (e.target as HTMLInputElement).value || null })}
                />
              </div>
              <div>
                <label class="field-label">Password</label>
                <input
                  class="input"
                  type="password"
                  value={form.password ?? ''}
                  onInput={(e) => setForm({ ...form, password: (e.target as HTMLInputElement).value || null })}
                />
              </div>
            </div>
          )}

          {form.protocol === 'ssh' && (
            <div>
              <label class="field-label">SSH Private Key (PEM, optional if password set)</label>
              <textarea
                class="textarea mono"
                placeholder="-----BEGIN OPENSSH PRIVATE KEY-----"
                value={form.ssh_private_key ?? ''}
                onInput={(e) =>
                  setForm({ ...form, ssh_private_key: (e.target as HTMLTextAreaElement).value || null })
                }
              />
            </div>
          )}

          {form.protocol === 'wireguard' && (
            <div class="col">
              <div class="grid-2">
                <div>
                  <label class="field-label">Client Private Key</label>
                  <input
                    class="input mono"
                    required
                    value={form.wg_private_key ?? ''}
                    onInput={(e) =>
                      setForm({ ...form, wg_private_key: (e.target as HTMLInputElement).value.trim() })
                    }
                  />
                </div>
                <div>
                  <label class="field-label">Peer Public Key</label>
                  <input
                    class="input mono"
                    required
                    value={form.wg_public_key ?? ''}
                    onInput={(e) =>
                      setForm({ ...form, wg_public_key: (e.target as HTMLInputElement).value.trim() })
                    }
                  />
                </div>
              </div>
              <div class="grid-3">
                <div>
                  <label class="field-label">Local Interface Address (CIDR)</label>
                  <input
                    class="input mono"
                    value={form.wg_local_address.join(', ')}
                    onInput={(e) =>
                      setForm({
                        ...form,
                        wg_local_address: (e.target as HTMLInputElement).value
                          .split(',')
                          .map((s) => s.trim())
                          .filter(Boolean),
                      })
                    }
                  />
                </div>
                <div>
                  <label class="field-label">Preshared Key (optional)</label>
                  <input
                    class="input mono"
                    value={form.wg_preshared_key ?? ''}
                    onInput={(e) =>
                      setForm({ ...form, wg_preshared_key: (e.target as HTMLInputElement).value.trim() || null })
                    }
                  />
                </div>
                <div>
                  <label class="field-label">MTU</label>
                  <input
                    class="input mono"
                    type="number"
                    value={form.wg_mtu ?? 1280}
                    onInput={(e) =>
                      setForm({ ...form, wg_mtu: Number((e.target as HTMLInputElement).value) || 1280 })
                    }
                  />
                </div>
              </div>
            </div>
          )}

          {/* Transport & Security constrained strictly to genuine supported options */}
          {(allowedTransports.length > 1 || allowedSecurities.length > 1 || allowedSecurities[0] !== 'none') && (
            <div class="grid-3">
              <div>
                <label class="field-label">Transport</label>
                <select
                  class="select"
                  value={form.transport}
                  onChange={(e) =>
                    setForm({ ...form, transport: (e.target as HTMLSelectElement).value as TransportType })
                  }
                >
                  {allowedTransports.map((t) => (
                    <option key={t} value={t}>
                      {t.toUpperCase()}
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label class="field-label">Security</label>
                <select
                  class="select"
                  value={form.security}
                  onChange={(e) =>
                    setForm({ ...form, security: (e.target as HTMLSelectElement).value as SecurityType })
                  }
                >
                  {allowedSecurities.map((s) => (
                    <option key={s} value={s}>
                      {s.toUpperCase()}
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label class="field-label">Preferred Core</label>
                <select
                  class="select"
                  value={form.preferred_core}
                  onChange={(e) =>
                    setForm({ ...form, preferred_core: (e.target as HTMLSelectElement).value as CoreEngine })
                  }
                >
                  <option value="auto">Auto (Recommended)</option>
                  <option value="singbox">sing-box</option>
                  <option value="xray">Xray-core</option>
                </select>
              </div>
            </div>
          )}

          {/* TLS / REALITY fields */}
          {form.security !== 'none' && (
            <div class="grid-3">
              <div>
                <label class="field-label">SNI / Server Name</label>
                <input
                  class="input mono"
                  value={form.sni ?? ''}
                  onInput={(e) => setForm({ ...form, sni: (e.target as HTMLInputElement).value.trim() || null })}
                />
              </div>
              <div>
                <label class="field-label">uTLS Fingerprint</label>
                <select
                  class="select"
                  value={form.fingerprint ?? ''}
                  onChange={(e) =>
                    setForm({ ...form, fingerprint: (e.target as HTMLSelectElement).value || null })
                  }
                >
                  <option value="">Default</option>
                  <option value="chrome">chrome</option>
                  <option value="firefox">firefox</option>
                  <option value="safari">safari</option>
                  <option value="edge">edge</option>
                  <option value="randomized">randomized</option>
                </select>
              </div>
              <div style="display:flex;align-items:flex-end;padding-bottom:6px">
                <label class="row" style="cursor:pointer;font-size:12px">
                  <input
                    type="checkbox"
                    checked={form.allow_insecure}
                    onChange={(e) => setForm({ ...form, allow_insecure: (e.target as HTMLInputElement).checked })}
                  />
                  Allow Insecure TLS
                </label>
              </div>
            </div>
          )}

          {form.security === 'reality' && (
            <div class="grid-2">
              <div>
                <label class="field-label">REALITY Public Key (pbk)</label>
                <input
                  class="input mono"
                  required
                  value={form.reality_public_key ?? ''}
                  onInput={(e) =>
                    setForm({ ...form, reality_public_key: (e.target as HTMLInputElement).value.trim() || null })
                  }
                />
              </div>
              <div>
                <label class="field-label">REALITY Short ID (sid)</label>
                <input
                  class="input mono"
                  value={form.reality_short_id ?? ''}
                  onInput={(e) =>
                    setForm({ ...form, reality_short_id: (e.target as HTMLInputElement).value.trim() || null })
                  }
                />
              </div>
            </div>
          )}

          {/* Transport-specific fields */}
          {(form.transport === 'ws' ||
            form.transport === 'h2' ||
            form.transport === 'httpupgrade' ||
            form.transport === 'xhttp') && (
            <div class="grid-2">
              <div>
                <label class="field-label">Path</label>
                <input
                  class="input mono"
                  placeholder="/"
                  value={form.path ?? ''}
                  onInput={(e) => setForm({ ...form, path: (e.target as HTMLInputElement).value || null })}
                />
              </div>
              <div>
                <label class="field-label">Host Header</label>
                <input
                  class="input mono"
                  value={form.host ?? ''}
                  onInput={(e) => setForm({ ...form, host: (e.target as HTMLInputElement).value || null })}
                />
              </div>
            </div>
          )}

          {form.transport === 'grpc' && (
            <div>
              <label class="field-label">gRPC Service Name</label>
              <input
                class="input mono"
                value={form.grpc_service_name ?? ''}
                onInput={(e) =>
                  setForm({ ...form, grpc_service_name: (e.target as HTMLInputElement).value || null })
                }
              />
            </div>
          )}

          {form.transport === 'mkcp' && (
            <div class="grid-2">
              <div>
                <label class="field-label">mKCP Header Type</label>
                <select
                  class="select"
                  value={form.kcp_header_type ?? 'none'}
                  onChange={(e) => setForm({ ...form, kcp_header_type: (e.target as HTMLSelectElement).value })}
                >
                  <option value="none">none</option>
                  <option value="srtp">srtp</option>
                  <option value="utp">utp</option>
                  <option value="wechat-video">wechat-video</option>
                  <option value="dtls">dtls</option>
                  <option value="wireguard">wireguard</option>
                </select>
              </div>
              <div>
                <label class="field-label">mKCP Seed</label>
                <input
                  class="input mono"
                  value={form.kcp_seed ?? ''}
                  onInput={(e) => setForm({ ...form, kcp_seed: (e.target as HTMLInputElement).value || null })}
                />
              </div>
            </div>
          )}
        </div>

        <div class="modal-footer">
          <button type="button" class="btn" onClick={onClose}>Cancel</button>
          <button type="submit" class="btn btn-gold" disabled={saving}>
            {saving ? 'Saving...' : 'Save Server'}
          </button>
        </div>
      </form>
    </div>
  );
}
