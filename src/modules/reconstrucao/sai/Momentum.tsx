/**
 * F3: "O que sai" do momentum em 2D (contrato-f3, (j)): a velocidade de cada veículo no impacto (destaque e
 * histograma de cada uma), a tabela por veículo com ΔV e PDOF, a energia depois / antes, o que mais pesa de cada
 * velocidade. Nenhum número formatado aqui: todo texto vem do Rust. Dono: T7 (esqueleto da abertura).
 */

import type { CalculoDoc, DescricaoModelo } from "@domain/reconstrucao";

export interface MomentumProps {
  modelo: DescricaoModelo;
  doc: CalculoDoc;
}

export function Momentum(_props: MomentumProps) {
  return null;
}
