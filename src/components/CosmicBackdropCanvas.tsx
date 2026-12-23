import { useEffect, useRef } from 'preact/hooks';
import type { AppTheme } from '../types';

interface Star {
  x: number;
  y: number;
  r: number;
  speed: number;
  phase: number;
  tint: string;
  driftX: number;
}

interface ShootingArc {
  startX: number;
  startY: number;
  vx: number;
  vy: number;
  life: number;
  maxLife: number;
  color: string;
}

const FRAME_INTERVAL_MS = 33; // ~30fps cap — silky smooth, negligible laptop CPU/GPU load

const STARS: Star[] = Array.from({ length: 86 }, (_, i) => ({
  x: ((i * 73.137 + 11.3) % 100) / 100,
  y: ((i * 41.793 + 5.7) % 100) / 100,
  r: 0.55 + ((i * 19) % 10) * 0.125,
  speed: 0.45 + ((i * 13) % 8) * 0.2,
  phase: i * 1.23,
  tint:
    i % 5 === 0
      ? '10, 255, 239'
      : i % 5 === 1
      ? '168, 85, 247'
      : i % 5 === 2
      ? '56, 189, 248'
      : '216, 244, 255',
  driftX: 0.0007 + ((i * 7) % 5) * 0.00035,
}));

/**
 * Lightweight animated Deep Space Cosmic Nebula & Twinkling Starfield backdrop (Plan 20).
 * Auto-pauses when hidden or when `reduce-motion` is active for ~0% idle CPU.
 */
export function CosmicBackdropCanvas({ theme }: { theme: AppTheme }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    if (theme === 'light') return;
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    let width = window.innerWidth;
    let height = window.innerHeight;
    let rafId = 0;
    let lastDraw = 0;
    let nextStreakAt = 2.5;
    const streaks: ShootingArc[] = [];

    const resize = () => {
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = width;
      canvas.height = height;
    };
    resize();

    const tick = (timeMs: number) => {
      rafId = window.requestAnimationFrame(tick);
      if (document.hidden) return;
      if (document.documentElement.classList.contains('reduce-motion')) {
        ctx.clearRect(0, 0, width, height);
        return;
      }
      if (timeMs - lastDraw < FRAME_INTERVAL_MS) return;
      const dt = Math.min(0.1, (timeMs - lastDraw) / 1000 || 0.033);
      lastDraw = timeMs;
      const t = timeMs * 0.001;

      ctx.clearRect(0, 0, width, height);

      // 1) Slowly breathing deep-space nebula clouds (soft radial light blooms)
      const n1x = width * (0.28 + Math.sin(t * 0.14) * 0.04);
      const n1y = height * (0.34 + Math.cos(t * 0.11) * 0.03);
      const g1 = ctx.createRadialGradient(n1x, n1y, 0, n1x, n1y, width * 0.44);
      g1.addColorStop(0, 'rgba(10, 215, 235, 0.10)');
      g1.addColorStop(0.5, 'rgba(14, 90, 150, 0.055)');
      g1.addColorStop(1, 'rgba(0, 0, 0, 0)');
      ctx.fillStyle = g1;
      ctx.fillRect(0, 0, width, height);

      const n2x = width * (0.78 + Math.cos(t * 0.12) * 0.045);
      const n2y = height * (0.26 + Math.sin(t * 0.15) * 0.04);
      const g2 = ctx.createRadialGradient(n2x, n2y, 0, n2x, n2y, width * 0.38);
      g2.addColorStop(0, 'rgba(139, 92, 246, 0.095)');
      g2.addColorStop(0.55, 'rgba(56, 189, 248, 0.04)');
      g2.addColorStop(1, 'rgba(0, 0, 0, 0)');
      ctx.fillStyle = g2;
      ctx.fillRect(0, 0, width, height);

      const n3x = width * (0.55 + Math.sin(t * 0.09 + 1.4) * 0.05);
      const n3y = height * (0.86 + Math.cos(t * 0.1) * 0.03);
      const g3 = ctx.createRadialGradient(n3x, n3y, 0, n3x, n3y, width * 0.34);
      g3.addColorStop(0, 'rgba(10, 255, 239, 0.06)');
      g3.addColorStop(1, 'rgba(0, 0, 0, 0)');
      ctx.fillStyle = g3;
      ctx.fillRect(0, 0, width, height);

      // 2) Twinkling multi-depth cosmic starfield
      for (const s of STARS) {
        const twinkle = 0.22 + 0.78 * (0.5 + 0.5 * Math.sin(t * s.speed + s.phase));
        const px = ((s.x + t * s.driftX) % 1) * width;
        const py = s.y * height;
        ctx.fillStyle = `rgba(${s.tint}, ${(twinkle * 0.72).toFixed(2)})`;
        ctx.beginPath();
        ctx.arc(px, py, s.r, 0, Math.PI * 2);
        ctx.fill();
        if (s.r > 1.45 && twinkle > 0.72) {
          ctx.fillStyle = `rgba(${s.tint}, ${((twinkle - 0.72) * 0.45).toFixed(2)})`;
          ctx.beginPath();
          ctx.arc(px, py, s.r * 2.8, 0, Math.PI * 2);
          ctx.fill();
        }
      }

      // 3) Occasional gentle cosmic light streak across deep space
      if (t >= nextStreakAt && streaks.length < 2) {
        nextStreakAt = t + 4.8 + (Math.sin(t * 17.3) * 0.5 + 0.5) * 5.0;
        const fromLeft = Math.sin(t * 3.1) > 0;
        streaks.push({
          startX: fromLeft ? width * (0.12 + (t % 0.35)) : width * (0.58 + (t % 0.32)),
          startY: height * (0.06 + ((t * 0.37) % 0.35)),
          vx: (fromLeft ? 1 : -1) * (240 + (t % 1) * 140),
          vy: 95 + (t % 0.5) * 90,
          life: 0,
          maxLife: 0.95,
          color: fromLeft ? '10, 255, 239' : '168, 85, 247',
        });
      }

      for (let i = streaks.length - 1; i >= 0; i--) {
        const st = streaks[i];
        st.life += dt;
        if (st.life >= st.maxLife) {
          streaks.splice(i, 1);
          continue;
        }
        const prog = st.life / st.maxLife;
        const fade = Math.sin(prog * Math.PI);
        const hx = st.startX + st.vx * st.life;
        const hy = st.startY + st.vy * st.life;
        const tx = hx - st.vx * 0.16;
        const ty = hy - st.vy * 0.16;
        const grad = ctx.createLinearGradient(hx, hy, tx, ty);
        grad.addColorStop(0, `rgba(${st.color}, ${(0.75 * fade).toFixed(2)})`);
        grad.addColorStop(1, `rgba(${st.color}, 0)`);
        ctx.strokeStyle = grad;
        ctx.lineWidth = 1.6;
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.moveTo(hx, hy);
        ctx.lineTo(tx, ty);
        ctx.stroke();
      }
    };

    window.addEventListener('resize', resize);
    rafId = window.requestAnimationFrame(tick);

    return () => {
      window.cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
    };
  }, [theme]);

  if (theme === 'light') return null;

  return <canvas ref={canvasRef} class="cosmic-backdrop-canvas" aria-hidden="true" />;
}
