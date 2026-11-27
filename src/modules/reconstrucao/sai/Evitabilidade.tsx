/**
 * F2: "O que sai" da evitabilidade (contrato-f2, (h)): a resposta (ícone pelo lado da probabilidade do critério,
 * "Parada antes do impacto" e a probabilidade com "k de M"), a margem (destaque e histograma com a marca no 0),
 * as distâncias DR × DNE (`DrDne`), "O que mais pesa" e os pontos de virada do critério com o lado. Só desenha:
 * todo número vem pronto do Rust. Dono: T6 (esqueleto da abertura).
 */

import type { CalculoDoc, DescricaoModelo } from "@domain/reconstrucao";

export interface EvitabilidadeProps {
  modelo: DescricaoModelo;
  doc: CalculoDoc;
}

export function Evitabilidade(_props: EvitabilidadeProps) {
  return null;
}
