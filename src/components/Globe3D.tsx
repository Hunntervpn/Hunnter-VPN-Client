import { useEffect, useRef } from 'preact/hooks';
import { geoOrthographic, geoPath } from 'd3-geo';
import { feature } from 'topojson-client';
import worldTopo from 'world-atlas/countries-110m.json';
import earthDayUrl from '../assets/earth-day.jpg';
import earthNightUrl from '../assets/earth-night.jpg';
import { CountryFlag } from './CountryFlag';
import {
  angularDistance,
  lonDelta,
  midpoint,
  normalizeLon,
  slerp,
  type LatLon,
} from '../lib/geo';

export interface GlobePoint {
  lat: number;
  lon: number;
  label: string;
  cc: string | null;
}

export type GlobeState =
  | 'disconnected'
  | 'connecting'
  | 'reconnecting'
  | 'connected'
  | 'disconnecting'
  | 'error';

interface Props {
  source: GlobePoint | null;
  dest: GlobePoint | null;
  /** true => destination is only a preview of the selected server (not a verified exit) */
  destPreview: boolean;
  state: GlobeState;
  compact?: boolean;
  /** Horizontal center ratio (0..1). In cinematic Plan 20 hero, sits left-of-center around 0.34 */
  centerXRatio?: number;
}

const topo: any = worldTopo;
const LAND: any = feature(topo, topo.objects.land);

function clamp(v: number, a: number, b: number) {
  return Math.max(a, Math.min(b, v));
}

// ---------------------------------------------------------------------------
// Zero-dependency WebGL Photorealistic 3D Earth Shader
// Renders real NASA Blue Marble + Earth-at-Night city lights + drifting clouds
// + cyan-turquoise Fresnel atmosphere matched pixel-for-pixel to orthographic HUD
// ---------------------------------------------------------------------------
const VERT_SRC = `
attribute vec2 aPos;
void main() {
  gl_Position = vec4(aPos, 0.0, 1.0);
}
`;

const FRAG_SRC = `
precision highp float;
uniform vec2 uRes;
uniform vec2 uCenter;
uniform float uRadius;
uniform float uLon0;
uniform float uLat0;
uniform float uTime;
uniform float uConnected;
uniform float uLightMode;
uniform sampler2D uDayTex;
uniform sampler2D uNightTex;

const float PI = 3.14159265359;

float hash(vec2 p) {
  return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}

float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(hash(i + vec2(0.0, 0.0)), hash(i + vec2(1.0, 0.0)), u.x),
    mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x),
    u.y
  );
}

float fbm(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  for (int i = 0; i < 4; i++) {
    v += a * noise(p);
    p = p * 2.05 + vec2(1.7, 9.2);
    a *= 0.5;
  }
  return v;
}

void main() {
  // Flip Y so canvas top-left origin matches 2D HUD coordinates
  vec2 frag = vec2(gl_FragCoord.x, uRes.y - gl_FragCoord.y);
  vec2 d = (frag - uCenter) / uRadius;
  float r2 = dot(d, d);
  float dist = sqrt(r2);

  // Soft glowing turquoise-blue outer atmospheric halo outside the sphere
  if (r2 > 1.0) {
    float edge = clamp(1.0 - (dist - 1.0) / 0.34, 0.0, 1.0);
    float halo = pow(edge, 3.0);
    vec3 haloCol = mix(
      mix(vec3(0.06, 0.72, 0.96), vec3(0.08, 0.98, 0.92), uConnected),
      vec3(0.10, 0.68, 0.88),
      uLightMode
    );
    float alpha = halo * mix(0.58, 0.36, uLightMode);
    gl_FragColor = vec4(haloCol * alpha, alpha);
    return;
  }

  float x = d.x;
  float y = -d.y; // +y is north/up
  float z = sqrt(max(0.0, 1.0 - r2));

  // Exact inverse orthographic rotation matching Globe3D.tsx project(lat, lon)
  float sinLat0 = sin(uLat0);
  float cosLat0 = cos(uLat0);
  float sx = x;
  float sy = cosLat0 * y + sinLat0 * z;
  float sz = -sinLat0 * y + cosLat0 * z;

  float lat = asin(clamp(sy, -1.0, 1.0));
  float dLon = atan(sx, sz);
  float lon = uLon0 + dLon;

  vec2 uv = vec2(fract(lon / (2.0 * PI) + 0.5), clamp(0.5 - lat / PI, 0.001, 0.999));

  vec3 dayTex = texture2D(uDayTex, uv).rgb;
  vec3 nightTex = texture2D(uNightTex, uv).rgb;

  // Cinematic NASA Black Marble orbital lighting (exact Plan 11 / Plan 20 aesthetic):
  // Deep midnight-indigo night Earth with realistic continent relief, icy upper-north twilight,
  // and ONLY true warm metropolitan city lights extracted cleanly (r > b) so deserts stay realistic!
  vec3 N = normalize(vec3(x, y, z));
  vec3 L = normalize(vec3(-0.35, 0.72, 0.42));
  float ndotl = dot(N, L);
  float dayMix = smoothstep(-0.12, 0.85, ndotl);

  // Use real NASA night Earth as midnight base + subtle sunlit Blue Marble relief along northern limb
  vec3 nightBase = nightTex * vec3(1.15, 1.28, 1.52);
  float oceanMask = smoothstep(0.02, 0.14, dayTex.b - max(dayTex.r, dayTex.g) * 0.90);
  vec3 sunlitDay = mix(dayTex * vec3(0.74, 0.84, 0.86), dayTex * vec3(0.32, 0.60, 0.85), oceanMask * 0.55);
  vec3 surface = mix(nightBase, sunlitDay, dayMix * 0.56);

  // Subtle orbital specular ocean glint
  vec3 H = normalize(L + vec3(0.0, 0.0, 1.0));
  float spec = pow(max(dot(N, H), 0.0), 40.0) * oceanMask * 0.28 * dayMix;
  surface += vec3(0.45, 0.95, 1.0) * spec;

  // Extract ONLY genuine warm golden city lights (r > b) — zero desert washout!
  float warmExcess = max(0.0, nightTex.r - nightTex.b * 0.72);
  float cityMask = smoothstep(0.03, 0.34, warmExcess) * smoothstep(0.12, 0.55, nightTex.r);
  vec3 cityGlow = vec3(1.0, 0.88, 0.48) * cityMask * 2.2 * (1.0 - uLightMode * 0.85);
  vec3 cityHalo = vec3(1.0, 0.66, 0.22) * smoothstep(0.08, 0.52, warmExcess) * 0.85 * (1.0 - uLightMode * 0.85);

  // Light mode shifts to crisp sunlit Arctic Blue Marble (Plan 6)
  vec3 lightSurface = dayTex * (0.64 + 0.52 * max(ndotl, 0.0)) + vec3(0.05, 0.14, 0.22) * (1.0 - dayMix);
  vec3 baseCol = mix(surface + cityGlow + cityHalo, lightSurface, uLightMode);

  // Wispy animated drifting orbital clouds
  vec2 cloudUv = vec2(fract(uv.x + uTime * 0.0035), uv.y);
  float c1 = fbm(cloudUv * vec2(11.0, 5.5));
  float c2 = fbm(cloudUv * vec2(22.0, 11.0) + vec2(3.1, 1.4));
  float clouds = smoothstep(0.57, 0.84, c1 * 0.7 + c2 * 0.3) * (0.16 + 0.30 * dayMix);
  vec3 cloudCol = mix(vec3(0.52, 0.84, 0.98), vec3(0.95, 0.99, 1.0), dayMix);
  baseCol = mix(baseCol, cloudCol, clouds * 0.46);

  // Spherical edge shading + brilliant cyan-turquoise Fresnel atmosphere rim
  float fresnel = pow(1.0 - z, 2.55);
  float rimTight = pow(1.0 - z, 5.6);
  vec3 atmoCol = mix(vec3(0.06, 0.84, 0.98), vec3(0.06, 1.0, 0.94), uConnected);
  baseCol *= (0.50 + 0.50 * pow(z, 0.30));
  baseCol += atmoCol * fresnel * mix(0.76, 0.48, uLightMode);
  baseCol += vec3(0.78, 1.0, 1.0) * rimTight * 0.62;

  // Anti-aliased soft sphere edge
  float aa = smoothstep(1.0, 0.986, dist);
  gl_FragColor = vec4(baseCol * aa, aa);
}
`;

interface EarthGl {
  gl: WebGLRenderingContext;
  prog: WebGLProgram;
  uRes: WebGLUniformLocation | null;
  uCenter: WebGLUniformLocation | null;
  uRadius: WebGLUniformLocation | null;
  uLon0: WebGLUniformLocation | null;
  uLat0: WebGLUniformLocation | null;
  uTime: WebGLUniformLocation | null;
  uConnected: WebGLUniformLocation | null;
  uLightMode: WebGLUniformLocation | null;
  dayTex: WebGLTexture | null;
  nightTex: WebGLTexture | null;
  readyDay: boolean;
  readyNight: boolean;
}

function initEarthGl(canvas: HTMLCanvasElement): EarthGl | null {
  const gl = canvas.getContext('webgl', {
    alpha: true,
    antialias: true,
    premultipliedAlpha: true,
    powerPreference: 'low-power',
  });
  if (!gl) return null;

  const compile = (type: number, src: string) => {
    const sh = gl.createShader(type);
    if (!sh) return null;
    gl.shaderSource(sh, src);
    gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
      gl.deleteShader(sh);
      return null;
    }
    return sh;
  };

  const vs = compile(gl.VERTEX_SHADER, VERT_SRC);
  const fs = compile(gl.FRAGMENT_SHADER, FRAG_SRC);
  if (!vs || !fs) return null;

  const prog = gl.createProgram();
  if (!prog) return null;
  gl.attachShader(prog, vs);
  gl.attachShader(prog, fs);
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
    gl.deleteProgram(prog);
    return null;
  }

  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(
    gl.ARRAY_BUFFER,
    new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1]),
    gl.STATIC_DRAW
  );
  const loc = gl.getAttribLocation(prog, 'aPos');
  gl.enableVertexAttribArray(loc);
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

  const createPlaceholderTex = (r: number, g: number, b: number) => {
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([r, g, b, 255]));
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    return tex;
  };

  const dayTex = createPlaceholderTex(8, 32, 56);
  const nightTex = createPlaceholderTex(0, 0, 0);

  gl.useProgram(prog);
  gl.uniform1i(gl.getUniformLocation(prog, 'uDayTex'), 0);
  gl.uniform1i(gl.getUniformLocation(prog, 'uNightTex'), 1);

  const state: EarthGl = {
    gl,
    prog,
    uRes: gl.getUniformLocation(prog, 'uRes'),
    uCenter: gl.getUniformLocation(prog, 'uCenter'),
    uRadius: gl.getUniformLocation(prog, 'uRadius'),
    uLon0: gl.getUniformLocation(prog, 'uLon0'),
    uLat0: gl.getUniformLocation(prog, 'uLat0'),
    uTime: gl.getUniformLocation(prog, 'uTime'),
    uConnected: gl.getUniformLocation(prog, 'uConnected'),
    uLightMode: gl.getUniformLocation(prog, 'uLightMode'),
    dayTex,
    nightTex,
    readyDay: false,
    readyNight: false,
  };

  const loadTex = (url: string, tex: WebGLTexture | null, onDone: () => void) => {
    if (!tex) return;
    const img = new Image();
    img.onload = () => {
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, 0);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      onDone();
    };
    img.src = url;
  };

  loadTex(earthDayUrl, dayTex, () => {
    state.readyDay = true;
  });
  loadTex(earthNightUrl, nightTex, () => {
    state.readyNight = true;
  });

  return state;
}

export function Globe3D({
  source,
  dest,
  destPreview,
  state,
  compact = false,
  centerXRatio,
}: Props) {
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const glCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const srcChipRef = useRef<HTMLDivElement | null>(null);
  const dstChipRef = useRef<HTMLDivElement | null>(null);

  const live = useRef({ source, dest, destPreview, state, compact, centerXRatio });
  live.current = { source, dest, destPreview, state, compact, centerXRatio };

  useEffect(() => {
    const wrap = wrapRef.current;
    const glCanvas = glCanvasRef.current;
    const canvas = canvasRef.current;
    if (!wrap || !canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const earthGl = glCanvas ? initEarthGl(glCanvas) : null;
    const proj = geoOrthographic().clipAngle(90).precision(0.6);
    const path = geoPath(proj, ctx);

    let width = 0;
    let height = 0;
    let dpr = 1;
    const resize = () => {
      dpr = Math.min(2, window.devicePixelRatio || 1);
      width = Math.max(10, wrap.clientWidth);
      height = Math.max(10, wrap.clientHeight);
      const pw = Math.round(width * dpr);
      const ph = Math.round(height * dpr);
      canvas.width = pw;
      canvas.height = ph;
      canvas.style.width = `${width}px`;
      canvas.style.height = `${height}px`;
      if (glCanvas) {
        glCanvas.width = pw;
        glCanvas.height = ph;
        glCanvas.style.width = `${width}px`;
        glCanvas.style.height = `${height}px`;
      }
    };
    resize();
    const ro = new ResizeObserver(resize);
    ro.observe(wrap);

    let viewLon = 22;
    let viewLat = 28;
    let manualUntil = 0;
    let dragging = false;
    let lastX = 0;
    let lastY = 0;

    const onDown = (e: PointerEvent) => {
      dragging = true;
      lastX = e.clientX;
      lastY = e.clientY;
      (e.target as HTMLElement).setPointerCapture?.(e.pointerId);
    };
    const onMove = (e: PointerEvent) => {
      if (!dragging) return;
      viewLon = normalizeLon(viewLon - (e.clientX - lastX) * 0.35);
      viewLat = clamp(viewLat + (e.clientY - lastY) * 0.3, -70, 70);
      lastX = e.clientX;
      lastY = e.clientY;
      manualUntil = performance.now() + 7000;
    };
    const onUp = () => {
      dragging = false;
    };
    canvas.addEventListener('pointerdown', onDown);
    canvas.addEventListener('pointermove', onMove);
    canvas.addEventListener('pointerup', onUp);
    canvas.addEventListener('pointercancel', onUp);

    let raf = 0;
    let lastDraw = 0;
    let stopped = false;

    const frame = (now: number) => {
      if (stopped) return;
      raf = requestAnimationFrame(frame);
      if (document.hidden) return;

      const p = live.current;
      const active =
        p.state === 'connected' || p.state === 'connecting' || p.state === 'reconnecting';
      const reduce = document.documentElement.classList.contains('reduce-motion');
      const minGap = reduce ? 350 : active || dragging ? 28 : 42;
      if (now - lastDraw < minGap) return;
      lastDraw = now;

      const t = now / 1000;

      // Target orientation centered on active route or real location
      let target: LatLon = [28, 22];
      if (p.source && p.dest) {
        target = midpoint([p.source.lat, p.source.lon], [p.dest.lat, p.dest.lon]);
      } else if (p.source) {
        target = [p.source.lat, p.source.lon];
      } else if (p.dest) {
        target = [p.dest.lat, p.dest.lon];
      }
      const tgtLat = clamp(target[0] * 0.92, -62, 62);
      if (now > manualUntil && !dragging) {
        viewLon = normalizeLon(viewLon + lonDelta(viewLon, target[1]) * 0.065);
        viewLat += (tgtLat - viewLat) * 0.065;
      }

      // Gentle alive orbital breathing/drift motion
      const sway = reduce ? 0 : Math.sin(t * 0.32) * 2.2;
      const cLon = normalizeLon(viewLon + sway);
      const cLat = viewLat + (reduce ? 0 : Math.cos(t * 0.24) * 1.1);

      // Cinematic unclipped full Earth sphere with breathing room for luminous halo (Plan 20)
      const R = p.compact
        ? Math.min(height * 0.45, width * 0.14)
        : Math.min(height * 0.43, width * 0.21);
      const xRatio = p.centerXRatio ?? (p.compact ? 0.5 : 0.34);
      const cx = width * xRatio;
      const cy = height * 0.51;

      const lon0 = (cLon * Math.PI) / 180;
      const lat0 = (cLat * Math.PI) / 180;
      const sinLat0 = Math.sin(lat0);
      const cosLat0 = Math.cos(lat0);
      const connected = p.state === 'connected';
      const isLight = document.documentElement.getAttribute('data-theme') === 'light';

      // --- Layer 1: WebGL Photorealistic Textured 3D Earth ---
      if (earthGl) {
        const { gl } = earthGl;
        gl.viewport(0, 0, gl.canvas.width, gl.canvas.height);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.useProgram(earthGl.prog);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, earthGl.dayTex);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, earthGl.nightTex);
        gl.uniform2f(earthGl.uRes, gl.canvas.width, gl.canvas.height);
        gl.uniform2f(earthGl.uCenter, cx * dpr, cy * dpr);
        gl.uniform1f(earthGl.uRadius, R * dpr);
        gl.uniform1f(earthGl.uLon0, lon0);
        gl.uniform1f(earthGl.uLat0, lat0);
        gl.uniform1f(earthGl.uTime, reduce ? 0 : t);
        gl.uniform1f(earthGl.uConnected, connected ? 1 : 0);
        gl.uniform1f(earthGl.uLightMode, isLight ? 1 : 0);
        gl.drawArrays(gl.TRIANGLES, 0, 6);
      }

      // --- Layer 2: 2D Interactive Overlay (Arcs, Orbits, Pulses, Chips) ---
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, width, height);

      // Graceful Canvas2D fallback if WebGL is unavailable
      if (!earthGl) {
        proj.translate([cx, cy]).scale(R).rotate([-cLon, -cLat]);
        const ocean = ctx.createRadialGradient(cx - R * 0.3, cy - R * 0.38, R * 0.08, cx, cy, R);
        ocean.addColorStop(0, '#0e4565');
        ocean.addColorStop(0.55, '#051f33');
        ocean.addColorStop(1, '#01070e');
        ctx.fillStyle = ocean;
        ctx.beginPath();
        ctx.arc(cx, cy, R, 0, Math.PI * 2);
        ctx.fill();
        ctx.save();
        ctx.beginPath();
        ctx.arc(cx, cy, R, 0, Math.PI * 2);
        ctx.clip();
        ctx.beginPath();
        path(LAND);
        ctx.fillStyle = 'rgba(14, 115, 138, 0.72)';
        ctx.fill();
        ctx.strokeStyle = 'rgba(40, 250, 236, 0.75)';
        ctx.lineWidth = 0.9;
        ctx.stroke();
        ctx.restore();
      }

      const project = (latDeg: number, lonDeg: number, alt = 0) => {
        const la = (latDeg * Math.PI) / 180;
        const lo = (lonDeg * Math.PI) / 180;
        const dLon = lo - lon0;
        const cl = Math.cos(la);
        const sl = Math.sin(la);
        const z = sinLat0 * sl + cosLat0 * cl * Math.cos(dLon);
        const x = cl * Math.sin(dLon);
        const y = cosLat0 * sl - sinLat0 * cl * Math.cos(dLon);
        const r = 1 + alt;
        const vis = z > 0 || Math.hypot(x, y) * r > 1.0;
        return { x: cx + R * r * x, y: cy - R * r * y, z, vis, flat: Math.hypot(x, y) };
      };

      // Delicate animated orbital satellite rings around Earth (subtle & sleek)
      if (!p.compact) {
        const rings: [number, number, number, number, string][] = [
          [1.24, 0.32, -0.24, 0.45, 'rgba(10, 255, 239, 0.24)'],
          [1.36, 0.42, 0.22, -0.34, 'rgba(168, 85, 247, 0.20)'],
        ];
        ctx.lineWidth = 1;
        for (let ri = 0; ri < rings.length; ri++) {
          const [rx, ry, rot, spd, col] = rings[ri];
          ctx.strokeStyle = col;
          ctx.beginPath();
          ctx.ellipse(cx, cy, R * rx, R * ry, rot, 0, Math.PI * 2);
          ctx.stroke();

          if (!reduce) {
            const ang = t * spd + ri * 2.4;
            const ex = Math.cos(ang) * R * rx;
            const ey = Math.sin(ang) * R * ry;
            const nx = cx + ex * Math.cos(rot) - ey * Math.sin(rot);
            const ny = cy + ex * Math.sin(rot) + ey * Math.cos(rot);
            const ng = ctx.createRadialGradient(nx, ny, 0, nx, ny, 6.5);
            ng.addColorStop(0, '#ffffff');
            ng.addColorStop(0.4, ri === 0 ? 'rgba(10,255,239,0.85)' : 'rgba(192,132,252,0.85)');
            ng.addColorStop(1, 'rgba(0,240,224,0)');
            ctx.fillStyle = ng;
            ctx.beginPath();
            ctx.arc(nx, ny, 6.5, 0, Math.PI * 2);
            ctx.fill();
          }
        }
      }

      // Lifted 3D great-circle VPN tunnel arc
      const s = p.source;
      const d = p.dest;
      let srcScreen: { x: number; y: number; vis: boolean; z: number } | null = null;
      let dstScreen: { x: number; y: number; vis: boolean; z: number } | null = null;
      if (s) srcScreen = project(s.lat, s.lon);
      if (d) dstScreen = project(d.lat, d.lon);

      if (s && d) {
        const A: LatLon = [s.lat, s.lon];
        const B: LatLon = [d.lat, d.lon];
        const omega = angularDistance(A, B);
        const lift = 0.08 + 0.22 * (omega / Math.PI);
        const N = 72;
        const pts: { x: number; y: number; vis: boolean }[] = [];
        for (let i = 0; i <= N; i++) {
          const f = i / N;
          const ll = slerp(A, B, f);
          const q = project(ll[0], ll[1], lift * Math.sin(Math.PI * f));
          pts.push({ x: q.x, y: q.y, vis: q.vis });
        }

        const tracePath = (upTo: number) => {
          ctx.beginPath();
          let pen = false;
          const lim = Math.min(N, Math.floor(upTo * N));
          for (let i = 0; i <= lim; i++) {
            const q = pts[i];
            if (!q.vis) {
              pen = false;
              continue;
            }
            if (!pen) {
              ctx.moveTo(q.x, q.y);
              pen = true;
            } else {
              ctx.lineTo(q.x, q.y);
            }
          }
        };

        const isConn = p.state === 'connected';
        const isBusy = p.state === 'connecting' || p.state === 'reconnecting';
        const reveal = isConn ? 1 : isBusy ? (t * 0.55) % 1 : 1;

        if (p.destPreview && !isConn && !isBusy) {
          ctx.setLineDash([4, 6]);
          ctx.strokeStyle = 'rgba(135, 220, 240, 0.45)';
          ctx.lineWidth = 1.4;
          tracePath(1);
          ctx.stroke();
          ctx.setLineDash([]);
        } else {
          ctx.lineCap = 'round';
          // Outer turquoise glow beam
          ctx.strokeStyle = isConn ? 'rgba(10, 255, 239, 0.26)' : 'rgba(56, 189, 248, 0.24)';
          ctx.lineWidth = 8;
          tracePath(reveal);
          ctx.stroke();

          // Sharp luminous core arc
          ctx.shadowColor = isConn ? 'rgba(10, 255, 239, 0.95)' : 'rgba(56, 189, 248, 0.9)';
          ctx.shadowBlur = 12;
          ctx.strokeStyle = isConn ? 'rgba(165, 255, 248, 0.98)' : 'rgba(125, 235, 255, 0.96)';
          ctx.lineWidth = 2.2;
          tracePath(reveal);
          ctx.stroke();
          ctx.shadowBlur = 0;

          // Animated luminous energy packets streaming along the encrypted tunnel
          if (!reduce) {
            const count = isConn ? 6 : 3;
            for (let k = 0; k < count; k++) {
              const f = ((t * (isConn ? 0.24 : 0.48) + k / count) % 1) * reveal;
              const idx = Math.min(N, Math.floor(f * N));
              const q = pts[idx];
              if (!q || !q.vis) continue;
              const pg = ctx.createRadialGradient(q.x, q.y, 0, q.x, q.y, 9.5);
              pg.addColorStop(0, '#ffffff');
              pg.addColorStop(0.32, isConn ? 'rgba(10, 255, 239, 0.9)' : 'rgba(168, 85, 247, 0.88)');
              pg.addColorStop(1, 'rgba(10, 255, 239, 0)');
              ctx.fillStyle = pg;
              ctx.beginPath();
              ctx.arc(q.x, q.y, 9.5, 0, Math.PI * 2);
              ctx.fill();
            }
          }
        }
      }

      // Pulsing orbital location beacons
      const drawMarker = (
        m: { x: number; y: number; vis: boolean; z: number } | null,
        color: string,
        hollow: boolean
      ) => {
        if (!m || !m.vis || m.z < 0.02) return;
        const ph = reduce ? 0.35 : (t * 0.85) % 1;
        ctx.strokeStyle = `rgba(${color},${(0.72 * (1 - ph)).toFixed(2)})`;
        ctx.lineWidth = 1.6;
        ctx.beginPath();
        ctx.arc(m.x, m.y, 4.5 + ph * 16, 0, Math.PI * 2);
        ctx.stroke();

        const g = ctx.createRadialGradient(m.x, m.y, 0, m.x, m.y, 13);
        g.addColorStop(0, `rgba(${color}, 0.95)`);
        g.addColorStop(1, `rgba(${color}, 0)`);
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.arc(m.x, m.y, 13, 0, Math.PI * 2);
        ctx.fill();

        ctx.fillStyle = hollow ? 'rgba(5, 16, 30, 0.92)' : '#ffffff';
        ctx.beginPath();
        ctx.arc(m.x, m.y, 3.6, 0, Math.PI * 2);
        ctx.fill();
        ctx.strokeStyle = `rgba(${color}, 1)`;
        ctx.lineWidth = 1.6;
        ctx.stroke();
      };

      drawMarker(srcScreen, '10,255,239', false);
      const dstColor = p.state === 'connected' ? '36,245,150' : '56,189,248';
      drawMarker(dstScreen, dstColor, p.destPreview && p.state !== 'connected');

      // Floating glass flag chips pinned directly to the real 3D coordinates (with smart anti-overlap!)
      let srcOx = 0;
      let srcOy = -14;
      let dstOx = 0;
      let dstOy = -14;
      if (srcScreen && dstScreen && srcScreen.vis && dstScreen.vis) {
        const dx = dstScreen.x - srcScreen.x;
        const dy = dstScreen.y - srcScreen.y;
        if (Math.abs(dx) < 155 && Math.abs(dy) < 52) {
          const pushX = (155 - Math.abs(dx)) * 0.34;
          if (dx >= 0) {
            srcOx = -pushX;
            dstOx = pushX;
          } else {
            srcOx = pushX;
            dstOx = -pushX;
          }
          if (dy <= 0) {
            srcOy = 22;
            dstOy = -18;
          } else {
            srcOy = -18;
            dstOy = 22;
          }
        }
      }
      const placeChip = (
        el: HTMLDivElement | null,
        m: { x: number; y: number; vis: boolean; z: number } | null,
        ox: number,
        oy: number
      ) => {
        if (!el) return;
        if (!m || !m.vis || m.z < 0.1) {
          el.style.opacity = '0';
          return;
        }
        el.style.opacity = '1';
        const anchorY = oy >= 0 ? `calc(0% + ${oy.toFixed(0)}px)` : `calc(-100% + ${oy.toFixed(0)}px)`;
        el.style.transform = `translate(${(m.x + ox).toFixed(1)}px, ${m.y.toFixed(1)}px) translate(-50%, ${anchorY})`;
      };
      placeChip(srcChipRef.current, srcScreen, srcOx, srcOy);
      placeChip(dstChipRef.current, dstScreen, dstOx, dstOy);
    };

    raf = requestAnimationFrame(frame);
    return () => {
      stopped = true;
      cancelAnimationFrame(raf);
      ro.disconnect();
      canvas.removeEventListener('pointerdown', onDown);
      canvas.removeEventListener('pointermove', onMove);
      canvas.removeEventListener('pointerup', onUp);
      canvas.removeEventListener('pointercancel', onUp);
    };
  }, []);

  return (
    <div class="globe-canvas-wrap" ref={wrapRef}>
      <canvas ref={glCanvasRef} class="globe-canvas-gl" aria-hidden="true" />
      <canvas ref={canvasRef} class="globe-canvas-3d" />
      <div class="globe-chip src" ref={srcChipRef} style="opacity:0">
        <CountryFlag code={source?.cc} width={18} height={13} />
        <div class="globe-chip-col">
          <span class="globe-chip-k">Origin</span>
          <span class="globe-chip-v">{source?.label ?? ''}</span>
        </div>
      </div>
      <div
        class={`globe-chip dst ${state === 'connected' ? 'live' : ''} ${destPreview ? 'preview' : ''}`}
        ref={dstChipRef}
        style="opacity:0"
      >
        <CountryFlag code={dest?.cc} width={18} height={13} />
        <div class="globe-chip-col">
          <span class="globe-chip-k">{state === 'connected' ? 'VPN Exit' : 'Selected'}</span>
          <span class="globe-chip-v">{dest?.label ?? ''}</span>
        </div>
      </div>
    </div>
  );
}
