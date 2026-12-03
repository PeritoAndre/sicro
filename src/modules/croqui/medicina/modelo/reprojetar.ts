/**
 * Marcas gravadas sobre a arte anterior do local de crime -> arte atual. Região a região: a posição relativa na
 * caixa da região antiga vai para a mesma posição na caixa da região nova (e para dentro dela); o tamanho da
 * lesão segue a razão de tamanho das regiões. Sem região, a caixa do corpo inteiro. O porte em Rust repete.
 */

import { aneis, naRegiao, regiao, vista, vistaAntiga } from "./catalogo";
import type { MarcaML } from "./schema";

/** Parâmetros de tamanho (px da vista). */
const TAMANHOS = ["alt", "comp", "d", "espac", "larg", "raio_tat", "rx", "ry"];

type Caixa = [number, number, number, number, number];

const CAIXAS = new Map<string, Caixa>();

/** Caixa [x0, y0, x1, y1] e área (soma dos anéis) dos contornos. */
export function caixaDe(ds: string[]): Caixa {
  const chave = ds.length === 1 ? ds[0]! : "";
  const c0 = chave ? CAIXAS.get(chave) : undefined;
  if (c0) return c0;
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  let area = 0;
  for (const d of ds)
    for (const a of aneis(d)) {
      let s = 0;
      for (let i = 0, j = a.length - 1; i < a.length; j = i++) {
        const [xi, yi] = a[i]!;
        const [xj, yj] = a[j]!;
        s += xj * yi - xi * yj;
        x0 = Math.min(x0, xi);
        y0 = Math.min(y0, yi);
        x1 = Math.max(x1, xi);
        y1 = Math.max(y1, yi);
      }
      area += Math.abs(s) / 2;
    }
  const c: Caixa = [x0, y0, x1, y1, area];
  if (chave) CAIXAS.set(chave, c);
  return c;
}

/** Leva o ponto para dentro da região: o primeiro ponto do caminho até o centro que cai nela. */
export function paraDentro(r: { d: string; centro: [number, number] }, x: number, y: number): [number, number] {
  if (naRegiao(r, x, y)) return [x, y];
  for (let i = 1; i <= 20; i++) {
    const t = i / 20;
    const px = x + (r.centro[0] - x) * t;
    const py = y + (r.centro[1] - y) * t;
    if (naRegiao(r, px, py)) return [px, py];
  }
  return [r.centro[0], r.centro[1]];
}

/** A marca na arte atual (só local de crime com vista na arte anterior; o resto volta igual). */
export function reprojetarMarca(m: MarcaML): MarcaML {
  const a = vistaAntiga(m.vista);
  const v = vista(m.vista);
  if (!a || a.igual || !v || v.familia !== "externo") return m;
  const ra = m.regiao ? a.regioes.find((r) => r.id === m.regiao) : undefined;
  const rn = m.regiao ? regiao(m.vista, m.regiao) : null;
  const [A, N] = ra && rn ? [caixaDe([ra.d]), caixaDe([rn.d])] : [caixaDe(a.regioes.map((r) => r.d)), caixaDe(v.regioes.map((r) => r.d))];
  const u = (m.x - A[0]) / Math.max(A[2] - A[0], 1e-9);
  const w = (m.y - A[1]) / Math.max(A[3] - A[1], 1e-9);
  let x = N[0] + u * (N[2] - N[0]);
  let y = N[1] + w * (N[3] - N[1]);
  if (ra && rn) [x, y] = paraDentro(rn, x, y);
  const k = A[4] > 0 && N[4] > 0 ? Math.sqrt(N[4] / A[4]) : 1;
  const p = { ...m.p };
  for (const c of TAMANHOS) if (typeof p[c] === "number") p[c] = (p[c] as number) * k;
  const n: MarcaML = { ...m, x, y, p, med: { ...m.med } };
  if (m.pts) n.pts = m.pts.map(([px, py]) => [px * k, py * k]);
  return n;
}
