/**
 * Catálogo das pranchas (gerado por scripts/medicina-legal-arte.mjs) e os tipos de lesão e achado (tipos.json).
 * Vista nova é dado: entra no catalogo.json sem mudar código. O LUPA lê os mesmos dois arquivos.
 */

import bruto from "../arte/catalogo.json";
import tiposBrutos from "./tipos.json";

export type Familia = "externo" | "necropsia";
export const FAMILIAS: readonly Familia[] = ["externo", "necropsia"];
export const ehFamilia = (v: unknown): v is Familia => v === "externo" || v === "necropsia";

export interface Regiao {
  id: string;
  nome: string;
  lado: "D" | "E" | "";
  /** Ordem topográfica (texto do laudo). */
  ordem: number;
  /** "na região frontal", "no fêmur direito". */
  loc: string;
  /** Nômina do POP ("frente 11 · Torácicas"), só nos corpos inteiros. */
  pop?: string;
  centro: [number, number];
  /** Contorno (M…L…Z) nas coordenadas da vista. */
  d: string;
}

export interface Vista {
  id: string;
  familia: Familia;
  prancha: string;
  titulo: string;
  imagem: string;
  largura: number;
  altura: number;
  /** Termos de direção para −x/+x e −y/+y da imagem (só no externo). */
  eixo_x: [string, string] | null;
  eixo_y: [string, string] | null;
  escala_px_cm: number | null;
  /** Retângulo na folha antiga do SICRO (migração). */
  recorte: [number, number, number, number] | null;
  regioes: Regiao[];
}

export interface Prancha {
  id: string;
  familia: Familia;
  grupo: string;
  nome: string;
  vistas: string[];
}

export interface InfoFamilia {
  id: Familia;
  nome: string;
  creditos: string;
  credito_curto: string;
}

export interface TemplateLegado {
  largura: number;
  altura: number;
  dx: number;
  dy: number;
  vistas: string[];
}

/** Vista da arte anterior do local de crime (reprojeção das marcas antigas e migração do formato 0.1). */
export interface VistaAntiga {
  /** A vista ficou com a arte anterior: reprojeção identidade. */
  igual?: boolean;
  largura: number;
  altura: number;
  escala_px_cm: number;
  recorte: [number, number, number, number];
  regioes: { id: string; centro: [number, number]; d: string; pop?: string }[];
}

interface Catalogo {
  familias: InfoFamilia[];
  pranchas: Prancha[];
  vistas: Vista[];
  arte_externo?: number;
  legado: { templates: Record<string, TemplateLegado>; apelidos: Record<string, string>; externo_v1?: Record<string, VistaAntiga> };
}

const CATALOGO = bruto as unknown as Catalogo;
const VISTAS = new Map(CATALOGO.vistas.map((v) => [v.id, v]));
const PRANCHAS = new Map(CATALOGO.pranchas.map((p) => [p.id, p]));
const REGIOES = new Map(CATALOGO.vistas.map((v) => [v.id, new Map(v.regioes.map((r) => [r.id, r]))]));

export const LEGADO = CATALOGO.legado;
/** Versão da arte do local de crime (documento com outra versão tem as marcas reprojetadas ao abrir). */
export const ARTE_EXTERNO = CATALOGO.arte_externo ?? 1;
export const vistaAntiga = (id: string): VistaAntiga | null => CATALOGO.legado.externo_v1?.[id] ?? null;

export function infoFamilia(f: Familia): InfoFamilia {
  return CATALOGO.familias.find((x) => x.id === f)!;
}
export const nomeFamilia = (f: Familia): string => infoFamilia(f).nome;

export function pranchasDe(f: Familia): Prancha[] {
  return CATALOGO.pranchas.filter((p) => p.familia === f);
}
export const prancha = (id: string): Prancha | null => PRANCHAS.get(id) ?? null;
export const vista = (id: string): Vista | null => VISTAS.get(id) ?? null;
export const todasAsVistas = (): Vista[] => CATALOGO.vistas;
export const regiao = (vistaId: string, id: string | null | undefined): Regiao | null => (id ? REGIOES.get(vistaId)?.get(id) ?? null : null);
export const familiaDaVista = (vistaId: string): Familia | null => VISTAS.get(vistaId)?.familia ?? null;

/** Primeira prancha da família (a que abre ao criar). */
export function pranchaPadrao(f: Familia): string {
  return pranchasDe(f)[0]?.id ?? "";
}

/** Grupos da família na ordem do catálogo. */
export function gruposDe(f: Familia): string[] {
  const out: string[] = [];
  for (const p of pranchasDe(f)) if (!out.includes(p.grupo)) out.push(p.grupo);
  return out;
}

// ---------------------------------------------------------------- geometria das regiões

const ANEIS = new Map<string, [number, number][][]>();

/** "M x y L x y … Z M …" → anéis. */
export function aneis(d: string): [number, number][][] {
  let a = ANEIS.get(d);
  if (a) return a;
  a = [];
  let atual: [number, number][] | null = null;
  for (const m of d.matchAll(/([MLZ])\s*([-\d.]+)?[\s,]*([-\d.]+)?/g)) {
    if (m[1] === "M") {
      atual = [[Number(m[2]), Number(m[3])]];
      a.push(atual);
    } else if (m[1] === "L" && atual) atual.push([Number(m[2]), Number(m[3])]);
  }
  ANEIS.set(d, a);
  return a;
}

function dentroDoAnel(x: number, y: number, anel: [number, number][]): boolean {
  let s = false;
  for (let i = 0, j = anel.length - 1; i < anel.length; j = i++) {
    const [xi, yi] = anel[i]!;
    const [xj, yj] = anel[j]!;
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) s = !s;
  }
  return s;
}

/** Par-ímpar sobre os anéis (como o fill-rule do SVG). */
export function naRegiao(r: Pick<Regiao, "d">, x: number, y: number): boolean {
  return aneis(r.d).reduce((s, a) => s !== dentroDoAnel(x, y, a), false);
}

/** Região da vista que contém o ponto (a primeira, na ordem do catálogo). */
export function regiaoEm(vistaId: string, x: number, y: number): Regiao | null {
  const v = VISTAS.get(vistaId);
  if (!v) return null;
  return v.regioes.find((r) => naRegiao(r, x, y)) ?? null;
}

// ---------------------------------------------------------------- tipos

/** Controle do painel: [chave, rótulo, mín, máx, passo?] (faixa) ou [chave, rótulo, "b" | "s" | "c" | "a", opções?]. */
export type Controle = [string, string, number | "b" | "s" | "c" | "a", (number | [string | number, string][])?, number?];

export interface TipoLesao {
  id: string;
  nome: string;
  texto: string;
  forma: "redonda" | "linha" | "area" | "elipse" | "mordida";
  rot: number;
  ctl: Controle[];
  /** [chave, rótulo, parâmetro do desenho?, fator cm → parâmetro?]. */
  med: [string, string, string?, number?][];
  cm: Record<string, number>;
  min: Record<string, number>;
  padrao: Record<string, number | boolean | string>;
  /** Necropsia: frase das medidas no texto ({a}, {b}), pela combinação preenchida (a, b, ab). */
  frase?: Partial<Record<"a" | "b" | "ab", string>>;
}

export interface Espectro {
  id: string;
  nome: string;
  cor: string;
  escura: string;
  tempo: string;
  texto: string;
}

const T = tiposBrutos as unknown as { externo: TipoLesao[]; necropsia: TipoLesao[]; espectro: Espectro[]; escala_necropsia: Record<string, number> };

export const TIPOS_LESAO: readonly TipoLesao[] = T.externo;
export const ACHADOS_NECROPSIA: readonly TipoLesao[] = T.necropsia;
export const ESPECTRO: readonly Espectro[] = T.espectro;

export const tipoLesao = (id: string): TipoLesao | null => T.externo.find((t) => t.id === id) ?? null;
export const achadoNecropsia = (id: string): TipoLesao | null => T.necropsia.find((t) => t.id === id) ?? null;
export const espectro = (id: unknown): Espectro => T.espectro.find((e) => e.id === id) ?? T.espectro[1]!;

/** Tipo na família (hematoma e outro existem nas duas). */
export const tipoDe = (f: Familia | null, id: string): TipoLesao | null => (f === "necropsia" ? achadoNecropsia(id) : f === "externo" ? tipoLesao(id) : null);
/** Tipo da marca pela vista. */
export const tipoNaVista = (vistaId: string, id: string): TipoLesao | null => tipoDe(familiaDaVista(vistaId), id);

/** px por cm da vista: a do catálogo; na necropsia, a estimada pela anatomia da prancha (tipos.json). */
export function escalaDaVista(vistaId: string): number {
  return VISTAS.get(vistaId)?.escala_px_cm ?? T.escala_necropsia[vistaId] ?? 5;
}

/** Mínimo legível: as pranchas do atlas são maiores, o mínimo cresce junto. */
export function fatorDoMinimo(vistaId: string): number {
  const v = VISTAS.get(vistaId);
  return v && v.familia === "necropsia" ? Math.max(v.largura, v.altura) / 900 : 1;
}

/** Prancha de osso (esqueleto, crânio): orifício com bisel. */
export function ehOsso(vistaId: string): boolean {
  const v = VISTAS.get(vistaId);
  const g = v ? PRANCHAS.get(v.prancha)?.grupo : undefined;
  return g === "Esqueleto" || g === "Crânio";
}

/** Tipos válidos da família. */
export function tiposDa(f: Familia): string[] {
  return f === "externo" ? T.externo.map((t) => t.id) : T.necropsia.map((t) => t.id);
}

/** Nome do tipo na família (chip/lista). */
export function nomeDoTipo(f: Familia, id: string): string {
  return (f === "externo" ? tipoLesao(id)?.nome : achadoNecropsia(id)?.nome) ?? "Outro";
}

/** Arrastadas do início ao fim (pontas e regiões de início e fim). */
export const ARRASTO = new Set(["incisa", "sulco"]);
/** Contornadas à mão. */
export const AREA = new Set(["escoriacao", "queimadura"]);
/** Com eixo: alças nas pontas e o número na ponta final. */
export const LINEAR = new Set(["incisa", "perfurocortante", "contusa", "sulco", "defesa"]);

/** Os mesmos papéis na necropsia. */
export const ARRASTO_NEC = new Set(["fratura", "trajeto", "laceracao", "ruptura"]);
export const AREA_NEC = new Set(["contusao", "hematoma", "hemorragia", "infiltracao"]);
export const LINEAR_NEC = new Set([...ARRASTO_NEC, "corpo_estranho"]);

const nec = (vistaId: string) => familiaDaVista(vistaId) === "necropsia";
export const arrasta = (vistaId: string, tipo: string): boolean => (nec(vistaId) ? ARRASTO_NEC : ARRASTO).has(tipo);
export const contorna = (vistaId: string, tipo: string): boolean => (nec(vistaId) ? AREA_NEC : AREA).has(tipo);
export const linear = (vistaId: string, tipo: string): boolean => (nec(vistaId) ? LINEAR_NEC : LINEAR).has(tipo);
