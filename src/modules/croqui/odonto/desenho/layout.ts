/**
 * Onde cada dente fica em cada vista, em px da caixa W×H.
 * Técnica: dentes em fila (raiz para cima nos superiores, espelhado nos inferiores), colunas alinhadas.
 * Boca: arcadas em U vistas de cima, cada dente no seu lugar e no seu tamanho.
 * A geometria do dente é gerada na escala `k` da técnica; na boca ela só é girada e reescalada,
 * o que deixa a transição entre as vistas contínua.
 */

import { ehDireito, ehSuperior } from "../modelo/fdi";
import { medidas } from "./medidas";

export interface Pose {
  fdi: number;
  sup: boolean;
  /** +1: mesial para +x na tela. */
  sx: 1 | -1;
  /** +1: vestibular para −y (superiores). */
  sy: 1 | -1;
  /** Junção amelocementária da vista frontal. */
  fx: number;
  fy: number;
  /** Centro da vista oclusal, giro (graus) e escala relativa a `k`. */
  ox: number;
  oy: number;
  rot: number;
  esc: number;
  /** Centro do número. */
  nx: number;
  ny: number;
  /** Faixa da coluna (técnica), para o destaque da seleção. */
  x0: number;
  x1: number;
}

export interface Caixa {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Layout {
  k: number;
  poses: Map<number, Pose>;
  conteudo: Caixa;
}

/** Uma faixa da técnica (permanentes ou decíduos): duas fileiras com os números entre elas. */
export interface Faixa {
  x0: number;
  x1: number;
  /** Linha entre as fileiras (onde ficam os números). */
  ySep: number;
  y0: number;
  y1: number;
}

export interface LayoutTecnica extends Layout {
  meio: number;
  faixas: Faixa[];
}

export interface LayoutBoca extends Layout {
  gengivaSup: string;
  gengivaInf: string;
  /** Largura da faixa de gengiva, em px. */
  larguraGengiva: { sup: number; inf: number };
  meio: number;
  ySup: number;
  yInf: number;
}

const GAP = 1.5;
const ESP_OCC = 2.4;
const ESP_NUM = 4.6;

const fmt = (v: number) => v.toFixed(1);

type Metr = { R: number; C: number; V: number };
const metr = (l: readonly number[]): Metr => ({
  R: Math.max(...l.map((n) => medidas(n).rl * (medidas(n).raizes === 3 ? 1.03 : 1.02))),
  C: Math.max(...l.map((n) => medidas(n).ch * 1.04)),
  V: Math.max(...l.map((n) => medidas(n).vl)),
});
const altFileira = (m: Metr) => m.R + m.C + ESP_OCC + m.V + ESP_NUM + 1.5;
const SEP = 5;
const ENTRE_FAIXAS = 8;

interface FaixaMm {
  sup: readonly number[];
  inf: readonly number[];
  larg: number[];
  w: number;
  h: number;
  ms: Metr;
  mi: Metr;
}

function faixaMm(sup: readonly number[], inf: readonly number[]): FaixaMm {
  const cols = Math.max(sup.length, inf.length);
  const larg: number[] = [];
  for (let i = 0; i < cols; i++) {
    const a = sup[i];
    const b = inf[i];
    larg.push(Math.max(a != null ? medidas(a).md : 0, b != null ? medidas(b).md : 0) + GAP);
  }
  const ms = metr(sup);
  const mi = metr(inf);
  return { sup, inf, larg, w: larg.reduce((s, v) => s + v, 0), h: altFileira(ms) + SEP + altFileira(mi), ms, mi };
}

/**
 * Técnica como o odontograma impresso da ficha clínica: permanentes 18–28 / 48–38 com os números
 * entre as arcadas e, numa faixa abaixo, os decíduos 55–65 / 85–75 (`dec` null esconde a faixa).
 */
export function layoutTecnica(
  perm: { sup: readonly number[]; inf: readonly number[] },
  dec: { sup: readonly number[]; inf: readonly number[] } | null,
  W: number,
  H: number,
  margem = 18,
): LayoutTecnica {
  const faixasMm = [faixaMm(perm.sup, perm.inf), ...(dec ? [faixaMm(dec.sup, dec.inf)] : [])];
  const totalW = Math.max(...faixasMm.map((f) => f.w));
  const totalH = faixasMm.reduce((s, f) => s + f.h, 0) + ENTRE_FAIXAS * (faixasMm.length - 1);
  const k = Math.min((W - 2 * margem) / totalW, (H - 2 * margem) / totalH);
  const y0 = (H - totalH * k) / 2;
  const poses = new Map<number, Pose>();
  const faixas: Faixa[] = [];
  let topo = y0;
  for (const fm of faixasMm) {
    const { ms, mi } = fm;
    const cervS = topo + ms.R * k;
    const occS = cervS + (ms.C + ESP_OCC + ms.V / 2) * k;
    const numS = occS + (ms.V / 2 + ESP_NUM / 2 + 0.6) * k;
    const fim = topo + fm.h * k;
    const cervI = fim - mi.R * k;
    const occI = cervI - (mi.C + ESP_OCC + mi.V / 2) * k;
    const numI = occI - (mi.V / 2 + ESP_NUM / 2 + 0.6) * k;
    const ySep = topo + (altFileira(ms) + SEP / 2) * k;
    let x = (W - fm.w * k) / 2;
    faixas.push({ x0: x, x1: x + fm.w * k, ySep, y0: topo, y1: fim });
    for (let i = 0; i < fm.larg.length; i++) {
      const w = fm.larg[i]! * k;
      const cx = x + w / 2;
      for (const [n, cerv, occ, num] of [
        [fm.sup[i], cervS, occS, numS],
        [fm.inf[i], cervI, occI, numI],
      ] as const) {
        if (n == null) continue;
        const s = ehSuperior(n);
        poses.set(n, { fdi: n, sup: s, sx: ehDireito(n) ? 1 : -1, sy: s ? 1 : -1, fx: cx, fy: cerv, ox: cx, oy: occ, rot: 0, esc: 1, nx: cx, ny: num, x0: x, x1: x + w });
      }
      x += w;
    }
    topo = fim + ENTRE_FAIXAS * k;
  }
  return { k, poses, conteudo: { x: (W - totalW * k) / 2, y: y0, w: totalW * k, h: totalH * k }, meio: W / 2, faixas };
}

// ---- arcada ----

type P = [number, number];
/** Metade direita do periciado (esquerda da tela), da linha média para distal, em mm. Superior: frente em y=0, molares para +y. */
const CURVA: [P, P, P, P] = [
  [0, 0],
  [-13, 0],
  [-26.5, 7.5],
  [-27.5, 44],
];

function bezier(t: number): P {
  const [a, b, c, d] = CURVA;
  const u = 1 - t;
  const k0 = u * u * u;
  const k1 = 3 * u * u * t;
  const k2 = 3 * u * t * t;
  const k3 = t * t * t;
  return [k0 * a[0] + k1 * b[0] + k2 * c[0] + k3 * d[0], k0 * a[1] + k1 * b[1] + k2 * c[1] + k3 * d[1]];
}

/** Tabela de comprimento de arco da curva-base. */
const AMOSTRAS = (() => {
  const pts: { t: number; s: number; p: P }[] = [];
  let s = 0;
  let ant = bezier(0);
  for (let i = 0; i <= 400; i++) {
    const t = i / 400;
    const q = bezier(t);
    s += Math.hypot(q[0] - ant[0], q[1] - ant[1]);
    pts.push({ t, s, p: q });
    ant = q;
  }
  return pts;
})();
const COMPRIMENTO = AMOSTRAS[AMOSTRAS.length - 1]!.s;

/** Ponto e tangente na curva-base pelo comprimento (extrapola reto depois do fim). */
function naCurva(s: number): { p: P; t: P } {
  if (s >= COMPRIMENTO) {
    const a = AMOSTRAS[AMOSTRAS.length - 2]!.p;
    const b = AMOSTRAS[AMOSTRAS.length - 1]!.p;
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
    const t: P = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
    return { p: [b[0] + t[0] * (s - COMPRIMENTO), b[1] + t[1] * (s - COMPRIMENTO)], t };
  }
  let lo = 0;
  let hi = AMOSTRAS.length - 1;
  while (hi - lo > 1) {
    const m = (lo + hi) >> 1;
    if (AMOSTRAS[m]!.s < s) lo = m;
    else hi = m;
  }
  const A = AMOSTRAS[lo]!;
  const B = AMOSTRAS[hi]!;
  const r = (s - A.s) / Math.max(1e-9, B.s - A.s);
  const p: P = [A.p[0] + (B.p[0] - A.p[0]) * r, A.p[1] + (B.p[1] - A.p[1]) * r];
  const l = Math.hypot(B.p[0] - A.p[0], B.p[1] - A.p[1]) || 1;
  return { p, t: [(B.p[0] - A.p[0]) / l, (B.p[1] - A.p[1]) / l] };
}

interface DenteNaArcada {
  fdi: number;
  /** Centro e normal para fora, em mm (arcada superior; frente em y=0). */
  p: P;
  n: P;
  /** Meia espessura vestibulolingual. */
  vl: number;
}

const G_ARCO = 0.35;
const somaMd = (l: readonly number[]) => l.reduce((s, n) => s + medidas(n).md + G_ARCO, 0);

/** Um lado da arcada, da linha média para distal, na curva-base escalada por `escala`. */
function lado(dentes: readonly number[], escala: number, espelho: boolean): DenteNaArcada[] {
  let s = G_ARCO / 2;
  return dentes.map((n) => {
    const md = medidas(n).md;
    const { p, t } = naCurva((s + md / 2) / escala);
    s += md + G_ARCO;
    // Metade esquerda da tela: normal (−t.y, t.x); a direita é o espelho em x.
    return espelho
      ? { fdi: n, p: [-p[0] * escala, p[1] * escala], n: [t[1], t[0]], vl: medidas(n).vl / 2 }
      : { fdi: n, p: [p[0] * escala, p[1] * escala], n: [-t[1], t[0]], vl: medidas(n).vl / 2 };
  });
}

/** Polilinha da gengiva ao longo da arcada inteira (mm, superior). */
function gengiva(escala: number, alem: number): P[] {
  const pts: P[] = [];
  const fim = COMPRIMENTO * 0.97 + alem / escala;
  for (let i = 0; i <= 60; i++) {
    const { p } = naCurva((fim * (60 - i)) / 60);
    pts.push([p[0] * escala, p[1] * escala]);
  }
  for (let i = 1; i <= 60; i++) {
    const { p } = naCurva((fim * i) / 60);
    pts.push([-p[0] * escala, p[1] * escala]);
  }
  return pts;
}

/**
 * Arcadas em U. `sup`/`inf` na ordem da tela (18→28, 48→38). `k` é a escala da técnica:
 * a pose leva `esc` = k_boca / k.
 */
export function layoutBoca(sup: readonly number[], inf: readonly number[], W: number, H: number, k: number, margem = 18): LayoutBoca {
  const metade = (l: readonly number[]) => {
    const m = l.length / 2;
    return { dir: l.slice(0, m).reverse(), esq: l.slice(m) };
  };
  const arc = (l: readonly number[]) => {
    const { dir, esq } = metade(l);
    // Mesma curva nos dois lados (a do lado maior): arcada simétrica.
    const escala = Math.max(somaMd(dir), somaMd(esq)) / (COMPRIMENTO * 0.97);
    return { itens: [...lado(dir, escala, false), ...lado(esq, escala, true)], escala };
  };
  const as = arc(sup);
  const ai = arc(inf);
  const PAD = 4.8;
  const bbox = (itens: DenteNaArcada[]) => {
    let x0 = Infinity;
    let x1 = -Infinity;
    let y0 = Infinity;
    let y1 = -Infinity;
    for (const d of itens) {
      const r = Math.max(d.vl, medidas(d.fdi).md / 2) + PAD;
      x0 = Math.min(x0, d.p[0] - r);
      x1 = Math.max(x1, d.p[0] + r);
      y0 = Math.min(y0, d.p[1] - r);
      y1 = Math.max(y1, d.p[1] + r * 0.6);
    }
    return { x0, x1, y0, y1 };
  };
  const bs = bbox(as.itens);
  const bi = bbox(ai.itens);
  const SEP = 7;
  const largMm = Math.max(bs.x1 - bs.x0, bi.x1 - bi.x0, 2 * Math.max(bs.x1, -bs.x0, bi.x1, -bi.x0));
  const altMm = bs.y1 - bs.y0 + SEP + (bi.y1 - bi.y0);
  const kb = Math.min((W - 2 * margem) / largMm, (H - 2 * margem) / altMm);
  const cx = W / 2;
  const topo = (H - altMm * kb) / 2;
  // Superior: frente em cima. Inferior: espelhado em y, frente embaixo.
  const ySup = topo - bs.y0 * kb;
  const yInf = topo + altMm * kb + bi.y0 * kb;

  const poses = new Map<number, Pose>();
  const por = (itens: DenteNaArcada[], superior: boolean) => {
    for (const d of itens) {
      const px = cx + d.p[0] * kb;
      const py = superior ? ySup + d.p[1] * kb : yInf - d.p[1] * kb;
      const n: P = superior ? d.n : [d.n[0], -d.n[1]];
      const rot = superior ? Math.atan2(n[0], -n[1]) : Math.atan2(-n[0], n[1]);
      const off = (d.vl + 3.1) * kb;
      poses.set(d.fdi, {
        fdi: d.fdi,
        sup: superior,
        sx: ehDireito(d.fdi) ? 1 : -1,
        sy: superior ? 1 : -1,
        fx: px,
        fy: py,
        ox: px,
        oy: py,
        rot: (rot * 180) / Math.PI,
        esc: kb / k,
        nx: px + n[0] * off,
        ny: py + n[1] * off,
        x0: px,
        x1: px,
      });
    }
  };
  por(as.itens, true);
  por(ai.itens, false);

  const caminho = (pts: P[], superior: boolean) =>
    pts.map(([x, y], i) => `${i ? "L" : "M"}${fmt(cx + x * kb)},${fmt(superior ? ySup + y * kb : yInf - y * kb)}`).join("");
  const gs = gengiva(as.escala, 3.5);
  const gi = gengiva(ai.escala, 3.5);
  const vlMax = (l: readonly number[]) => Math.max(...l.map((n) => medidas(n).vl));
  return {
    k,
    poses,
    conteudo: { x: cx - (largMm / 2) * kb, y: topo, w: largMm * kb, h: altMm * kb },
    gengivaSup: caminho(gs, true),
    gengivaInf: caminho(gi, false),
    larguraGengiva: { sup: (vlMax(sup) + 4.5) * kb, inf: (vlMax(inf) + 4.5) * kb },
    meio: cx,
    ySup,
    yInf,
  };
}
