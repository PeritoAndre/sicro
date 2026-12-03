/**
 * Documento do croqui de Medicina Veterinária (`.sicrovet`): achados marcados nas pranchas, escore de
 * condição corporal e PPBEA (POP 1.02, SENASP 2024). O backend guarda como JSON opaco;
 * `coerceVetDoc` abre qualquer JSON sem quebrar.
 */

import { ESPECIES, ehEspecie, ladoDoNome, vista as vistaDoCatalogo, vistaPadrao, type Especie } from "./catalogo";

export const VET_SCHEMA_VERSION = "1.0.0";

export type TipoAchado =
  | "escoriacao"
  | "contusao"
  | "laceracao"
  | "ferida_incisa"
  | "ferida_perfurocortante"
  | "ferida_perfurocontundente"
  | "queimadura"
  | "mordedura"
  | "fratura"
  | "lesao_coleira"
  | "cicatriz"
  | "alopecia"
  | "ectoparasitas"
  | "miiase"
  | "ulcera_decubito"
  | "casco_unha_crescidos"
  | "marcas_arreio"
  | "outro";

/** Os achados do menu, na ordem do protótipo aprovado. */
export const TIPOS_ACHADO: readonly { id: TipoAchado; nome: string }[] = [
  { id: "escoriacao", nome: "Escoriação" },
  { id: "contusao", nome: "Contusão / hematoma" },
  { id: "laceracao", nome: "Laceração" },
  { id: "ferida_incisa", nome: "Ferida incisa" },
  { id: "ferida_perfurocortante", nome: "Ferida perfurocortante" },
  { id: "ferida_perfurocontundente", nome: "Ferida perfurocontundente (arma de fogo)" },
  { id: "queimadura", nome: "Queimadura" },
  { id: "mordedura", nome: "Mordedura" },
  { id: "fratura", nome: "Fratura" },
  { id: "lesao_coleira", nome: "Lesão por coleira ou corda" },
  { id: "cicatriz", nome: "Cicatriz" },
  { id: "alopecia", nome: "Alopecia" },
  { id: "ectoparasitas", nome: "Ectoparasitas" },
  { id: "miiase", nome: "Miíase" },
  { id: "ulcera_decubito", nome: "Úlcera de decúbito" },
  { id: "casco_unha_crescidos", nome: "Casco ou unha crescidos" },
  { id: "marcas_arreio", nome: "Marcas de arreio" },
  { id: "outro", nome: "Outro achado" },
];
export const TIPOS: readonly TipoAchado[] = TIPOS_ACHADO.map((t) => t.id);
export const nomeTipo = (t: TipoAchado): string => TIPOS_ACHADO.find((x) => x.id === t)?.nome ?? "Outro achado";
/** Nome do achado da marca: no "outro", o que a perita escreveu. */
export const nomeAchado = (m: { tipo: TipoAchado; outro?: string }): string => (m.tipo === "outro" && m.outro ? m.outro : nomeTipo(m.tipo));

export type Lado = "esquerdo" | "direito";

export interface MarcaVet {
  especie: Especie;
  vista: string;
  regiao: string;
  /** Nome da região na hora da marca (o texto não depende do catálogo). */
  nome: string;
  lado: Lado | null;
  tipo: TipoAchado;
  /** Nome do achado quando o tipo é "outro". */
  outro?: string;
  /** Coordenadas na prancha. */
  x: number;
  y: number;
  obs?: string;
  /** Livre: "3,0 cm × 1,5 cm". */
  medida?: string;
}

/** Só a escala 1–5 do POP 1.02, Anexo 3 (pedido da perita). */
export type EscalaEcc = 5;
export const ECC5 = ["muito magro", "magro", "ideal", "acima do peso", "obeso"] as const;

export interface Ecc {
  escala: EscalaEcc;
  /** null = não avaliado. */
  valor: number | null;
}

export type NivelPpbea = "inadequado" | "regular" | "adequado";
export const NIVEIS: readonly NivelPpbea[] = ["inadequado", "regular", "adequado"];
export type GrupoPpbea = "nutricionais" | "conforto" | "saude" | "comportamentais";
export const GRUPOS_PPBEA: readonly { id: GrupoPpbea; nome: string }[] = [
  { id: "nutricionais", nome: "Nutricionais" },
  { id: "conforto", nome: "Conforto" },
  { id: "saude", nome: "Saúde" },
  { id: "comportamentais", nome: "Comportamentais" },
];

export interface Ppbea {
  nutricionais: NivelPpbea | null;
  conforto: NivelPpbea | null;
  saude: NivelPpbea | null;
  comportamentais: NivelPpbea | null;
  /** Agressão física intencional evidente: grau muito baixo. */
  agressao: boolean;
}

export type ExportacaoVet = "marcadas" | "atual";

export interface SicroVetDoc {
  schema_version: string;
  vet_id: string;
  occurrence_id: string;
  title: string;
  created_at: string;
  updated_at: string;
  especie: Especie;
  /** Vista aberta na tela. */
  vista: string;
  marcas: MarcaVet[];
  ecc: Ecc;
  ppbea: Ppbea;
  /** Na figura: as vistas com marcas ou só a aberta. */
  exportar: ExportacaoVet;
}

export const OBS_MAX = 500;
export const MEDIDA_MAX = 80;
export const OUTRO_MAX = 80;
export const MARCAS_MAX = 300;

export function makeVetDoc(id: string, occurrenceId: string, o: { title?: string; especie?: Especie; vista?: string } = {}): SicroVetDoc {
  const agora = new Date().toISOString();
  const especie = o.especie ?? "cao";
  return {
    schema_version: VET_SCHEMA_VERSION,
    vet_id: id,
    occurrence_id: occurrenceId,
    title: o.title ?? "Medicina Veterinária",
    created_at: agora,
    updated_at: agora,
    especie,
    vista: o.vista && vistaDoCatalogo(especie, o.vista) ? o.vista : vistaPadrao(especie),
    marcas: [],
    ecc: { escala: 5, valor: null },
    ppbea: { nutricionais: null, conforto: null, saude: null, comportamentais: null, agressao: false },
    exportar: "marcadas",
  };
}

const str = (v: unknown, padrao: string) => (typeof v === "string" ? v : padrao);
const num = (v: unknown) => (typeof v === "number" && Number.isFinite(v) ? v : 0);
const nivel = (v: unknown): NivelPpbea | null => (NIVEIS.includes(v as NivelPpbea) ? (v as NivelPpbea) : null);
const texto = (v: unknown, max: number) => (typeof v === "string" && v.trim() ? v.slice(0, max) : undefined);

function coerceMarca(raw: unknown, especie: Especie): MarcaVet | null {
  if (!raw || typeof raw !== "object") return null;
  const r = raw as Record<string, unknown>;
  if (typeof r.regiao !== "string" || !r.regiao || typeof r.vista !== "string" || !r.vista) return null;
  const nome = str(r.nome, r.regiao);
  const m: MarcaVet = {
    especie: ehEspecie(r.especie) ? r.especie : especie,
    vista: r.vista,
    regiao: r.regiao,
    nome,
    lado: r.lado === "esquerdo" || r.lado === "direito" ? r.lado : ladoDoNome(nome),
    tipo: TIPOS.includes(r.tipo as TipoAchado) ? (r.tipo as TipoAchado) : "outro",
    x: num(r.x),
    y: num(r.y),
  };
  const outro = m.tipo === "outro" ? texto(r.outro, OUTRO_MAX) : undefined;
  const obs = texto(r.obs, OBS_MAX);
  const medida = texto(r.medida, MEDIDA_MAX);
  if (outro) m.outro = outro;
  if (obs) m.obs = obs;
  if (medida) m.medida = medida;
  return m;
}

/** Aceita qualquer JSON; o que não reconhece vira padrão. Nunca lança. */
export function coerceVetDoc(raw: unknown, padrao: Partial<SicroVetDoc> = {}): SicroVetDoc {
  const r = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
  const especie: Especie = ehEspecie(r.especie) ? r.especie : ehEspecie(padrao.especie) ? padrao.especie : ESPECIES[0]!;
  const base = makeVetDoc(str(r.vet_id, padrao.vet_id ?? ""), str(r.occurrence_id, padrao.occurrence_id ?? ""), {
    title: str(r.title, padrao.title ?? "Medicina Veterinária"),
    especie,
    vista: typeof r.vista === "string" ? r.vista : undefined,
  });
  const marcas = Array.isArray(r.marcas) ? r.marcas.slice(0, MARCAS_MAX).map((m) => coerceMarca(m, especie)).filter((m): m is MarcaVet => !!m) : [];
  const e = (r.ecc && typeof r.ecc === "object" ? r.ecc : {}) as Record<string, unknown>;
  // Escala 1–9 (versão anterior) não converte para 1–5: o escore volta a "não avaliado".
  const valor = e.escala !== 9 && typeof e.valor === "number" && Number.isInteger(e.valor) && e.valor >= 1 && e.valor <= 5 ? e.valor : null;
  const p = (r.ppbea && typeof r.ppbea === "object" ? r.ppbea : {}) as Record<string, unknown>;
  return {
    ...base,
    schema_version: VET_SCHEMA_VERSION,
    created_at: str(r.created_at, base.created_at),
    updated_at: str(r.updated_at, base.updated_at),
    marcas,
    ecc: { escala: 5, valor },
    ppbea: {
      nutricionais: nivel(p.nutricionais),
      conforto: nivel(p.conforto),
      saude: nivel(p.saude),
      comportamentais: nivel(p.comportamentais),
      agressao: p.agressao === true,
    },
    exportar: r.exportar === "atual" ? "atual" : "marcadas",
  };
}

/** Forma canônica para gravar (chaves em ordem fixa, opcionais só quando há). */
export function serializeVetDoc(doc: SicroVetDoc): SicroVetDoc {
  return {
    schema_version: VET_SCHEMA_VERSION,
    vet_id: doc.vet_id,
    occurrence_id: doc.occurrence_id,
    title: doc.title,
    created_at: doc.created_at,
    updated_at: doc.updated_at,
    especie: doc.especie,
    vista: doc.vista,
    marcas: doc.marcas.map((m) => ({
      especie: m.especie,
      vista: m.vista,
      regiao: m.regiao,
      nome: m.nome,
      lado: m.lado,
      tipo: m.tipo,
      ...(m.outro ? { outro: m.outro } : {}),
      x: Math.round(m.x * 10) / 10,
      y: Math.round(m.y * 10) / 10,
      ...(m.obs ? { obs: m.obs } : {}),
      ...(m.medida ? { medida: m.medida } : {}),
    })),
    ecc: { escala: 5, valor: doc.ecc.valor },
    ppbea: { ...doc.ppbea },
    exportar: doc.exportar,
  };
}
