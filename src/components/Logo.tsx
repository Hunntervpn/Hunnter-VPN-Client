import hunnterLogoUrl from '../assets/hunnter-logo.png';

interface LogoProps {
  size?: number;
  withTile?: boolean;
  glow?: boolean;
}

/**
 * Official Hunnter_VPN turquoise/cyan H brand logo (exact symbol from Image 2).
 * Preserves exact curves, edges, aspect ratio, and turquoise/cyan gradient.
 */
export function Logo({ size = 34, withTile = false, glow = true }: LogoProps) {
  if (withTile) {
    return (
      <span
        class="official-logo-tile"
        style={`width:${size}px;height:${size}px;display:inline-flex;align-items:center;justify-content:center;border-radius:${Math.round(size * 0.24)}px;background:linear-gradient(145deg,#111827,#070a12);border:1px solid rgba(26,230,224,0.38);box-shadow:${
          glow ? '0 0 16px rgba(0,210,235,0.28), inset 0 1px 0 rgba(255,255,255,0.08)' : 'none'
        };padding:${Math.max(3, Math.round(size * 0.12))}px;flex-shrink:0`}
      >
        <img
          src={hunnterLogoUrl}
          alt="Hunnter_VPN"
          draggable={false}
          style="width:100%;height:100%;object-fit:contain;display:block"
        />
      </span>
    );
  }

  return (
    <img
      src={hunnterLogoUrl}
      alt="Hunnter_VPN"
      draggable={false}
      width={size}
      height={size}
      style={`width:${size}px;height:${size}px;object-fit:contain;display:block;flex-shrink:0;${
        glow ? 'filter:drop-shadow(0 0 10px rgba(0,218,240,0.45))' : ''
      }`}
    />
  );
}
