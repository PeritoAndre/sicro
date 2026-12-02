/**
 * Contornos anatômicos em px, num referencial canônico:
 * - frontal (vestibular): junção amelocementária em y=0, coroa para +y, raízes para −y;
 * - oclusal (de cima): centro em (0,0), vestibular em −y, mesial em +x.
 * O desenho espelha conforme o quadrante.
 */

import type { Face } from "../modelo/fdi";
import { ehDeciduo, ehSuperior, tipoDente, type TipoDente } from "../modelo/fdi";
import { medidas } from "./medidas";

const f = (v: number) => (Math.abs(v) < 1e-9 ? "0" : v.toFixed(2).replace(/\.?0+$/, ""));
const p = (x: number, y: number) => `${f(x)},${f(y)}`;

export interface Frontal {
  w: number;
  ch: number;
  rl: number;
  /** Meia largura cervical. */
  c: number;
  coroa: string;
  raizes: string;
  /** Raiz palatina, atrás das vestibulares. */
  raizFundo: string | null;
  /** Câmara pulpar e canais (para o tratamento endodôntico). */
  camara: string;
  canais: string;
  /** Regiões das faces visíveis de frente (recortadas pela coroa). */
  zonas: Record<Exclude<Face, "L">, string>;
  /** Linhas de lobo/sulco, decorativas. */
  detalhe: string;
}

export interface Oclusal {
  a: number;
  b: number;
  contorno: string;
  faces: Record<Face, string>;
  sulcos: string;
}

function coroaFrontal(t: TipoDente, w: number, ch: number, c: number, dip: number): string {
  const h = w / 2;
  const cerv = `Q0,${f(-dip)} ${p(-c, 0)}Z`;
  const subida = `M${p(-c, 0)}C${p(-c * 1.06, ch * 0.24)} ${p(-h, ch * 0.34)} ${p(-h, ch * 0.6)}`;
  const descida = `C${p(h, ch * 0.34)} ${p(c * 1.06, ch * 0.24)} ${p(c, 0)}`;
  switch (t) {
    case "incisivo":
      return (
        `M${p(-c, 0)}C${p(-c * 1.05, ch * 0.22)} ${p(-h, ch * 0.4)} ${p(-h, ch * 0.7)}` +
        `C${p(-h, ch * 0.88)} ${p(-w * 0.45, ch)} ${p(-w * 0.34, ch)}` +
        `Q${p(-w * 0.17, ch * 1.015)} 0,${f(ch * 0.995)}Q${p(w * 0.17, ch * 1.015)} ${p(w * 0.34, ch)}` +
        `C${p(w * 0.45, ch)} ${p(h, ch * 0.88)} ${p(h, ch * 0.7)}` +
        `C${p(h, ch * 0.4)} ${p(c * 1.05, ch * 0.22)} ${p(c, 0)}` +
        cerv
      );
    case "canino":
      return (
        subida +
        `C${p(-h, ch * 0.7)} ${p(-w * 0.32, ch * 0.8)} ${p(-w * 0.12, ch * 0.96)}` +
        `Q0,${f(ch * 1.04)} ${p(w * 0.12, ch * 0.96)}` +
        `C${p(w * 0.32, ch * 0.8)} ${p(h, ch * 0.7)} ${p(h, ch * 0.6)}` +
        descida +
        cerv
      );
    case "premolar":
      return (
        subida +
        `C${p(-h, ch * 0.78)} ${p(-w * 0.3, ch * 0.9)} ${p(-w * 0.1, ch * 0.985)}` +
        `Q0,${f(ch * 1.02)} ${p(w * 0.1, ch * 0.985)}` +
        `C${p(w * 0.3, ch * 0.9)} ${p(h, ch * 0.78)} ${p(h, ch * 0.6)}` +
        descida +
        cerv
      );
    case "molar":
      return (
        `M${p(-c, 0)}C${p(-c * 1.08, ch * 0.24)} ${p(-h, ch * 0.28)} ${p(-h, ch * 0.55)}` +
        `C${p(-h, ch * 0.82)} ${p(-w * 0.42, ch * 0.99)} ${p(-w * 0.26, ch * 0.99)}` +
        `Q${p(-w * 0.1, ch * 0.99)} 0,${f(ch * 0.88)}Q${p(w * 0.1, ch * 0.99)} ${p(w * 0.26, ch * 0.99)}` +
        `C${p(w * 0.42, ch * 0.99)} ${p(h, ch * 0.82)} ${p(h, ch * 0.55)}` +
        `C${p(h, ch * 0.28)} ${p(c * 1.08, ch * 0.24)} ${p(c, 0)}` +
        cerv
      );
  }
}

/** Raiz única, afilando até o ápice. */
function raizUnica(cx: number, meia: number, rl: number, inclina = 0): string {
  const ax = cx + inclina;
  return (
    `M${p(cx - meia, 0)}C${p(cx - meia * 0.97, -rl * 0.45)} ${p(ax - meia * 0.55, -rl * 0.84)} ${p(ax - meia * 0.14, -rl * 0.985)}` +
    `Q${p(ax, -rl * 1.012)} ${p(ax + meia * 0.14, -rl * 0.985)}` +
    `C${p(ax + meia * 0.55, -rl * 0.84)} ${p(cx + meia * 0.97, -rl * 0.45)} ${p(cx + meia, 0)}Z`
  );
}

/** Duas raízes saindo de um tronco (furca em `fu`); `abre` afasta os ápices (decíduos). */
function raizDupla(c: number, rl: number, fu: number, abre: number): string {
  const rw = c * 0.42;
  const ax = c * 0.6 * abre;
  return (
    `M${p(-c, 0)}C${p(-c * 1.01, -rl * 0.4)} ${p(-ax - rw * 0.9, -rl * 0.76)} ${p(-ax - rw * 0.3, -rl * 0.98)}` +
    `Q${p(-ax, -rl * 1.02)} ${p(-ax + rw * 0.32, -rl * 0.97)}` +
    `C${p(-ax + rw * 0.85, -rl * 0.7)} ${p(-rw * 0.55, -fu * 1.25)} 0,${f(-fu)}` +
    `C${p(rw * 0.55, -fu * 1.25)} ${p(ax - rw * 0.85, -rl * 0.7)} ${p(ax - rw * 0.32, -rl * 0.97)}` +
    `Q${p(ax, -rl * 1.02)} ${p(ax + rw * 0.3, -rl * 0.98)}` +
    `C${p(ax + rw * 0.9, -rl * 0.76)} ${p(c * 1.01, -rl * 0.4)} ${p(c, 0)}Z`
  );
}

/** Raiz que bifurca perto do ápice (primeiro pré-molar superior). */
function raizBifida(c: number, rl: number): string {
  const r = c * 0.98;
  return (
    `M${p(-r, 0)}C${p(-r * 0.96, -rl * 0.45)} ${p(-r * 0.62, -rl * 0.8)} ${p(-r * 0.36, -rl * 0.98)}` +
    `Q${p(-r * 0.22, -rl * 1.015)} ${p(-r * 0.1, -rl * 0.93)}L0,${f(-rl * 0.7)}L${p(r * 0.1, -rl * 0.93)}` +
    `Q${p(r * 0.22, -rl * 1.015)} ${p(r * 0.36, -rl * 0.98)}` +
    `C${p(r * 0.62, -rl * 0.8)} ${p(r * 0.96, -rl * 0.45)} ${p(r, 0)}Z`
  );
}

const CERVICAL: Record<TipoDente, number> = { incisivo: 0.34, canino: 0.35, premolar: 0.36, molar: 0.4 };

/** Vista vestibular do dente `n` na escala `k` (px/mm). */
export function frontal(n: number, k: number): Frontal {
  const md = medidas(n);
  const t = tipoDente(n);
  const dec = ehDeciduo(n);
  const w = md.md * k;
  const ch = md.ch * k;
  const rl = md.rl * k;
  const c = w * CERVICAL[t];
  const dip = ch * (t === "incisivo" ? 0.13 : t === "molar" ? 0.06 : 0.1);
  const coroa = coroaFrontal(t, w, ch, c, dip);

  let raizes: string;
  let raizFundo: string | null = null;
  let eixos: number[];
  const fu = rl * (dec ? 0.16 : 0.28);
  if (md.raizes === 1 && !md.bifida) {
    raizes = raizUnica(0, c * 0.98, rl);
    eixos = [0];
  } else if (md.bifida) {
    raizes = raizBifida(c, rl);
    eixos = [-c * 0.36, c * 0.36];
  } else {
    const abre = dec ? 1.55 : 1;
    raizes = raizDupla(c, rl * (md.raizes === 3 ? 0.9 : 1), fu, abre);
    eixos = [-c * 0.6 * abre, c * 0.6 * abre];
    if (md.raizes === 3) raizFundo = raizUnica(0, c * 0.5, rl * 1.02, 0);
  }

  const camaraH = t === "molar" ? ch * 0.32 : ch * 0.42;
  const camara =
    t === "molar"
      ? `M${p(-c * 0.55, -fu * 0.2)}Q${p(-c * 0.6, camaraH)} ${p(-c * 0.25, camaraH * 0.9)}Q0,${f(camaraH * 0.7)} ${p(c * 0.25, camaraH * 0.9)}Q${p(c * 0.6, camaraH)} ${p(c * 0.55, -fu * 0.2)}Z`
      : `M${p(-c * 0.32, 0)}Q${p(-c * 0.3, camaraH)} 0,${f(camaraH * 1.1)}Q${p(c * 0.3, camaraH)} ${p(c * 0.32, 0)}Z`;
  const topo = t === "molar" ? -fu * 0.1 : ch * 0.05;
  const canais = eixos
    .map((x) => {
      const apice = -rl * (md.raizes === 3 ? 0.86 : 0.95);
      return `M${p(x * 0.35, topo)}Q${p(x * 0.9, -fu * 0.9)} ${p(x, apice)}`;
    })
    .join("");

  const yO = ch * (t === "molar" ? 0.74 : 0.78);
  const xs = w * 0.27;
  const big = w;
  const zonas = {
    O: `M${p(-big, yO)}L${p(big, yO)}L${p(big, ch * 1.2)}L${p(-big, ch * 1.2)}Z`,
    M: `M${p(xs, -ch * 0.3)}L${p(big, -ch * 0.3)}L${p(big, yO)}L${p(xs, yO)}Z`,
    D: `M${p(-big, -ch * 0.3)}L${p(-xs, -ch * 0.3)}L${p(-xs, yO)}L${p(-big, yO)}Z`,
    V: `M${p(-xs, -ch * 0.3)}L${p(xs, -ch * 0.3)}L${p(xs, yO)}L${p(-xs, yO)}Z`,
  };

  const detalhe =
    t === "molar"
      ? `M0,${f(ch * 0.86)}Q${p(w * 0.02, ch * 0.6)} 0,${f(ch * 0.4)}`
      : t === "incisivo"
        ? `M${p(-w * 0.15, ch * 0.92)}Q${p(-w * 0.17, ch * 0.6)} ${p(-w * 0.12, ch * 0.35)}M${p(w * 0.15, ch * 0.92)}Q${p(w * 0.17, ch * 0.6)} ${p(w * 0.12, ch * 0.35)}`
        : `M0,${f(ch * 0.9)}Q${p(w * 0.03, ch * 0.6)} 0,${f(ch * 0.3)}`;

  return { w, ch, rl, c, coroa, raizes, raizFundo, camara, canais, zonas, detalhe };
}

/** Polígono de cantos arredondados (quadráticas nos vértices). */
function poligonoSuave(pts: [number, number][], r: number): string {
  const n = pts.length;
  let d = "";
  for (let i = 0; i < n; i++) {
    const [x0, y0] = pts[(i - 1 + n) % n]!;
    const [x1, y1] = pts[i]!;
    const [x2, y2] = pts[(i + 1) % n]!;
    const l1 = Math.hypot(x1 - x0, y1 - y0);
    const l2 = Math.hypot(x2 - x1, y2 - y1);
    const r1 = Math.min(r, l1 / 2) / l1;
    const r2 = Math.min(r, l2 / 2) / l2;
    const a: [number, number] = [x1 - (x1 - x0) * r1, y1 - (y1 - y0) * r1];
    const b: [number, number] = [x1 + (x2 - x1) * r2, y1 + (y2 - y1) * r2];
    d += `${i === 0 ? "M" : "L"}${p(a[0], a[1])}Q${p(x1, y1)} ${p(b[0], b[1])}`;
  }
  return d + "Z";
}

/** Vista oclusal/incisal do dente `n` na escala `k`. */
export function oclusal(n: number, k: number): Oclusal {
  const md = medidas(n);
  const t = tipoDente(n);
  const a = (md.md * k) / 2;
  const b = (md.vl * k) / 2;
  const sup = ehSuperior(n);
  let contorno: string;
  switch (t) {
    case "incisivo":
      contorno = sup
        ? `M${p(-a, -b * 0.35)}C${p(-a, -b * 0.92)} ${p(-a * 0.5, -b)} 0,${f(-b)}C${p(a * 0.5, -b)} ${p(a, -b * 0.92)} ${p(a, -b * 0.35)}C${p(a * 0.9, b * 0.35)} ${p(a * 0.42, b)} 0,${f(b)}C${p(-a * 0.42, b)} ${p(-a * 0.9, b * 0.35)} ${p(-a, -b * 0.35)}Z`
        : `M0,${f(-b)}C${p(a * 0.75, -b)} ${p(a, -b * 0.6)} ${p(a, -b * 0.1)}C${p(a, b * 0.55)} ${p(a * 0.6, b)} 0,${f(b)}C${p(-a * 0.6, b)} ${p(-a, b * 0.55)} ${p(-a, -b * 0.1)}C${p(-a, -b * 0.6)} ${p(-a * 0.75, -b)} 0,${f(-b)}Z`;
      break;
    case "canino":
      contorno = `M0,${f(-b * 1.02)}C${p(a * 0.62, -b * 0.98)} ${p(a, -b * 0.5)} ${p(a, -b * 0.05)}C${p(a, b * 0.5)} ${p(a * 0.52, b)} 0,${f(b)}C${p(-a * 0.52, b)} ${p(-a, b * 0.5)} ${p(-a, -b * 0.05)}C${p(-a, -b * 0.5)} ${p(-a * 0.62, -b * 0.98)} 0,${f(-b * 1.02)}Z`;
      break;
    case "premolar":
      contorno = `M0,${f(-b)}C${p(a * 0.58, -b)} ${p(a, -b * 0.58)} ${p(a, -b * 0.02)}C${p(a, b * 0.55)} ${p(a * 0.5, b)} 0,${f(b)}C${p(-a * 0.5, b)} ${p(-a, b * 0.55)} ${p(-a, -b * 0.02)}C${p(-a, -b * 0.58)} ${p(-a * 0.58, -b)} 0,${f(-b)}Z`;
      break;
    case "molar": {
      const s = sup ? a * 0.1 : 0;
      contorno = poligonoSuave(
        [
          [-a + s, -b],
          [a + s, -b],
          [a - s, b],
          [-a - s, b],
        ],
        Math.min(a, b) * 0.62,
      );
      break;
    }
  }

  const anterior = t === "incisivo" || t === "canino";
  const iw = anterior ? a * (t === "canino" ? 0.5 : 0.66) : a * 0.5;
  const ih = anterior ? b * (t === "canino" ? 0.3 : 0.2) : b * 0.44;
  const oy = anterior ? -b * 0.12 : 0;
  const A = a * 1.3;
  const B = b * 1.3;
  const [x1, x2, y1, y2] = [-iw, iw, oy - ih, oy + ih];
  const r = Math.min(iw, ih) * 0.55;
  const faces: Record<Face, string> = {
    V: `M${p(-A, -B)}L${p(A, -B)}L${p(x2, y1)}L${p(x1, y1)}Z`,
    L: `M${p(-A, B)}L${p(A, B)}L${p(x2, y2)}L${p(x1, y2)}Z`,
    D: `M${p(-A, -B)}L${p(x1, y1)}L${p(x1, y2)}L${p(-A, B)}Z`,
    M: `M${p(A, -B)}L${p(x2, y1)}L${p(x2, y2)}L${p(A, B)}Z`,
    O: poligonoSuave(
      [
        [x1, y1],
        [x2, y1],
        [x2, y2],
        [x1, y2],
      ],
      r,
    ),
  };

  let sulcos = "";
  if (t === "premolar") sulcos = `M${p(x1 * 0.75, oy)}Q0,${f(oy + ih * 0.25)} ${p(x2 * 0.75, oy)}`;
  if (t === "molar") {
    sulcos = sup
      ? `M${p(x1 * 0.8, -ih * 0.25)}L${p(x2 * 0.1, ih * 0.05)}L${p(x2 * 0.8, ih * 0.35)}M${p(x2 * 0.1, ih * 0.05)}L${p(-x2 * 0.05, -ih * 0.85)}M${p(x2 * 0.1, ih * 0.05)}L${p(x2 * 0.3, ih * 0.85)}`
      : `M${p(x1 * 0.85, 0)}L${p(x2 * 0.85, 0)}M${p(-x2 * 0.3, 0)}L${p(-x2 * 0.35, -ih * 0.8)}M${p(x2 * 0.3, 0)}L${p(x2 * 0.35, -ih * 0.8)}M0,0L0,${f(ih * 0.8)}`;
  }
  return { a, b, contorno, faces, sulcos };
}
