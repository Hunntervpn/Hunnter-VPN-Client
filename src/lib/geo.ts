/**
 * Geographic helpers for the 3D globe: great-circle math + country centroids.
 * Centroids are ONLY used to preview the (inactive) route toward a selected server's
 * detected endpoint country while disconnected. Once connected, the real exit
 * coordinates reported by the IP-geolocation provider are always used.
 */

export type LatLon = [number, number]; // [lat, lon] in degrees

const RAW_CENTROIDS =
  'AF:33.9,67.7;AL:41.2,20.2;DZ:28.0,1.7;AD:42.5,1.6;AO:-11.2,17.9;AR:-38.4,-63.6;AM:40.1,45.0;AU:-25.3,133.8;' +
  'AT:47.5,14.6;AZ:40.1,47.6;BH:26.0,50.6;BD:23.7,90.4;BY:53.7,27.9;BE:50.5,4.5;BO:-16.3,-63.6;BA:43.9,17.7;' +
  'BR:-14.2,-51.9;BG:42.7,25.5;KH:12.6,104.9;CM:7.4,12.4;CA:56.1,-106.3;CL:-35.7,-71.5;CN:35.9,104.2;CO:4.6,-74.3;' +
  'CR:9.7,-83.8;HR:45.1,15.2;CU:21.5,-77.8;CY:35.1,33.4;CZ:49.8,15.5;DK:56.3,9.5;DO:18.7,-70.2;EC:-1.8,-78.2;' +
  'EG:26.8,30.8;SV:13.8,-88.9;EE:58.6,25.0;ET:9.1,40.5;FI:61.9,25.7;FR:46.2,2.2;GE:42.3,43.4;DE:51.2,10.5;' +
  'GH:7.9,-1.0;GR:39.1,21.8;GT:15.8,-90.2;HK:22.3,114.2;HU:47.2,19.5;IS:64.96,-19.0;IN:20.6,78.96;ID:-0.8,113.9;' +
  'IR:32.4,53.7;IQ:33.2,43.7;IE:53.4,-8.2;IL:31.0,34.9;IT:41.9,12.6;JM:18.1,-77.3;JP:36.2,138.3;JO:30.6,36.2;' +
  'KZ:48.0,66.9;KE:-0.02,37.9;KR:35.9,127.8;KW:29.3,47.5;KG:41.2,74.8;LA:19.9,102.5;LV:56.9,24.6;LB:33.9,35.9;' +
  'LY:26.3,17.2;LI:47.2,9.6;LT:55.2,23.9;LU:49.8,6.1;MO:22.2,113.5;MK:41.6,21.7;MY:4.2,102.0;MV:3.2,73.2;' +
  'MT:35.9,14.4;MX:23.6,-102.6;MD:47.4,28.4;MC:43.7,7.4;MN:46.9,103.8;ME:42.7,19.4;MA:31.8,-7.1;MM:21.9,95.96;' +
  'NP:28.4,84.1;NL:52.1,5.3;NZ:-40.9,174.9;NG:9.1,8.7;NO:60.5,8.5;OM:21.5,55.9;PK:30.4,69.3;PA:8.5,-80.8;' +
  'PY:-23.4,-58.4;PE:-9.2,-75.0;PH:12.9,121.8;PL:51.9,19.1;PT:39.4,-8.2;PR:18.2,-66.6;QA:25.4,51.2;RO:45.9,24.97;' +
  'RU:61.5,105.3;SA:23.9,45.1;RS:44.0,21.0;SC:-4.7,55.5;SG:1.35,103.8;SK:48.7,19.7;SI:46.2,14.99;ZA:-30.6,22.9;' +
  'ES:40.5,-3.7;LK:7.9,80.8;SE:60.1,18.6;CH:46.8,8.2;SY:34.8,39.0;TW:23.7,121.0;TJ:38.9,71.3;TZ:-6.4,34.9;' +
  'TH:15.9,100.99;TN:33.9,9.5;TR:38.96,35.2;TM:38.97,59.6;UA:48.4,31.2;AE:23.4,53.8;GB:55.4,-3.4;US:37.1,-95.7;' +
  'UY:-32.5,-55.8;UZ:41.4,64.6;VE:6.4,-66.6;VN:14.1,108.3;YE:15.6,48.5';

const CENTROIDS: Record<string, LatLon> = {};
for (const part of RAW_CENTROIDS.split(';')) {
  const [cc, coords] = part.split(':');
  if (!cc || !coords) continue;
  const [la, lo] = coords.split(',').map(Number);
  CENTROIDS[cc] = [la, lo];
}

export function countryCentroid(code: string | null | undefined): LatLon | null {
  if (!code) return null;
  const cc = code.trim().toUpperCase();
  return CENTROIDS[cc === 'UK' ? 'GB' : cc] ?? null;
}

const D2R = Math.PI / 180;
const R2D = 180 / Math.PI;

export function toVec(p: LatLon): [number, number, number] {
  const la = p[0] * D2R;
  const lo = p[1] * D2R;
  return [Math.cos(la) * Math.cos(lo), Math.cos(la) * Math.sin(lo), Math.sin(la)];
}

export function fromVec(v: [number, number, number]): LatLon {
  const n = Math.hypot(v[0], v[1], v[2]) || 1;
  return [Math.asin(v[2] / n) * R2D, Math.atan2(v[1], v[0]) * R2D];
}

/** Central angle between two points (radians). */
export function angularDistance(a: LatLon, b: LatLon): number {
  const va = toVec(a);
  const vb = toVec(b);
  const dot = Math.max(-1, Math.min(1, va[0] * vb[0] + va[1] * vb[1] + va[2] * vb[2]));
  return Math.acos(dot);
}

/** Spherical interpolation along the great circle from a to b (t in 0..1). */
export function slerp(a: LatLon, b: LatLon, t: number): LatLon {
  const va = toVec(a);
  const vb = toVec(b);
  const omega = angularDistance(a, b);
  if (omega < 1e-6) return a;
  const s = Math.sin(omega);
  const k1 = Math.sin((1 - t) * omega) / s;
  const k2 = Math.sin(t * omega) / s;
  return fromVec([
    va[0] * k1 + vb[0] * k2,
    va[1] * k1 + vb[1] * k2,
    va[2] * k1 + vb[2] * k2,
  ]);
}

export function midpoint(a: LatLon, b: LatLon): LatLon {
  return slerp(a, b, 0.5);
}

export function normalizeLon(lon: number): number {
  let l = ((lon + 180) % 360 + 360) % 360 - 180;
  if (l === -180) l = 180;
  return l;
}

/** Shortest signed angular difference b - a in degrees (-180..180]. */
export function lonDelta(a: number, b: number): number {
  return normalizeLon(b - a);
}

export function isValidLatLon(lat: number | null | undefined, lon: number | null | undefined): boolean {
  return (
    typeof lat === 'number' &&
    typeof lon === 'number' &&
    Number.isFinite(lat) &&
    Number.isFinite(lon) &&
    Math.abs(lat) <= 90 &&
    Math.abs(lon) <= 180 &&
    !(lat === 0 && lon === 0)
  );
}
