import { latencyQualityLabel } from '../lib/format';

interface IconProps {
  size?: number;
  color?: string;
}

const base = (size: number) => ({
  width: size,
  height: size,
  viewBox: '0 0 24 24',
  fill: 'none',
  strokeWidth: 1.85,
  strokeLinecap: 'round' as const,
  strokeLinejoin: 'round' as const,
  style: 'flex-shrink:0;display:block',
});

export function IconDashboard({ size = 16, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5.5v-6.5h-5V21H4a1 1 0 0 1-1-1v-9.5Z" />
    </svg>
  );
}

export function IconServers({ size = 16, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <rect x="3" y="4" width="18" height="6" rx="1.5" />
      <rect x="3" y="14" width="18" height="6" rx="1.5" />
      <circle cx="7" cy="7" r="1" fill={color} />
      <circle cx="7" cy="17" r="1" fill={color} />
      <path d="M11 7h6M11 17h6" />
    </svg>
  );
}

export function IconSubscriptions({ size = 16, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M10 13a5 5 0 0 0 7.07 0l2.83-2.83a5 5 0 0 0-7.07-7.07L11.2 4.7" />
      <path d="M14 11a5 5 0 0 0-7.07 0L4.1 13.83a5 5 0 1 0 7.07 7.07l1.6-1.6" />
    </svg>
  );
}

export function IconRouting({ size = 16, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <circle cx="6" cy="5" r="2.2" />
      <circle cx="18" cy="5" r="2.2" />
      <circle cx="12" cy="19" r="2.2" />
      <path d="M6 7.2v2.3a4 4 0 0 0 4 4h4a4 4 0 0 0 4-4V7.2M12 13.5v3.3" />
    </svg>
  );
}

export function IconDns({ size = 16, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <circle cx="12" cy="12" r="9" />
      <path d="M3.6 9h16.8M3.6 15h16.8M12 3a13.5 13.5 0 0 1 0 18M12 3a13.5 13.5 0 0 0 0 18" />
    </svg>
  );
}

export function IconTun({ size = 16, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <circle cx="12" cy="12" r="2.2" fill={color} />
      <path d="M8.5 8.5a5 5 0 0 0 0 7M15.5 8.5a5 5 0 0 1 0 7" />
      <path d="M5.5 5.5a9.2 9.2 0 0 0 0 13M18.5 5.5a9.2 9.2 0 0 1 0 13" />
    </svg>
  );
}

export function IconLogs({ size = 16, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <rect x="4" y="3" width="16" height="18" rx="2" />
      <path d="M8 8h8M8 12h8M8 16h5" />
    </svg>
  );
}

export function IconSettings({ size = 16, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
    </svg>
  );
}

export function IconAbout({ size = 16, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 16v-4.5M12 8h.01" />
    </svg>
  );
}

export function IconPin({ size = 15, color = 'var(--accent-primary)' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M12 21s7-5.5 7-11a7 7 0 1 0-14 0c0 5.5 7 11 7 11Z" />
      <circle cx="12" cy="10" r="2.4" />
    </svg>
  );
}

export function IconCopy({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <rect x="9" y="9" width="11" height="11" rx="2" />
      <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
    </svg>
  );
}

export function IconTag({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M20.59 13.41l-7.17 7.17a2 2 0 0 1-2.83 0L2 12V2h10l8.59 8.59a2 2 0 0 1 0 2.82Z" />
      <circle cx="7" cy="7" r="1.4" fill={color} />
    </svg>
  );
}

export function IconRefresh({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M21 12a9 9 0 1 1-2.64-6.36L21 8" />
      <path d="M21 3v5h-5" />
    </svg>
  );
}

export function IconPower({ size = 18, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M12 3v9" />
      <path d="M18.36 6.64a9 9 0 1 1-12.73 0" />
    </svg>
  );
}

export function IconArrowDown({ size = 15, color = 'var(--accent-primary)' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M12 4v15M6 13l6 6 6-6" />
    </svg>
  );
}

export function IconArrowUp({ size = 15, color = 'var(--sapphire)' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M12 20V5M6 11l6-6 6 6" />
    </svg>
  );
}

export function IconDatabase({ size = 15, color = 'var(--accent-primary)' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <ellipse cx="12" cy="5.5" rx="8" ry="3" />
      <path d="M4 5.5v6.5c0 1.66 3.58 3 8 3s8-1.34 8-3V5.5" />
      <path d="M4 12v6.5c0 1.66 3.58 3 8 3s8-1.34 8-3V12" />
    </svg>
  );
}

export function IconBolt({ size = 15, color = 'var(--accent-primary)' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" fill={color} fillOpacity="0.18" />
    </svg>
  );
}

export function IconPulse({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <polyline points="2 12 6 12 9 4 14 20 17 12 22 12" />
    </svg>
  );
}

export function IconClock({ size = 15, color = 'var(--accent-primary)' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7v5l3.2 2" />
    </svg>
  );
}

export function IconLayers({ size = 14, color = 'var(--accent-primary)' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <polygon points="12 3 2 8 12 13 22 8 12 3" />
      <polyline points="2 12.5 12 17.5 22 12.5" />
      <polyline points="2 17 12 22 22 17" />
    </svg>
  );
}

export function IconShield({ size = 14, color = 'var(--accent-primary)' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z" />
    </svg>
  );
}

export function IconChart({ size = 15, color = 'var(--accent-primary)' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M3 3v18h18" />
      <path d="M7 15l4-5 4 3 5-7" />
    </svg>
  );
}

export function IconQr({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <rect x="3" y="3" width="7" height="7" rx="1" />
      <rect x="14" y="3" width="7" height="7" rx="1" />
      <rect x="3" y="14" width="7" height="7" rx="1" />
      <path d="M14 14h3v3h-3zM19 14h2v2M14 20h7v-2" />
    </svg>
  );
}

export function IconFlask({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M9 3h6M10 3v6.5L5 19a1.5 1.5 0 0 0 1.3 2.25h11.4A1.5 1.5 0 0 0 19 19l-5-9.5V3" />
      <path d="M7.5 15h9" />
    </svg>
  );
}

export function IconExport({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M12 3v12M7 10l5 5 5-5" />
      <path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
    </svg>
  );
}

export function IconImport({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M12 15V3M7 8l5-5 5 5" />
      <path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
    </svg>
  );
}

export function IconPlus({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M12 5v14M5 12h14" />
    </svg>
  );
}

export function IconSearch({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <circle cx="11" cy="11" r="7" />
      <path d="M21 21l-4.35-4.35" />
    </svg>
  );
}

export function IconStar({
  size = 15,
  filled = false,
  color = 'var(--accent-primary)',
}: IconProps & { filled?: boolean }) {
  return (
    <svg {...base(size)} stroke={color} fill={filled ? color : 'none'}>
      <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
    </svg>
  );
}

export function IconEye({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M2 12s3.8-7 10-7 10 7 10 7-3.8 7-10 7-10-7-10-7Z" />
      <circle cx="12" cy="12" r="3" />
    </svg>
  );
}

export function IconEdit({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M12 20h9" />
      <path d="M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4Z" />
    </svg>
  );
}

export function IconDuplicate({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <rect x="8" y="8" width="12" height="12" rx="2" />
      <path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" />
      <path d="M14 11v6M11 14h6" />
    </svg>
  );
}

export function IconTrash({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <polyline points="3 6 5 6 21 6" />
      <path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6" />
      <path d="M10 11v6M14 11v6M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2" />
    </svg>
  );
}

export function IconGlobe({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <circle cx="12" cy="12" r="9" />
      <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
    </svg>
  );
}

export function IconChevronDown({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <polyline points="6 9 12 15 18 9" />
    </svg>
  );
}

export function IconCheck({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <polyline points="20 6 9 17 4 12" />
    </svg>
  );
}

export function IconX({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <line x1="18" y1="6" x2="6" y2="18" />
      <line x1="6" y1="6" x2="18" y2="18" />
    </svg>
  );
}

export function IconBell({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M18 8a6 6 0 1 0-12 0c0 7-3 9-3 9h18s-3-2-3-9" />
      <path d="M13.73 21a2 2 0 0 1-3.46 0" />
    </svg>
  );
}

export function IconSun({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41" />
    </svg>
  );
}

export function IconMoon({ size = 15, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79Z" />
    </svg>
  );
}

export function IconLock({ size = 14, color = 'currentColor' }: IconProps) {
  return (
    <svg {...base(size)} stroke={color}>
      <rect x="5" y="11" width="14" height="10" rx="2" />
      <path d="M8 11V7a4 4 0 0 1 8 0v4" />
    </svg>
  );
}

export function IconTelegram({ size = 20 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" style="flex-shrink:0;display:block">
      <circle cx="12" cy="12" r="11" fill="#229ED9" />
      <path
        d="M17.4 7.4L15.3 17.1c-.16.7-.58.87-1.17.54l-3.23-2.38-1.56 1.5c-.17.17-.32.32-.65.32l.23-3.28 5.98-5.4c.26-.23-.06-.36-.4-.13l-7.4 4.66-3.19-1c-.69-.22-.71-.69.14-1.03l12.46-4.8c.58-.21 1.09.14.87 1.3Z"
        fill="#FFFFFF"
      />
    </svg>
  );
}

/**
 * Dynamic 5-Bar VPN Latency Signal Indicator (Spec §9 & §20)
 * Thresholds:
 *   0–80 ms   -> 5 turquoise bars (Excellent)
 *   81–150 ms -> 4 turquoise bars (Good)
 *   151–250ms -> 3 cyan bars      (Moderate)
 *   251–400ms -> 2 amber bars     (Poor)
 *   > 400 ms  -> 1 red bar        (Very Poor)
 *   Disconnected / Unknown -> All 5 bars gray
 *   Connecting / Testing   -> Animated wave across bars
 */
export function SignalIndicator5Bars({
  latencyMs,
  available = true,
  disconnected = false,
  loading = false,
  size = 'md',
}: {
  latencyMs: number | null;
  available?: boolean | null;
  disconnected?: boolean;
  loading?: boolean;
  size?: 'sm' | 'md' | 'lg';
}) {
  const info = latencyQualityLabel(latencyMs, available, disconnected);
  const scale = size === 'lg' ? 1.25 : size === 'sm' ? 0.85 : 1;
  const w = Math.round(28 * scale);
  const h = Math.round(20 * scale);
  const heights = [5, 8, 11, 15, 19];

  return (
    <svg
      width={w}
      height={h}
      viewBox="0 0 28 20"
      class={`signal-5bars ${loading ? 'loading' : ''}`}
      style="display:block;flex-shrink:0"
      aria-label={`VPN latency quality: ${loading ? 'Testing' : info.label}`}
    >
      {heights.map((bh, idx) => {
        const active = !loading && idx < info.bars;
        const fill = loading
          ? '#00f0e0'
          : active
          ? info.color
          : 'rgba(148, 163, 184, 0.25)';
        return (
          <rect
            key={idx}
            x={idx * 5.6 + 0.5}
            y={20 - bh}
            width="3.8"
            height={bh}
            rx="1.3"
            fill={fill}
            class={loading ? `sig-bar sig-bar-${idx}` : 'sig-bar'}
            style={
              active
                ? `filter:drop-shadow(0 0 3px ${info.color})`
                : undefined
            }
          />
        );
      })}
    </svg>
  );
}
