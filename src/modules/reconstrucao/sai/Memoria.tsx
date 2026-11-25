/**
 * Diálogo "Memória de cálculo": a fórmula do modelo e os passos do caso central (expressão, valores substituídos,
 * resultado), como vieram do Rust. Dono: T3. Peça vazia da abertura.
 */

import type { DescricaoModelo, PassoMemoria } from "@domain/reconstrucao";

export interface MemoriaProps {
  modelo: DescricaoModelo;
  passos: readonly PassoMemoria[];
  onFechar(): void;
}

export function Memoria(_props: MemoriaProps) {
  return null;
}
