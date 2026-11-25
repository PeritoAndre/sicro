/**
 * Histograma da saída principal (SVG): as classes de `Histograma.contagens`, as marcas dos percentis 2,5, 50 e
 * 97,5 e, quando há, a linha do limite. Só desenha: posições saem de `min`, `max` e dos valores `Numero.v`.
 * Dono: T3. Peça vazia da abertura.
 */

import type { ResultadoSaida } from "@domain/reconstrucao";

export interface HistogramaProps {
  saida: ResultadoSaida;
  /** Valor do limite na unidade de exibição da saída, se houver. */
  limite: number | null;
}

export function Histograma(_props: HistogramaProps) {
  return null;
}

/** Posição (0 a 1) de `v` no eixo do histograma; fora do eixo fica presa na borda. */
export function posicaoNoEixo(_v: number, _min: number, _max: number): number {
  throw new Error("nao_implementado: Histograma.posicaoNoEixo");
}
