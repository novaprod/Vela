// A controller in real 3D, for the films. Every piece is described as a solid
// (how far a point is from its skin), turned once into triangles and then lit
// like an object on a table. No model files and no library.
type Solid = (x: number, y: number, z: number) => number;

const { abs, max, min, hypot, sin, cos, sqrt } = Math;
const smin = (a: number, b: number, k: number) => { const h = max(k - abs(a - b), 0) / k; return min(a, b) - h * h * k * 0.25; };
const smax = (a: number, b: number, k: number) => -smin(-a, -b, k);
/** A box with round edges, half sizes `a b c`. */
const box = (x: number, y: number, z: number, a: number, b: number, c: number, r: number) => {
  const u = abs(x) - a + r, v = abs(y) - b + r, w = abs(z) - c + r;
  return hypot(max(u, 0), max(v, 0), max(w, 0)) + min(max(u, v, w), 0) - r;
};
const disc = (x: number, y: number, z: number, radius: number, half: number, r: number) => {
  const u = hypot(x, y) - radius + r, w = abs(z) - half + r;
  return hypot(max(u, 0), max(w, 0)) + min(max(u, w), 0) - r;
};
/** A drawn outline as a distance: negative inside. Same units as the controller test. */
const SCALE = 150;
const px = (x: number) => (x - 320) / SCALE, py = (y: number) => (235 - y) / SCALE;
function outline(d: string, mirror = false): (x: number, y: number) => number {
  const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  path.setAttribute('d', d);
  const long = path.getTotalLength(), N = 260;
  const p = Array.from({ length: N }, (_, i) => path.getPointAtLength((long * i) / N)).map((q) => [px(q.x), py(q.y)]);
  const xs = p.map((q) => q[0]), ys = p.map((q) => q[1]);
  const pad = 0.4, step = 0.02, x0 = min(...xs) - pad, y0 = min(...ys) - pad;
  const w = Math.ceil((max(...xs) + pad - x0) / step) + 1, h = Math.ceil((max(...ys) + pad - y0) / step) + 1;
  let grid = new Float32Array(w * h);
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
    const x = x0 + i * step, y = y0 + j * step;
    let best = 1e9, inside = false;
    for (let k = 0, l = N - 1; k < N; l = k++) {
      const [ax, ay] = p[k], [bx, by] = p[l], ex = bx - ax, ey = by - ay;
      const t = max(0, min(1, ((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey || 1)));
      best = min(best, (x - ax - ex * t) ** 2 + (y - ay - ey * t) ** 2);
      if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) inside = !inside;
    }
    grid[j * w + i] = inside ? -sqrt(best) : sqrt(best);
  }
  // Softened a little, so no crease runs down the middle of the grips.
  for (let n = 0; n < 5; n++) {
    const soft = grid.slice();
    for (let j = 1; j < h - 1; j++) for (let i = 1; i < w - 1; i++) { const c = j * w + i; soft[c] = (grid[c] * 4 + grid[c - 1] + grid[c + 1] + grid[c - w] + grid[c + w]) / 8; }
    grid = soft;
  }
  return (x, y) => {
    const u = max(0, min(w - 1.001, ((mirror ? -x : x) - x0) / step)), v = max(0, min(h - 1.001, (y - y0) / step));
    const i = u | 0, j = v | 0, a = u - i, b = v - j, c = j * w + i;
    return (grid[c] * (1 - a) + grid[c + 1] * a) * (1 - b) + (grid[c + w] * (1 - a) + grid[c + w + 1] * a) * b;
  };
}
/** An outline given thickness: flat in the middle, round towards the edge. */
const pillow = (d: number, z: number, edge: number, half: number, power: number) =>
  ((max(0, 1 + d / edge) ** power + (abs(z) / half) ** power) ** (1 / power) - 1) * min(edge, half);
const ease = (a: number, b: number, v: number) => { const t = max(0, min(1, (v - a) / (b - a))); return t * t * (3 - 2 * t); };

const LEFT = [px(186), py(172)], RIGHT = [px(388), py(238)], CROSS = [px(252), py(238)], FACES = [px(454), py(172)];
const SHAPE = outline('M194 98C154 98 122 116 106 160C86 216 64 292 70 336C74 370 104 382 130 364C158 344 172 314 204 300C230 290 262 290 320 290C378 290 410 290 436 300C468 314 482 344 510 364C536 382 566 370 570 336C576 292 554 216 534 160C518 116 486 98 446 98C426 98 416 106 398 106H242C224 106 214 98 194 98Z');
const BUMPER = 'M116 146C124 110 150 87 192 87H242C258 87 266 95 268 110V146Z', TRIGGER = 'M142 126C140 98 152 74 176 66C194 60 214 61 228 68C243 76 247 98 246 126Z';
/** The grips fall away from the face, and are fuller behind. */
const fall = (y: number) => 0.42 * ease(0.1, -1.05, y);
const body: Solid = (x, y, z) => {
  const flat = SHAPE(x, y), grip = ease(-0.1, -0.7, y), w = z + fall(y) + 0.06 * x * x * 0.4;
  let d = w > 0 ? pillow(flat, w, 0.34, 0.27, 2.5) : pillow(flat, w, 0.34, 0.27 + 0.15 * grip, 2.1);
  for (const [cx, cy] of [LEFT, RIGHT]) {
    const r = hypot(x - cx, y - cy);
    d = smax(d, -max(r - 0.245 - max(0, z - 0.1) * 0.12, 0.03 - z), 0.012);
  }
  const c = hypot(x - CROSS[0], y - CROSS[1]);
  d = smax(d, -max(c - 0.262, 0.185 - z), 0.014);
  // Where the front half meets the back one.
  return smax(d, 0.011 - hypot(d, (w + 0.02) * 0.8), 0.008);
};
const cap: Solid = (x, y, z) => {
  const r = hypot(x, y), grip = 0.0035 * cos(Math.atan2(y, x) * 44) * ease(0.17, 0.195, r);
  const top = smax(disc(x, y, z - 0.42, 0.2 + grip, 0.045, 0.022), 0.62 - hypot(x, y, z - 1.055), 0.012);
  return min(smin(top, disc(x, y, z - 0.25, 0.1 + 0.05 * ease(0.3, 0.4, z), 0.15, 0.02), 0.03), hypot(r, z + 0.0) - 0.2);
};
const ring: Solid = (x, y, z) => hypot(hypot(x, y) - 0.262, (z - 0.246) * 0.7) - 0.017;
const cross: Solid = (x, y, z) => {
  const plus = smin(box(x, y, z - 0.27, 0.222, 0.074, 0.07, 0.022), box(x, y, z - 0.27, 0.074, 0.222, 0.07, 0.022), 0.025);
  return smax(plus, 0.62 - hypot(x, y, z - 0.945), 0.012);
};
const button: Solid = (x, y, z) => smax(disc(x, y, z - 0.25, 0.1, 0.09, 0.022), hypot(x, y, z + 0.16) - 0.49, 0.02);
const small: Solid = (x, y, z) => disc(x, y, z - 0.255, 0.056, 0.032, 0.018);
const home: Solid = (x, y, z) => smax(disc(x, y, z - 0.23, 0.098, 0.05, 0.02), hypot(x, y, z + 0.4) - 0.675, 0.015);
const bumper = (side: number): Solid => { const o = outline(BUMPER, side > 0); return (x, y, z) => pillow(o(x, y), z + 0.05 + 0.05 * x * x, 0.09, 0.17, 2.8); };
const trigger = (side: number): Solid => { const o = outline(TRIGGER, side > 0); return (x, y, z) => pillow(o(x, y), z + 0.4 - 0.1 * ease(0.8, 1.2, y), 0.15, 0.2, 2.3); };
const BUMPERS = [bumper(-1), bumper(1)], PULLS = [trigger(-1), trigger(1)];

/** Finds the skin of a solid on a grid and returns position, normal, shade ×7 and triangles. */
function skin(f: Solid, lo: number[], hi: number[], step: number, shade: (x: number, y: number, z: number, n: number[]) => number) {
  const [nx, ny, nz] = lo.map((v, i) => Math.ceil((hi[i] - v) / step) + 1);
  const field = new Float32Array(nx * ny * nz);
  const at = (i: number, j: number, k: number) => i + nx * (j + ny * k);
  for (let k = 0; k < nz; k++) for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) field[at(i, j, k)] = f(lo[0] + i * step, lo[1] + j * step, lo[2] + k * step);
  const points: number[] = [], faces: number[] = [];
  const mine = new Int32Array(field.length).fill(-1);
  const corners = [0, 1, 2, 3, 4, 5, 6, 7].map((c) => [c & 1, (c >> 1) & 1, c >> 2]);
  const edges = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
  for (let k = 0; k < nz - 1; k++) for (let j = 0; j < ny - 1; j++) for (let i = 0; i < nx - 1; i++) {
    const v = corners.map(([a, b, c]) => field[at(i + a, j + b, k + c)]);
    if (v.every((n) => n < 0) || v.every((n) => n >= 0)) continue;
    let px = 0, py = 0, pz = 0, n = 0;
    for (const [a, b] of edges) {
      if (v[a] < 0 === v[b] < 0) continue;
      const t = v[a] / (v[a] - v[b]), p = corners[a], q = corners[b];
      px += p[0] + (q[0] - p[0]) * t; py += p[1] + (q[1] - p[1]) * t; pz += p[2] + (q[2] - p[2]) * t; n++;
    }
    let x = lo[0] + (i + px / n) * step, y = lo[1] + (j + py / n) * step, z = lo[2] + (k + pz / n) * step;
    const e = step * 0.35;
    const slope = () => { const g = [f(x + e, y, z) - f(x - e, y, z), f(x, y + e, z) - f(x, y - e, z), f(x, y, z + e) - f(x, y, z - e)], l = hypot(g[0], g[1], g[2]) || 1; return g.map((c) => c / l); };
    // One step back onto the true skin: no stairs left by the grid.
    let g = slope();
    const off = max(-step, min(step, f(x, y, z)));
    x -= g[0] * off; y -= g[1] * off; z -= g[2] * off;
    g = slope();
    mine[at(i, j, k)] = points.length / 7;
    points.push(x, y, z, g[0], g[1], g[2], shade(x, y, z, g));
  }
  const quad = (a: number, b: number, c: number, d: number, flip: boolean) => { if (min(a, b, c, d) >= 0) faces.push(...(flip ? [a, c, b, a, d, c] : [a, b, c, a, c, d])); };
  for (let k = 1; k < nz - 1; k++) for (let j = 1; j < ny - 1; j++) for (let i = 1; i < nx - 1; i++) {
    const here = field[at(i, j, k)] < 0;
    if (here !== field[at(i + 1, j, k)] < 0) quad(mine[at(i, j - 1, k - 1)], mine[at(i, j, k - 1)], mine[at(i, j, k)], mine[at(i, j - 1, k)], !here);
    if (here !== field[at(i, j + 1, k)] < 0) quad(mine[at(i - 1, j, k - 1)], mine[at(i - 1, j, k)], mine[at(i, j, k)], mine[at(i, j, k - 1)], !here);
    if (here !== field[at(i, j, k + 1)] < 0) quad(mine[at(i - 1, j - 1, k)], mine[at(i, j - 1, k)], mine[at(i, j, k)], mine[at(i - 1, j, k)], !here);
  }
  return { points: new Float32Array(points), faces: new Uint32Array(faces) };
}

type Matrix = number[];
const by = (a: Matrix, b: Matrix) => { const o = Array(16).fill(0); for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) o[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k]; return o; };
const go = (x: number, y: number, z: number): Matrix => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1];
const pitch = (a: number): Matrix => [1, 0, 0, 0, 0, cos(a), sin(a), 0, 0, -sin(a), cos(a), 0, 0, 0, 0, 1];
const yaw = (a: number): Matrix => [cos(a), 0, -sin(a), 0, 0, 1, 0, 0, sin(a), 0, cos(a), 0, 0, 0, 0, 1];
const roll = (a: number): Matrix => [cos(a), sin(a), 0, 0, -sin(a), cos(a), 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

const VERTEX = `attribute vec3 p; attribute vec3 n; attribute float s; uniform mat4 view, model; varying vec3 vp, vn, vl; varying float vs;
void main() { vec4 w = model * vec4(p, 1.); vp = w.xyz; vn = mat3(model) * n; vl = p; vs = s; gl_Position = view * w; }`;
const FRAGMENT = `precision highp float; varying vec3 vp, vn, vl; varying float vs;
uniform vec3 eye, colour, glow; uniform float rough, letter, grain; uniform sampler2D letters;
// The studio: a big soft light above, a warm strip on the right, a cold one on the left.
vec3 room(vec3 d, float r) {
  float e = mix(.03, .6, r);
  vec3 c = mix(vec3(.02, .024, .03), vec3(.17, .19, .22), smoothstep(-.7, 1., d.y));
  float box = smoothstep(.45 - e, .5 + e, d.y) * smoothstep(.93 + e, .88 - e, d.y) * smoothstep(.62 + e, .55 - e, abs(d.x)) * smoothstep(-.3 - e, .1 + e, d.z);
  c += vec3(2.55) * box * (1. - .62 * r);
  c += vec3(1.45) * smoothstep(.76 - e, .86 + e, d.x) * (1. - .6 * r);
  c += vec3(.5, .85, 1.5) * smoothstep(.76 - e, .86 + e, -d.x) * (1. - .6 * r);
  return c;
}
void main() {
  vec3 n = normalize(vn), v = normalize(eye - vp), r = reflect(-v, n);
  vec3 base = colour;
  // The grips are textured: tiny dots, only felt where the light grazes them.
  if (grain > 0.) {
    float hold = smoothstep(-.05, -.35, vl.y) * smoothstep(.62, .85, abs(vl.x));
    vec2 q = fract(vl.xy * 34. + vec2(0., .0)) - .5;
    n = normalize(n + vec3(q * smoothstep(.42, .15, length(q)) * .55 * hold, 0.));
    r = reflect(-v, n);
    base *= 1. - .10 * hold;
  }
  if (letter >= 0.) {
    vec2 u = vl.xy / .17 + .5;
    if (vl.z > .3 && u.x > 0. && u.x < 1. && u.y > 0. && u.y < 1.) {
      vec4 ink = texture2D(letters, vec2((u.x + letter) / 4., u.y));
      base = mix(base, pow(ink.rgb, vec3(2.2)), ink.a);
    }
  }
  float shade = vs;
  vec3 key = normalize(vec3(-.35, .85, .75));
  float lit = max(dot(n, key), 0.);
  vec3 c = base * (room(n, 1.) * .95 + vec3(1.1) * lit) * shade;
  float f = mix(.04, .055, 1. - rough) + (1. - rough * .75) * .5 * pow(1. - max(dot(n, v), 0.), 5.);
  c += room(r, rough) * f * shade * 1.6;
  vec3 h = normalize(key + v);
  c += vec3(1.) * pow(max(dot(n, h), 0.), mix(220., 14., rough)) * mix(.55, .10, rough) * shade;
  c += glow;
  c = c / (1. + c * .28);
  gl_FragColor = vec4(pow(c, vec3(1. / 2.2)), 1.);
}`;

const DARK = [0.02, 0.022, 0.026], SHELL = [0.79, 0.83, 0.9], METAL = [0.32, 0.33, 0.35];
interface Piece { solid: Solid; lo: number[]; hi: number[]; step: number; colour: number[]; rough: number; at?: number[]; letter?: number; keys: string[]; grain?: number; move?: (down: Record<string, number>) => Matrix }

const around = (r: number, z: [number, number]) => ({ lo: [-r, -r, z[0]], hi: [r, r, z[1]] });
const lean = (d: Record<string, number>, how: number) => by(pitch(((d.down ?? 0) - (d.up ?? 0)) * how), yaw(((d.right ?? 0) - (d.left ?? 0)) * how));
const faceAt: Record<string, number[]> = { a: [0, -0.205], b: [0.205, 0], x: [-0.205, 0], y: [0, 0.205] };
const PIECES: Piece[] = [
  { solid: body, lo: [-1.78, -1.05, -0.9], hi: [1.78, 1.0, 0.34], step: 0.0155, colour: SHELL, rough: 0.5, grain: 1, keys: [] },
  ...[0, 1].flatMap((i): Piece[] => {
    const span = (a: number, b: number) => (i ? [a, b] : [-b, -a]);
    const [x0, x1] = span(0.28, 1.46), [t0, t1] = span(0.4, 1.3), key = i ? 'r' : 'l';
    return [
      { solid: BUMPERS[i], lo: [x0, 0.55, -0.4], hi: [x1, 1.12, 0.22], step: 0.016, colour: DARK, rough: 0.22, keys: [key + '1'], move: (d) => go(0, -0.03 * (d[key + '1'] ?? 0), 0) },
      { solid: PULLS[i], lo: [t0, 0.7, -0.72], hi: [t1, 1.4, 0.02], step: 0.018, colour: DARK, rough: 0.42, keys: [key + '2'], move: (d) => go(0, -0.1 * (d[key + '2'] ?? 0), 0.02) },
    ];
  }),
  ...[LEFT, RIGHT].flatMap((at, i): Piece[] => [
    { solid: cap, ...around(0.225, [0.04, 0.5]), step: 0.0095, colour: DARK, rough: 0.72, at, keys: [], move: (d) => (i ? go(0, 0, 0) : lean(d, 0.3)) },
    { solid: ring, ...around(0.295, [0.2, 0.29]), step: 0.0095, colour: METAL, rough: 0.12, at, keys: [] },
  ]),
  { solid: ring, ...around(0.295, [0.2, 0.29]), step: 0.0095, colour: METAL, rough: 0.12, at: CROSS, keys: [] },
  { solid: (x, y, z) => disc(x, y, z - 0.16, 0.265, 0.04, 0.01), ...around(0.29, [0.1, 0.23]), step: 0.0105, colour: DARK, rough: 0.3, at: CROSS, keys: [] },
  { solid: cross, ...around(0.25, [0.17, 0.37]), step: 0.0105, colour: DARK, rough: 0.35, at: CROSS, keys: [] },
  ...['a', 'b', 'x', 'y'].map((k, i): Piece => ({ solid: button, ...around(0.125, [0.14, 0.36]), step: 0.0085, colour: DARK, rough: 0.1, letter: i, at: [FACES[0] + faceAt[k][0], FACES[1] + faceAt[k][1]], keys: [k], move: (d) => go(0, 0, -0.032 * (d[k] ?? 0)) })),
  ...[-1, 1].map((s): Piece => ({ solid: small, ...around(0.075, [0.2, 0.31]), step: 0.0085, colour: DARK, rough: 0.25, at: [s * 0.24, 0.5], keys: [s < 0 ? 'view' : 'menu'], move: (d) => go(0, 0, -0.02 * (d[s < 0 ? 'view' : 'menu'] ?? 0)) })),
  { solid: home, ...around(0.12, [0.16, 0.3]), step: 0.0085, colour: METAL, rough: 0.16, at: [0, 0.665], keys: ['guide'], move: (d) => go(0, 0, -0.02 * (d.guide ?? 0)) },
];

/** How open the air is around a point: corners and wells get darker. */
function open(x: number, y: number, z: number, n: number[]): number {
  let shut = 0;
  for (let i = 1, w = 1; i <= 5; i++, w *= 0.72) {
    const h = i * 0.045, a = x + n[0] * h, b = y + n[1] * h, c = z + n[2] * h;
    let d = body(a, b, c);
    for (const at of [LEFT, RIGHT]) d = min(d, cap(a - at[0], b - at[1], c));
    d = min(d, cross(a - CROSS[0], b - CROSS[1], c), BUMPERS[a < 0 ? 0 : 1](a, b, c));
    for (const k in faceAt) d = min(d, button(a - FACES[0] - faceAt[k][0], b - FACES[1] - faceAt[k][1], c));
    shut += w * max(0, h - d);
  }
  return max(0.12, 1 - shut * 2.6);
}
type Mesh = ReturnType<typeof skin>;
let meshes: Mesh[] | undefined;

export interface Hold { yaw: number; pitch: number; roll: number }
/** Draws on `canvas` until stopped. `now` tells which button is down and how the pad is held. */
export function drawPad(canvas: HTMLCanvasElement, now: () => { lit: string; hold: Hold }): () => void {
  const gl = canvas.getContext('webgl', { antialias: true, alpha: true, premultipliedAlpha: false });
  if (!gl || !gl.getExtension('OES_element_index_uint')) return () => {};
  meshes ??= PIECES.map((p) => { const [ax, ay] = p.at ?? [0, 0]; return skin(p.solid, p.lo, p.hi, p.step, (x, y, z, n) => open(x + ax, y + ay, z, n)); });
  const program = gl.createProgram()!;
  for (const [kind, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, FRAGMENT]] as const) {
    const shader = gl.createShader(kind)!;
    gl.shaderSource(shader, text);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(shader));
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  gl.useProgram(program);
  const where = (name: string) => gl.getUniformLocation(program, name);
  const at = Object.fromEntries(['view', 'model', 'eye', 'colour', 'glow', 'rough', 'letter', 'grain'].map((n) => [n, where(n)]));
  const made = meshes.map((m) => {
    const points = gl.createBuffer()!, faces = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, points);
    gl.bufferData(gl.ARRAY_BUFFER, m.points, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, faces);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, m.faces, gl.STATIC_DRAW);
    return { points, faces, count: m.faces.length };
  });
  // The four letters, side by side.
  const sheet = Object.assign(document.createElement('canvas'), { width: 1024, height: 256 });
  const pen = sheet.getContext('2d')!;
  pen.font = "800 170px 'Figtree Variable', sans-serif";
  pen.textAlign = 'center';
  pen.textBaseline = 'middle';
  [...'ABXY'].forEach((l, i) => {
    pen.fillStyle = ['#39ed63', '#ff303e', '#278bff', '#ffdf12'][i];
    pen.fillText(l, 128 + i * 256, 140);
  });
  gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
  gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, sheet);
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.enable(gl.DEPTH_TEST);
  const names = ['p', 'n', 's'].map((n) => gl.getAttribLocation(program, n));
  names.forEach((n) => gl.enableVertexAttribArray(n));

  const down: Record<string, number> = {};
  const directions = ['left', 'right', 'up', 'down'];
  const speed: Record<string, number> = {};
  const side = (k: string) => directions.includes(k) || k.startsWith('l') || k === 'view' ? -1 : k === 'guide' ? 0 : 1;
  let id = 0, last = performance.now();
  const draw = (time: number) => {
    id = requestAnimationFrame(draw);
    const dt = min(0.05, (time - last) / 1000);
    last = time;
    const { lit, hold } = now();
    let tilt = 0;
    for (const k of new Set([...Object.keys(down), lit])) {
      if (!k) continue;
      const target = k === lit ? 1 : 0;
      const offset = (down[k] ?? 0) - target;
      if (directions.includes(k)) {
        // Damped spring, independent of frame rate.
        const v = speed[k] ?? 0, c = cos(17 * dt), s = sin(17 * dt) / 17, decay = Math.exp(-21 * dt);
        down[k] = target + decay * (offset * c + (v + 21 * offset) * s);
        speed[k] = decay * (v * c - (21 * v + 730 * offset) * s);
      } else down[k] = target + offset * Math.exp(-dt * (target ? 30 : 20));
      tilt += side(k) * down[k];
    }
    const width = Math.round(canvas.clientWidth * min(devicePixelRatio * 1.5, 2)), height = Math.round(canvas.clientHeight * min(devicePixelRatio * 1.5, 2));
    if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
    gl.viewport(0, 0, width, height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    const far = 9.4, focus = 1 / Math.tan(0.195), t = time / 1000;
    const lens: Matrix = [focus * (height / width), 0, 0, 0, 0, focus, 0, 0, 0, 0, -1.6, -1, 0, 0, -10, 0];
    gl.uniformMatrix4fv(at.view, false, by(lens, go(0, 0, -far)));
    gl.uniform3f(at.eye, 0, 0, far);
    // Hands are never quite still.
    const whole = [
      go(0, 0.02 + 0.008 * sin(t * 1.3), 0),
      roll(hold.roll + 0.004 * sin(t * 0.9) - 0.012 * max(-1, min(1, tilt))),
      pitch(hold.pitch + 0.01 * sin(t * 1.1) - 0.008 * (down.guide ?? 0)),
      yaw(hold.yaw + 0.016 * sin(t * 0.7)),
    ].reduce(by);
    PIECES.forEach((piece, i) => {
      const [x, y] = piece.at ?? [0, 0];
      const model = by(by(whole, go(x, y, 0)), piece.move?.(down) ?? go(0, 0, 0));
      const on = max(0, ...piece.keys.map((k) => down[k] ?? 0));
      gl.uniformMatrix4fv(at.model, false, model);
      gl.uniform3fv(at.colour, piece.colour);
      gl.uniform3f(at.glow, 0.055 * on, 0.055 * on, 0.055 * on);
      gl.uniform1f(at.rough, piece.rough);
      gl.uniform1f(at.letter, piece.letter ?? -1);
      gl.uniform1f(at.grain, piece.grain ?? 0);
      gl.bindBuffer(gl.ARRAY_BUFFER, made[i].points);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, made[i].faces);
      [3, 3, 1].forEach((n, a) => gl.vertexAttribPointer(names[a], n, gl.FLOAT, false, 28, [0, 12, 24][a]));
      gl.drawElements(gl.TRIANGLES, made[i].count, gl.UNSIGNED_INT, 0);
    });
  };
  draw(last);
  return () => {
    cancelAnimationFrame(id);
    gl.getExtension('WEBGL_lose_context')?.loseContext();
  };
}
