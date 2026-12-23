import { formatSpeed } from '../lib/format';
import type { TrafficPoint } from '../types';

export function Sparkline({
  values,
  color,
  id,
}: {
  values: number[];
  color: string;
  id: string;
}) {
  const data = values.length >= 2 ? values : [0, 0, 0, 0, 0, 0];
  const max = Math.max(...data, 1);
  const w = 168;
  const h = 26;
  const step = w / (data.length - 1);
  const pts = data.map((v, i) => ({
    x: i * step,
    y: h - 3 - (v / max) * (h - 7),
  }));

  let line = `M ${pts[0].x.toFixed(1)},${pts[0].y.toFixed(1)}`;
  for (let i = 1; i < pts.length; i++) {
    const prev = pts[i - 1];
    const cur = pts[i];
    const midX = ((prev.x + cur.x) / 2).toFixed(1);
    line += ` Q ${prev.x.toFixed(1)},${prev.y.toFixed(1)} ${midX},${((prev.y + cur.y) / 2).toFixed(1)}`;
  }
  const last = pts[pts.length - 1];
  line += ` L ${last.x.toFixed(1)},${last.y.toFixed(1)}`;
  const area = `${line} L ${w},${h} L 0,${h} Z`;

  return (
    <svg viewBox={`0 0 ${w} ${h}`} preserveAspectRatio="none" style="width:100%;height:24px;display:block">
      <defs>
        <linearGradient id={`spk-${id}`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color={color} stop-opacity="0.42" />
          <stop offset="100%" stop-color={color} stop-opacity="0.01" />
        </linearGradient>
      </defs>
      <path d={area} fill={`url(#spk-${id})`} />
      <path
        d={line}
        fill="none"
        stroke={color}
        stroke-width="1.85"
        stroke-linecap="round"
        stroke-linejoin="round"
        style={`filter:drop-shadow(0 0 4px ${color})`}
      />
    </svg>
  );
}

export function MeterBar({
  bytes,
  accent,
}: {
  bytes: number;
  accent: 'turquoise' | 'violet';
}) {
  const pct =
    bytes <= 0
      ? 0
      : Math.min(100, Math.max(8, (Math.log10(bytes + 1) / 10.5) * 100));
  const bg =
    accent === 'turquoise'
      ? 'linear-gradient(90deg, #00a8cc, #0affef)'
      : 'linear-gradient(90deg, #7c3aed, #c084fc)';
  const glow =
    accent === 'turquoise'
      ? '0 0 10px rgba(10, 255, 239, 0.55)'
      : '0 0 10px rgba(168, 85, 247, 0.55)';
  return (
    <div class="kpi-meter-track">
      <div
        class="kpi-meter-fill"
        style={`width:${pct.toFixed(1)}%;background:${bg};box-shadow:${pct > 0 ? glow : 'none'}`}
      />
    </div>
  );
}

export function NetworkTrafficGraph({ points }: { points: TrafficPoint[] }) {
  const w = 640;
  const h = 148;
  const padL = 68;
  const padR = 12;
  const padT = 12;
  const padB = 14;
  const plotW = w - padL - padR;
  const plotH = h - padT - padB;

  const data =
    points.length >= 2
      ? points
      : [
          { timestamp: 0, down_bps: 0, up_bps: 0 },
          { timestamp: 1, down_bps: 0, up_bps: 0 },
        ];

  const maxBps = Math.max(
    ...data.map((p) => Math.max(p.down_bps, p.up_bps)),
    1024
  );

  const buildSmoothPath = (getter: (p: TrafficPoint) => number) => {
    const step = plotW / (data.length - 1);
    const pts = data.map((p, i) => ({
      x: padL + i * step,
      y: padT + plotH - (getter(p) / maxBps) * plotH,
    }));
    let line = `M ${pts[0].x.toFixed(1)},${pts[0].y.toFixed(1)}`;
    for (let i = 1; i < pts.length; i++) {
      const prev = pts[i - 1];
      const cur = pts[i];
      const midX = ((prev.x + cur.x) / 2).toFixed(1);
      line += ` Q ${prev.x.toFixed(1)},${prev.y.toFixed(1)} ${midX},${((prev.y + cur.y) / 2).toFixed(1)}`;
    }
    const last = pts[pts.length - 1];
    line += ` L ${last.x.toFixed(1)},${last.y.toFixed(1)}`;
    const baseY = (padT + plotH).toFixed(1);
    const area = `${line} L ${last.x.toFixed(1)},${baseY} L ${padL},${baseY} Z`;
    return { line, area };
  };

  const down = buildSmoothPath((p) => p.down_bps);
  const up = buildSmoothPath((p) => p.up_bps);
  const ticks = [0, 0.33, 0.66, 1];

  return (
    <svg
      viewBox={`0 0 ${w} ${h}`}
      preserveAspectRatio="none"
      style="width:100%;flex:1;min-height:112px;max-height:158px;display:block"
    >
      <defs>
        <linearGradient id="trDownFill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#0affef" stop-opacity="0.46" />
          <stop offset="55%" stop-color="#00c4f0" stop-opacity="0.16" />
          <stop offset="100%" stop-color="#0affef" stop-opacity="0.01" />
        </linearGradient>
        <linearGradient id="trUpFill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#a855f7" stop-opacity="0.44" />
          <stop offset="60%" stop-color="#7c3aed" stop-opacity="0.14" />
          <stop offset="100%" stop-color="#a855f7" stop-opacity="0.01" />
        </linearGradient>
      </defs>

      {/* Subtle glass horizontal gridlines */}
      {ticks.map((t, i) => {
        const y = padT + plotH - t * plotH;
        return (
          <line
            key={i}
            x1={padL}
            y1={y}
            x2={padL + plotW}
            y2={y}
            stroke="rgba(160, 225, 245, 0.12)"
            stroke-dasharray="3 4"
          />
        );
      })}

      {/* Vertical axis hairline */}
      <line
        x1={padL}
        y1={padT}
        x2={padL}
        y2={padT + plotH}
        stroke="rgba(160, 225, 245, 0.18)"
        stroke-width="1"
      />

      {/* Glowing Cyan (Download) + Electric Violet (Upload) dual waveforms (Plan 20) */}
      <path d={up.area} fill="url(#trUpFill)" />
      <path d={down.area} fill="url(#trDownFill)" />
      <path
        d={up.line}
        fill="none"
        stroke="#a855f7"
        stroke-width="2.1"
        stroke-linejoin="round"
        style="filter:drop-shadow(0 0 6px rgba(168, 85, 247, 0.72))"
      />
      <path
        d={down.line}
        fill="none"
        stroke="#0affef"
        stroke-width="2.3"
        stroke-linejoin="round"
        style="filter:drop-shadow(0 0 6px rgba(10, 255, 239, 0.8))"
      />

      {/* Crisp Y-axis labels */}
      {ticks.map((t, i) => {
        const y = padT + plotH - t * plotH;
        return (
          <text
            key={i}
            x={padL - 9}
            y={y + 3.5}
            text-anchor="end"
            fill="var(--text-muted)"
            font-size="9.5"
            font-weight="600"
          >
            {formatSpeed(maxBps * t)}
          </text>
        );
      })}

      {points.length === 0 && (
        <text
          x={padL + plotW / 2}
          y={padT + plotH / 2}
          text-anchor="middle"
          fill="var(--text-muted)"
          font-size="11.5"
        >
          Connect to a VPN server to stream live network traffic
        </text>
      )}
    </svg>
  );
}
