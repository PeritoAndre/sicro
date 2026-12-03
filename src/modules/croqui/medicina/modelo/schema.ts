/**
 * Documento do croqui de Medicina Legal (`.sicrocorpo`, tipo "corporal"): marcas nas pranchas do local de crime
 * (lesões desenhadas por parâmetros) e da necropsia (achados no atlas). O backend guarda JSON opaco;
 * `coerceMedicinaDoc` abre qualquer JSON sem quebrar, inclusive o formato antigo (0.1), que migra.
 */

import { ARTE_EXTERNO, AREA, ehFamilia, familiaDaVista, pranchaPadrao, prancha as pranchaDoCatalogo, tiposDa, type Familia } from "./catalogo";
import { ehLegado, migrarLegado } from "./migrar";
import { reprojetarMarca } from "./reprojetar";
import { coerceParametros, type Valor } from "./parametros";

export type { Valor } from "./parametros";

export const ML_SCHEMA_VERSION = "1.0.0";
export const OBS_MAX = 500;
export const MEDIDA_MAX = 80;
export const MARCAS_MAX = 300;
export const PONTOS_MAX = 400;

export interface MarcaML {
  /** Vista (define a família). */
  vista: string;
  tipo: string;
  /** Centro, nas coordenadas da vista. */
  x: number;
  y: number;
  /** Graus, no sentido da imagem (0 = eixo x). */
  rot: number;
  /** Parâmetros do desenho (px da vista); vazio na necropsia. */
  p: Record<string, Valor>;
  /** Contorno à mão (escoriação, queimadura), relativo ao centro. */
  pts?: [number, number][];
  /** Medidas para o laudo, em cm (local de crime). */
  med: { a?: number; b?: number };
  regiao: string | null;
  /** Regiões das pontas (incisa, sulco). */
  reg_ini?: string | null;
  reg_fim?: string | null;
  seed: number;
  /** Necropsia: medida em texto livre. */
  medida?: string;
  obs?: string;
}

export type ExportacaoML = "marcadas" | "atual";

export interface SicroMedicinaDoc {
  schema_version: string;
  /** Versão da arte do local de crime em que as coordenadas estão (sem o campo: a primeira). */
  arte_externo: number;
  corpo_id: string;
  occurrence_id: string;
  title: string;
  created_at: string;
  updated_at: string;
  modo: Familia;
  /** Prancha aberta em cada modo. */
  pranchas: Record<Familia, string>;
  marcas: MarcaML[];
  exportar: ExportacaoML;
}

export function makeMedicinaDoc(id: string, occurrenceId: string, o: { title?: string; modo?: Familia; prancha?: string; now?: string } = {}): SicroMedicinaDoc {
  const agora = o.now ?? new Date().toISOString();
  const modo = o.modo ?? "externo";
  const pranchas: Record<Familia, string> = { externo: pranchaPadrao("externo"), necropsia: pranchaPadrao("necropsia") };
  const pr = o.prancha ? pranchaDoCatalogo(o.prancha) : null;
  if (pr) pranchas[pr.familia] = pr.id;
  return {
    schema_version: ML_SCHEMA_VERSION,
    arte_externo: ARTE_EXTERNO,
    corpo_id: id,
    occurrence_id: occurrenceId,
    title: o.title ?? "Medicina Legal",
    created_at: agora,
    updated_at: agora,
    modo,
    pranchas,
    marcas: [],
    exportar: "marcadas",
  };
}

// ---------------------------------------------------------------- coerção

const str = (v: unknown, padrao: string) => (typeof v === "string" ? v : padrao);
const num = (v: unknown, padrao = 0) => (typeof v === "number" && Number.isFinite(v) ? v : padrao);
const texto = (v: unknown, max: number) => (typeof v === "string" && v.trim() ? v.slice(0, max) : undefined);

function coercePts(v: unknown): [number, number][] | undefined {
  if (!Array.isArray(v) || v.length < 4) return undefined;
  const out: [number, number][] = [];
  for (const p of v.slice(0, PONTOS_MAX)) {
    if (!Array.isArray(p) || typeof p[0] !== "number" || typeof p[1] !== "number" || !Number.isFinite(p[0]) || !Number.isFinite(p[1])) return undefined;
    out.push([p[0], p[1]]);
  }
  return out;
}

function medida(v: unknown): number | undefined {
  return typeof v === "number" && Number.isFinite(v) && v >= 0 ? v : undefined;
}

function regiaoOuNull(_vista: string, v: unknown): string | null {
  return typeof v === "string" && v ? v : null;
}

export function coerceMarca(raw: unknown): MarcaML | null {
  if (!raw || typeof raw !== "object") return null;
  const r = raw as Record<string, unknown>;
  const vistaId = typeof r.vista === "string" ? r.vista : "";
  const fam = familiaDaVista(vistaId);
  if (!fam) return null;
  const tipos = tiposDa(fam);
  const tipo = tipos.includes(r.tipo as string) ? (r.tipo as string) : "outro";
  const m: MarcaML = {
    vista: vistaId,
    tipo,
    x: num(r.x),
    y: num(r.y),
    rot: num(r.rot),
    p: fam === "externo" ? coerceParametros(tipo, vistaId, r.p) : {},
    med: {},
    regiao: regiaoOuNull(vistaId, r.regiao),
    seed: Math.trunc(num(r.seed, 1)),
  };
  if (fam === "externo") {
    const med = (r.med && typeof r.med === "object" ? r.med : {}) as Record<string, unknown>;
    const a = medida(med.a);
    const b = medida(med.b);
    if (a !== undefined) m.med.a = a;
    if (b !== undefined) m.med.b = b;
    if (AREA.has(tipo)) {
      const pts = coercePts(r.pts);
      if (pts) m.pts = pts;
    }
    if (r.reg_ini !== undefined || r.reg_fim !== undefined) {
      m.reg_ini = regiaoOuNull(vistaId, r.reg_ini);
      m.reg_fim = regiaoOuNull(vistaId, r.reg_fim);
    }
  } else {
    const md = texto(r.medida, MEDIDA_MAX);
    if (md) m.medida = md;
  }
  const obs = texto(r.obs, OBS_MAX);
  if (obs) m.obs = obs;
  return m;
}

/** Aceita qualquer JSON; o formato antigo (0.1, com `markers`) migra. Nunca lança. */
export function coerceMedicinaDoc(raw: unknown, padraoDoc: Partial<SicroMedicinaDoc> = {}): SicroMedicinaDoc {
  if (ehLegado(raw)) return migrarLegado(raw as Record<string, unknown>, padraoDoc);
  const r = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
  const base = makeMedicinaDoc(str(r.corpo_id, padraoDoc.corpo_id ?? ""), str(r.occurrence_id, padraoDoc.occurrence_id ?? ""), {
    title: str(r.title, padraoDoc.title ?? "Medicina Legal"),
    modo: ehFamilia(r.modo) ? r.modo : "externo",
  });
  const pr = (r.pranchas && typeof r.pranchas === "object" ? r.pranchas : {}) as Record<string, unknown>;
  for (const f of ["externo", "necropsia"] as const) {
    const p = pranchaDoCatalogo(str(pr[f], ""));
    if (p && p.familia === f) base.pranchas[f] = p.id;
  }
  let marcas = Array.isArray(r.marcas) ? r.marcas.slice(0, MARCAS_MAX).map(coerceMarca).filter((m): m is MarcaML => !!m) : [];
  // Gravado sobre a arte anterior do local de crime: as marcas vão para a atual (uma vez; grava a versão).
  const arte = typeof r.arte_externo === "number" && Number.isFinite(r.arte_externo) ? r.arte_externo : 1;
  if (arte < ARTE_EXTERNO) marcas = marcas.map(reprojetarMarca);
  return {
    ...base,
    created_at: str(r.created_at, base.created_at),
    updated_at: str(r.updated_at, base.updated_at),
    marcas,
    exportar: r.exportar === "atual" ? "atual" : "marcadas",
  };
}

/** Uma casa decimal (como o Math.round, que o porte em Rust repete). */
export const r1 = (n: number): number => Math.floor(n * 10 + 0.5) / 10;
const r2 = (n: number): number => Math.floor(n * 100 + 0.5) / 100;

/** Forma canônica para gravar (chaves em ordem fixa, opcionais só quando há). */
export function serializeMarca(m: MarcaML): MarcaML {
  const fam = familiaDaVista(m.vista);
  const p: Record<string, Valor> = {};
  for (const k of Object.keys(m.p).sort()) {
    const v = m.p[k]!;
    p[k] = typeof v === "number" ? r2(v) : v;
  }
  const o: MarcaML = {
    vista: m.vista,
    tipo: m.tipo,
    x: r1(m.x),
    y: r1(m.y),
    rot: r1(m.rot),
    p,
    med: {},
    regiao: m.regiao,
    seed: m.seed,
  };
  if (m.med.a !== undefined) o.med.a = r2(m.med.a);
  if (m.med.b !== undefined) o.med.b = r2(m.med.b);
  if (m.pts && m.pts.length >= 4) o.pts = m.pts.map(([x, y]) => [r1(x), r1(y)]);
  if (fam === "externo" && (m.reg_ini !== undefined || m.reg_fim !== undefined)) {
    o.reg_ini = m.reg_ini ?? null;
    o.reg_fim = m.reg_fim ?? null;
  }
  if (m.medida) o.medida = m.medida;
  if (m.obs) o.obs = m.obs;
  return o;
}

export function serializeMedicinaDoc(doc: SicroMedicinaDoc): SicroMedicinaDoc {
  return {
    schema_version: ML_SCHEMA_VERSION,
    arte_externo: doc.arte_externo,
    corpo_id: doc.corpo_id,
    occurrence_id: doc.occurrence_id,
    title: doc.title,
    created_at: doc.created_at,
    updated_at: doc.updated_at,
    modo: doc.modo,
    pranchas: { externo: doc.pranchas.externo, necropsia: doc.pranchas.necropsia },
    marcas: doc.marcas.map(serializeMarca),
    exportar: doc.exportar,
  };
}
