/** Parâmetros do desenho das lesões e achados: padrão pela escala da vista, opções e coerção. */

import { ESPECTRO, escalaDaVista, familiaDaVista, fatorDoMinimo, tipoLesao, tipoNaVista } from "./catalogo";

export type Valor = number | boolean | string;

/** Tamanho inicial pela escala da vista (cm → px), nunca menor que o mínimo legível; e os padrões do tipo. */
export function padrao(tipo: string, vistaId: string): Record<string, Valor> {
  const t = tipoNaVista(vistaId, tipo);
  if (!t) return {};
  const k = escalaDaVista(vistaId);
  const km = fatorDoMinimo(vistaId);
  const p: Record<string, Valor> = {};
  for (const [c, v] of Object.entries(t.cm)) p[c] = Math.max(v * k, (t.min[c] ?? 0) * km);
  Object.assign(p, t.padrao);
  if (tipo === "faf_entrada") p.raio_tat = (p.d as number) * 3.4;
  return p;
}

/** Valores aceitos de um parâmetro de opções (gumes, grau, n, mecanismo, cor, bisel, frag); null = livre. */
export function opcoesDe(tipo: string, chave: string, vistaId?: string): Valor[] | null {
  const nec = vistaId !== undefined && familiaDaVista(vistaId) === "necropsia";
  if (chave === "cor" && !nec) return ESPECTRO.map((e) => e.id);
  const t = vistaId === undefined ? tipoLesao(tipo) : tipoNaVista(vistaId, tipo);
  const c = t?.ctl.find((x) => x[0] === chave);
  if (c && c[2] === "s" && Array.isArray(c[3])) return (c[3] as [string | number, string][]).map((o) => o[0]);
  return null;
}

/** Só as chaves do tipo, com o tipo certo; o que falta ou não vale vem do padrão. */
export function coerceParametros(tipo: string, vistaId: string, raw: unknown): Record<string, Valor> {
  const base = padrao(tipo, vistaId);
  const r = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
  for (const [k, v0] of Object.entries(base)) {
    const v = r[k];
    const ops = opcoesDe(tipo, k, vistaId);
    if (ops) {
      if (ops.includes(v as Valor)) base[k] = v as Valor;
    } else if (typeof v0 === "number") {
      if (typeof v === "number" && Number.isFinite(v)) base[k] = v;
    } else if (typeof v0 === "boolean") {
      if (typeof v === "boolean") base[k] = v;
    }
  }
  return base;
}
