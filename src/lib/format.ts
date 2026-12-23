export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let idx = 0;
  let val = bytes;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx++;
  }
  return `${val >= 100 ? val.toFixed(0) : val >= 10 ? val.toFixed(1) : val.toFixed(2)} ${units[idx]}`;
}

export function formatSpeed(bps: number): string {
  if (!Number.isFinite(bps) || bps <= 0) return '0 B/s';
  return `${formatBytes(bps)}/s`;
}

export function formatDuration(secs: number): string {
  const s = Math.max(0, Math.floor(secs));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const rem = s % 60;
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${pad(h)}:${pad(m)}:${pad(rem)}`;
}

export function formatTimestamp(ts: number | null): string {
  if (!ts) return 'Never';
  const d = new Date(ts * 1000);
  return d.toLocaleString();
}

export function countryCodeToFlag(cc: string | null | undefined): string {
  if (!cc || cc.trim().length !== 2) return '🌐';
  const code = cc.trim().toUpperCase();
  const a = code.charCodeAt(0) - 65 + 0x1f1e6;
  const b = code.charCodeAt(1) - 65 + 0x1f1e6;
  if (a < 0x1f1e6 || a > 0x1f1ff || b < 0x1f1e6 || b > 0x1f1ff) return '🌐';
  return String.fromCodePoint(a, b);
}

export function latencyClass(ms: number | null, available: boolean | null): string {
  if (available === false) return 'ping-dead';
  if (ms === null || ms === undefined) return 'ping-none';
  if (ms <= 80) return 'ping-excellent';
  if (ms <= 150) return 'ping-good';
  if (ms <= 250) return 'ping-moderate';
  if (ms <= 400) return 'ping-mid';
  return 'ping-bad';
}

export function latencyQualityLabel(
  ms: number | null,
  available: boolean | null,
  disconnected = false
): { bars: number; color: string; label: string } {
  if (disconnected) {
    return { bars: 0, color: 'rgba(148, 163, 184, 0.35)', label: 'Disconnected' };
  }
  if (available === false) {
    return { bars: 0, color: '#ef4444', label: 'Unreachable' };
  }
  if (ms === null || ms === undefined) {
    return { bars: 0, color: 'rgba(148, 163, 184, 0.35)', label: 'Unknown' };
  }
  if (ms <= 80) return { bars: 5, color: '#00f0e0', label: 'Excellent' };
  if (ms <= 150) return { bars: 4, color: '#14e8de', label: 'Good' };
  if (ms <= 250) return { bars: 3, color: '#38bdf8', label: 'Moderate' };
  if (ms <= 400) return { bars: 2, color: '#f59e0b', label: 'Poor' };
  return { bars: 1, color: '#ef4444', label: 'Very Poor' };
}

export function protocolBadgeLabel(p: string): string {
  const map: Record<string, string> = {
    vless: 'VLESS',
    vmess: 'VMess',
    trojan: 'Trojan',
    shadowsocks: 'SS',
    socks5: 'SOCKS5',
    http: 'HTTP',
    https: 'HTTPS',
    hysteria2: 'Hysteria2',
    tuic: 'TUIC',
    wireguard: 'WireGuard',
    ssh: 'SSH',
  };
  return map[p] || p.toUpperCase();
}
