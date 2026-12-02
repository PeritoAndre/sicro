/**
 * Notação FDI (ISO 3950): quadrante × 10 + unidade. Permanentes 11–48, decíduos 51–85.
 * Q1/Q5 superior direito, Q2/Q6 superior esquerdo, Q3/Q7 inferior esquerdo, Q4/Q8 inferior direito
 * (lados do periciado).
 */

/** O = oclusal/incisal · M = mesial · D = distal · V = vestibular · L = lingual/palatina. */
export type Face = "O" | "M" | "D" | "V" | "L";
export const FACES: readonly Face[] = ["O", "M", "D", "V", "L"];

export type TipoDente = "incisivo" | "canino" | "premolar" | "molar";

const faixa = (q: number, ate: number) => Array.from({ length: ate }, (_, i) => q * 10 + i + 1);

export const PERMANENTES: readonly number[] = [1, 2, 3, 4].flatMap((q) => faixa(q, 8));
export const DECIDUOS: readonly number[] = [5, 6, 7, 8].flatMap((q) => faixa(q, 5));
export const TODOS_FDI: readonly number[] = [...PERMANENTES, ...DECIDUOS];

export const quadrante = (n: number): number => Math.floor(n / 10);
export const unidade = (n: number): number => n % 10;

export function ehFdi(n: unknown): n is number {
  if (typeof n !== "number" || !Number.isInteger(n)) return false;
  const q = quadrante(n);
  const u = unidade(n);
  return (q >= 1 && q <= 4 && u >= 1 && u <= 8) || (q >= 5 && q <= 8 && u >= 1 && u <= 5);
}

/** Lança com mensagem legível (a IA e a interface mostram o erro). */
export function exigirFdi(n: unknown): number {
  const v = typeof n === "string" ? Number(n) : n;
  if (!ehFdi(v)) throw new Error(`Dente inválido na notação FDI: ${String(n)} (use 11–48 ou 51–85).`);
  return v;
}

export const ehDeciduo = (n: number): boolean => quadrante(n) >= 5;
export const ehSuperior = (n: number): boolean => [1, 2, 5, 6].includes(quadrante(n));
/** Direita do periciado (esquerda de quem olha o odontograma). */
export const ehDireito = (n: number): boolean => [1, 4, 5, 8].includes(quadrante(n));
export const ehAnterior = (n: number): boolean => unidade(n) <= 3;

/** Posição na arcada = número do permanente daquele lugar (51 → 11). */
export const posicaoDe = (n: number): number => (ehDeciduo(n) ? n - 40 : n);
/** Decíduo daquela posição, se existe (16–18 não têm). */
export const deciduoDa = (pos: number): number | null => (unidade(pos) <= 5 ? posicaoDe(pos) + 40 : null);

export function tipoDente(n: number): TipoDente {
  const u = unidade(n);
  if (u <= 2) return "incisivo";
  if (u === 3) return "canino";
  if (!ehDeciduo(n) && u <= 5) return "premolar";
  return "molar";
}

const NOME_PERM = ["", "incisivo central", "incisivo lateral", "canino", "primeiro pré-molar", "segundo pré-molar", "primeiro molar", "segundo molar", "terceiro molar"];
const NOME_DEC = ["", "incisivo central", "incisivo lateral", "canino", "primeiro molar", "segundo molar"];

/** "incisivo central superior direito", "primeiro molar inferior esquerdo decíduo". */
export function nomeDente(n: number): string {
  const u = unidade(n);
  const base = ehDeciduo(n) ? NOME_DEC[u] : NOME_PERM[u];
  return `${base} ${ehSuperior(n) ? "superior" : "inferior"} ${ehDireito(n) ? "direito" : "esquerdo"}${ehDeciduo(n) ? " decíduo" : ""}`;
}

/** Nome da face no dente: incisal nos anteriores, palatina nos superiores. */
export function nomeFace(n: number, f: Face): string {
  switch (f) {
    case "O":
      return ehAnterior(n) ? "incisal" : "oclusal";
    case "L":
      return ehSuperior(n) ? "palatina" : "lingual";
    case "M":
      return "mesial";
    case "D":
      return "distal";
    case "V":
      return "vestibular";
  }
}

/** Sigla clínica: I/O, M, D, V, P/L. */
export function siglaFace(n: number, f: Face): string {
  if (f === "O") return ehAnterior(n) ? "I" : "O";
  if (f === "L") return ehSuperior(n) ? "P" : "L";
  return f;
}

/** Ordem de leitura do odontograma: 18→11, 21→28, 48→41, 31→38 (da esquerda para a direita na tela). */
export const ORDEM_SUPERIOR_POS: readonly number[] = [18, 17, 16, 15, 14, 13, 12, 11, 21, 22, 23, 24, 25, 26, 27, 28];
export const ORDEM_INFERIOR_POS: readonly number[] = [48, 47, 46, 45, 44, 43, 42, 41, 31, 32, 33, 34, 35, 36, 37, 38];
