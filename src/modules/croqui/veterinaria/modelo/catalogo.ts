/**
 * Catálogo das pranchas (gerado por scripts/veterinaria-arte.mjs): vistas por espécie e regiões com nome,
 * centro e contorno. Vista nova é dado: entra no catalogo.json sem mudar código.
 */

import bruto from "../arte/catalogo.json";

export type Especie = "cao" | "gato" | "equino" | "bovino";
export const ESPECIES: readonly Especie[] = ["cao", "gato", "equino", "bovino"];

export const NOME_ESPECIE: Record<Especie, string> = { cao: "Cão", gato: "Gato", equino: "Equino", bovino: "Bovino" };
/** Como entra no texto do laudo. */
export const NOME_ESPECIE_LAUDO: Record<Especie, string> = {
  cao: "cão (Canis lupus familiaris)",
  gato: "gato (Felis catus)",
  equino: "equino (Equus caballus)",
  bovino: "bovino (Bos taurus indicus)",
};

export interface Regiao {
  id: string;
  nome: string;
  /** Ponto bem dentro da região, nas coordenadas da prancha. */
  centro: [number, number];
  /** Contorno (SVG path) nas coordenadas da prancha. */
  d: string;
}

export interface Vista {
  id: string;
  nome: string;
  imagem: string;
  largura: number;
  altura: number;
  regioes: Regiao[];
}

interface Catalogo {
  especies: Record<string, Vista[]>;
  creditos: string;
}

const CATALOGO = bruto as unknown as Catalogo;

export const CREDITOS: string = CATALOGO.creditos;

export const ehEspecie = (v: unknown): v is Especie => ESPECIES.includes(v as Especie);

export function vistasDe(e: Especie): Vista[] {
  return CATALOGO.especies[e] ?? [];
}

export function vista(e: Especie, id: string): Vista | null {
  return vistasDe(e).find((v) => v.id === id) ?? null;
}

export function regiao(e: Especie, vistaId: string, id: string): Regiao | null {
  return vista(e, vistaId)?.regioes.find((r) => r.id === id) ?? null;
}

/** Primeira vista da espécie (a lateral esquerda, quando há). */
export function vistaPadrao(e: Especie): string {
  return vistasDe(e)[0]?.id ?? "lateral-esquerda";
}

/** Lado pelo nome da região ("… esquerdo", "… direita"). */
export function ladoDoNome(nome: string): "esquerdo" | "direito" | null {
  const s = nome.toLowerCase();
  if (/\besquerd[oa]s?\b/.test(s)) return "esquerdo";
  if (/\bdireit[oa]s?\b/.test(s)) return "direito";
  return null;
}
