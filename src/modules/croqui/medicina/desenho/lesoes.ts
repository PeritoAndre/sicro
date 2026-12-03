/* eslint-disable @typescript-eslint/no-explicit-any */
/**
 * Lesões do croqui de Medicina Legal: desenho vetorial paramétrico (SVG puro), porte do protótipo aprovado.
 * Cada função recebe os parâmetros e devolve o texto de um <g> já posicionado (translate + rotate).
 * Unidades em px da vista. Comuns: x, y, rot (graus), uid (id único p/ gradientes), seed.
 * Morfologia: França (Medicina Legal, 11ª ed.), Croce & Croce Jr. e POP 7.02 SENASP; espectro de Legrand du Saulle.
 */

type Pt = [number, number];
type LP = Record<string, any>;

// ---------- utilitários
const f = (n: number): string => (Math.round(n * 100) / 100).toString();
function rng(seed: number): () => number {
  let a = (seed >>> 0) || 1;
  return function () {
    a |= 0; a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
// Catmull-Rom fechado -> Bézier cúbicas
function suave(pts: Pt[], fechado = true, k = 1): string {
  const n = pts.length;
  if (n < 3) return "";
  const P = (i: number): Pt => pts[fechado ? (i + n) % n : Math.max(0, Math.min(n - 1, i))]!;
  let d = `M${f(pts[0]![0])} ${f(pts[0]![1])}`;
  const lim = fechado ? n : n - 1;
  for (let i = 0; i < lim; i++) {
    const p0 = P(i - 1), p1 = P(i), p2 = P(i + 1), p3 = P(i + 2);
    const c1: Pt = [p1[0] + ((p2[0] - p0[0]) / 6) * k, p1[1] + ((p2[1] - p0[1]) / 6) * k];
    const c2: Pt = [p2[0] - ((p3[0] - p1[0]) / 6) * k, p2[1] - ((p3[1] - p1[1]) / 6) * k];
    d += ` C${f(c1[0])} ${f(c1[1])} ${f(c2[0])} ${f(c2[1])} ${f(p2[0])} ${f(p2[1])}`;
  }
  return d + (fechado ? " Z" : "");
}
function bolha(rx: number, ry: number, n: number, jit: number, R: () => number, cx = 0, cy = 0): Pt[] {
  const pts: Pt[] = [];
  const fase = R() * Math.PI * 2;
  for (let i = 0; i < n; i++) {
    const a = fase + (i / n) * Math.PI * 2;
    const j = 1 + (R() * 2 - 1) * jit;
    pts.push([cx + Math.cos(a) * rx * j, cy + Math.sin(a) * ry * j]);
  }
  return pts;
}
const poli = (pts: Pt[]): string => "M" + pts.map((p) => f(p[0]) + " " + f(p[1])).join(" L") + " Z";
const abre = (p: LP): string => `<g transform="translate(${f(p.x)} ${f(p.y)}) rotate(${f(p.rot || 0)})">`;
function dentro(pts: Pt[], x: number, y: number): boolean {
  let ins = false;
  for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
    const [xi, yi] = pts[i]!, [xj, yj] = pts[j]!;
    if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) ins = !ins;
  }
  return ins;
}
function caixa(pts: Pt[]): [number, number, number, number] {
  let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9;
  for (const [x, y] of pts) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); }
  return [x0, y0, x1, y1];
}
// contorno de área: mão livre (p.pts, coords locais) ou elipse irregular (rx, ry)
function contornoArea(p: LP, R: () => number): Pt[] {
  if (p.pts && p.pts.length > 3) return p.pts;
  return bolha(p.rx, p.ry, 14, 0.09, R);
}

// ---------- paleta (contida, de esquema médico-legal)
const C = {
  fundo: "#2a0a08", ferida: "#4a120e", bordaF: "#2b0907", lab: "#9a3b2e",
  orla: "#a8563b", orlaEsc: "#8a3a27", enxugo: "#2b211d", fuligem: "#2e2c2b", grao: "#1a1918",
  escor: "#c9785b", estria: "#9c3f27", crosta: "#6e2116",
};
const ESPECTRO = [
  { id: "vermelha", nome: "vermelha", cor: "#b2352c", escura: "#7d1f19", tempo: "1º dia" },
  { id: "violacea", nome: "violácea", cor: "#6e3473", escura: "#47204c", tempo: "2º ao 3º dia" },
  { id: "azulada", nome: "azulada", cor: "#36518f", escura: "#22355f", tempo: "4º ao 6º dia" },
  { id: "esverdeada", nome: "esverdeada", cor: "#6c8c43", escura: "#46602a", tempo: "7º ao 10º dia" },
  { id: "amarelada", nome: "amarelada", cor: "#c6a13d", escura: "#8c6f22", tempo: "por volta do 12º dia" },
];
const espectro = (id: unknown) => ESPECTRO.find((e) => e.id === id) || ESPECTRO[1]!;

// ---------- 1. Orifício de entrada de PAF
// Orla de contusão e escoriação (excêntrica no tiro oblíquo, mais larga do lado de onde veio o projétil),
// orla de enxugo; a curta distância, zona de tatuagem (grãos incrustados) e de esfumaçamento (fuligem);
// encostado: câmara de mina (bordas estreladas) e sinal de Puppe-Werkgaertner (impressão da boca do cano).
function faf_entrada(p: LP): string {
  const R = rng(p.seed || 7), u = p.uid || "l";
  const d = p.d, r = d / 2, o = p.orla != null ? p.orla : d * 0.3, q = p.obliq || 0;
  const Rt = p.raio_tat || d * 3.4;
  let s = abre(p) + "<defs>";
  s += `<radialGradient id="${u}-fu"><stop offset="0" stop-color="${C.fuligem}" stop-opacity=".62"/><stop offset=".55" stop-color="${C.fuligem}" stop-opacity=".3"/><stop offset="1" stop-color="${C.fuligem}" stop-opacity="0"/></radialGradient>`;
  s += `<radialGradient id="${u}-or"><stop offset=".55" stop-color="${C.orlaEsc}"/><stop offset="1" stop-color="${C.orla}"/></radialGradient>`;
  s += `<radialGradient id="${u}-fd" cx=".45" cy=".42"><stop offset="0" stop-color="#120403"/><stop offset="1" stop-color="${C.ferida}"/></radialGradient>`;
  s += `<filter id="${u}-bl" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${f(Math.max(0.6, d * 0.25))}"/></filter></defs>`;
  if (p.esfumacamento && !p.encostado) {
    const re = Rt * 0.82;
    s += `<ellipse cx="${f(-q * re * 0.28)}" cy="0" rx="${f(re * (1 + q * 0.25))}" ry="${f(re)}" fill="url(#${u}-fu)" filter="url(#${u}-bl)"/>`;
  }
  if (p.tatuagem && !p.encostado) {
    const n = Math.round(80 + (Rt / d) * 30);
    s += `<g fill="${C.grao}">`;
    for (let i = 0; i < n; i++) {
      const a = R() * Math.PI * 2;
      const rr = r + o * 0.8 + (Rt - r - o) * Math.pow(R(), 1.7);
      const x = Math.cos(a) * rr * (1 + q * 0.3) - q * rr * 0.32, y = Math.sin(a) * rr;
      const g = d * (0.022 + R() * 0.04);
      s += `<ellipse cx="${f(x)}" cy="${f(y)}" rx="${f(g)}" ry="${f(g * (0.6 + R() * 0.4))}" transform="rotate(${f(R() * 180)} ${f(x)} ${f(y)})" opacity="${f(0.65 + R() * 0.35)}"/>`;
    }
    s += "</g>";
  }
  if (p.encostado) {
    // sinal de Puppe-Werkgaertner: impressão (escoriada/equimótica) da boca do cano, incompleta
    const rc = d * 1.7;
    s += `<path d="${suave(bolha(rc * 0.95, rc * 0.85, 11, 0.2, R))}" fill="url(#${u}-fu)" filter="url(#${u}-bl)"/>`;
    s += `<path d="${suave(bolha(rc, rc, 18, 0.025, R))}" fill="none" stroke="#93503c" stroke-width="${f(d * 0.24)}" opacity=".55" stroke-dasharray="${f(rc * 3.6)} ${f(rc * 0.7)} ${f(rc * 1.1)} ${f(rc * 0.9)}"/>`;
    s += `<path d="${suave(bolha(rc + d * 0.09, rc + d * 0.09, 18, 0.02, R))}" fill="none" stroke="#6a3328" stroke-width="${f(Math.max(0.25, d * 0.035))}" opacity=".6" stroke-dasharray="${f(rc * 3.2)} ${f(rc * 1.4)}"/>`;
    // câmara de mina de Hoffmann: bordas lacero-estreladas, enegrecidas pela fuligem
    const pts = estrela(r * 1.2, 3 + Math.floor(R() * 3), [1.0, 1.75], R, 0.72, 0.34);
    s += `<path d="${suave(pts.map(([x, y]) => [x * 1.45, y * 1.45]), true, 0.8)}" fill="${C.fuligem}" opacity=".55" filter="url(#${u}-bl)"/>`;
    s += `<path d="${suave(pts.map(([x, y]) => [x * 1.14, y * 1.14]), true, 0.8)}" fill="#7a3a2b" opacity=".8"/>`;
    s += `<path d="${suave(pts, true, 0.8)}" fill="url(#${u}-fd)" stroke="#1a0a08" stroke-width="${f(Math.max(0.3, d * 0.06))}" stroke-linejoin="round"/>`;
    return s + "</g>";
  }
  // orla de contusão e escoriação (excêntrica)
  s += `<ellipse cx="${f(-q * o * 0.95)}" cy="0" rx="${f(r * (1 + q * 0.3) + o * (1 + q * 0.95))}" ry="${f(r + o * (1 - q * 0.15))}" fill="url(#${u}-or)" opacity=".92"/>`;
  // orla de enxugo
  s += `<ellipse rx="${f(r * (1 + q * 0.3) + d * 0.06)}" ry="${f(r + d * 0.06)}" fill="none" stroke="${C.enxugo}" stroke-width="${f(Math.max(0.3, d * 0.09))}" opacity=".85"/>`;
  // orifício (bordas invertidas)
  s += `<ellipse rx="${f(r * (1 + q * 0.3))}" ry="${f(r)}" fill="url(#${u}-fd)"/>`;
  s += `<ellipse rx="${f(r * (1 + q * 0.3) * 0.52)}" ry="${f(r * 0.52)}" cx="${f(r * 0.08)}" cy="${f(r * 0.06)}" fill="#0b0202" opacity=".55"/>`;
  return s + "</g>";
}

// ---------- 2. Orifício de saída de PAF: irregular (estrelado/em fenda), bordas evertidas, sem orlas
// contorno estrelado irregular: base arredondada + rasgos de comprimento e direção variados
function estrela(r: number, nRasgos: number, compRasgo: [number, number], R: () => number, fb = 0.55, lg = 0.22): Pt[] {
  const base = bolha(1, 1, 10, 0.22, R).map(([x, y]) => Math.hypot(x, y));
  const rasgos: [number, number, number][] = [];
  let a0 = R() * Math.PI * 2;
  for (let i = 0; i < nRasgos; i++) {
    a0 += (Math.PI * 2) / nRasgos * (0.6 + R() * 0.8);
    rasgos.push([a0, r * (compRasgo[0] + R() * (compRasgo[1] - compRasgo[0])), lg + R() * 0.18]);
  }
  const pts: Pt[] = [], N = 48;
  for (let k = 0; k < N; k++) {
    const t = (k / N) * Math.PI * 2;
    const bi = (k / N) * base.length, b0 = base[Math.floor(bi) % base.length]!, b1 = base[(Math.floor(bi) + 1) % base.length]!;
    let rr = r * fb * (b0 + (b1 - b0) * (bi % 1));
    for (const [a, l, larg] of rasgos) {
      let dt = Math.abs(((t - a + Math.PI * 3) % (Math.PI * 2)) - Math.PI);
      if (dt < larg) rr = Math.max(rr, r * fb + (l - r * fb) * Math.pow(1 - dt / larg, 1.8));
    }
    pts.push([Math.cos(t) * rr, Math.sin(t) * rr]);
  }
  return pts;
}
function faf_saida(p: LP): string {
  const R = rng(p.seed || 11), u = p.uid || "l";
  const d = p.d, r = d / 2, ir = p.irreg != null ? p.irreg : 0.6;
  const pts = estrela(r * 0.9, 3 + Math.floor(R() * 2), [0.7, 0.75 + ir * 0.7], R);
  const desloca = (q: Pt[], dd: number): Pt[] => q.map(([x, y]) => { const h = Math.hypot(x, y) || 1; return [x + (x / h) * dd, y + (y / h) * dd]; });
  const lab = desloca(pts, r * (0.42 + R() * 0.08));
  let s = abre(p) + `<defs><radialGradient id="${u}-fd" cx=".5" cy=".5"><stop offset="0" stop-color="#120403"/><stop offset=".7" stop-color="${C.ferida}"/><stop offset="1" stop-color="#6d2219"/></radialGradient></defs>`;
  // lábios evertidos: tecido voltado para fora, sem orla de escoriação
  s += `<path d="${suave(lab, true, 0.8)}" fill="#d29483" opacity=".85"/>`;
  s += `<path d="${suave(desloca(pts, r * 0.2), true, 0.8)}" fill="#b4584a" opacity=".9"/>`;
  s += `<path d="${suave(lab, true, 0.8)}" fill="none" stroke="#a24d40" stroke-width="${f(Math.max(0.25, d * 0.025))}" opacity=".6"/>`;
  s += `<path d="${suave(pts, true, 0.8)}" fill="url(#${u}-fd)" stroke="${C.bordaF}" stroke-width="${f(Math.max(0.3, d * 0.04))}" stroke-linejoin="round"/>`;
  return s + "</g>";
}

// ---------- 3. Ferida incisa: fusiforme, mais profunda no início, cauda de escoriação no fim (sentido do golpe)
function fuso(L: number, w: number, ini = 0.38): string {
  const a = -L / 2, b = L / 2, m = a + L * ini;
  return `M${f(a)} 0 C${f(a + L * 0.1)} ${f(-w * 0.62)} ${f(m - L * 0.12)} ${f(-w)} ${f(m)} ${f(-w)}` +
    ` C${f(m + L * 0.22)} ${f(-w)} ${f(b - L * 0.14)} ${f(-w * 0.32)} ${f(b)} 0` +
    ` C${f(b - L * 0.14)} ${f(w * 0.32)} ${f(m + L * 0.22)} ${f(w)} ${f(m)} ${f(w)}` +
    ` C${f(m - L * 0.12)} ${f(w)} ${f(a + L * 0.1)} ${f(w * 0.62)} ${f(a)} 0 Z`;
}
function corteInciso(u: string, L: number, w: number, cauda: number): string {
  let s = "";
  if (cauda > 0) {
    const b = L / 2, c = L * cauda;
    s += `<path d="M${f(b - L * 0.04)} ${f(-w * 0.16)} Q${f(b + c * 0.45)} ${f(-w * 0.1)} ${f(b + c)} ${f(w * 0.02)} Q${f(b + c * 0.45)} ${f(w * 0.08)} ${f(b - L * 0.04)} ${f(w * 0.16)} Z" fill="${C.escor}" opacity=".8"/>`;
    s += `<path d="M${f(b - L * 0.02)} ${f(-w * 0.05)} L${f(b + c * 0.92)} ${f(w * 0.01)}" stroke="${C.estria}" stroke-width="${f(Math.max(0.25, w * 0.09))}" stroke-linecap="round" opacity=".75"/>`;
  }
  s += `<path d="${fuso(L, w)}" fill="url(#${u}-gi)" stroke="${C.bordaF}" stroke-width="${f(Math.max(0.3, w * 0.14))}" stroke-linejoin="round"/>`;
  s += `<path d="M${f(-L / 2 + L * 0.07)} 0 L${f(L / 2 - L * 0.1)} 0" stroke="#120302" stroke-width="${f(Math.max(0.25, w * 0.22))}" stroke-linecap="round" opacity=".8"/>`;
  return s;
}
const gradIncisa = (u: string): string => `<linearGradient id="${u}-gi" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.lab}"/><stop offset=".3" stop-color="${C.ferida}"/><stop offset=".5" stop-color="${C.fundo}"/><stop offset=".7" stop-color="${C.ferida}"/><stop offset="1" stop-color="${C.lab}"/></linearGradient>`;
function incisa(p: LP): string {
  const u = p.uid || "l", L = p.comp, w = (p.larg != null ? p.larg : Math.max(1.2, L * 0.09)) / 2;
  return abre(p) + `<defs>${gradIncisa(u)}</defs>` + corteInciso(u, L, w, p.cauda === false ? 0 : (p.cauda_frac || 0.2)) + "</g>";
}

// ---------- 4. Ferida perfuroincisa (perfurocortante): em botoeira; um gume = um ângulo agudo e outro romo
function perfurocortante(p: LP): string {
  const u = p.uid || "l", L = p.comp, w = (p.larg != null ? p.larg : L * 0.3) / 2;
  const a = -L / 2, b = L / 2;
  let d;
  if ((p.gumes || 1) === 2) {
    d = `M${f(a)} 0 C${f(a + L * 0.3)} ${f(-w * 1.25)} ${f(b - L * 0.3)} ${f(-w * 1.25)} ${f(b)} 0 C${f(b - L * 0.3)} ${f(w * 1.25)} ${f(a + L * 0.3)} ${f(w * 1.25)} ${f(a)} 0 Z`;
  } else {
    const h = w * 0.42;
    d = `M${f(a + w * 0.18)} ${f(-h)} C${f(a + L * 0.32)} ${f(-w * 1.18)} ${f(b - L * 0.28)} ${f(-w * 0.95)} ${f(b)} 0` +
      ` C${f(b - L * 0.28)} ${f(w * 0.95)} ${f(a + L * 0.32)} ${f(w * 1.18)} ${f(a + w * 0.18)} ${f(h)}` +
      ` C${f(a - w * 0.12)} ${f(h * 0.75)} ${f(a - w * 0.12)} ${f(-h * 0.75)} ${f(a + w * 0.18)} ${f(-h)} Z`;
  }
  let s = abre(p) + `<defs>${gradIncisa(u)}</defs>`;
  if (p.cauda) s += `<path d="M${f(b - L * 0.03)} ${f(-w * 0.12)} L${f(b + L * 0.32)} 0 L${f(b - L * 0.03)} ${f(w * 0.12)} Z" fill="${C.escor}" opacity=".75"/>`;
  s += `<path d="${d}" fill="url(#${u}-gi)" stroke="${C.bordaF}" stroke-width="${f(Math.max(0.3, w * 0.16))}" stroke-linejoin="round"/>`;
  s += `<path d="M${f(a + L * 0.12)} 0 L${f(b - L * 0.12)} 0" stroke="#120302" stroke-width="${f(Math.max(0.25, w * 0.28))}" stroke-linecap="round" opacity=".8"/>`;
  return s + "</g>";
}

// ---------- 5. Ferida perfurocontusa (não balística): orifício arredondado com orla de contusão
function perfurocontusa(p: LP): string {
  const R = rng(p.seed || 5), u = p.uid || "l", d = p.d, r = d / 2;
  let s = abre(p) + `<defs><filter id="${u}-bl" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="${f(Math.max(0.5, d * 0.22))}"/></filter>` +
    `<radialGradient id="${u}-fd"><stop offset="0" stop-color="#120403"/><stop offset="1" stop-color="${C.ferida}"/></radialGradient></defs>`;
  s += `<path d="${suave(bolha(r * 2.1, r * 1.9, 10, 0.14, R))}" fill="#6f3550" opacity=".28" filter="url(#${u}-bl)"/>`;
  s += `<path d="${suave(bolha(r * 1.5, r * 1.45, 12, 0.1, R))}" fill="#8e4636" opacity=".85"/>`;
  s += `<path d="${suave(bolha(r, r * 0.95, 11, 0.09, R))}" fill="url(#${u}-fd)" stroke="${C.bordaF}" stroke-width="${f(Math.max(0.3, d * 0.06))}"/>`;
  return s + "</g>";
}

// ---------- 6. Ferida contusa: bordas irregulares e escoriadas, ângulos obtusos, pontes de tecido no fundo
function contusa(p: LP): string {
  const R = rng(p.seed || 3), u = p.uid || "l", L = p.comp, w = (p.larg != null ? p.larg : L * 0.2) / 2;
  const n = 20, sup: Pt[] = [], inf: Pt[] = [];
  for (let i = 0; i <= n; i++) {
    const t = i / n, x = -L / 2 + L * t;
    const perf = Math.pow(Math.sin(Math.PI * t), 0.5) + 0.16;
    const serr = i % 2 ? 0.78 : 1.0;
    sup.push([x + (R() - 0.5) * L * 0.012, -w * perf * serr * (0.75 + R() * 0.35)]);
    inf.push([x + (R() - 0.5) * L * 0.012, w * perf * (i % 2 ? 1.0 : 0.8) * (0.75 + R() * 0.35)]);
  }
  const ferida = sup.concat(inf.slice().reverse());
  const margem = ferida.map(([x, y]): Pt => [x * 1.05 + (R() - 0.5) * w * 0.3, y * 1.6 + Math.sign(y) * w * 0.25 + (R() - 0.5) * w * 0.25]);
  let s = abre(p) + `<defs><filter id="${u}-bl" x="-40%" y="-80%" width="180%" height="260%"><feGaussianBlur stdDeviation="${f(Math.max(0.5, w * 0.55))}"/></filter>` +
    `<linearGradient id="${u}-gc" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8a3427"/><stop offset=".35" stop-color="${C.ferida}"/><stop offset=".5" stop-color="${C.fundo}"/><stop offset=".65" stop-color="${C.ferida}"/><stop offset="1" stop-color="#8a3427"/></linearGradient></defs>`;
  s += `<ellipse rx="${f(L * 0.6)}" ry="${f(w * 2.8)}" fill="#6e3653" opacity=".22" filter="url(#${u}-bl)"/>`;
  s += `<path d="${suave(margem, true, 0.5)}" fill="${C.escor}" opacity=".5"/>`;
  s += `<path d="${poli(ferida)}" fill="url(#${u}-gc)" stroke="${C.bordaF}" stroke-width="${f(Math.max(0.3, w * 0.1))}" stroke-linejoin="round"/>`;
  if (p.pontes !== false) {
    // pontes de tecido: traves finas no fundo, sem cruzar a ferida inteira
    s += `<g stroke="#b9786a" stroke-linecap="round" opacity=".9" fill="none">`;
    for (const t of [0.36, 0.63]) {
      const i = Math.round(t * n), x = sup[i]![0];
      s += `<path d="M${f(x - w * 0.15)} ${f(sup[i]![1] * 0.45)} Q${f(x + w * 0.2)} 0 ${f(x + w * 0.05)} ${f(inf[i]![1] * 0.45)}" stroke-width="${f(Math.max(0.25, w * 0.11))}"/>`;
    }
    s += "</g>";
  }
  return s + "</g>";
}

// ---------- 7. Escoriação: área (mão livre ou elipse) com estrias paralelas no sentido do atrito
function escoriacao(p: LP): string {
  const R = rng(p.seed || 13), u = p.uid || "l";
  const pts = contornoArea(p, R);
  const [x0, y0, x1, y1] = caixa(pts);
  const tam = Math.max(4, Math.min(x1 - x0, y1 - y0));
  const sp = Math.max(1.1, tam / 9);
  const ang = ((p.estrias != null ? p.estrias : 0) * Math.PI) / 180;
  const cx = (x0 + x1) / 2, cy = (y0 + y1) / 2, Rb = Math.hypot(x1 - x0, y1 - y0) / 2 + sp;
  const d = suave(pts, true, 0.9);
  let s = abre(p) + `<defs><clipPath id="${u}-cl"><path d="${d}"/></clipPath></defs>`;
  s += `<path d="${d}" fill="${C.escor}" opacity=".38"/>`;
  s += `<g clip-path="url(#${u}-cl)" stroke="${C.estria}" stroke-linecap="round" fill="none">`;
  const ca = Math.cos(ang), sa = Math.sin(ang);
  for (let t = -Rb; t <= Rb; t += sp) {
    const jit = (R() - 0.5) * sp * 0.5;
    const a: Pt = [cx - ca * Rb - sa * (t + jit), cy - sa * Rb + ca * (t + jit)];
    const b: Pt = [cx + ca * Rb - sa * (t + jit * 0.4), cy + sa * Rb + ca * (t + jit * 0.4)];
    const traco = sp * (2.5 + R() * 5), vazio = sp * (0.6 + R() * 1.8);
    s += `<path d="M${f(a[0])} ${f(a[1])} L${f(b[0])} ${f(b[1])}" stroke-width="${f(sp * (0.16 + R() * 0.12))}" stroke-dasharray="${f(traco)} ${f(vazio)}" stroke-dashoffset="${f(R() * 10)}" opacity="${f(0.55 + R() * 0.3)}"/>`;
  }
  s += "</g>";
  if (p.crosta) {
    s += `<g fill="${C.crosta}" opacity=".6">`;
    for (let i = 0; i < 6; i++) {
      let x = 0, y = 0, k = 0;
      do { x = x0 + (x1 - x0) * R(); y = y0 + (y1 - y0) * R(); k++; } while (!dentro(pts, x, y) && k < 30);
      s += `<path d="${suave(bolha(sp * (0.6 + R()), sp * (0.4 + R() * 0.6), 7, 0.25, R, x, y))}"/>`;
    }
    s += "</g>";
  }
  s += `<path d="${d}" fill="none" stroke="${C.estria}" stroke-width="${f(sp * 0.14)}" stroke-dasharray="${f(sp * 0.9)} ${f(sp * 0.55)}" opacity=".5"/>`;
  return s + "</g>";
}

// ---------- 8. Equimose e hematoma: cor pelo espectro equimótico de Legrand du Saulle
function mancha(p: LP, hemat: boolean): string {
  const R = rng(p.seed || 17), u = p.uid || "l", e = espectro(p.cor);
  const rx = p.rx, ry = p.ry, m = Math.min(rx, ry);
  const pts = bolha(rx, ry, 12, hemat ? 0.08 : 0.16, R);
  const d = suave(pts);
  let s = abre(p) + `<defs><filter id="${u}-bl" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${f(Math.max(0.5, m * (hemat ? 0.08 : 0.14)))}"/></filter>` +
    `<radialGradient id="${u}-gm"><stop offset="0" stop-color="${e.escura}" stop-opacity="${hemat ? 0.95 : 0.8}"/><stop offset=".55" stop-color="${e.cor}" stop-opacity="${hemat ? 0.85 : 0.62}"/><stop offset="1" stop-color="${e.cor}" stop-opacity="${hemat ? 0.55 : 0.12}"/></radialGradient></defs>`;
  s += `<g filter="url(#${u}-bl)"><path d="${d}" fill="url(#${u}-gm)"/>`;
  for (let i = 0; i < 4; i++) {
    const cx = (R() - 0.5) * rx * 0.9, cy = (R() - 0.5) * ry * 0.9;
    s += `<path d="${suave(bolha(rx * (0.18 + R() * 0.2), ry * (0.15 + R() * 0.2), 7, 0.3, R, cx, cy))}" fill="${i % 2 ? e.escura : e.cor}" opacity=".38"/>`;
  }
  s += "</g>";
  if (hemat) {
    s += `<path d="${d}" fill="none" stroke="${e.escura}" stroke-width="${f(Math.max(0.3, m * 0.045))}" opacity=".5"/>`;
    s += `<ellipse cx="${f(-rx * 0.28)}" cy="${f(-ry * 0.32)}" rx="${f(rx * 0.32)}" ry="${f(ry * 0.18)}" fill="#fff" opacity=".28" filter="url(#${u}-bl)"/>`;
  }
  return s + "</g>";
}
const equimose = (p: LP): string => mancha(p, false);
const hematoma = (p: LP): string => mancha(p, true);

// ---------- 9. Queimadura: grau no padrão (1º eritema; 2º flictenas; 3º escara; 4º carbonização)
function queimadura(p: LP): string {
  const R = rng(p.seed || 19), u = p.uid || "l", g = p.grau || 2;
  const pts = contornoArea(p, R);
  const [x0, y0, x1, y1] = caixa(pts);
  const tam = Math.max(4, Math.min(x1 - x0, y1 - y0));
  const d = suave(pts, true, 0.9);
  const cx = (x0 + x1) / 2, cy = (y0 + y1) / 2;
  let s = abre(p) + `<defs><clipPath id="${u}-cl"><path d="${d}"/></clipPath><filter id="${u}-bl" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="${f(Math.max(0.4, tam * 0.05))}"/></filter></defs>`;
  const halo = pts.map(([x, y]): Pt => [cx + (x - cx) * 1.16, cy + (y - cy) * 1.16]);
  if (g >= 3) s += `<path d="${suave(halo, true, 0.9)}" fill="#df7b62" opacity=".3" filter="url(#${u}-bl)"/>`;
  if (g === 1) {
    s += `<path d="${d}" fill="#df7b62" opacity=".42" filter="url(#${u}-bl)"/>`;
    s += `<path d="${d}" fill="none" stroke="#c2563f" stroke-width="${f(tam * 0.02)}" stroke-dasharray="${f(tam * 0.02)} ${f(tam * 0.05)}" stroke-linecap="round" opacity=".7"/>`;
  } else if (g === 2) {
    s += `<path d="${d}" fill="#df7b62" opacity=".4"/>`;
    s += `<g clip-path="url(#${u}-cl)">`;
    const nb = Math.round(8 + R() * 5);
    const feitas: [number, number, number][] = [];
    for (let i = 0; i < nb * 6 && feitas.length < nb; i++) {
      const x = x0 + (x1 - x0) * R(), y = y0 + (y1 - y0) * R();
      const rb = tam * (0.06 + R() * 0.09);
      if (!dentro(pts, x, y) || feitas.some(([a, b, c]) => Math.hypot(a - x, b - y) < (c + rb) * 0.9)) continue;
      feitas.push([x, y, rb]);
      const rot = feitas.length % 3 === 0;
      if (rot) {
        s += `<path d="${suave(bolha(rb, rb * 0.85, 8, 0.15, R, x, y))}" fill="#c96a5a" opacity=".5"/>`;
        s += `<path d="M${f(x - rb)} ${f(y)} A${f(rb)} ${f(rb * 0.85)} 0 0 1 ${f(x + rb * 0.7)} ${f(y - rb * 0.6)}" fill="none" stroke="#efe0cc" stroke-width="${f(rb * 0.22)}" stroke-linecap="round"/>`;
      } else {
        s += `<path d="${suave(bolha(rb, rb * 0.85, 8, 0.12, R, x, y))}" fill="#f4e7d4" stroke="#a9543f" stroke-width="${f(Math.max(0.25, rb * 0.12))}" opacity=".95"/>`;
        s += `<path d="M${f(x - rb * 0.45)} ${f(y - rb * 0.3)} Q${f(x - rb * 0.2)} ${f(y - rb * 0.6)} ${f(x + rb * 0.2)} ${f(y - rb * 0.55)}" fill="none" stroke="#fff" stroke-width="${f(rb * 0.14)}" stroke-linecap="round" opacity=".85"/>`;
      }
    }
    s += "</g>";
    s += `<path d="${d}" fill="none" stroke="#b5503b" stroke-width="${f(tam * 0.018)}" opacity=".55"/>`;
  } else if (g === 3) {
    s += `<path d="${d}" fill="#6c5446" opacity=".92"/>`;
    s += `<g clip-path="url(#${u}-cl)" stroke="#3a2a21" stroke-width="${f(Math.max(0.25, tam * 0.018))}" opacity=".6">`;
    const sp = Math.max(1.2, tam / 8), Rb = Math.hypot(x1 - x0, y1 - y0);
    for (let t = -Rb; t <= Rb; t += sp) {
      s += `<path d="M${f(cx + t - Rb)} ${f(cy - Rb)} L${f(cx + t + Rb)} ${f(cy + Rb)}"/><path d="M${f(cx + t + Rb)} ${f(cy - Rb)} L${f(cx + t - Rb)} ${f(cy + Rb)}"/>`;
    }
    s += "</g>";
    s += `<path d="${d}" fill="none" stroke="#33241b" stroke-width="${f(Math.max(0.3, tam * 0.03))}"/>`;
  } else {
    s += `<path d="${d}" fill="#231e1c" opacity=".95"/>`;
    s += `<g clip-path="url(#${u}-cl)" stroke="#8a776a" fill="none" stroke-linecap="round" opacity=".75">`;
    for (let i = 0; i < 7; i++) {
      let a = (i / 7) * Math.PI * 2 + R() * 0.6, x = cx + Math.cos(a) * tam * 0.08, y = cy + Math.sin(a) * tam * 0.08, dd = `M${f(x)} ${f(y)}`;
      for (let k = 0; k < 5; k++) { a += (R() - 0.5) * 0.9; x += Math.cos(a) * tam * 0.14; y += Math.sin(a) * tam * 0.14; dd += ` L${f(x)} ${f(y)}`;
        if (k === 2) s += `<path d="M${f(x)} ${f(y)} l${f(Math.cos(a + 1) * tam * 0.12)} ${f(Math.sin(a + 1) * tam * 0.12)}" stroke-width="${f(Math.max(0.2, tam * 0.012))}"/>`; }
      s += `<path d="${dd}" stroke-width="${f(Math.max(0.2, tam * 0.02))}"/>`;
    }
    s += "</g>";
    s += `<path d="${d}" fill="none" stroke="#120e0c" stroke-width="${f(Math.max(0.3, tam * 0.03))}"/>`;
  }
  return s + "</g>";
}

// ---------- 10. Mordedura: dois arcos opostos, de concavidades voltadas entre si, com marcas dentárias
function mordedura(p: LP): string {
  const R = rng(p.seed || 23), u = p.uid || "l";
  const W = p.larg, H = p.alt != null ? p.alt : W * 0.52, prof = W * 0.14;
  let s = abre(p) + `<defs><filter id="${u}-bl" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="${f(Math.max(0.6, W * 0.06))}"/></filter>` +
    `<filter id="${u}-b2" x="-20%" y="-50%" width="140%" height="200%"><feGaussianBlur stdDeviation="${f(Math.max(0.3, W * 0.018))}"/></filter></defs>`;
  // equimose central (sucção) entre as arcadas
  s += `<ellipse rx="${f(W * 0.3)}" ry="${f(H * 0.36)}" fill="#7a3a68" opacity=".34" filter="url(#${u}-bl)"/>`;
  function arco(sinal: number, larg: number): string {
    const yb = (sinal * H) / 2;
    const Y = (x: number): number => yb + sinal * prof * (1 - Math.pow((2 * x) / larg, 2));
    let t = "", dd = "";
    for (let i = 0; i <= 20; i++) { const x = -larg / 2 + (larg * i) / 20; dd += (i ? " L" : "M") + f(x) + " " + f(Y(x)); }
    // halo equimótico contínuo ao longo da arcada
    t += `<path d="${dd}" fill="none" stroke="#8a3a52" stroke-width="${f(W * 0.11)}" stroke-linecap="round" opacity=".38" filter="url(#${u}-b2)"/>`;
    // marcas dentárias: 4 incisivos (retangulares) + caninos (arredondados, mais marcados)
    const xs = [-0.47, -0.3, -0.1, 0.1, 0.3, 0.47];
    xs.forEach((k, i) => {
      const x = k * larg, y = Y(x);
      const ang = (Math.atan(-sinal * prof * 8 * x / (larg * larg)) * 180) / Math.PI;
      if (i === 0 || i === 5) {
        const rr = W * 0.05;
        t += `<path d="${suave(bolha(rr * 1.05, rr * 0.9, 7, 0.15, R, x, y))}" fill="#6e1f27" opacity=".9"/>`;
      } else {
        const lw = W * (i === 2 || i === 3 ? 0.15 : 0.125), lh = W * 0.062;
        t += `<rect x="${f(x - lw / 2)}" y="${f(y - lh / 2)}" width="${f(lw)}" height="${f(lh)}" rx="${f(lh * 0.4)}" transform="rotate(${f(ang + (R() - 0.5) * 8)} ${f(x)} ${f(y)})" fill="#87292d" stroke="#5a171b" stroke-width="${f(Math.max(0.2, W * 0.006))}" opacity="${f(0.78 + R() * 0.18)}"/>`;
      }
    });
    return t;
  }
  s += arco(-1, W);          // arcada superior
  s += arco(1, W * 0.86);    // arcada inferior (mais estreita)
  return s + "</g>";
}

// ---------- 11. Sulco cervical: enforcamento (oblíquo ascendente, interrompido no nó, profundidade desigual)
//                ou estrangulamento (horizontal, contínuo, profundidade uniforme); fundo pergaminhado
function sulco(p: LP): string {
  const u = p.uid || "l", L = p.comp, w = p.larg, enf = (p.tipo || "estrangulamento") === "enforcamento";
  const curv = p.curv != null ? p.curv : 0.1;
  const P = (t: number): Pt => [-L / 2 + L * t, curv * L * 4 * t * (1 - t)];
  const N = 40, fim = enf && p.interrompido !== false ? 0.9 : 1;
  const larg = (t: number): number => w * (enf ? 1 - 0.6 * Math.pow(t, 1.5) : 1);
  // contorno da faixa (bordas paralelas ao eixo)
  const top: Pt[] = [], bot: Pt[] = [], eixo: Pt[] = [];
  for (let i = 0; i <= N; i++) {
    const t = (i / N) * fim, a = P(t), b = P(Math.min(1, t + 0.001));
    const ang = Math.atan2(b[1] - a[1], b[0] - a[0]), nx = -Math.sin(ang), ny = Math.cos(ang), h = larg(t) / 2;
    top.push([a[0] + nx * h, a[1] + ny * h]); bot.push([a[0] - nx * h, a[1] - ny * h]); eixo.push(a);
  }
  const linha = (pts: Pt[]): string => "M" + pts.map((q) => f(q[0]) + " " + f(q[1])).join(" L");
  const faixa = linha(top) + " L" + bot.slice().reverse().map((q) => f(q[0]) + " " + f(q[1])).join(" L") + " Z";
  let s = abre(p) + `<defs><linearGradient id="${u}-gs" gradientUnits="userSpaceOnUse" x1="${f(-L / 2)}" y1="0" x2="${f(L / 2)}" y2="0">` +
    `<stop offset="0" stop-color="#c29a66" stop-opacity=".95"/><stop offset="${enf ? 0.75 : 1}" stop-color="#c29a66" stop-opacity=".95"/><stop offset="1" stop-color="#c29a66" stop-opacity="${enf ? 0.35 : 0.95}"/></linearGradient>` +
    `<clipPath id="${u}-cs"><path d="${faixa}"/></clipPath></defs>`;
  // hiperemia/equimose nas bordas
  s += `<path d="${faixa}" fill="none" stroke="#9c4c3c" stroke-width="${f(Math.max(0.6, w * 0.32))}" stroke-linejoin="round" opacity=".35"/>`;
  // fundo pergaminhado
  s += `<path d="${faixa}" fill="url(#${u}-gs)"/>`;
  // impressão discreta da trama do laço
  s += `<g clip-path="url(#${u}-cs)" fill="none" stroke-linecap="round"><path d="${linha(top)}" stroke="#7c5532" stroke-width="${f(w * 0.55)}" opacity=".42"/><path d="${linha(bot)}" stroke="#8a6440" stroke-width="${f(w * 0.3)}" opacity=".25"/><path d="${linha(eixo)}" stroke="#e1c79f" stroke-width="${f(w * 0.18)}" opacity=".45"/></g>`;
  s += `<g clip-path="url(#${u}-cs)" stroke="#8d6a40" stroke-width="${f(Math.max(0.15, w * 0.05))}" opacity=".18">`;
  const passo = Math.max(1, w * 0.7);
  for (let x = -L / 2; x < -L / 2 + L * fim; x += passo) s += `<path d="M${f(x)} ${f(P((x + L / 2) / L)[1] - w)} l${f(w * 0.6)} ${f(w * 2)}"/>`;
  s += "</g>";
  // bordas do sulco
  s += `<g fill="none" stroke="#6b3f28" stroke-width="${f(Math.max(0.25, w * 0.07))}" stroke-linecap="round" opacity=".8"><path d="${linha(top)}"/><path d="${linha(bot)}"/></g>`;
  return s + "</g>";
}

// ---------- 12. Lesões de defesa: feridas incisas múltiplas, curtas e paralelas (palmas, dedos, borda ulnar)
function defesa(p: LP): string {
  const R = rng(p.seed || 29), u = p.uid || "l", L = p.comp, n = p.n || 3;
  const w = (p.larg != null ? p.larg : Math.max(1, L * 0.1)) / 2, esp = p.espac != null ? p.espac : L * 0.32;
  let s = abre(p) + `<defs>${gradIncisa(u)}</defs>`;
  for (let i = 0; i < n; i++) {
    const dy = (i - (n - 1) / 2) * esp, dx = (R() - 0.5) * L * 0.25, k = 0.75 + R() * 0.4;
    s += `<g transform="translate(${f(dx)} ${f(dy)}) rotate(${f((R() - 0.5) * 10)})">` + corteInciso(u, L * k, w * (0.8 + R() * 0.3), 0.14) + "</g>";
  }
  return s + "</g>";
}


const FN: Record<string, (p: LP) => string> = {
  faf_entrada,
  faf_saida,
  incisa,
  perfurocortante,
  perfurocontusa,
  contusa,
  escoriacao,
  equimose,
  hematoma,
  queimadura,
  mordedura,
  sulco,
  defesa,
  outro,
};

/** Achado genérico (tipo "outro"): anel com ponto. */
function outro(p: LP): string {
  const r = (p.d || 10) / 2;
  return abre(p) + `<circle r="${f(r)}" fill="#fff" fill-opacity=".55" stroke="#1d2a3d" stroke-width="${f(Math.max(0.6, r * 0.18))}"/><circle r="${f(r * 0.28)}" fill="#1d2a3d"/></g>`;
}

/** SVG (texto) da lesão. */
export function desenharLesao(tipo: string, p: LP): string {
  const fn = FN[tipo];
  return fn ? fn(p) : "";
}

export { ESPECTRO, espectro };
/** Peças comuns aos achados da necropsia (achados.ts). */
export { f as num2, rng, suave, bolha, poli, abre, dentro, caixa, contornoArea, estrela, faf_saida, C as PALETA };
