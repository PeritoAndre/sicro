/**
 * Documento do croqui de Odontologia Legal (`.sicroodonto`): odontograma FDI pelo
 * POP 7.05 (SENASP 2024) e formulário PM da INTERPOL (campos 630, 635 e 645).
 * O backend guarda como JSON opaco; `coerceOdontoDoc` abre qualquer JSON sem quebrar.
 */

import { FACES, ORDEM_INFERIOR_POS, ORDEM_SUPERIOR_POS, deciduoDa, ehDeciduo, ehFdi, posicaoDe, unidade, type Face } from "./fdi";

export const ODONTO_SCHEMA_VERSION = "1.0.0";

export type Denticao = "permanente" | "mista" | "decidua";
export const DENTICOES: readonly Denticao[] = ["permanente", "mista", "decidua"];

/** Estado geral do dente. Hígido não é guardado: é o dente sem marcação. */
export type EstadoDente =
  | "ausente_am"
  | "ausente_pm"
  | "nao_irrompido"
  | "sem_informacao"
  | "coroa"
  | "pontico"
  | "implante"
  | "endodontia"
  | "fratura"
  | "protese_removivel";

export const ESTADOS: readonly EstadoDente[] = [
  "ausente_am",
  "ausente_pm",
  "nao_irrompido",
  "sem_informacao",
  "coroa",
  "pontico",
  "implante",
  "endodontia",
  "fratura",
  "protese_removivel",
];

export type MaterialRestauracao = "amalgama" | "resina" | "ionomero" | "ouro" | "outro";
export const MATERIAIS_RESTAURACAO: readonly MaterialRestauracao[] = ["amalgama", "resina", "ionomero", "ouro", "outro"];

/** Material de coroa e pôntico. */
export type MaterialProtese = "ouro" | "metaloceramica" | "ceramica" | "metalica" | "resina" | "outro";
export const MATERIAIS_PROTESE: readonly MaterialProtese[] = ["ouro", "metaloceramica", "ceramica", "metalica", "resina", "outro"];

export interface MarcaDeFace {
  restauracao?: MaterialRestauracao;
  carie?: boolean;
}

export interface RegistroDente {
  /** Vazio = hígido (ou só com marcas de face). */
  estados: EstadoDente[];
  /** Coroa ou pôntico. */
  material?: MaterialProtese;
  faces: Partial<Record<Face, MarcaDeFace>>;
  obs?: string;
}

export type VistaOdonto = "tecnica" | "boca";
export type VistaExportacao = "tecnica" | "boca" | "ambas";

export interface SicroOdontoDoc {
  schema_version: string;
  odonto_id: string;
  occurrence_id: string;
  title: string;
  created_at: string;
  updated_at: string;
  denticao: Denticao;
  /** Posições (x1–x5, como 14) com o decíduo na boca. Só vale na dentição mista. */
  deciduos: number[];
  /** Chave = número FDI. Dente sem registro = hígido. */
  dentes: Record<string, RegistroDente>;
  vista: VistaOdonto;
  exportar: VistaExportacao;
}

/** Mista padrão (~8 anos): incisivos e primeiros molares permanentes; caninos e molares decíduos. */
export const MISTA_PADRAO: readonly number[] = [13, 14, 15, 23, 24, 25, 33, 34, 35, 43, 44, 45];

export function makeOdontoDoc(
  id: string,
  occurrenceId: string,
  o: { title?: string; denticao?: Denticao } = {},
): SicroOdontoDoc {
  const agora = new Date().toISOString();
  const denticao = o.denticao ?? "permanente";
  return {
    schema_version: ODONTO_SCHEMA_VERSION,
    odonto_id: id,
    occurrence_id: occurrenceId,
    title: o.title ?? "Odontograma",
    created_at: agora,
    updated_at: agora,
    denticao,
    deciduos: denticao === "mista" ? [...MISTA_PADRAO] : [],
    dentes: {},
    vista: "tecnica",
    exportar: "ambas",
  };
}

const str = (v: unknown, padrao: string) => (typeof v === "string" ? v : padrao);
const de = <T extends string>(v: unknown, lista: readonly T[], padrao: T): T => (lista.includes(v as T) ? (v as T) : padrao);

function coerceFaces(raw: unknown): Partial<Record<Face, MarcaDeFace>> {
  const out: Partial<Record<Face, MarcaDeFace>> = {};
  if (!raw || typeof raw !== "object") return out;
  for (const f of FACES) {
    const m = (raw as Record<string, unknown>)[f];
    if (!m || typeof m !== "object") continue;
    const r = (m as Record<string, unknown>).restauracao;
    const marca: MarcaDeFace = {};
    if (MATERIAIS_RESTAURACAO.includes(r as MaterialRestauracao)) marca.restauracao = r as MaterialRestauracao;
    if ((m as Record<string, unknown>).carie === true) marca.carie = true;
    if (marca.restauracao || marca.carie) out[f] = marca;
  }
  return out;
}

function coerceRegistro(raw: unknown): RegistroDente | null {
  if (!raw || typeof raw !== "object") return null;
  const r = raw as Record<string, unknown>;
  const estados = Array.isArray(r.estados) ? [...new Set(r.estados.filter((e): e is EstadoDente => ESTADOS.includes(e as EstadoDente)))] : [];
  const reg: RegistroDente = { estados, faces: coerceFaces(r.faces) };
  if (MATERIAIS_PROTESE.includes(r.material as MaterialProtese)) reg.material = r.material as MaterialProtese;
  if (typeof r.obs === "string" && r.obs.trim()) reg.obs = r.obs;
  return reg;
}

/** Aceita qualquer JSON; o que não reconhece vira padrão. Nunca lança. */
export function coerceOdontoDoc(raw: unknown, padrao: Partial<SicroOdontoDoc> = {}): SicroOdontoDoc {
  const r = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
  const base = makeOdontoDoc(str(r.odonto_id, padrao.odonto_id ?? ""), str(r.occurrence_id, padrao.occurrence_id ?? ""), {
    title: str(r.title, padrao.title ?? "Odontograma"),
  });
  const denticao = de(r.denticao, DENTICOES, "permanente");
  const dentes: Record<string, RegistroDente> = {};
  if (r.dentes && typeof r.dentes === "object") {
    for (const [k, v] of Object.entries(r.dentes as Record<string, unknown>)) {
      const n = Number(k);
      const reg = ehFdi(n) ? coerceRegistro(v) : null;
      if (reg) dentes[String(n)] = reg;
    }
  }
  const deciduos = Array.isArray(r.deciduos)
    ? [...new Set(r.deciduos.map(Number).filter((p) => ehFdi(p) && !ehDeciduo(p) && unidade(p) <= 5))].sort((a, b) => a - b)
    : denticao === "mista"
      ? [...MISTA_PADRAO]
      : [];
  return {
    ...base,
    schema_version: ODONTO_SCHEMA_VERSION,
    created_at: str(r.created_at, base.created_at),
    updated_at: str(r.updated_at, base.updated_at),
    denticao,
    deciduos,
    dentes,
    vista: de(r.vista, ["tecnica", "boca"] as const, "tecnica"),
    exportar: de(r.exportar, ["tecnica", "boca", "ambas"] as const, "ambas"),
  };
}

/** Registro vazio sai do documento (dente hígido não ocupa espaço). */
export function registroVazio(r: RegistroDente | undefined): boolean {
  return !r || (r.estados.length === 0 && Object.keys(r.faces).length === 0 && !r.obs);
}

/** Forma canônica para gravar: dentes em ordem, sem registros vazios. */
export function serializeOdontoDoc(doc: SicroOdontoDoc): SicroOdontoDoc {
  const dentes: Record<string, RegistroDente> = {};
  for (const k of Object.keys(doc.dentes).sort((a, b) => Number(a) - Number(b))) {
    const r = doc.dentes[k];
    if (!r || registroVazio(r)) continue;
    const faces: Partial<Record<Face, MarcaDeFace>> = {};
    for (const f of FACES) if (r.faces[f]) faces[f] = { ...r.faces[f] };
    dentes[k] = { estados: [...r.estados], faces, ...(r.material ? { material: r.material } : {}), ...(r.obs ? { obs: r.obs } : {}) };
  }
  return { ...doc, schema_version: ODONTO_SCHEMA_VERSION, deciduos: [...doc.deciduos].sort((a, b) => a - b), dentes };
}

/** Dente que ocupa a posição agora (permanente ou decíduo). */
export function denteNaPosicao(doc: SicroOdontoDoc, pos: number): number | null {
  const dec = deciduoDa(pos);
  if (doc.denticao === "decidua") return dec;
  if (doc.denticao === "mista" && dec != null && doc.deciduos.includes(pos)) return dec;
  return pos;
}

/** Dentes na boca, na ordem da tela: superior 18→28 e inferior 48→38 (nulos ficam fora). */
export function arcadas(doc: SicroOdontoDoc): { superior: number[]; inferior: number[] } {
  const lado = (ordem: readonly number[]) => ordem.map((p) => denteNaPosicao(doc, p)).filter((n): n is number => n != null);
  return { superior: lado(ORDEM_SUPERIOR_POS), inferior: lado(ORDEM_INFERIOR_POS) };
}

export function dentesNaBoca(doc: SicroOdontoDoc): number[] {
  const a = arcadas(doc);
  return [...a.superior, ...a.inferior];
}

export const estaNaBoca = (doc: SicroOdontoDoc, fdi: number): boolean => denteNaPosicao(doc, posicaoDe(fdi)) === fdi;
