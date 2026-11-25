/**
 * "O que mais pesa": o balanço de incerteza em barras, da entrada que mais contribui para a que menos
 * (`documento.balancoOrdenado`), com o rótulo da entrada e a fração pronta ("62 %"). Dono: T3.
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
