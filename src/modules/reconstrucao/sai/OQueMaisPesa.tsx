/**
 * "O que mais pesa": o balanço de incerteza da saída principal em barras, da entrada que mais contribui para a
 * que menos (`documento.balancoOrdenado(saida)`), com o rótulo da entrada e a fração pronta ("62 %"). Dono: T3.
 * Peça vazia da abertura.
 */

import type { DescricaoModelo, LinhaBalanco } from "@domain/reconstrucao";

export interface OQueMaisPesaProps {
  modelo: DescricaoModelo;
  balanco: readonly LinhaBalanco[];
}

export function OQueMaisPesa(_props: OQueMaisPesaProps) {
  return null;
}
